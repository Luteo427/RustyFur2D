# Записи 1607001–1608000

[По модулям](README.md) · [Предыдущий том](symbols-1607.md) · [Следующий том](symbols-1609.md)

<a id="sym-1607001"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 239 · prototype

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getNumSamples() const
```

Комментарий исходника

```
! Get number of samples written so far.
! ...
```

<a id="sym-1607002"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 242 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getTimeSampling() const
```

AST · строки 242–252

```
244 Если ( m_positionsProperty.valid() )
246   Возвращает m_positionsProperty.getTimeSampling()
248 Иначе
250   Возвращает getObject().getArchive().getTimeSampling( 0 )
```

<a id="sym-1607003"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 254 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::get(Sample & iSamp,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 260](symbols-1608.md#sym-1607004)

<a id="sym-1607004"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 257 · function

```
Sample Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getValue(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

AST · строки 257–262

```
259 Объявляет — Sample smp;
260 Вызывает get( smp, iSS )
261 Возвращает smp
```

<a id="sym-1607005"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceCountsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 264 · function

```
Abc::IInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceCountsProperty() const
```

AST · строки 264–265

```
265 Возвращает m_faceCountsProperty
```

<a id="sym-1607006"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceIndicesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 266 · function

```
Abc::IInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceIndicesProperty() const
```

AST · строки 266–267

```
267 Возвращает m_faceIndicesProperty
```

<a id="sym-1607007"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getPositionsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 268 · function

```
Abc::IP3fArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getPositionsProperty() const
```

AST · строки 268–269

```
269 Возвращает m_positionsProperty
```

<a id="sym-1607008"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceVaryingInterpolateBoundaryProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 271 · function

```
Abc::IInt32Property Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceVaryingInterpolateBoundaryProperty() const
```

AST · строки 271–272

```
272 Возвращает m_faceVaryingInterpolateBoundaryProperty
```

<a id="sym-1607009"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceVaryingPropagateCornersProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 274 · function

```
Abc::IInt32Property Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceVaryingPropagateCornersProperty() const
```

AST · строки 274–275

```
275 Возвращает m_faceVaryingPropagateCornersProperty
```

<a id="sym-1607010"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getInterpolateBoundaryProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 277 · function

```
Abc::IInt32Property Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getInterpolateBoundaryProperty() const
```

AST · строки 277–278

```
278 Возвращает m_interpolateBoundaryProperty
```

<a id="sym-1607011"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getCreaseIndicesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 280 · function

```
Abc::IInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getCreaseIndicesProperty() const
```

AST · строки 280–281

```
281 Возвращает m_creaseIndicesProperty
```

<a id="sym-1607012"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getCreaseLengthsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 282 · function

```
Abc::IInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getCreaseLengthsProperty() const
```

AST · строки 282–283

```
283 Возвращает m_creaseLengthsProperty
```

<a id="sym-1607013"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getCreaseSharpnessesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 284 · function

```
Abc::IFloatArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getCreaseSharpnessesProperty() const
```

AST · строки 284–285

```
285 Возвращает m_creaseSharpnessesProperty
```

<a id="sym-1607014"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getCornerIndicesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 287 · function

```
Abc::IInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getCornerIndicesProperty() const
```

AST · строки 287–288

```
288 Возвращает m_cornerIndicesProperty
```

<a id="sym-1607015"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getCornerSharpnessesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 289 · function

```
Abc::IFloatArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getCornerSharpnessesProperty() const
```

AST · строки 289–290

```
290 Возвращает m_cornerSharpnessesProperty
```

<a id="sym-1607016"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getHolesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 292 · function

```
Abc::IInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getHolesProperty() const
```

AST · строки 292–292

```
292 Возвращает m_holesProperty
```

<a id="sym-1607017"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getSubdivisionSchemeProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 294 · function

```
Abc::IStringProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getSubdivisionSchemeProperty() const
```

AST · строки 294–295

```
295 Возвращает m_subdSchemeProperty
```

<a id="sym-1607018"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getVelocitiesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 297 · function

```
Abc::IV3fArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getVelocitiesProperty() const
```

AST · строки 297–298

```
298 Возвращает m_velocitiesProperty
```

<a id="sym-1607019"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getUVsParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 300 · function

```
IV2fGeomParam Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getUVsParam() const
```

AST · строки 300–303

```
302 Возвращает m_uvsParam
```

<a id="sym-1607020"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 313 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::reset()
```

AST · строки 313–338

```
315 Вызывает m_positionsProperty.reset()
316 Вызывает m_velocitiesProperty.reset()
317 Вызывает m_faceIndicesProperty.reset()
318 Вызывает m_faceCountsProperty.reset()
320 Вызывает m_faceVaryingInterpolateBoundaryProperty.reset()
321 Вызывает m_faceVaryingPropagateCornersProperty.reset()
322 Вызывает m_interpolateBoundaryProperty.reset()
324 Вызывает m_creaseIndicesProperty.reset()
325 Вызывает m_creaseLengthsProperty.reset()
326 Вызывает m_creaseSharpnessesProperty.reset()
328 Вызывает m_cornerIndicesProperty.reset()
329 Вызывает m_cornerSharpnessesProperty.reset()
331 Вызывает m_holesProperty.reset()
333 Вызывает m_subdSchemeProperty.reset()
335 Вызывает m_uvsParam.reset()
337 Вызывает IGeomBaseSchema<SubDSchemaInfo>::reset()
```

<a id="sym-1607021"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 342 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::valid() const
```

AST · строки 342–348

```
344 Возвращает ( IGeomBaseSchema<SubDSchemaInfo>::valid() && m_positionsProperty.valid() && m_faceIndicesProperty.valid() && m_faceCountsProperty.valid() )
```

<a id="sym-1607022"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceSetNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 352 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceSetNames(std::vector<std::string> & oFaceSetNames)
```

Комментарий исходника

```
FaceSet related
! Appends the names of any FaceSets for this SubD.
```

<a id="sym-1607023"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 353 · prototype

```
IFaceSet Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::getFaceSet(const std::string & iFaceSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607024"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::hasFaceSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 354 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::hasFaceSet(const std::string & iFaceSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607025"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 358 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(ISubDSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1607026"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::ISubDSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 361 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::ISubDSchema(const ISubDSchema & iCopy)
```

AST · строки 361–365

```
362 Инициализирует — : IGeomBaseSchema<SubDSchemaInfo>()
364 Записывает в *this значение iCopy
```

<a id="sym-1607027"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 366 · prototype

```
const ISubDSchema & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::operator =(const ISubDSchema & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607028"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 369 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::init(const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 206](symbols-1607.md#sym-1606997) · [строка 218](symbols-1607.md#sym-1606998)

<a id="sym-1607029"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::loadFaceSetNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ISubD.h, строка 405 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ISubDSchema::loadFaceSetNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607030"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::IXformSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 70 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::IXformSchema()
```

AST · строки 70–75

```
72 Записывает в m_useArrayProp значение false
73 Записывает в m_isConstant значение true
74 Записывает в m_isConstantIdentity значение true
```

<a id="sym-1607031"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::IXformSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 83 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::IXformSchema(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 83–92

```
87 Инициализирует — : Abc::ISchema<XformSchemaInfo>( iParent, iName, iArg0, iArg1 )
91 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1607032"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::IXformSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 98 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::IXformSchema(const ICompoundProperty & iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 98–104

```
101 Инициализирует — : Abc::ISchema<XformSchemaInfo>( iProp, iArg0, iArg1 )
103 Вызывает init( iArg0, iArg1 )
```

<a id="sym-1607033"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 106 · prototype

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getTimeSampling() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607034"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::isConstant

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 108 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::isConstant() const
```

AST · строки 108–108

```
108 Возвращает m_isConstant
```

<a id="sym-1607035"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::isConstantIdentity

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 111 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::isConstantIdentity() const
```

AST · строки 111–111

```
111 Возвращает m_isConstantIdentity
```

<a id="sym-1607036"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 113 · prototype

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getNumSamples() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607037"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 116 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::get(XformSample & oSamp,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

Комментарий исходника

```
! fill the supplied sample reference with values
```

<a id="sym-1607038"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 119 · prototype

```
XformSample Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getValue(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607039"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getChildBoundsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 122 · function

```
Abc::IBox3dProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getChildBoundsProperty() const
```

AST · строки 122–125

```
124 Возвращает m_childBoundsProperty
```

<a id="sym-1607040"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getInheritsXforms

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 129 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getInheritsXforms(const Abc::ISampleSelector & iSS=Abc::ISampleSelector ()) const
```

Комментарий исходника

```
lightweight get to avoid constructing a sample
see XformSample.h for explanation of this property
```

<a id="sym-1607041"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getNumOps

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 132 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getNumOps() const
```

Возвращает результат m_sample.getNumOps без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает m_sample.getNumOps()
```

<a id="sym-1607042"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 136 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::reset()
```

AST · строки 136–148

```
138 Вызывает m_childBoundsProperty.reset()
139 Записывает в m_sample значение XformSample()
140 Вызывает m_inheritsProperty.reset()
141 Записывает в m_isConstant значение true
142 Записывает в m_isConstantIdentity значение true
144 Вызывает m_arbGeomParams.reset()
145 Вызывает m_userProperties.reset()
147 Вызывает super_type::reset()
```

<a id="sym-1607043"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 151 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::valid() const
```

AST · строки 151–154

```
153 Возвращает ( super_type::valid() )
```

<a id="sym-1607044"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getArbGeomParams

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 156 · function

```
ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getArbGeomParams() const
```

AST · строки 156–156

```
156 Возвращает m_arbGeomParams
```

<a id="sym-1607045"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getUserProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 158 · function

```
ICompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getUserProperties() const
```

AST · строки 158–158

```
158 Возвращает m_userProperties
```

<a id="sym-1607046"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 162 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(this_type::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1607047"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 182 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::init(const Abc::Argument & iArg0,const Abc::Argument & iArg1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 91](symbols-1608.md#sym-1607031) · [строка 103](symbols-1608.md#sym-1607032)

<a id="sym-1607048"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getChannelValues

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/IXform.h, строка 188 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::IXformSchema::getChannelValues(const AbcA::index_t iSampleIndex,XformSample & oSamp) const
```

Комментарий исходника

```
fills m_valVec with data
```

<a id="sym-1607049"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::OCameraSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 66 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::OCameraSchema()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1607050"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::OCameraSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 72 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::OCameraSchema(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument (),const Abc::Argument & iArg3=Abc::Argument ())
```

AST · строки 72–100

```
79 Инициализирует — : Abc::OSchema<CameraSchemaInfo>( iParent, iName, iArg0, iArg1, iArg2, iArg3 )
83 Объявляет — AbcA::TimeSamplingPtr tsPtr = Abc::GetTimeSampling( iArg0, iArg1, iArg2, iArg3 );
85 Объявляет — uint32_t tsIndex = Abc::GetTimeSamplingIndex( iArg0, iArg1, iArg2, iArg3 );
91 Если (tsPtr)
93   Записывает в tsIndex значение iParent->getObject()->getArchive()->addTimeSampling( *tsPtr)
99 Вызывает init( tsIndex )
```

<a id="sym-1607051"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 109 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::getTimeSampling() const
```

Возвращает результат m_coreProperties.getTimeSampling без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–110

```
110 Возвращает m_coreProperties.getTimeSampling()
```

<a id="sym-1607052"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 118 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::getNumSamples()
```

Возвращает результат m_coreProperties.getNumSamples без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–119

```
119 Возвращает m_coreProperties.getNumSamples()
```

<a id="sym-1607053"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 122 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::set(const CameraSample & iSamp)
```

Комментарий исходника

```
! Set a sample
```

<a id="sym-1607054"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::setFromPrevious

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 125 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::setFromPrevious()
```

Комментарий исходника

```
! Set from previous sample.
```

<a id="sym-1607055"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 127 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::setTimeSampling(uint32_t iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607056"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 128 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607057"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::getUserProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 130 · prototype

```
Abc::OCompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::getUserProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607058"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::getArbGeomParams

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 131 · prototype

```
Abc::OCompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::getArbGeomParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607059"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::getChildBoundsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 133 · prototype

```
Abc::OBox3dProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::getChildBoundsProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607060"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 143 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::reset()
```

AST · строки 143–152

```
145 Вызывает m_coreProperties.reset()
146 Вызывает m_childBoundsProperty.reset()
147 Вызывает m_userProperties.reset()
148 Вызывает m_arbGeomParams.reset()
149 Вызывает m_bigFilmBackChannelsProperty.reset()
150 Вызывает m_smallFilmBackChannelsProperty.reset()
151 Вызывает Abc::OSchema<CameraSchemaInfo>::reset()
```

<a id="sym-1607061"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 155 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::valid() const
```

AST · строки 155–159

```
157 Возвращает ( Abc::OSchema<CameraSchemaInfo>::valid() && m_coreProperties.valid() )
```

<a id="sym-1607062"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 163 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(OCameraSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1607063"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCamera.h, строка 166 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCameraSchema::init(uint32_t iTsIdx)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 99](symbols-1608.md#sym-1607050)

<a id="sym-1607064"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 73 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::Sample()
```

AST · строки 73–82

```
78 Вызывает reset()
79 Записывает в m_type значение kCubic
80 Записывает в m_wrap значение kNonPeriodic
81 Записывает в m_basis значение kBezierBasis
```

<a id="sym-1607065"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 86 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::Sample(const Abc::P3fArraySample & iPos)
```

AST · строки 86–95

```
87 Инициализирует — : m_positions( iPos )
92 Записывает в m_type значение kCubic
93 Записывает в m_wrap значение kNonPeriodic
94 Записывает в m_basis значение kBezierBasis
```

<a id="sym-1607066"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 103 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::Sample(const Abc::P3fArraySample & iPos,const Abc::Int32ArraySample & iNVertices,const CurveType & iType=kCubic,const CurvePeriodicity iWrap=kNonPeriodic,const OFloatGeomParam::Sample & iWidths=OFloatGeomParam::Sample (),const OV2fGeomParam::Sample & iUVs=OV2fGeomParam::Sample (),const ON3fGeomParam::Sample & iNormals=ON3fGeomParam::Sample (),const BasisType & iBasis=kBezierBasis,const Abc::FloatArraySample & iPosWeight=Abc::FloatArraySample (),const Abc::UcharArraySample & iOrders=Abc::UcharArraySample (),const Abc::FloatArraySample & iKnots=Abc::FloatArraySample ())
```

AST · строки 103–127

```
117 Инициализирует — : m_positions( iPos ), m_nVertices( iNVertices ), m_type( iType ), m_wrap( iWrap ), m_widths( iWidths ), m_uvs( iUVs ), m_normals( iNormals ), m_basis( iBasis ), m_positionWeights( iPosWeight ), m_orders( iOrders ), m_knots( iKnots )
127 Пустое тело функции.
```

<a id="sym-1607067"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getWidths

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 130 · function

```
const OFloatGeomParam::Sample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getWidths() const
```

Границы Ctags · строки 130–130

```
130 Возвращает m_widths
```

<a id="sym-1607068"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setWidths

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 131 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setWidths(const OFloatGeomParam::Sample & iWidths)
```

Выполняет присваивание m_widths из iWidths. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–132

```
132 Записывает в m_widths значение iWidths
```

<a id="sym-1607069"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 135 · function

```
const Abc::P3fArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getPositions() const
```

Границы Ctags · строки 135–135

```
135 Возвращает m_positions
```

<a id="sym-1607070"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 136 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setPositions(const Abc::P3fArraySample & iSmp)
```

Выполняет присваивание m_positions из iSmp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–137

```
137 Записывает в m_positions значение iSmp
```

<a id="sym-1607071"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getPositionWeights

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 140 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getPositionWeights() const
```

Границы Ctags · строки 140–141

```
141 Возвращает m_positionWeights
```

<a id="sym-1607072"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setPositionWeights

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 142 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setPositionWeights(const Abc::FloatArraySample & iSmp)
```

Выполняет присваивание m_positionWeights из iSmp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–143

```
143 Записывает в m_positionWeights значение iSmp
```

<a id="sym-1607073"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 146 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setType(const CurveType & iType)
```

Выполняет присваивание m_type из iType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–147

```
147 Записывает в m_type значение iType
```

<a id="sym-1607074"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 148 · function

```
CurveType Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getType() const
```

AST · строки 148–148

```
148 Возвращает m_type
```

<a id="sym-1607075"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setWrap

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 151 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setWrap(const CurvePeriodicity & iWrap)
```

Выполняет присваивание m_wrap из iWrap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–152

```
152 Записывает в m_wrap значение iWrap
```

<a id="sym-1607076"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getWrap

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 153 · function

```
CurvePeriodicity Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getWrap() const
```

AST · строки 153–153

```
153 Возвращает m_wrap
```

<a id="sym-1607077"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getNumCurves

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 155 · function

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getNumCurves() const
```

Возвращает результат m_nVertices.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает m_nVertices.size()
```

<a id="sym-1607078"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setCurvesNumVertices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 159 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setCurvesNumVertices(const Abc::Int32ArraySample & iNVertices)
```

Выполняет присваивание m_nVertices из iNVertices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–160

```
160 Записывает в m_nVertices значение iNVertices
```

<a id="sym-1607079"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getCurvesNumVertices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 161 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getCurvesNumVertices() const
```

Границы Ctags · строки 161–162

```
162 Возвращает m_nVertices
```

<a id="sym-1607080"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getUVs

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 165 · function

```
const OV2fGeomParam::Sample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getUVs() const
```

Границы Ctags · строки 165–165

```
165 Возвращает m_uvs
```

<a id="sym-1607081"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setUVs

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 166 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setUVs(const OV2fGeomParam::Sample & iUVs)
```

Выполняет присваивание m_uvs из iUVs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–167

```
167 Записывает в m_uvs значение iUVs
```

<a id="sym-1607082"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 170 · function

```
const Abc::Box3d & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getSelfBounds() const
```

Границы Ctags · строки 170–170

```
170 Возвращает m_selfBounds
```

<a id="sym-1607083"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 171 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setSelfBounds(const Abc::Box3d & iBnds)
```

Выполняет присваивание m_selfBounds из iBnds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–172

```
172 Записывает в m_selfBounds значение iBnds
```

<a id="sym-1607084"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 175 · function

```
const Abc::V3fArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getVelocities() const
```

Границы Ctags · строки 175–175

```
175 Возвращает m_velocities
```

<a id="sym-1607085"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 176 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setVelocities(const Abc::V3fArraySample & iVelocities)
```

Выполняет присваивание m_velocities из iVelocities. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–177

```
177 Записывает в m_velocities значение iVelocities
```

<a id="sym-1607086"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getNormals

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 180 · function

```
const ON3fGeomParam::Sample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getNormals() const
```

Границы Ctags · строки 180–180

```
180 Возвращает m_normals
```

<a id="sym-1607087"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setNormals

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 181 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setNormals(const ON3fGeomParam::Sample & iNormals)
```

Выполняет присваивание m_normals из iNormals. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–182

```
182 Записывает в m_normals значение iNormals
```

<a id="sym-1607088"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getBasis

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 185 · function

```
BasisType Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getBasis() const
```

AST · строки 185–185

```
185 Возвращает m_basis
```

<a id="sym-1607089"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setBasis

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 186 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setBasis(const BasisType & iBasis)
```

Выполняет присваивание m_basis из iBasis. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–187

```
187 Записывает в m_basis значение iBasis
```

<a id="sym-1607090"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getOrders

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 190 · function

```
const Abc::UcharArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getOrders() const
```

Границы Ctags · строки 190–190

```
190 Возвращает m_orders
```

<a id="sym-1607091"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setOrders

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 191 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setOrders(const Abc::UcharArraySample & iOrders)
```

Выполняет присваивание m_orders из iOrders. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–192

```
192 Записывает в m_orders значение iOrders
```

<a id="sym-1607092"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getKnots

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 195 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::getKnots() const
```

Границы Ctags · строки 195–195

```
195 Возвращает m_knots
```

<a id="sym-1607093"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setKnots

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 196 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::setKnots(const Abc::FloatArraySample & iKnots)
```

Выполняет присваивание m_knots из iKnots. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–197

```
197 Записывает в m_knots значение iKnots
```

<a id="sym-1607094"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 199 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::reset()
```

AST · строки 199–218

```
201 Вызывает m_positions.reset()
202 Вызывает m_positionWeights.reset()
203 Вызывает m_velocities.reset()
204 Вызывает m_uvs.reset()
205 Вызывает m_normals.reset()
206 Вызывает m_widths.reset()
208 Вызывает m_nVertices.reset()
210 Вызывает m_orders.reset()
211 Вызывает m_knots.reset()
213 Вызывает m_selfBounds.makeEmpty()
215 Записывает в m_type значение kCubic
216 Записывает в m_wrap значение kNonPeriodic
217 Записывает в m_basis значение kBezierBasis
```

<a id="sym-1607095"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::isPartialSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 220 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::Sample::isPartialSample() const
```

AST · строки 220–231

```
222 Если ( !m_positions.getData() )
224   Если ( m_uvs.getVals() || m_normals.getVals() || m_velocities.getData() )
226     Возвращает true
230 Возвращает false
```

<a id="sym-1607096"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::OCurvesSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 276 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::OCurvesSchema()
```

AST · строки 276–281

```
278 Записывает в m_selectiveExport значение false
279 Записывает в m_numSamples значение 0
280 Записывает в m_timeSamplingIndex значение 0
```

<a id="sym-1607097"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::OCurvesSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 288 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::OCurvesSchema(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument (),const Abc::Argument & iArg3=Abc::Argument ())
```

AST · строки 288–312

```
294 Инициализирует — : OGeomBaseSchema<CurvesSchemaInfo>( iParent, iName, iArg0, iArg1, iArg2, iArg3)
299 Объявляет — AbcA::TimeSamplingPtr tsPtr = Abc::GetTimeSampling( iArg0, iArg1, iArg2, iArg3 );
302 Объявляет — AbcA::index_t tsIndex = Abc::GetTimeSamplingIndex( iArg0, iArg1, iArg2, iArg3 );
305 Если ( tsPtr )
307   Записывает в tsIndex значение GetCompoundPropertyWriterPtr( iParent )->getObject( )->getArchive()->addTimeSampling( *tsPtr )
311 Вызывает init( tsIndex, Abc::IsSparse( iArg0, iArg1, iArg2, iArg3 ) )
```

<a id="sym-1607098"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 322 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::getTimeSampling() const
```

AST · строки 322–332

```
324 Если ( m_positionsProperty.valid() )
326   Возвращает m_positionsProperty.getTimeSampling()
328 Иначе
330   Возвращает getObject().getArchive().getTimeSampling( 0 )
```

<a id="sym-1607099"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 334 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::setTimeSampling(uint32_t iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607100"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 335 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607101"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 343 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::getNumSamples() const
```

AST · строки 343–343

```
343 Возвращает m_numSamples
```

<a id="sym-1607102"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 347 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::set(const sample_type & iSamp)
```

Комментарий исходника

```
! Set a sample! Sample zero has to have non-degenerate
! positions, indices and counts.
```

<a id="sym-1607103"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::setFromPrevious

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 351 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::setFromPrevious()
```

Комментарий исходника

```
! Set from previous sample. Will apply to each of positions,
! indices, and counts.
```

<a id="sym-1607104"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 361 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::reset()
```

AST · строки 361–375

```
363 Вызывает m_positionsProperty.reset()
364 Вызывает m_positionWeightsProperty.reset()
365 Вызывает m_uvsParam.reset()
366 Вызывает m_normalsParam.reset()
367 Вызывает m_widthsParam.reset()
368 Вызывает m_nVerticesProperty.reset()
369 Вызывает m_ordersProperty.reset()
370 Вызывает m_knotsProperty.reset()
372 Вызывает m_basisAndTypeProperty.reset()
374 Вызывает OGeomBaseSchema<CurvesSchemaInfo>::reset()
```

<a id="sym-1607105"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 379 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::valid() const
```

AST · строки 379–384

```
381 Возвращает ( ( OGeomBaseSchema<CurvesSchemaInfo>::valid() && m_positionsProperty.valid() ) || m_selectiveExport )
```

<a id="sym-1607106"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 388 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(this_type::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1607107"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 391 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::init(const AbcA::index_t iTsIdx,bool isSparse)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 311](symbols-1608.md#sym-1607097)

<a id="sym-1607108"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::selectiveSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 396 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::selectiveSet(const Sample & iSamp)
```

Комментарий исходника

```
! Set only some property data. Does not need to be a valid schema sample
! This is to be used when created a file which will be layered in to
! another file.
```

<a id="sym-1607109"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createPositionProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 411 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createPositionProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607110"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createVertexProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 412 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createVertexProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607111"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createVelocityProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 413 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createVelocityProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607112"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createUVsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 414 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createUVsProperty(const Sample & iSamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607113"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createNormalsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 415 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createNormalsProperty(const Sample & iSamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607114"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createWidthProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 416 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createWidthProperty(const Sample & iSamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607115"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createPositionWeightsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 417 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createPositionWeightsProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607116"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createOrdersProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 418 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createOrdersProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607117"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createKnotsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 419 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::createKnotsProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607118"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::calcBasisAndType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OCurves.h, строка 420 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OCurvesSchema::calcBasisAndType(Alembic::Util::uint8_t (& basisAndType)[4],const Sample & iSamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607119"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 65 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает reset()
```

<a id="sym-1607120"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 76 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::Sample(const Abc::Int32ArraySample & iFaceNums)
```

AST · строки 76–78

```
77 Инициализирует — : m_faces( iFaceNums )
78 Пустое тело функции.
```

<a id="sym-1607121"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::getFaces

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 82 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::getFaces() const
```

Границы Ctags · строки 82–82

```
82 Возвращает m_faces
```

<a id="sym-1607122"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::setFaces

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 83 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::setFaces(const Abc::Int32ArraySample & iFaces)
```

Выполняет присваивание m_faces из iFaces. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–84

```
84 Записывает в m_faces значение iFaces
```

<a id="sym-1607123"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 87 · function

```
const Abc::Box3d & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::getSelfBounds() const
```

Границы Ctags · строки 87–87

```
87 Возвращает m_selfBounds
```

<a id="sym-1607124"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::setSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 88 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::setSelfBounds(const Abc::Box3d & iBnds)
```

Выполняет присваивание m_selfBounds из iBnds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–89

```
89 Записывает в m_selfBounds значение iBnds
```

<a id="sym-1607125"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 91 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::Sample::reset()
```

AST · строки 91–96

```
93 Вызывает m_faces.reset()
95 Вызывает m_selfBounds.makeEmpty()
```

<a id="sym-1607126"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::OFaceSetSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 119 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::OFaceSetSchema()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1607127"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::OFaceSetSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 127 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::OFaceSetSchema(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument (),const Abc::Argument & iArg3=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new faceset writer.
! The first argument is an CompoundPropertyWriterPtr to use as a parent.
! The next is the name to give the schema which is usually the default
! name given by OFaceSet (.faceset)   The remaining optional arguments
! can be used to override the ErrorHandlerPolicy, to specify
! MetaData, specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607128"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::OFaceSetSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 140 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::OFaceSetSchema(Abc::OCompoundProperty iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new faceset writer.
! The first argument is an OCompundProperty to use as a parent, and from
! which the ErrorHandlerPolicy is derived.  The next is the name to give
! the schema which is usually the default name given by OFaceSet
! (.faceset) The remaining optional arguments can be used to specify
! MetaData, specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607129"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 158 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::getNumSamples() const
```

Возвращает результат m_facesProperty.getNumSamples без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–159

```
159 Возвращает m_facesProperty.getNumSamples()
```

<a id="sym-1607130"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 162 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::set(const Sample & iSamp)
```

Комментарий исходника

```
! Set a sample! First sample must have the list of faces in the faceset.
```

<a id="sym-1607131"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 164 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::setTimeSampling(uint32_t iTimeSamplingID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607132"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 165 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607133"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::setFaceExclusivity

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 167 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::setFaceExclusivity(FaceSetExclusivity iFacesExclusive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607134"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::getFaceExclusivity

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 168 · function

```
FaceSetExclusivity Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::getFaceExclusivity()
```

AST · строки 168–168

```
168 Возвращает m_facesExclusive
```

<a id="sym-1607135"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 177 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::reset()
```

AST · строки 177–182

```
179 Вызывает m_facesProperty.reset()
181 Вызывает OGeomBaseSchema<FaceSetSchemaInfo>::reset()
```

<a id="sym-1607136"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 185 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::valid() const
```

AST · строки 185–190

```
187 Возвращает ( OGeomBaseSchema<FaceSetSchemaInfo>::valid() && m_facesProperty.valid() )
```

<a id="sym-1607137"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 194 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(OFaceSetSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1607138"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::_recordExclusivityHint

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 197 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::_recordExclusivityHint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607139"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 199 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OFaceSetSchema::init(AbcA::CompoundPropertyWriterPtr iParent,const Abc::Argument & iArg0,const Abc::Argument & iArg1,const Abc::Argument & iArg2,const Abc::Argument & iArg3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607140"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::computeBoundsFromPositionsByFaces

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OFaceSet.h, строка 217 · prototype

```
Abc::Box3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::computeBoundsFromPositionsByFaces(const Int32ArraySample & faces,const Int32ArraySample & meshFaceCounts,const Int32ArraySample & vertexIndices,const P3fArraySample & meshP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607141"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::OGeomBaseSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomBase.h, строка 74 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::OGeomBaseSchema()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1607142"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::OGeomBaseSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomBase.h, строка 78 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::OGeomBaseSchema(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument (),const Argument & iArg3=Argument ())
```

AST · строки 78–101

```
84 Инициализирует — : Abc::OSchema<info_type>( iParent, iName, iArg0, iArg1, iArg2, iArg3 )
86 Объявляет — AbcA::TimeSamplingPtr tsPtr = Abc::GetTimeSampling( iArg0, iArg1, iArg2, iArg3 );
88 Объявляет — uint32_t tsIndex = Abc::GetTimeSamplingIndex( iArg0, iArg1, iArg2, iArg3 );
93 Если ( tsPtr )
95   Записывает в tsIndex значение iParent->getObject()->getArchive()->addTimeSampling( *tsPtr )
100 Вызывает init( tsIndex, Abc::IsSparse( iArg0, iArg1, iArg2, iArg3 ) )
```

<a id="sym-1607143"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomBase.h, строка 103 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::reset()
```

AST · строки 103–110

```
105 Вызывает m_selfBoundsProperty.reset()
106 Вызывает m_childBoundsProperty.reset()
107 Вызывает m_arbGeomParams.reset()
108 Вызывает m_userProperties.reset()
109 Вызывает Abc::OSchema<info_type>::reset()
```

<a id="sym-1607144"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomBase.h, строка 112 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::valid() const
```

AST · строки 112–115

```
114 Возвращает ( Abc::OSchema<info_type>::valid() )
```

<a id="sym-1607145"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::getArbGeomParams

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomBase.h, строка 117 · function

```
Abc::OCompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::getArbGeomParams()
```

AST · строки 117–135

```
121 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OGeomBaseSchema::getArbGeomParams()" )
123 Если ( ! m_arbGeomParams )
125   Записывает в m_arbGeomParams значение Abc::OCompoundProperty( this->getPtr(), ".arbGeomParams" )
129 Возвращает m_arbGeomParams
131 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
133 Объявляет — Abc::OCompoundProperty ret;
134 Возвращает ret
```

<a id="sym-1607146"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::getUserProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomBase.h, строка 137 · function

```
Abc::OCompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::getUserProperties()
```

AST · строки 137–155

```
141 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OGeomBaseSchema::getUserProperties()" )
143 Если ( ! m_userProperties )
145   Записывает в m_userProperties значение Abc::OCompoundProperty( this->getPtr(), ".userProperties" )
149 Возвращает m_userProperties
151 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
153 Объявляет — Abc::OCompoundProperty ret;
154 Возвращает ret
```

<a id="sym-1607147"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::getChildBoundsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomBase.h, строка 157 · function

```
Abc::OBox3dProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::getChildBoundsProperty()
```

AST · строки 157–177

```
160 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OGeomBaseSchema::getChildBoundsProperty()" )
163 Если ( ! m_childBoundsProperty )
165   Объявляет — AbcA::CompoundPropertyWriterPtr _this = this->getPtr();
170   Записывает в m_childBoundsProperty значение Abc::OBox3dProperty( _this, ".childBnds", m_selfBoundsProperty.getTimeSampling() )
175 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
176 Возвращает m_childBoundsProperty
```

<a id="sym-1607148"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomBase.h, строка 181 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::init(uint32_t iTsIndex,bool isSparse)
```

AST · строки 181–191

```
183 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OGeomBaseSchema::init()" )
185 Если ( !isSparse )
187   Вызывает createSelfBoundsProperty(iTsIndex, 0)
190 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1607149"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::createSelfBoundsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomBase.h, строка 194 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OGeomBaseSchema::createSelfBoundsProperty(uint32_t iTsIndex,size_t iNumSamples)
```

AST · строки 194–212

```
196 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OGeomBaseSchema::createSelfBoundsProperty()" )
198 Если ( m_selfBoundsProperty.valid() )
200   Завершает вызов без значения
203 Записывает в m_selfBoundsProperty значение Abc::OBox3dProperty( this->getPtr(), ".selfBnds", iTsIndex )
206 Объявляет — Abc::Box3d bnds;
207 Цикл — for ( size_t i = 0; i < iNumSamples; ++i )
209   Вызывает m_selfBoundsProperty.set( bnds )
211 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
```

<a id="sym-1607150"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 63 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::Sample()
```

AST · строки 63–65

```
64 Инициализирует — : m_scope( kUnknownScope )
65 Пустое тело функции.
```

<a id="sym-1607151"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 67 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::Sample(const Abc::TypedArraySample<TRAITS> & iVals,GeometryScope iScope)
```

AST · строки 67–71

```
69 Инициализирует — : m_vals( iVals ) , m_scope( iScope )
71 Пустое тело функции.
```

<a id="sym-1607152"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 73 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::Sample(const Abc::TypedArraySample<TRAITS> & iVals,const Abc::UInt32ArraySample & iIndices,GeometryScope iScope)
```

AST · строки 73–79

```
76 Инициализирует — : m_vals( iVals ) , m_indices( iIndices ) , m_scope ( iScope )
79 Пустое тело функции.
```

<a id="sym-1607153"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::setVals

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 81 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::setVals(const Abc::TypedArraySample<TRAITS> & iVals)
```

Выполняет присваивание m_vals из iVals. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–82

```
82 Записывает в m_vals значение iVals
```

<a id="sym-1607154"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::getVals

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 83 · function

```
const Abc::TypedArraySample<TRAITS> & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::getVals() const
```

Границы Ctags · строки 83–84

```
84 Возвращает m_vals
```

<a id="sym-1607155"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::setIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 86 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::setIndices(const Abc::UInt32ArraySample & iIndices)
```

Выполняет присваивание m_indices из iIndices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–87

```
87 Записывает в m_indices значение iIndices
```

<a id="sym-1607156"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::getIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 88 · function

```
const Abc::UInt32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::getIndices() const
```

Границы Ctags · строки 88–89

```
89 Возвращает m_indices
```

<a id="sym-1607157"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::setScope

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 91 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::setScope(GeometryScope iScope)
```

Выполняет присваивание m_scope из iScope. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–92

```
92 Записывает в m_scope значение iScope
```

<a id="sym-1607158"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::getScope

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 93 · function

```
GeometryScope Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::getScope() const
```

AST · строки 93–94

```
94 Возвращает m_scope
```

<a id="sym-1607159"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 96 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::reset()
```

AST · строки 96–101

```
98 Вызывает m_vals.reset()
99 Вызывает m_indices.reset()
100 Записывает в m_scope значение kUnknownScope
```

<a id="sym-1607160"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 103 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::valid() const
```

AST · строки 103–103

```
103 Возвращает m_vals
```

<a id="sym-1607161"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 105 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::Sample::ALEMBIC_OPERATOR_BOOL(valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

<a id="sym-1607162"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getInterpretation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 117 · function

```
const char * Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getInterpretation()
```

Возвращает результат TRAITS::interpretation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает TRAITS::interpretation()
```

<a id="sym-1607163"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::matches

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 122 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::matches(const AbcA::PropertyHeader & iHeader,SchemaInterpMatching iMatching=kStrictMatching)
```

AST · строки 122–142

```
125 Если ( iHeader.isCompound() )
127   Возвращает ( iHeader.getMetaData().get( "podName" ) == Alembic::Util::PODName( TRAITS::dataType().getPod() ) && ( std::string() == getInterpretation() || atoi( iHeader.getMetaData().get( "podExtent" ).c_str() ) == TRAITS::dataType().getExtent() ) ) && prop_type::matches( iHeader.getMetaData(), iMatching )
135 Иначе
135   Если ( iHeader.isArray() )
137     Возвращает prop_type::matches( iHeader, iMatching )
140 Возвращает false
```

<a id="sym-1607164"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::OTypedGeomParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 144 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::OTypedGeomParam()
```

AST · строки 144–149

```
145 Инициализирует — : m_isIndexed(false) , m_scope(kUnknownScope)
148 Пустое тело функции.
```

<a id="sym-1607165"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::OTypedGeomParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 151 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::OTypedGeomParam(OCompoundProperty iParent,const std::string & iName,bool iIsIndexed,GeometryScope iScope,size_t iArrayExtent,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

AST · строки 151–166

```
160 Инициализирует — : m_name( iName ) , m_isIndexed( iIsIndexed ) , m_scope( iScope )
164 Записывает в *this значение OTypedGeomParam( iParent.getPtr(), iName, iIsIndexed, iScope, iArrayExtent, iArg0, iArg1, iArg2 )
```

<a id="sym-1607166"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::OTypedGeomParam

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 168 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::OTypedGeomParam(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,bool iIsIndexed,GeometryScope iScope,size_t iArrayExtent,const Argument & iArg0=Argument (),const Argument & iArg1=Argument (),const Argument & iArg2=Argument ())
```

AST · строки 168–240

```
177 Инициализирует — : m_name( iName ) , m_isIndexed( iIsIndexed ) , m_scope( iScope )
181 Объявляет — Arguments args( Abc::GetErrorHandlerPolicy( iParent ) );
182 Вызывает iArg0.setInto( args )
183 Вызывает iArg1.setInto( args )
184 Вызывает iArg2.setInto( args )
186 Объявляет — AbcA::MetaData md = args.getMetaData();
188 Вызывает SetGeometryScope( md, iScope )
190 Вызывает md.set( "isGeomParam", "true" )
192 Объявляет — std::string podName( Alembic::Util::PODName( TRAITS::dataType().getPod() ) );
195 Объявляет — size_t extent = TRAITS::dataType().getExtent();
197 Вызывает md.set( "podName", podName )
199 Объявляет — std::ostringstream extentStrm;
200 Операция — extentStrm << extent
201 Объявляет — std::string extentStr = extentStrm.str();
202 Вызывает md.set( "podExtent", extentStr )
204 Объявляет — std::ostringstream arrayExtentStrm;
205 Операция — arrayExtentStrm << iArrayExtent
206 Объявляет — std::string arrayExtentStr = arrayExtentStrm.str();
207 Вызывает md.set( "arrayExtent", arrayExtentStr )
209 Вызывает md.set( "interpretation", TRAITS::interpretation() )
211 Объявляет — Abc::ErrorHandler::Policy ehp = args.getErrorHandlerPolicy();
213 Объявляет — AbcA::TimeSamplingPtr tsPtr = args.getTimeSampling();
214 Объявляет — uint32_t tsIndex = args.getTimeSamplingIndex();
219 Если (tsPtr)
221   Объявляет — AbcA::CompoundPropertyWriterPtr parent = GetCompoundPropertyWriterPtr( iParent );
223   Записывает в tsIndex значение parent->getObject()->getArchive()->addTimeSampling(*tsPtr)
227 Если ( m_isIndexed )
229   Записывает в m_cprop значение Abc::OCompoundProperty( iParent, iName, md, ehp )
231   Записывает в m_valProp значение prop_type( m_cprop, ".vals", md, ehp, tsIndex )
233   Записывает в m_indicesProperty значение Abc::OUInt32ArrayProperty( m_cprop, ".indices", tsIndex )
236 Иначе
238   Записывает в m_valProp значение prop_type( iParent, iName, md, ehp, tsIndex )
```

<a id="sym-1607167"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 244 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::set(const sample_type & iSamp)
```

AST · строки 244–263

```
246 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OTypedGeomParam::set()" )
248 Если ( m_valProp.getNumSamples() == 0 )
250   Вызывает m_valProp.set( iSamp.getVals() )
251   Если ( m_isIndexed )
251     Вызывает m_indicesProperty.set( iSamp.getIndices() )
253 Иначе
255   Вызывает SetPropUsePrevIfNull( m_valProp, iSamp.getVals() )
256   Если ( m_isIndexed )
258     Вызывает SetPropUsePrevIfNull( m_indicesProperty, iSamp.getIndices() )
262 Вызывает ALEMBIC_ABC_SAFE_CALL_END_RESET()
```

<a id="sym-1607168"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::setFromPrevious

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 265 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::setFromPrevious()
```

AST · строки 265–274

```
267 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OTypedGeomParam::setFromPrevious()" )
269 Вызывает m_valProp.setFromPrevious()
271 Если ( m_isIndexed )
271   Вызывает m_indicesProperty.setFromPrevious()
273 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
```

<a id="sym-1607169"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 276 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::setTimeSampling(uint32_t iIndex)
```

AST · строки 276–286

```
278 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OTypedGeomParam::setTimeSampling( uint32_t )" )
281 Вызывает m_valProp.setTimeSampling( iIndex )
283 Если ( m_isIndexed )
283   Вызывает m_indicesProperty.setTimeSampling( iIndex )
285 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
```

<a id="sym-1607170"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 288 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

AST · строки 288–302

```
290 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OTypedGeomParam::setTimeSampling( TimeSamplingPtr )" )
293 Если (iTime)
295   Объявляет — uint32_t tsIndex = m_valProp.getParent().getObject().getArchive().addTimeSampling( *iTime);
298   Вызывает setTimeSampling( tsIndex )
301 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
```

<a id="sym-1607171"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 304 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getNumSamples() const
```

AST · строки 304–326

```
306 Вызывает ALEMBIC_ABC_SAFE_CALL_BEGIN( "OTypedGeomParam::getNumSamples()" )
308 Если ( m_isIndexed )
310   Если ( m_indicesProperty )
312     Возвращает std::max( m_indicesProperty.getNumSamples(), m_valProp.getNumSamples() )
315   Иначе
315     Возвращает 0
317 Иначе
319   Если ( m_valProp )
319     Возвращает m_valProp.getNumSamples()
320   Иначе
320     Возвращает 0
323 Вызывает ALEMBIC_ABC_SAFE_CALL_END()
325 Возвращает 0
```

<a id="sym-1607172"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getDataType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 328 · function

```
AbcA::DataType Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getDataType() const
```

Возвращает результат TRAITS::dataType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–328

```
328 Возвращает TRAITS::dataType()
```

<a id="sym-1607173"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::isIndexed

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 330 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::isIndexed() const
```

AST · строки 330–330

```
330 Возвращает m_isIndexed
```

<a id="sym-1607174"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getScope

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 332 · function

```
GeometryScope Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getScope() const
```

AST · строки 332–332

```
332 Возвращает m_scope
```

<a id="sym-1607175"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 334 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getTimeSampling() const
```

Возвращает результат m_valProp.getTimeSampling без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает m_valProp.getTimeSampling()
```

<a id="sym-1607176"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 339 · function

```
const std::string & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getName() const
```

Границы Ctags · строки 339–339

```
339 Возвращает m_name
```

<a id="sym-1607177"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 341 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::valid() const
```

AST · строки 341–345

```
343 Возвращает ( m_valProp.valid() && ( ( ! m_isIndexed ) || m_indicesProperty ) )
```

<a id="sym-1607178"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::ALEMBIC_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 347 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::ALEMBIC_OPERATOR_BOOL(this_type::valid ())
```

[Одноимённые определения макроса](macros.md#macro-17)

<a id="sym-1607179"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 349 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::reset()
```

AST · строки 349–357

```
351 Записывает в m_name значение ""
352 Вызывает m_valProp.reset()
353 Вызывает m_indicesProperty.reset()
354 Вызывает m_cprop.reset()
355 Записывает в m_scope значение kUnknownScope
356 Записывает в m_isIndexed значение false
```

<a id="sym-1607180"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getValueProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 359 · function

```
prop_type Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getValueProperty() const
```

AST · строки 359–359

```
359 Возвращает m_valProp
```

<a id="sym-1607181"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getIndexProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 361 · function

```
OUInt32ArrayProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getIndexProperty() const
```

AST · строки 361–361

```
361 Возвращает m_indicesProperty
```

<a id="sym-1607182"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getErrorHandler

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OGeomParam.h, строка 364 · function

```
Abc::ErrorHandler & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OTypedGeomParam::getErrorHandler() const
```

Возвращает результат m_valProp.getErrorHandler без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 364–365

```
365 Возвращает m_valProp.getErrorHandler()
```

<a id="sym-1607183"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::OLightSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 67 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::OLightSchema()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1607184"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::OLightSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 75 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::OLightSchema(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument (),const Abc::Argument & iArg3=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new light writer.
! The first argument is an CompoundPropertyWriterPtr to use as a parent.
! The next is the name to give the schema which is usually the default
! name given by OLight (.geom)   The remaining optional arguments
! can be used to override the ErrorHandlerPolicy, to specify
! MetaData, specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607185"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::OLightSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 88 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::OLightSchema(Abc::OCompoundProperty iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new light writer.
! The first argument is an OCompundProperty to use as a parent, and from
! which the ErrorHandlerPolicy is derived.  The next is the name to give
! the schema which is usually the default name given by OLight (.geom)
! The remaining optional arguments can be used to specify MetaData,
! specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607186"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 101 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::getTimeSampling() const
```

AST · строки 101–101

```
101 Возвращает m_tsPtr
```

<a id="sym-1607187"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 109 · prototype

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::getNumSamples()
```

Комментарий исходника

```
! All of our properties are not mandatory so we'll just use the
! child bounds.
```

<a id="sym-1607188"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::setCameraSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 111 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::setCameraSample(const CameraSample & iSamp)
```

Комментарий исходника

```
! Set a sample
```

<a id="sym-1607189"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::setFromPrevious

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 114 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::setFromPrevious()
```

Комментарий исходника

```
! Set from previous sample.
```

<a id="sym-1607190"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 116 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::setTimeSampling(uint32_t iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607191"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 117 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607192"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::getUserProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 119 · prototype

```
Abc::OCompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::getUserProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607193"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::getArbGeomParams

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 120 · prototype

```
Abc::OCompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::getArbGeomParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607194"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::getChildBoundsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 121 · prototype

```
Abc::OBox3dProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::getChildBoundsProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607195"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 131 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::reset()
```

AST · строки 131–138

```
133 Вызывает m_userProperties.reset()
134 Вызывает m_arbGeomParams.reset()
135 Вызывает m_cameraSchema.reset()
136 Вызывает m_childBoundsProperty.reset()
137 Вызывает Abc::OSchema<LightSchemaInfo>::reset()
```

<a id="sym-1607196"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 141 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::valid() const
```

AST · строки 141–144

```
143 Возвращает ( Abc::OSchema<LightSchemaInfo>::valid() )
```

<a id="sym-1607197"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 148 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(OLightSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1607198"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OLight.h, строка 152 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OLightSchema::init(AbcA::CompoundPropertyWriterPtr iParent,const Abc::Argument & iArg0,const Abc::Argument & iArg1,const Abc::Argument & iArg2,const Abc::Argument & iArg3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607199"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 67 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает reset()
```

<a id="sym-1607200"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 69 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::Sample(const Abc::P3fArraySample & iPos,const int32_t & iNumU,const int32_t & iNumV,const int32_t & iUOrder,const int32_t & iVOrder,const Abc::FloatArraySample & iUKnot,const Abc::FloatArraySample & iVKnot,const ON3fGeomParam::Sample & iNormals=ON3fGeomParam::Sample (),const OV2fGeomParam::Sample & iUVs=OV2fGeomParam::Sample (),const Abc::FloatArraySample & iPosWeight=Abc::FloatArraySample ())
```

AST · строки 69–100

```
80 Инициализирует — : m_positions( iPos ) , m_numU( iNumU ) , m_numV( iNumV ) , m_uOrder( iUOrder ) , m_vOrder( iVOrder ) , m_uKnot( iUKnot ) , m_vKnot( iVKnot ) , m_positionWeights( iPosWeight ) , m_normals( iNormals ) , m_uvs( iUVs ) , m_trimNumLoops( ABC_GEOM_NUPATCH_NULL_INT_VALUE ) , m_trimNumVertices( Abc::Int32ArraySample() ) , m_trimOrder( Abc::Int32ArraySample() ) , m_trimKnot( Abc::FloatArraySample() ) , m_trimMin( Abc::FloatArraySample() ) , m_trimMax( Abc::FloatArraySample() ) , m_trimU( Abc::FloatArraySample() ) , m_trimV( Abc::FloatArraySample() ) , m_trimW( Abc::FloatArraySample() ) , m_hasTrimCurve( false )
100 Пустое тело функции.
```

<a id="sym-1607201"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 103 · function

```
const Abc::P3fArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getPositions() const
```

Границы Ctags · строки 103–103

```
103 Возвращает m_positions
```

<a id="sym-1607202"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 104 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setPositions(const Abc::P3fArraySample & iSmp)
```

Выполняет присваивание m_positions из iSmp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–105

```
105 Записывает в m_positions значение iSmp
```

<a id="sym-1607203"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getPositionWeights

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 108 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getPositionWeights() const
```

Границы Ctags · строки 108–109

```
109 Возвращает m_positionWeights
```

<a id="sym-1607204"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setPositionWeights

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 110 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setPositionWeights(const Abc::FloatArraySample & iSmp)
```

Выполняет присваивание m_positionWeights из iSmp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–111

```
111 Записывает в m_positionWeights значение iSmp
```

<a id="sym-1607205"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getNu

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 114 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getNu() const
```

AST · строки 114–114

```
114 Возвращает m_numU
```

<a id="sym-1607206"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setNu

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 115 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setNu(const int32_t iNu)
```

Выполняет присваивание m_numU из iNu. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–116

```
116 Записывает в m_numU значение iNu
```

<a id="sym-1607207"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getNv

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 119 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getNv() const
```

AST · строки 119–119

```
119 Возвращает m_numV
```

<a id="sym-1607208"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setNv

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 120 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setNv(const int32_t iNv)
```

Выполняет присваивание m_numV из iNv. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–121

```
121 Записывает в m_numV значение iNv
```

<a id="sym-1607209"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getUOrder

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 124 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getUOrder() const
```

AST · строки 124–124

```
124 Возвращает m_uOrder
```

<a id="sym-1607210"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setUOrder

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 125 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setUOrder(const int32_t iUOrder)
```

Выполняет присваивание m_uOrder из iUOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–126

```
126 Записывает в m_uOrder значение iUOrder
```

<a id="sym-1607211"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getVOrder

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 129 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getVOrder() const
```

AST · строки 129–129

```
129 Возвращает m_vOrder
```

<a id="sym-1607212"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setVOrder

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 130 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setVOrder(const int32_t iVOrder)
```

Выполняет присваивание m_vOrder из iVOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–131

```
131 Записывает в m_vOrder значение iVOrder
```

<a id="sym-1607213"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getUKnot

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 134 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getUKnot() const
```

Границы Ctags · строки 134–134

```
134 Возвращает m_uKnot
```

<a id="sym-1607214"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setUKnot

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 135 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setUKnot(const Abc::FloatArraySample & iUKnot)
```

Выполняет присваивание m_uKnot из iUKnot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–136

```
136 Записывает в m_uKnot значение iUKnot
```

<a id="sym-1607215"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getVKnot

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 139 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getVKnot() const
```

Границы Ctags · строки 139–139

```
139 Возвращает m_vKnot
```

<a id="sym-1607216"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setVKnot

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 140 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setVKnot(const Abc::FloatArraySample & iVKnot)
```

Выполняет присваивание m_vKnot из iVKnot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–141

```
141 Записывает в m_vKnot значение iVKnot
```

<a id="sym-1607217"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getUVs

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 144 · function

```
const OV2fGeomParam::Sample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getUVs() const
```

Границы Ctags · строки 144–144

```
144 Возвращает m_uvs
```

<a id="sym-1607218"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setUVs

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 145 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setUVs(const OV2fGeomParam::Sample & iUVs)
```

Выполняет присваивание m_uvs из iUVs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–146

```
146 Записывает в m_uvs значение iUVs
```

<a id="sym-1607219"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getNormals

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 149 · function

```
const ON3fGeomParam::Sample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getNormals() const
```

Границы Ctags · строки 149–149

```
149 Возвращает m_normals
```

<a id="sym-1607220"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setNormals

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 150 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setNormals(const ON3fGeomParam::Sample & iNormals)
```

Выполняет присваивание m_normals из iNormals. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–151

```
151 Записывает в m_normals значение iNormals
```

<a id="sym-1607221"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 154 · function

```
const Abc::Box3d & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getSelfBounds() const
```

Границы Ctags · строки 154–154

```
154 Возвращает m_selfBounds
```

<a id="sym-1607222"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 155 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setSelfBounds(const Abc::Box3d & iBnds)
```

Выполняет присваивание m_selfBounds из iBnds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–156

```
156 Записывает в m_selfBounds значение iBnds
```

<a id="sym-1607223"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 159 · function

```
const Abc::V3fArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getVelocities() const
```

Границы Ctags · строки 159–159

```
159 Возвращает m_velocities
```

<a id="sym-1607224"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 160 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setVelocities(const Abc::V3fArraySample & iVelocities)
```

Выполняет присваивание m_velocities из iVelocities. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–161

```
161 Записывает в m_velocities значение iVelocities
```

<a id="sym-1607225"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setTrimCurve

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 164 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::setTrimCurve(const int32_t i_trim_nLoops,const Abc::Int32ArraySample & i_trim_nCurves,const Abc::Int32ArraySample & i_trim_n,const Abc::Int32ArraySample & i_trim_order,const Abc::FloatArraySample & i_trim_knot,const Abc::FloatArraySample & i_trim_min,const Abc::FloatArraySample & i_trim_max,const Abc::FloatArraySample & i_trim_u,const Abc::FloatArraySample & i_trim_v,const Abc::FloatArraySample & i_trim_w)
```

AST · строки 164–187

```
175 Записывает в m_trimNumLoops значение i_trim_nLoops
176 Записывает в m_trimNumCurves значение i_trim_nCurves
177 Записывает в m_trimNumVertices значение i_trim_n
178 Записывает в m_trimOrder значение i_trim_order
179 Записывает в m_trimKnot значение i_trim_knot
180 Записывает в m_trimMin значение i_trim_min
181 Записывает в m_trimMax значение i_trim_max
182 Записывает в m_trimU значение i_trim_u
183 Записывает в m_trimV значение i_trim_v
184 Записывает в m_trimW значение i_trim_w
186 Записывает в m_hasTrimCurve значение true
```

<a id="sym-1607226"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimNumLoops

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 189 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimNumLoops() const
```

AST · строки 189–189

```
189 Возвращает m_trimNumLoops
```

<a id="sym-1607227"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimNumCurves

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 190 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimNumCurves() const
```

Границы Ctags · строки 190–191

```
191 Возвращает m_trimNumCurves
```

<a id="sym-1607228"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimNumVertices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 192 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimNumVertices() const
```

Границы Ctags · строки 192–193

```
193 Возвращает m_trimNumVertices
```

<a id="sym-1607229"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimOrder

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 194 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimOrder() const
```

Границы Ctags · строки 194–195

```
195 Возвращает m_trimOrder
```

<a id="sym-1607230"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimKnot

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 196 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimKnot() const
```

Границы Ctags · строки 196–196

```
196 Возвращает m_trimKnot
```

<a id="sym-1607231"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimMin

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 197 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimMin() const
```

Границы Ctags · строки 197–197

```
197 Возвращает m_trimMin
```

<a id="sym-1607232"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimMax

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 198 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimMax() const
```

Границы Ctags · строки 198–198

```
198 Возвращает m_trimMax
```

<a id="sym-1607233"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimU

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 199 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimU() const
```

Границы Ctags · строки 199–199

```
199 Возвращает m_trimU
```

<a id="sym-1607234"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimV

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 200 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimV() const
```

Границы Ctags · строки 200–200

```
200 Возвращает m_trimV
```

<a id="sym-1607235"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimW

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 201 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::getTrimW() const
```

Границы Ctags · строки 201–201

```
201 Возвращает m_trimW
```

<a id="sym-1607236"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::hasTrimCurve

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 203 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::hasTrimCurve() const
```

AST · строки 203–206

```
205 Возвращает m_hasTrimCurve
```

<a id="sym-1607237"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 208 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::reset()
```

AST · строки 208–235

```
210 Вызывает m_positions.reset()
211 Вызывает m_velocities.reset()
212 Записывает в m_numU значение ABC_GEOM_NUPATCH_NULL_INT_VALUE
213 Записывает в m_numV значение ABC_GEOM_NUPATCH_NULL_INT_VALUE
214 Записывает в m_uOrder значение ABC_GEOM_NUPATCH_NULL_INT_VALUE
215 Записывает в m_vOrder значение ABC_GEOM_NUPATCH_NULL_INT_VALUE
216 Вызывает m_uKnot.reset()
217 Вызывает m_vKnot.reset()
218 Вызывает m_positionWeights.reset()
219 Вызывает m_normals.reset()
220 Вызывает m_uvs.reset()
221 Вызывает m_selfBounds.makeEmpty()
224 Записывает в m_trimNumLoops значение ABC_GEOM_NUPATCH_NULL_INT_VALUE
225 Вызывает m_trimNumCurves.reset()
226 Вызывает m_trimNumVertices.reset()
227 Вызывает m_trimOrder.reset()
228 Вызывает m_trimKnot.reset()
229 Вызывает m_trimMin.reset()
230 Вызывает m_trimMax.reset()
231 Вызывает m_trimU.reset()
232 Вызывает m_trimV.reset()
233 Вызывает m_trimW.reset()
234 Записывает в m_hasTrimCurve значение false
```

<a id="sym-1607238"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::isPartialSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 237 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::isPartialSample() const
```

AST · строки 237–248

```
239 Если ( !m_positions.getData() )
241   Если ( m_uvs.getVals() || m_normals.getVals() || m_velocities.getData() )
243     Возвращает true
247 Возвращает false
```

<a id="sym-1607239"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::hasKnotSampleData

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 250 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::Sample::hasKnotSampleData() const
```

AST · строки 250–260

```
252 Если ( (m_numU != ABC_GEOM_NUPATCH_NULL_INT_VALUE) || (m_numV != ABC_GEOM_NUPATCH_NULL_INT_VALUE) || (m_uOrder != ABC_GEOM_NUPATCH_NULL_INT_VALUE) || (m_vOrder != ABC_GEOM_NUPATCH_NULL_INT_VALUE) || m_uKnot || m_vKnot)
257   Возвращает true
258 Иначе
259   Возвращает false
```

<a id="sym-1607240"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::ONuPatchSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 313 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::ONuPatchSchema()
```

AST · строки 313–318

```
315 Записывает в m_selectiveExport значение false
316 Записывает в m_numSamples значение 0
317 Записывает в m_timeSamplingIndex значение 0
```

<a id="sym-1607241"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::ONuPatchSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 326 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::ONuPatchSchema(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument (),const Abc::Argument & iArg3=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new poly mesh writer.
! The first argument is an CompoundPropertyWriterPtr to use as a parent.
! The next is the name to give the schema which is usually the default
! name given by OFaceSet (.geom)   The remaining optional arguments
! can be used to override the ErrorHandlerPolicy, to specify
! MetaData, specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607242"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::ONuPatchSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 339 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::ONuPatchSchema(Abc::OCompoundProperty iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new poly mesh writer.
! The first argument is an OCompundProperty to use as a parent, and from
! which the ErrorHandlerPolicy is derived.  The next is the name to give
! the schema which is usually the default name given by OFaceSet (.geom)
! The remaining optional arguments can be used to specify MetaData,
! specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607243"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 351 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::getTimeSampling() const
```

AST · строки 351–361

```
353 Если ( m_positionsProperty.valid() )
355   Возвращает m_positionsProperty.getTimeSampling()
357 Иначе
359   Возвращает getObject().getArchive().getTimeSampling( 0 )
```

<a id="sym-1607244"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 363 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::setTimeSampling(uint32_t iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607245"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 364 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607246"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 372 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::getNumSamples() const
```

AST · строки 372–375

```
374 Возвращает m_numSamples
```

<a id="sym-1607247"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 378 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::set(const sample_type & iSamp)
```

Комментарий исходника

```
! Set a sample!
```

<a id="sym-1607248"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::setFromPrevious

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 382 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::setFromPrevious()
```

Комментарий исходника

```
! Set from previous sample. Will apply to each of positions,
! indices, and counts.
```

<a id="sym-1607249"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 392 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::reset()
```

AST · строки 392–419

```
394 Вызывает m_positionsProperty.reset()
395 Вызывает m_positionWeightsProperty.reset()
396 Вызывает m_velocitiesProperty.reset()
397 Вызывает m_numUProperty.reset()
398 Вызывает m_numVProperty.reset()
399 Вызывает m_uOrderProperty.reset()
400 Вызывает m_vOrderProperty.reset()
401 Вызывает m_uKnotProperty.reset()
402 Вызывает m_vKnotProperty.reset()
404 Вызывает m_normalsParam.reset()
405 Вызывает m_uvsParam.reset()
408 Вызывает m_trimNumLoopsProperty.reset()
409 Вызывает m_trimNumVerticesProperty.reset()
410 Вызывает m_trimOrderProperty.reset()
411 Вызывает m_trimKnotProperty.reset()
412 Вызывает m_trimMinProperty.reset()
413 Вызывает m_trimMaxProperty.reset()
414 Вызывает m_trimUProperty.reset()
415 Вызывает m_trimVProperty.reset()
416 Вызывает m_trimWProperty.reset()
418 Вызывает OGeomBaseSchema<NuPatchSchemaInfo>::reset()
```

<a id="sym-1607250"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 423 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::valid() const
```

AST · строки 423–428

```
425 Возвращает ( ( OGeomBaseSchema<NuPatchSchemaInfo>::valid() && m_positionsProperty.valid() ) || m_selectiveExport )
```

<a id="sym-1607251"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 432 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(ONuPatchSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1607252"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 435 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::init(const AbcA::index_t iTsIdx,bool isSparse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607253"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::selectiveSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 440 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::selectiveSet(const Sample & iSamp)
```

Комментарий исходника

```
! Set only some property data. Does not need to be a valid schema sample
! This is to be used when created a file which will be layered in to
! another file.
```

<a id="sym-1607254"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createPositionProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 451 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createPositionProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607255"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createKnotProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 452 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createKnotProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607256"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createVelocityProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 453 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createVelocityProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607257"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createUVsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 454 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createUVsProperty(const Sample & iSamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607258"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createNormalsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 455 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createNormalsProperty(const Sample & iSamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607259"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createPositionWeightsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 456 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createPositionWeightsProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607260"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createTrimPropreties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/ONuPatch.h, строка 457 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::ONuPatchSchema::createTrimPropreties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607261"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 62 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает reset()
```

<a id="sym-1607262"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 66 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::Sample(const Abc::P3fArraySample & iPos,const Abc::V3fArraySample & iVelocities=Abc::V3fArraySample (),const OFloatGeomParam::Sample & iWidths=OFloatGeomParam::Sample ())
```

AST · строки 66–73

```
70 Инициализирует — : m_positions( iPos ) , m_velocities( iVelocities ) , m_widths( iWidths )
73 Пустое тело функции.
```

<a id="sym-1607263"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 78 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::Sample(const Abc::P3fArraySample & iPos,const Abc::UInt64ArraySample & iId,const Abc::V3fArraySample & iVelocities=Abc::V3fArraySample (),const OFloatGeomParam::Sample & iWidths=OFloatGeomParam::Sample ())
```

AST · строки 78–87

```
83 Инициализирует — : m_positions( iPos ) , m_velocities( iVelocities ) , m_ids( iId ) , m_widths( iWidths )
87 Пустое тело функции.
```

<a id="sym-1607264"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::getPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 90 · function

```
const Abc::P3fArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::getPositions() const
```

Границы Ctags · строки 90–90

```
90 Возвращает m_positions
```

<a id="sym-1607265"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::setPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 91 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::setPositions(const Abc::P3fArraySample & iSmp)
```

Выполняет присваивание m_positions из iSmp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–92

```
92 Записывает в m_positions значение iSmp
```

<a id="sym-1607266"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::getIds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 95 · function

```
const Abc::UInt64ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::getIds() const
```

Границы Ctags · строки 95–95

```
95 Возвращает m_ids
```

<a id="sym-1607267"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::setIds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 96 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::setIds(const Abc::UInt64ArraySample & iSmp)
```

Выполняет присваивание m_ids из iSmp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–97

```
97 Записывает в m_ids значение iSmp
```

<a id="sym-1607268"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::getVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 100 · function

```
const Abc::V3fArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::getVelocities() const
```

Границы Ctags · строки 100–100

```
100 Возвращает m_velocities
```

<a id="sym-1607269"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::setVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 101 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::setVelocities(const Abc::V3fArraySample & iVelocities)
```

Выполняет присваивание m_velocities из iVelocities. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–102

```
102 Записывает в m_velocities значение iVelocities
```

<a id="sym-1607270"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::getWidths

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 105 · function

```
const OFloatGeomParam::Sample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::getWidths() const
```

Границы Ctags · строки 105–105

```
105 Возвращает m_widths
```

<a id="sym-1607271"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::setWidths

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 106 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::setWidths(const OFloatGeomParam::Sample & iWidths)
```

Выполняет присваивание m_widths из iWidths. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–107

```
107 Записывает в m_widths значение iWidths
```

<a id="sym-1607272"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 109 · function

```
const Abc::Box3d & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::getSelfBounds() const
```

Границы Ctags · строки 109–109

```
109 Возвращает m_selfBounds
```

<a id="sym-1607273"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::setSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 110 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::setSelfBounds(const Abc::Box3d & iBnds)
```

Выполняет присваивание m_selfBounds из iBnds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–111

```
111 Записывает в m_selfBounds значение iBnds
```

<a id="sym-1607274"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 113 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::reset()
```

AST · строки 113–121

```
115 Вызывает m_positions.reset()
116 Вызывает m_velocities.reset()
117 Вызывает m_ids.reset()
118 Вызывает m_widths.reset()
120 Вызывает m_selfBounds.makeEmpty()
```

<a id="sym-1607275"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::isPartialSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 123 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::Sample::isPartialSample() const
```

AST · строки 123–131

```
125 Если ( !m_positions.getData() )
127   Возвращает true
130 Возвращает false
```

<a id="sym-1607276"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::OPointsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 156 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::OPointsSchema()
```

AST · строки 156–161

```
158 Записывает в m_selectiveExport значение false
159 Записывает в m_numSamples значение 0
160 Записывает в m_timeSamplingIndex значение 0
```

<a id="sym-1607277"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::OPointsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 169 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::OPointsSchema(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument (),const Abc::Argument & iArg3=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new poly mesh writer.
! The first argument is an CompoundPropertyWriterPtr to use as a parent.
! The next is the name to give the schema which is usually the default
! name given by OFaceSet (.geom)   The remaining optional arguments
! can be used to override the ErrorHandlerPolicy, to specify
! MetaData, specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607278"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::OPointsSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 182 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::OPointsSchema(Abc::OCompoundProperty iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new poly mesh writer.
! The first argument is an OCompundProperty to use as a parent, and from
! which the ErrorHandlerPolicy is derived.  The next is the name to give
! the schema which is usually the default name given by OFaceSet (.geom)
! The remaining optional arguments can be used to specify MetaData,
! specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607279"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 195 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::getTimeSampling() const
```

AST · строки 195–205

```
197 Если ( m_positionsProperty.valid() )
199   Возвращает m_positionsProperty.getTimeSampling()
201 Иначе
203   Возвращает getObject().getArchive().getTimeSampling( 0 )
```

<a id="sym-1607280"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 213 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::getNumSamples() const
```

AST · строки 213–213

```
213 Возвращает m_numSamples
```

<a id="sym-1607281"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 216 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::set(const Sample & iSamp)
```

Комментарий исходника

```
! Set a sample
```

<a id="sym-1607282"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::setFromPrevious

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 220 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::setFromPrevious()
```

Комментарий исходника

```
! Set from previous sample. Will apply to each of positions,
! ids, velocities, and widths
```

<a id="sym-1607283"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 222 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::setTimeSampling(uint32_t iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607284"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 223 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607285"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 233 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::reset()
```

AST · строки 233–241

```
235 Вызывает m_positionsProperty.reset()
236 Вызывает m_idsProperty.reset()
237 Вызывает m_velocitiesProperty.reset()
238 Вызывает m_widthsParam.reset()
240 Вызывает OGeomBaseSchema<PointsSchemaInfo>::reset()
```

<a id="sym-1607286"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 245 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::valid() const
```

AST · строки 245–251

```
247 Возвращает ( ( OGeomBaseSchema<PointsSchemaInfo>::valid() && m_positionsProperty.valid() && m_idsProperty.valid() ) || m_selectiveExport )
```

<a id="sym-1607287"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 255 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(OPointsSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1607288"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 258 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::init(uint32_t iTsIdx,bool isSparse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607289"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::selectiveSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 263 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::selectiveSet(const Sample & iSamp)
```

Комментарий исходника

```
! Set only some property data. Does not need to be a valid schema sample
! This is to be used when created a file which will be layered in to
! another file.
```

<a id="sym-1607290"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::createPositionProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 265 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::createPositionProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607291"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::createIdProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 266 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::createIdProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607292"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::createVelocityProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 267 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::createVelocityProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607293"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::createWidthsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPoints.h, строка 268 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPointsSchema::createWidthsProperty(const Sample & iSamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607294"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 64 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает reset()
```

<a id="sym-1607295"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 68 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::Sample(const Abc::P3fArraySample & iPos)
```

AST · строки 68–69

```
69 Инициализирует — : m_positions( iPos )
69 Пустое тело функции.
```

<a id="sym-1607296"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 77 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::Sample(const Abc::P3fArraySample & iPos,const Abc::Int32ArraySample & iInd,const Abc::Int32ArraySample & iCnt,const OV2fGeomParam::Sample & iUVs=OV2fGeomParam::Sample (),const ON3fGeomParam::Sample & iNormals=ON3fGeomParam::Sample ())
```

AST · строки 77–87

```
82 Инициализирует — : m_positions( iPos ) , m_indices( iInd ) , m_counts( iCnt ) , m_uvs( iUVs ) , m_normals( iNormals )
87 Пустое тело функции.
```

<a id="sym-1607297"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 89 · function

```
const Abc::P3fArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getPositions() const
```

Границы Ctags · строки 89–89

```
89 Возвращает m_positions
```

<a id="sym-1607298"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 90 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setPositions(const Abc::P3fArraySample & iSmp)
```

Выполняет присваивание m_positions из iSmp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–91

```
91 Записывает в m_positions значение iSmp
```

<a id="sym-1607299"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 94 · function

```
const Abc::V3fArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getVelocities() const
```

Границы Ctags · строки 94–94

```
94 Возвращает m_velocities
```

<a id="sym-1607300"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 95 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setVelocities(const Abc::V3fArraySample & iVelocities)
```

Выполняет присваивание m_velocities из iVelocities. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–96

```
96 Записывает в m_velocities значение iVelocities
```

<a id="sym-1607301"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getFaceIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 98 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getFaceIndices() const
```

Границы Ctags · строки 98–98

```
98 Возвращает m_indices
```

<a id="sym-1607302"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setFaceIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 99 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setFaceIndices(const Abc::Int32ArraySample & iSmp)
```

Выполняет присваивание m_indices из iSmp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–100

```
100 Записывает в m_indices значение iSmp
```

<a id="sym-1607303"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getFaceCounts

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 102 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getFaceCounts() const
```

Границы Ctags · строки 102–102

```
102 Возвращает m_counts
```

<a id="sym-1607304"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setFaceCounts

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 103 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setFaceCounts(const Abc::Int32ArraySample & iCnt)
```

Выполняет присваивание m_counts из iCnt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–104

```
104 Записывает в m_counts значение iCnt
```

<a id="sym-1607305"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 106 · function

```
const Abc::Box3d & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getSelfBounds() const
```

Границы Ctags · строки 106–106

```
106 Возвращает m_selfBounds
```

<a id="sym-1607306"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 107 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setSelfBounds(const Abc::Box3d & iBnds)
```

Выполняет присваивание m_selfBounds из iBnds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–108

```
108 Записывает в m_selfBounds значение iBnds
```

<a id="sym-1607307"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getUVs

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 110 · function

```
const OV2fGeomParam::Sample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getUVs() const
```

Границы Ctags · строки 110–110

```
110 Возвращает m_uvs
```

<a id="sym-1607308"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setUVs

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 111 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setUVs(const OV2fGeomParam::Sample & iUVs)
```

Выполняет присваивание m_uvs из iUVs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–112

```
112 Записывает в m_uvs значение iUVs
```

<a id="sym-1607309"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getNormals

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 114 · function

```
const ON3fGeomParam::Sample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::getNormals() const
```

Границы Ctags · строки 114–114

```
114 Возвращает m_normals
```

<a id="sym-1607310"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setNormals

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 115 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::setNormals(const ON3fGeomParam::Sample & iNormals)
```

Выполняет присваивание m_normals из iNormals. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–116

```
116 Записывает в m_normals значение iNormals
```

<a id="sym-1607311"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 118 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::reset()
```

AST · строки 118–129

```
120 Вызывает m_positions.reset()
121 Вызывает m_indices.reset()
122 Вызывает m_counts.reset()
124 Вызывает m_selfBounds.makeEmpty()
126 Вызывает m_velocities.reset()
127 Вызывает m_uvs.reset()
128 Вызывает m_normals.reset()
```

<a id="sym-1607312"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::isPartialSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 131 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::Sample::isPartialSample() const
```

AST · строки 131–142

```
133 Если ( !m_positions.getData() && !m_indices.getData() && !m_counts.getData() )
135   Если ( m_uvs.getVals() || m_normals.getVals() || m_velocities.getData() )
137     Возвращает true
141 Возвращает false
```

<a id="sym-1607313"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::OPolyMeshSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 170 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::OPolyMeshSchema()
```

AST · строки 170–175

```
172 Записывает в m_selectiveExport значение false
173 Записывает в m_numSamples значение 0
174 Записывает в m_timeSamplingIndex значение 0
```

<a id="sym-1607314"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::OPolyMeshSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 183 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::OPolyMeshSchema(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument (),const Abc::Argument & iArg3=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new poly mesh writer.
! The first argument is an CompoundPropertyWriterPtr to use as a parent.
! The next is the name to give the schema which is usually the default
! name given by OPolyMesh (.geom)   The remaining optional arguments
! can be used to override the ErrorHandlerPolicy, to specify
! MetaData, specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607315"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::OPolyMeshSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 196 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::OPolyMeshSchema(Abc::OCompoundProperty iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new poly mesh writer.
! The first argument is an OCompundProperty to use as a parent, and from
! which the ErrorHandlerPolicy is derived.  The next is the name to give
! the schema which is usually the default name given by OPolyMesh (.geom)
! The remaining optional arguments can be used to specify MetaData,
! specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607316"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 210 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::getTimeSampling() const
```

AST · строки 210–220

```
212 Если ( m_positionsProperty.valid() )
214   Возвращает m_positionsProperty.getTimeSampling()
216 Иначе
218   Возвращает getObject().getArchive().getTimeSampling( 0 )
```

<a id="sym-1607317"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 228 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::getNumSamples() const
```

AST · строки 228–229

```
229 Возвращает m_numSamples
```

<a id="sym-1607318"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 233 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::set(const Sample & iSamp)
```

Комментарий исходника

```
! Set a sample! Sample zero has to have non-degenerate
! positions, indices and counts.
```

<a id="sym-1607319"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::setFromPrevious

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 237 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::setFromPrevious()
```

Комментарий исходника

```
! Set from previous sample. Will apply to each of positions,
! indices, and counts.
```

<a id="sym-1607320"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 239 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::setTimeSampling(uint32_t iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607321"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 240 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607322"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 250 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::reset()
```

AST · строки 250–262

```
252 Вызывает m_positionsProperty.reset()
253 Вызывает m_velocitiesProperty.reset()
254 Вызывает m_indicesProperty.reset()
255 Вызывает m_countsProperty.reset()
256 Вызывает m_uvsParam.reset()
257 Вызывает m_normalsParam.reset()
259 Вызывает m_faceSets.clear()
261 Вызывает OGeomBaseSchema<PolyMeshSchemaInfo>::reset()
```

<a id="sym-1607323"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 266 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::valid() const
```

AST · строки 266–273

```
268 Возвращает ( ( OGeomBaseSchema<PolyMeshSchemaInfo>::valid() && m_positionsProperty.valid() && m_indicesProperty.valid() && m_countsProperty.valid() ) ) || m_selectiveExport
```

<a id="sym-1607324"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::createFaceSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 276 · prototype

```
OFaceSet & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::createFaceSet(const std::string & iFaceSetName)
```

Комментарий исходника

```
FaceSet stuff
```

<a id="sym-1607325"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::getFaceSetNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 278 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::getFaceSetNames(std::vector<std::string> & oFaceSetNames)
```

Комментарий исходника

```
! Appends the names of any FaceSets for this PolyMesh.
```

<a id="sym-1607326"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::getFaceSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 279 · prototype

```
OFaceSet Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::getFaceSet(const std::string & iFaceSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607327"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::hasFaceSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 280 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::hasFaceSet(const std::string & iFaceSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607328"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::setUVSourceName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 284 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::setUVSourceName(const std::string & iName)
```

Комментарий исходника

```
! Optional source name for the UV param.
! Must be set before the first UV sample is set.
```

<a id="sym-1607329"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 288 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(OPolyMeshSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1607330"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 291 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::init(uint32_t iTsIdx,bool isSparse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607331"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::selectiveSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 296 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::selectiveSet(const Sample & iSamp)
```

Комментарий исходника

```
! Set only some property data. Does not need to be a valid schema sample
! This is to be used when created a file which will be layered in to
! another file.
```

<a id="sym-1607332"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::createPositionsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 321 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::createPositionsProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607333"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::createVelocitiesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 323 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::createVelocitiesProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607334"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::createUVsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 325 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::createUVsProperty(const Sample & iSamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607335"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::createNormalsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OPolyMesh.h, строка 327 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OPolyMeshSchema::createNormalsProperty(const Sample & iSamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607336"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 68 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::Sample()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает reset()
```

<a id="sym-1607337"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::Sample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 74 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::Sample(const Abc::P3fArraySample & iPositions,const Abc::Int32ArraySample & iFaceIndices,const Abc::Int32ArraySample & iFaceCounts,const Abc::Int32ArraySample & iCreaseIndices=Abc::Int32ArraySample (),const Abc::Int32ArraySample & iCreaseLengths=Abc::Int32ArraySample (),const Abc::FloatArraySample & iCreaseSharpnesses=Abc::FloatArraySample (),const Abc::Int32ArraySample & iCornerIndices=Abc::Int32ArraySample (),const Abc::FloatArraySample & iCornerSharpnesses=Abc::FloatArraySample (),const Abc::Int32ArraySample & iHoles=Abc::Int32ArraySample ())
```

AST · строки 74–106

```
93 Инициализирует — : m_positions( iPositions ) , m_faceIndices( iFaceIndices ) , m_faceCounts( iFaceCounts ) , m_faceVaryingInterpolateBoundary( ABC_GEOM_SUBD_NULL_INT_VALUE ) , m_faceVaryingPropagateCorners( ABC_GEOM_SUBD_NULL_INT_VALUE ) , m_interpolateBoundary( ABC_GEOM_SUBD_NULL_INT_VALUE ) , m_creaseIndices ( iCreaseIndices ) , m_creaseLengths ( iCreaseLengths ) , m_creaseSharpnesses ( iCreaseSharpnesses ) , m_cornerIndices ( iCornerIndices ) , m_cornerSharpnesses ( iCornerSharpnesses ) , m_holes ( iHoles ) , m_subdScheme ( "catmull-clark" )
106 Пустое тело функции.
```

<a id="sym-1607338"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 109 · function

```
const Abc::P3fArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getPositions() const
```

Границы Ctags · строки 109–109

```
109 Возвращает m_positions
```

<a id="sym-1607339"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setPositions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 110 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setPositions(const Abc::P3fArraySample & iSmp)
```

Выполняет присваивание m_positions из iSmp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–111

```
111 Записывает в m_positions значение iSmp
```

<a id="sym-1607340"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getFaceIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 113 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getFaceIndices() const
```

Границы Ctags · строки 113–113

```
113 Возвращает m_faceIndices
```

<a id="sym-1607341"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setFaceIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 114 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setFaceIndices(const Abc::Int32ArraySample & iSmp)
```

Выполняет присваивание m_faceIndices из iSmp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–115

```
115 Записывает в m_faceIndices значение iSmp
```

<a id="sym-1607342"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getFaceCounts

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 117 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getFaceCounts() const
```

Границы Ctags · строки 117–117

```
117 Возвращает m_faceCounts
```

<a id="sym-1607343"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setFaceCounts

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 118 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setFaceCounts(const Abc::Int32ArraySample & iCnt)
```

Выполняет присваивание m_faceCounts из iCnt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–119

```
119 Записывает в m_faceCounts значение iCnt
```

<a id="sym-1607344"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getFaceVaryingInterpolateBoundary

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 123 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getFaceVaryingInterpolateBoundary() const
```

AST · строки 123–124

```
124 Возвращает m_faceVaryingInterpolateBoundary
```

<a id="sym-1607345"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setFaceVaryingInterpolateBoundary

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 125 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setFaceVaryingInterpolateBoundary(int32_t i)
```

Выполняет присваивание m_faceVaryingInterpolateBoundary из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–126

```
126 Записывает в m_faceVaryingInterpolateBoundary значение i
```

<a id="sym-1607346"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getFaceVaryingPropagateCorners

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 128 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getFaceVaryingPropagateCorners() const
```

AST · строки 128–129

```
129 Возвращает m_faceVaryingPropagateCorners
```

<a id="sym-1607347"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setFaceVaryingPropagateCorners

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 130 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setFaceVaryingPropagateCorners(int32_t i)
```

Выполняет присваивание m_faceVaryingPropagateCorners из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–131

```
131 Записывает в m_faceVaryingPropagateCorners значение i
```

<a id="sym-1607348"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getInterpolateBoundary

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 133 · function

```
int32_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getInterpolateBoundary() const
```

AST · строки 133–134

```
134 Возвращает m_interpolateBoundary
```

<a id="sym-1607349"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setInterpolateBoundary

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 135 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setInterpolateBoundary(int32_t i)
```

Выполняет присваивание m_interpolateBoundary из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–136

```
136 Записывает в m_interpolateBoundary значение i
```

<a id="sym-1607350"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getCreaseIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 139 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getCreaseIndices() const
```

Границы Ctags · строки 139–140

```
140 Возвращает m_creaseIndices
```

<a id="sym-1607351"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCreaseIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 141 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCreaseIndices(const Abc::Int32ArraySample & iCreaseIndices)
```

Выполняет присваивание m_creaseIndices из iCreaseIndices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–142

```
142 Записывает в m_creaseIndices значение iCreaseIndices
```

<a id="sym-1607352"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getCreaseLengths

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 144 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getCreaseLengths() const
```

Границы Ctags · строки 144–145

```
145 Возвращает m_creaseLengths
```

<a id="sym-1607353"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCreaseLengths

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 146 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCreaseLengths(const Abc::Int32ArraySample & iCreaseLengths)
```

Выполняет присваивание m_creaseLengths из iCreaseLengths. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–147

```
147 Записывает в m_creaseLengths значение iCreaseLengths
```

<a id="sym-1607354"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getCreaseSharpnesses

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 149 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getCreaseSharpnesses() const
```

Границы Ctags · строки 149–150

```
150 Возвращает m_creaseSharpnesses
```

<a id="sym-1607355"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCreaseSharpnesses

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 151 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCreaseSharpnesses(const Abc::FloatArraySample & iCreaseSharpnesses)
```

Выполняет присваивание m_creaseSharpnesses из iCreaseSharpnesses. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–153

```
153 Записывает в m_creaseSharpnesses значение iCreaseSharpnesses
```

<a id="sym-1607356"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCreases

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 155 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCreases(const Abc::Int32ArraySample & iCreaseIndices,const Abc::Int32ArraySample & iCreaseLengths)
```

AST · строки 155–160

```
158 Записывает в m_creaseIndices значение iCreaseIndices
159 Записывает в m_creaseLengths значение iCreaseLengths
```

<a id="sym-1607357"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCreases

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 162 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCreases(const Abc::Int32ArraySample & iCreaseIndices,const Abc::Int32ArraySample & iCreaseLengths,const Abc::FloatArraySample & iCreaseSharpnesses)
```

AST · строки 162–169

```
166 Записывает в m_creaseIndices значение iCreaseIndices
167 Записывает в m_creaseLengths значение iCreaseLengths
168 Записывает в m_creaseSharpnesses значение iCreaseSharpnesses
```

<a id="sym-1607358"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getCornerIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 172 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getCornerIndices() const
```

Границы Ctags · строки 172–173

```
173 Возвращает m_cornerIndices
```

<a id="sym-1607359"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCornerIndices

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 174 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCornerIndices(const Abc::Int32ArraySample & iCornerIndices)
```

Выполняет присваивание m_cornerIndices из iCornerIndices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–175

```
175 Записывает в m_cornerIndices значение iCornerIndices
```

<a id="sym-1607360"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getCornerSharpnesses

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 177 · function

```
const Abc::FloatArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getCornerSharpnesses() const
```

Границы Ctags · строки 177–178

```
178 Возвращает m_cornerSharpnesses
```

<a id="sym-1607361"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCornerSharpnesses

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 179 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCornerSharpnesses(const Abc::FloatArraySample & iCornerSharpnesses)
```

Выполняет присваивание m_cornerSharpnesses из iCornerSharpnesses. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–181

```
181 Записывает в m_cornerSharpnesses значение iCornerSharpnesses
```

<a id="sym-1607362"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCorners

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 183 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setCorners(const Abc::Int32ArraySample & iCornerIndices,const Abc::FloatArraySample & iCornerSharpnesses)
```

AST · строки 183–188

```
186 Записывает в m_cornerIndices значение iCornerIndices
187 Записывает в m_cornerSharpnesses значение iCornerSharpnesses
```

<a id="sym-1607363"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getHoles

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 191 · function

```
const Abc::Int32ArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getHoles() const
```

Границы Ctags · строки 191–192

```
192 Возвращает m_holes
```

<a id="sym-1607364"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setHoles

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 193 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setHoles(const Abc::Int32ArraySample & iHoles)
```

Выполняет присваивание m_holes из iHoles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–194

```
194 Записывает в m_holes значение iHoles
```

<a id="sym-1607365"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getSubdivisionScheme

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 197 · function

```
std::string Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getSubdivisionScheme() const
```

AST · строки 197–198

```
198 Возвращает m_subdScheme
```

<a id="sym-1607366"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setSubdivisionScheme

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 199 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setSubdivisionScheme(const std::string & iScheme)
```

Выполняет присваивание m_subdScheme из iScheme. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–200

```
200 Записывает в m_subdScheme значение iScheme
```

<a id="sym-1607367"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 203 · function

```
const Abc::Box3d & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getSelfBounds() const
```

Границы Ctags · строки 203–203

```
203 Возвращает m_selfBounds
```

<a id="sym-1607368"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setSelfBounds

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 204 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setSelfBounds(const Abc::Box3d & iBnds)
```

Выполняет присваивание m_selfBounds из iBnds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–205

```
205 Записывает в m_selfBounds значение iBnds
```

<a id="sym-1607369"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 208 · function

```
const Abc::V3fArraySample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getVelocities() const
```

Границы Ctags · строки 208–208

```
208 Возвращает m_velocities
```

<a id="sym-1607370"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setVelocities

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 209 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setVelocities(const Abc::V3fArraySample & iVelocities)
```

Выполняет присваивание m_velocities из iVelocities. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–210

```
210 Записывает в m_velocities значение iVelocities
```

<a id="sym-1607371"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getUVs

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 213 · function

```
const OV2fGeomParam::Sample & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::getUVs() const
```

Границы Ctags · строки 213–213

```
213 Возвращает m_uvs
```

<a id="sym-1607372"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setUVs

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 214 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::setUVs(const OV2fGeomParam::Sample & iUVs)
```

Выполняет присваивание m_uvs из iUVs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 214–215

```
215 Записывает в m_uvs значение iUVs
```

<a id="sym-1607373"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 217 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::reset()
```

AST · строки 217–243

```
219 Вызывает m_positions.reset()
220 Вызывает m_faceIndices.reset()
221 Вызывает m_faceCounts.reset()
223 Записывает в m_faceVaryingInterpolateBoundary значение ABC_GEOM_SUBD_NULL_INT_VALUE
224 Записывает в m_faceVaryingPropagateCorners значение ABC_GEOM_SUBD_NULL_INT_VALUE
225 Записывает в m_interpolateBoundary значение ABC_GEOM_SUBD_NULL_INT_VALUE
227 Вызывает m_creaseIndices.reset()
228 Вызывает m_creaseLengths.reset()
229 Вызывает m_creaseSharpnesses.reset()
231 Вызывает m_cornerIndices.reset()
232 Вызывает m_cornerSharpnesses.reset()
234 Вызывает m_holes.reset()
236 Записывает в m_subdScheme значение "catmull-clark"
238 Вызывает m_velocities.reset()
240 Вызывает m_selfBounds.makeEmpty()
242 Вызывает m_uvs.reset()
```

<a id="sym-1607374"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::isPartialSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 245 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::Sample::isPartialSample() const
```

AST · строки 245–263

```
247 Если ( !m_positions.getData() && !m_faceIndices.getData() && !m_faceCounts.getData() )
249   Если ( m_uvs.getVals() || m_velocities.getData() || (m_faceVaryingInterpolateBoundary != ABC_GEOM_SUBD_NULL_INT_VALUE) || (m_faceVaryingPropagateCorners != ABC_GEOM_SUBD_NULL_INT_VALUE) || (m_interpolateBoundary != ABC_GEOM_SUBD_NULL_INT_VALUE) || m_creaseIndices.getData() || m_creaseLengths.getData() || m_creaseSharpnesses.getData() || m_cornerIndices.getData() || m_cornerSharpnesses.getData() || m_holes.getData() )
258     Возвращает true
262 Возвращает false
```

<a id="sym-1607375"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::OSubDSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 315 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::OSubDSchema()
```

AST · строки 315–320

```
317 Записывает в m_selectiveExport значение false
318 Записывает в m_numSamples значение 0
319 Записывает в m_timeSamplingIndex значение 0
```

<a id="sym-1607376"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::OSubDSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 328 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::OSubDSchema(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument (),const Abc::Argument & iArg3=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new subd writer.
! The first argument is an CompoundPropertyWriterPtr to use as a parent.
! The next is the name to give the schema which is usually the default
! name given by OSubD (.geom)   The remaining optional arguments
! can be used to override the ErrorHandlerPolicy, to specify
! MetaData, specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607377"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::OSubDSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 341 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::OSubDSchema(Abc::OCompoundProperty iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new subd writer.
! The first argument is an OCompundProperty to use as a parent, and from
! which the ErrorHandlerPolicy is derived.  The next is the name to give
! the schema which is usually the default name given by OSubD (.geom)
! The remaining optional arguments can be used to specify MetaData,
! specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607378"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 355 · function

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::getTimeSampling() const
```

AST · строки 355–365

```
357 Если ( m_positionsProperty.valid() )
359   Возвращает m_positionsProperty.getTimeSampling()
361 Иначе
363   Возвращает getObject().getArchive().getTimeSampling( 0 )
```

<a id="sym-1607379"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 373 · function

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::getNumSamples() const
```

AST · строки 373–374

```
374 Возвращает m_numSamples
```

<a id="sym-1607380"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 378 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::set(const Sample & iSamp)
```

Комментарий исходника

```
! Set a sample! Sample zero has to have non-degenerate
! positions, indices and counts.
```

<a id="sym-1607381"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::setFromPrevious

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 382 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::setFromPrevious()
```

Комментарий исходника

```
! Set from previous sample. Will apply to each of positions,
! indices, and counts.
```

<a id="sym-1607382"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 384 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::setTimeSampling(uint32_t iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607383"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 385 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607384"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 395 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::reset()
```

AST · строки 395–423

```
397 Вызывает m_positionsProperty.reset()
398 Вызывает m_faceIndicesProperty.reset()
399 Вызывает m_faceCountsProperty.reset()
401 Вызывает m_faceVaryingInterpolateBoundaryProperty.reset()
402 Вызывает m_faceVaryingPropagateCornersProperty.reset()
403 Вызывает m_interpolateBoundaryProperty.reset()
405 Вызывает m_creaseIndicesProperty.reset()
406 Вызывает m_creaseLengthsProperty.reset()
407 Вызывает m_creaseSharpnessesProperty.reset()
409 Вызывает m_cornerIndicesProperty.reset()
410 Вызывает m_cornerSharpnessesProperty.reset()
412 Вызывает m_holesProperty.reset()
414 Вызывает m_subdSchemeProperty.reset()
416 Вызывает m_velocitiesProperty.reset()
418 Вызывает m_uvsParam.reset()
420 Вызывает m_faceSets.clear ()
422 Вызывает OGeomBaseSchema<SubDSchemaInfo>::reset()
```

<a id="sym-1607385"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 427 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::valid() const
```

AST · строки 427–434

```
429 Возвращает ( OGeomBaseSchema<SubDSchemaInfo>::valid() && m_positionsProperty.valid() && m_faceIndicesProperty.valid() && m_faceCountsProperty.valid() ) || m_selectiveExport
```

<a id="sym-1607386"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createFaceSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 437 · prototype

```
OFaceSet & Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createFaceSet(const std::string & iFaceSetName)
```

Комментарий исходника

```
FaceSet stuff
```

<a id="sym-1607387"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::getFaceSetNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 439 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::getFaceSetNames(std::vector<std::string> & oFaceSetNames)
```

Комментарий исходника

```
! Appends the names of any FaceSets for this SubD.
```

<a id="sym-1607388"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::getFaceSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 440 · prototype

```
OFaceSet Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::getFaceSet(const std::string & iFaceSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607389"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::hasFaceSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 441 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::hasFaceSet(const std::string & iFaceSetName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607390"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::setUVSourceName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 446 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::setUVSourceName(const std::string & iName)
```

Комментарий исходника

```
! Optional source name for the UV param.
! Must be set before the first UV sample is set.
```

<a id="sym-1607391"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 450 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(OSubDSchema::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1607392"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 453 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::init(uint32_t iTsIdx,bool isSparse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607393"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::selectiveSet

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 458 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::selectiveSet(const Sample & iSamp)
```

Комментарий исходника

```
! Set only some property data. Does not need to be a valid schema sample
! This is to be used when created a file which will be layered in to
! another file.
```

<a id="sym-1607394"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::initCreases

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 494 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::initCreases(uint32_t iNumSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607395"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::initCorners

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 495 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::initCorners(uint32_t iNumSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607396"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::initHoles

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 496 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::initHoles(uint32_t iNumSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607397"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createSubDSchemeProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 510 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createSubDSchemeProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607398"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createFaceVaryingInterpolateBoundaryProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 512 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createFaceVaryingInterpolateBoundaryProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607399"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createFaceVaryingPropagateCornersProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 514 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createFaceVaryingPropagateCornersProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607400"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createInterpolateBoundaryProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 516 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createInterpolateBoundaryProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607401"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createVelocitiesProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 518 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createVelocitiesProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607402"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createUVsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 520 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createUVsProperty(const Sample & iSamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607403"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createPositionsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OSubD.h, строка 522 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OSubDSchema::createPositionsProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607404"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::OXformSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 74 · function

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::OXformSchema()
```

AST · строки 74–80

```
76 Записывает в m_numChannels значение 0
77 Записывает в m_numOps значение 0
78 Записывает в m_useArrayProp значение false
79 Записывает в m_isIdentity значение true
```

<a id="sym-1607405"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::OXformSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 88 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::OXformSchema(AbcA::CompoundPropertyWriterPtr iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument (),const Abc::Argument & iArg3=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new xform writer.
! The first argument is an CompoundPropertyWriterPtr to use as a parent.
! The next is the name to give the schema which is usually the default
! name given by OFaceSet (.xform)  The remaining optional arguments
! can be used to override the ErrorHandlerPolicy, to specify
! MetaData, specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607406"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::OXformSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 101 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::OXformSchema(Abc::OCompoundProperty iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument ())
```

Комментарий исходника

```
! This constructor creates a new xform writer.
! The first argument is an OCompundProperty to use as a parent, and from
! which the ErrorHandlerPolicy is derived.  The next is the name to give
! the schema which is usually the default name given by OXform (.xform)
! The remaining optional arguments can be used to specify MetaData,
! specify sparse sampling and to set TimeSampling.
```

<a id="sym-1607407"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::getTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 113 · prototype

```
AbcA::TimeSamplingPtr Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::getTimeSampling() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607408"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::getNumSamples

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 121 · prototype

```
size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::getNumSamples() const
```

Комментарий исходника

```
! Get number of samples written so far.
! ...
```

<a id="sym-1607409"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 125 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::set(XformSample & ioSamp)
```

Комментарий исходника

```
! Set an animated sample.  On first call to set, the sample is modified,
! so it can't be const.
```

<a id="sym-1607410"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::setFromPrevious

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 128 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::setFromPrevious()
```

Комментарий исходника

```
! Set from previous sample. Will hold the animated channels.
```

<a id="sym-1607411"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 130 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::setTimeSampling(uint32_t iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607412"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::setTimeSampling

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 131 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::setTimeSampling(AbcA::TimeSamplingPtr iTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607413"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::getArbGeomParams

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 133 · prototype

```
Abc::OCompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::getArbGeomParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607414"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::getUserProperties

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 134 · prototype

```
Abc::OCompoundProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::getUserProperties()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607415"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::getChildBoundsProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 135 · prototype

```
Abc::OBox3dProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::getChildBoundsProperty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607416"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 145 · function

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::reset()
```

AST · строки 145–161

```
147 Вызывает m_childBoundsProperty.reset()
148 Вызывает m_inheritsProperty.reset()
149 Вызывает m_opsPWPtr.reset()
150 Вызывает m_valsPWPtr.reset()
151 Вызывает m_protoSample.reset()
152 Вызывает m_data.reset()
154 Вызывает m_arbGeomParams.reset()
155 Вызывает m_userProperties.reset()
157 Записывает в m_useArrayProp значение false
158 Записывает в m_isIdentity значение true
160 Вызывает super_type::reset()
```

<a id="sym-1607417"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 164 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::valid() const
```

AST · строки 164–167

```
166 Возвращает ( super_type::valid() )
```

<a id="sym-1607418"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 171 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::ALEMBIC_OVERRIDE_OPERATOR_BOOL(this_type::valid ())
```

[Одноимённые определения макроса](macros.md#macro-18)

Комментарий исходника

```
! unspecified-bool-type operator overload.
! ...
```

<a id="sym-1607419"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 175 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::init(const AbcA::index_t iTSIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607420"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::setChannelValues

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/OXform.h, строка 188 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::OXformSchema::setChannelValues(const std::vector<double> & iVals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607421"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CreateVisibilityProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Visibility.h, строка 90 · prototype

```
ALEMBIC_EXPORT OVisibilityProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::CreateVisibilityProperty(OObject & iObject,uint32_t iTimeSamplingID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607422"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::CreateVisibilityProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Visibility.h, строка 97 · prototype

```
ALEMBIC_EXPORT OVisibilityProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::CreateVisibilityProperty(OObject & iObject,AbcA::TimeSamplingPtr iTimeSampling)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607423"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetVisibilityProperty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Visibility.h, строка 105 · prototype

```
ALEMBIC_EXPORT IVisibilityProperty Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetVisibilityProperty(IObject & schemaObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607424"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetVisibility

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Visibility.h, строка 113 · prototype

```
ALEMBIC_EXPORT ObjectVisibility Alembic::AbcGeom::ALEMBIC_VERSION_NS::GetVisibility(IObject & schemaObject,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1607425"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::IsAncestorInvisible

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/Visibility.h, строка 124 · prototype

```
ALEMBIC_EXPORT bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::IsAncestorInvisible(IObject schemaObject,const Abc::ISampleSelector & iSS=Abc::ISampleSelector ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1607426"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::XformOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 123 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::XformOp()
```

Вхождение вызова · строки 123–123

```
123 В теле другой функции вызывается XformOp(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1607427"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::XformOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 125 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::XformOp(const XformOperationType iType,const Alembic::Util::uint8_t iHint=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607428"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::XformOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 128 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::XformOp(const Alembic::Util::uint8_t iEncodedOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607429"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 131 · prototype

```
XformOperationType Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getType() const
```

Комментарий исходника

```
! Get the type of transform operation. (Translate, Rotate, Scale, Matrix)
```

<a id="sym-1607430"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 135 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setType(const XformOperationType iType)
```

Комментарий исходника

```
! Set the type of transform operation. (Translate, Rotate, Scale, Matrix)
! Setting the type resets the hint, and sets all the channels to static.
```

<a id="sym-1607431"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getHint

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 139 · prototype

```
Alembic::Util::uint8_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getHint() const
```

Комментарий исходника

```
! Get the MatrixHint, RotateHint, TranslateHint, or ScaleHint to help
! disambiguate certain options that may have the same type.
```

<a id="sym-1607432"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setHint

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 143 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setHint(const Alembic::Util::uint8_t iHint)
```

Комментарий исходника

```
! Set the hint, if it is an illegal value for the type, then the hint
! is set to the default, 0.
```

<a id="sym-1607433"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isXAnimated

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 147 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isXAnimated() const
```

Комментарий исходника

```
! Returns whether the x component (index 0) is animated.
! Only meaningful on read.
```

<a id="sym-1607434"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isYAnimated

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 151 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isYAnimated() const
```

Комментарий исходника

```
! Returns whether the y component (index 1) is animated.
! Only meaningful on read.
```

<a id="sym-1607435"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isZAnimated

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 155 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isZAnimated() const
```

Комментарий исходника

```
! Returns whether the z component (index 2) is animated.
! Only meaningful on read.
```

<a id="sym-1607436"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isAngleAnimated

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 161 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isAngleAnimated() const
```

Комментарий исходника

```
! Returns whether the angle component (index 3) is animated.
! Since Scale and Translate do not have an angle component,
! false is returned for those types.
! Only meaningful on read.
```

<a id="sym-1607437"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isChannelAnimated

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 168 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isChannelAnimated(std::size_t iIndex) const
```

Комментарий исходника

```
! Returns whether a particular channel is animated.
! Scale and Translate only have 3 channels, Rotate has 4, and
! Matrix has 16.  Indices greater than the number of channels will
! return false.
! Only meaningful on read.
```

<a id="sym-1607438"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getNumChannels

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 173 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getNumChannels() const
```

Комментарий исходника

```
! Get the number of components that this operation has based on the type.
! Translate and Scale have 3, Rotate has 4 and Matrix has 16, and
! single-axis rotate ops (rotateX, rotateY, rotateZ) have 1.
```

<a id="sym-1607439"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getDefaultChannelValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 179 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getDefaultChannelValue(std::size_t iIndex) const
```

Комментарий исходника

```
! For every channel, there's a default value.  Typically, for each op
! type, it's the same across channels. But matrix ops have different
! defaults to allow the identity matrix to be defaulted (most channels
! there are 0.0, the determinant channels are 1.0).
```

<a id="sym-1607440"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getChannelValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 181 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getChannelValue(std::size_t iIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607441"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setChannelValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 185 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setChannelValue(std::size_t iIndex,double iVal)
```

Комментарий исходника

```
! Set a single channel; will throw if iIndex is greater than
! numchannels - 1.
```

<a id="sym-1607442"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setVector

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 187 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setVector(const Abc::V3d & iVec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607443"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setTranslate

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 188 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setTranslate(const Abc::V3d & iTrans)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607444"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setScale

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 189 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setScale(const Abc::V3d & iScale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607445"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setAxis

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 190 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setAxis(const Abc::V3d & iAxis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607446"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setAngle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 191 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setAngle(const double iAngle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607447"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setMatrix

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 192 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setMatrix(const Abc::M44d & iMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607448"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setXRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 194 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setXRotation(const double iAngle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607449"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setYRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 195 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setYRotation(const double iAngle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607450"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setZRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 196 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::setZRotation(const double iAngle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607451"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getVector

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 199 · prototype

```
Abc::V3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getVector() const
```

Комментарий исходника

```
synthetic getters return by value
```

<a id="sym-1607452"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getTranslate

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 200 · prototype

```
Abc::V3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getTranslate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607453"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getScale

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 201 · prototype

```
Abc::V3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getScale() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607454"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getAxis

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 202 · prototype

```
Abc::V3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607455"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getAngle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 203 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getAngle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607456"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getMatrix

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 204 · prototype

```
Abc::M44d Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607457"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getXRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 206 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getXRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607458"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getYRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 207 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getYRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607459"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getZRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 208 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getZRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607460"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isTranslateOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 210 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isTranslateOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607461"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isScaleOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 212 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isScaleOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607462"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isRotateOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 214 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isRotateOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607463"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isMatrixOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 216 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isMatrixOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607464"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isRotateXOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 218 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isRotateXOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607465"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isRotateYOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 219 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isRotateYOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607466"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isRotateZOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 220 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::isRotateZOp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607467"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getOpEncoding

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformOp.h, строка 226 · prototype

```
Alembic::Util::uint8_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformOp::getOpEncoding() const
```

Комментарий исходника

```
! Function for returning the combined encoded type and hint.
! The type is in the first four bits, the hint in the second.
!
! This is not really intended for use by human clients of this class.
```

<a id="sym-1607468"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::XformSample

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 53 · prototype

```
Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::XformSample()
```

Вхождение вызова · строки 53–53

```
53 В теле другой функции вызывается XformSample(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1607469"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::addOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 57 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::addOp(XformOp iTransOrScaleOp,const Abc::V3d & iVal)
```

Комментарий исходника

```
add translate or scale op
returns the index of the op in its op-stack
```

<a id="sym-1607470"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::addOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 61 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::addOp(XformOp iRotateOp,const Abc::V3d & iAxis,const double iAngleInDegrees)
```

Комментарий исходника

```
add rotate op
returns the index of the op in its op-stack
```

<a id="sym-1607471"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::addOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 66 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::addOp(XformOp iMatrixOp,const Abc::M44d & iMatrix)
```

Комментарий исходника

```
add matrix op
returns the index of the op in its op-stack
```

<a id="sym-1607472"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::addOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 69 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::addOp(XformOp iSingleRotateOp,const double iSingleAxisRotationInDegrees)
```

Комментарий исходника

```
add rotateX, rotateY, or rotateZ op
```

<a id="sym-1607473"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::addOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 73 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::addOp(const XformOp & iOp)
```

Комментарий исходника

```
add an op with values already set on the op
```

<a id="sym-1607474"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getOp

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 75 · prototype

```
XformOp Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getOp(const std::size_t iIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607475"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::operator []

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 77 · prototype

```
XformOp & Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::operator [](const std::size_t & iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607476"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::operator []

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 78 · prototype

```
const XformOp & Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::operator [](const std::size_t & iIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607477"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getNumOps

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 80 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getNumOps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607478"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getNumOpChannels

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 82 · prototype

```
std::size_t Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getNumOpChannels() const
```

Комментарий исходника

```
! The sum of the number of channels of all the ops in this Sample.
```

<a id="sym-1607479"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setInheritsXforms

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 86 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setInheritsXforms(bool iInherits)
```

Комментарий исходника

```
! "Inherits xforms" means, "Does this xform concatenate to or ignore the
! transforms of its parents?"
```

<a id="sym-1607480"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getInheritsXforms

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 87 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getInheritsXforms() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607481"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setTranslation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 98 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setTranslation(const Abc::V3d & iTrans)
```

Комментарий исходника

```
! Order matters when calling different setFoo() methods;
! callstack of methods must be the same for each call to
! OXformSchmea::set() with a given Sample.
! For example, a Sample with calls to setTranslation() and
! setRotation() must make thgose same calls in the same order
! between each use of OXforSchema::set().
```

<a id="sym-1607482"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getTranslation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 99 · prototype

```
Abc::V3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getTranslation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607483"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 101 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setRotation(const Abc::V3d & iAxis,const double iAngleInDegress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607484"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getAxis

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 102 · prototype

```
Abc::V3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607485"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getAngle

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 103 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getAngle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607486"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setXRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 105 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setXRotation(const double iAngleInDegrees)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607487"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getXRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 106 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getXRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607488"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setYRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 108 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setYRotation(const double iAngleInDegrees)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607489"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getYRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 109 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getYRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607490"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setZRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 111 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setZRotation(const double iAngleInDegrees)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607491"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getZRotation

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 112 · prototype

```
double Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getZRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607492"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setScale

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 114 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setScale(const Abc::V3d & iScale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607493"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getScale

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 115 · prototype

```
Abc::V3d Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getScale() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607494"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setMatrix

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 117 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::setMatrix(const Abc::M44d & iMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607495"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getMatrix

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 118 · prototype

```
Abc::M44d Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607496"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::isTopologyEqual

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 121 · prototype

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::isTopologyEqual(const XformSample & iSample)
```

Комментарий исходника

```
! Tests whether this sample has the same topology as iSample
```

<a id="sym-1607497"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getIsTopologyFrozen

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 124 · function

```
bool Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getIsTopologyFrozen() const
```

AST · строки 124–124

```
124 Возвращает m_hasBeenRead
```

<a id="sym-1607498"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::reset

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 126 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607499"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::freezeTopology

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 131 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::freezeTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607500"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getOpsArray

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 132 · prototype

```
const std::vector<Alembic::Util::uint8_t> & Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::getOpsArray() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1607501"></a>

## Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::clear

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcGeom/XformSample.h, строка 133 · prototype

```
void Alembic::AbcGeom::ALEMBIC_VERSION_NS::XformSample::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607502"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::IMaterialSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 62 · function

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::IMaterialSchema()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1607503"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::IMaterialSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 70 · function

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::IMaterialSchema(const ICompoundProperty & iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 70–78

```
75 Инициализирует — : Abc::ISchema<MaterialSchemaInfo>( iParent, iName, iArg0, iArg1 )
77 Вызывает init()
```

<a id="sym-1607504"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::IMaterialSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 84 · function

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::IMaterialSchema(const ICompoundProperty & iProp,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument ())
```

AST · строки 84–90

```
87 Инициализирует — : Abc::ISchema<MaterialSchemaInfo>( iProp, iArg0, iArg1 )
89 Вызывает init()
```

<a id="sym-1607505"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getTargetNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 100 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getTargetNames(std::vector<std::string> & iTargetNames)
```

Комментарий исходника

```
! Fills a list of target name strings for which either shader or
! parameter definitions are locally present.
! Target name values match an upon convention for a renderer
! or application (i.e. "prman")
! This gets the target names for the monolithic shaders
```

<a id="sym-1607506"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getShaderTypesForTarget

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 106 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getShaderTypesForTarget(const std::string & iTargetName,std::vector<std::string> & oShaderTypeNames)
```

Комментарий исходника

```
! Fills a list of shader type strings for which either shader or
! parameter definitions are locally present for a given target.
! Shader type names match an agreed upon convention for shader terminals
! such as "surface," "displacement," "light", "coshader_somename."
```

<a id="sym-1607507"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getShader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 111 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getShader(const std::string & iTarget,const std::string & iShaderType,std::string & oResult)
```

Комментарий исходника

```
! Returns true and fills result with the shader name for a given
! target and shaderType if locally defined
```

<a id="sym-1607508"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getShaderParameters

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 118 · prototype

```
Abc::ICompoundProperty Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getShaderParameters(const std::string & iTarget,const std::string & iShaderType)
```

Комментарий исходника

```
! Returns the enclosing compound property for the given target and
! shader type. Call .valid() on the result to determine whether it's
! locally defined or not.
```

<a id="sym-1607509"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::NetworkNode

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 127 · prototype

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::NetworkNode()
```

Вхождение вызова · строки 127–127

```
127 В теле другой функции вызывается NetworkNode(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1607510"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::NetworkNode

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 128 · prototype

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::NetworkNode(Abc::ICompoundProperty iCompound)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607511"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::NetworkNode

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 129 · prototype

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::NetworkNode(Abc::ICompoundProperty iParent,const std::string & iNodeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607512"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 132 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::valid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607513"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 134 · prototype

```
std::string Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607514"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getTarget

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 136 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getTarget(std::string & oResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607515"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getNodeType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 137 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getNodeType(std::string & oResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607516"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getParameters

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 139 · prototype

```
Abc::ICompoundProperty Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607517"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getNumConnections

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 141 · prototype

```
size_t Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getNumConnections()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607518"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getConnection

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 142 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getConnection(size_t iIndex,std::string & oInputName,std::string & oConnectedNodeName,std::string & oConnectedOutputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607519"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getConnection

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 147 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::getConnection(const std::string & iInputName,std::string & oConnectedNodeName,std::string & oConnectedOutputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607520"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::splitConnectionValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 158 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::NetworkNode::splitConnectionValue(const std::string & v,std::string & a,std::string & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607521"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNumNetworkNodes

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 163 · prototype

```
size_t Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNumNetworkNodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607522"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkNodeNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 164 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkNodeNames(std::vector<std::string> & oNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607523"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkNode

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 166 · prototype

```
NetworkNode Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkNode(size_t iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607524"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkNode

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 167 · prototype

```
NetworkNode Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkNode(const std::string & iNodeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607525"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkTerminalTargetNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 169 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkTerminalTargetNames(std::vector<std::string> & oTargetNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607526"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkTerminalShaderTypesForTarget

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 172 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkTerminalShaderTypesForTarget(const std::string & iTargetName,std::vector<std::string> & oShaderTypeNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607527"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkTerminal

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 176 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkTerminal(const std::string & iTarget,const std::string & iShaderType,std::string & oNodeName,std::string & oOutputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607528"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNumNetworkInterfaceParameterMappings

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 181 · prototype

```
size_t Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNumNetworkInterfaceParameterMappings()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607529"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkInterfaceParameterMapping

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 182 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkInterfaceParameterMapping(size_t iIndex,std::string & oInterfaceParamName,std::string & oMapToNodeName,std::string & oMapToParamName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607530"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkInterfaceParameterMappingNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 187 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkInterfaceParameterMappingNames(std::vector<std::string> & oNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607531"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkInterfaceParameterMapping

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 190 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkInterfaceParameterMapping(const std::string & iInterfaceParamName,std::string & oMapToNodeName,std::string & oMapToParamName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607532"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkInterfaceParameters

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 195 · prototype

```
Abc::ICompoundProperty Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::getNetworkInterfaceParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607533"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/IMaterial.h, строка 201 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::IMaterialSchema::init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 77](symbols-1608.md#sym-1607503) · [строка 89](symbols-1608.md#sym-1607504)

<a id="sym-1607534"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::addMaterialAssignment

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialAssignment.h, строка 60 · prototype

```
ALEMBIC_EXPORT void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::addMaterialAssignment(Abc::OObject iObject,const std::string & iValue,const std::string & iPropName=MATERIALASSIGN_PROPNAME)
```

Комментарий исходника

```
! Adds a material assignment to an object. The value should be
! the absolute path to an Material object.
! (The default interpretation is that this path is to an object within
! the same archive.)
!
! The default value for "propName" is officially supported convention
! of the library. You may provide an alternative value for custom
! solutions that want to make use of this convenience.
```

<a id="sym-1607535"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::addMaterialAssignment

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialAssignment.h, строка 69 · prototype

```
ALEMBIC_EXPORT void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::addMaterialAssignment(Abc::OCompoundProperty iProp,const std::string & iValue,const std::string & iPropName=MATERIALASSIGN_PROPNAME)
```

Комментарий исходника

```
! Adds a material assignment within a compound property. The conventions
! and concerns are identical as with applying to an object. This exists
! primarily for custom solutions which want to make use of the convenience
! within nested compounds.
```

<a id="sym-1607536"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::addMaterial

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialAssignment.h, строка 80 · prototype

```
ALEMBIC_EXPORT OMaterialSchema Alembic::AbcMaterial::ALEMBIC_VERSION_NS::addMaterial(Abc::OObject iObject,const std::string & iPropName=MATERIAL_PROPNAME)
```

Комментарий исходника

```
! Adds a local material schema to any object. This is intended for
! "has-a" cases such as "this polymesh has a material locally defined."
!
! The default value for "propName" is officially supported convention
! of the library. You may provide an alternative value for custom
! solutions that want to make use of this convenience.
```

<a id="sym-1607537"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::addMaterial

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialAssignment.h, строка 86 · prototype

```
ALEMBIC_EXPORT OMaterialSchema Alembic::AbcMaterial::ALEMBIC_VERSION_NS::addMaterial(Abc::OCompoundProperty iProp,const std::string & iPropName=MATERIAL_PROPNAME)
```

Комментарий исходника

```
! Adds a local material schema within any compound. This is intended
! for the "has-a" cases for nested compound properties.
```

<a id="sym-1607538"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::getMaterialAssignmentPath

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialAssignment.h, строка 98 · prototype

```
ALEMBIC_EXPORT bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::getMaterialAssignmentPath(Abc::IObject iObject,std::string & oResult,const std::string & iPropName=MATERIALASSIGN_PROPNAME)
```

Комментарий исходника

```
! Returns true and fills result with the value of previously defined
! material assignment path. The default interpretation of the value
! is as a full path to an IMaterial object within the same archive.
!
! The default value for "propName" is officially supported convention
! of the library. You may provide an alternative value for custom
! solutions that want to make use of this convenience.
```

<a id="sym-1607539"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::getMaterialAssignmentPath

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialAssignment.h, строка 108 · prototype

```
ALEMBIC_EXPORT bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::getMaterialAssignmentPath(Abc::ICompoundProperty iProp,std::string & oResult,const std::string & iPropName=MATERIALASSIGN_PROPNAME)
```

Комментарий исходника

```
! Returns true and fills result with the value of previously defined
! material assignment path within a given compound property.
!
! The common case is at the object level but this is here as a convenince
! for custom solutions
```

<a id="sym-1607540"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::hasMaterial

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialAssignment.h, строка 119 · prototype

```
ALEMBIC_EXPORT bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::hasMaterial(Abc::IObject iObject,IMaterialSchema & oResult,const std::string & iPropName=MATERIAL_PROPNAME)
```

Комментарий исходника

```
! Returns true and fills result a previously defined local material
! on this object following the "has a" pattern.
!
! The default value for "propName" is officially supported convention
! of the library. You may provide an alternative value for custom
! solutions that want to make use of this convenience.
```

<a id="sym-1607541"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::hasMaterial

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialAssignment.h, строка 128 · prototype

```
ALEMBIC_EXPORT bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::hasMaterial(Abc::ICompoundProperty iCompound,IMaterialSchema & oResult,const std::string & iPropName=MATERIAL_PROPNAME)
```

Комментарий исходника

```
! Returns true and fills result a previously defined local material
! within the given compound property. This is useful for solutions
! in which another schema wants to contain a material definition
! but not advertise it as such at the object level
```

<a id="sym-1607542"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::MaterialFlatten

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 54 · prototype

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::MaterialFlatten()
```

Комментарий исходника

```
! Create empty. Use append to add material schema manually
```

<a id="sym-1607543"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::MaterialFlatten

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 57 · prototype

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::MaterialFlatten(IMaterialSchema iMaterialSchema)
```

Комментарий исходника

```
! Create with a single materialSchema
```

<a id="sym-1607544"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::MaterialFlatten

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 61 · prototype

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::MaterialFlatten(IMaterial iMaterialObject)
```

Комментарий исходника

```
! Create from a material object. The schemas of matching parent
! material objects are automatically append
```

<a id="sym-1607545"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::MaterialFlatten

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 72 · prototype

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::MaterialFlatten(Abc::IObject iObject,Abc::IArchive iAlternateSearchArchive=Abc::IArchive ())
```

Комментарий исходника

```
! Create from an IObject. This will interpret values for hasMaterial
! and getMaterialAssignmentPath to flatten the full assignment
! and inheritance chain. A locally present material is first in the
! inheritance path. A material assignment is then appended with
! IMaterial rules.
!
! An alternate archive can be optionally specified. If provided,
! assigned material paths will be traversed within that archive
! instead of the archive of the object itself.
```

<a id="sym-1607546"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::append

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 77 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::append(IMaterialSchema iMaterialSchema)
```

Комментарий исходника

```
! Manually append a schema to the inheritance hierarchy
```

<a id="sym-1607547"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::append

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 80 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::append(IMaterial iMaterialObject)
```

Комментарий исходника

```
! Append the schemas of matching parent material objects
```

<a id="sym-1607548"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::empty

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 84 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::empty()
```

Комментарий исходника

```
! Returns true is there are no schema in the inheritance path
```

<a id="sym-1607549"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getTargetNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 88 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getTargetNames(std::vector<std::string> & oTargetNames)
```

Комментарий исходника

```
! Fill the list with a union of target names defined within
! the inheritance hierarchy
```

<a id="sym-1607550"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getShaderTypesForTarget

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 92 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getShaderTypesForTarget(const std::string & iTargetName,std::vector<std::string> & oShaderTypeNames)
```

Комментарий исходника

```
! Fill the list with a union of shader types define for the specified
! target within the inheritance hierarchy
```

<a id="sym-1607551"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getShader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 98 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getShader(const std::string & iTarget,const std::string & iShaderType,std::string & oResult)
```

Комментарий исходника

```
! Returns true and fills result with the shader name of first defined
! for the target and shaderType within the inheritance hierarchy. False
! if not defined.
```

<a id="sym-1607552"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::ParameterEntry::ParameterEntry

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 104 · function

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::ParameterEntry::ParameterEntry()
```

AST · строки 104–107

```
105 Инициализирует — : header(0)
106 Пустое тело функции.
```

<a id="sym-1607553"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::ParameterEntry::ParameterEntry

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 109 · function

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::ParameterEntry::ParameterEntry(const std::string & iName,Abc::ICompoundProperty iParent,const AbcCoreAbstract::PropertyHeader * iHeader)
```

AST · строки 109–116

```
112 Инициализирует — : name(iName) , parent(iParent) , header(iHeader)
115 Пустое тело функции.
```

<a id="sym-1607554"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::ParameterEntry::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 118 · function

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::ParameterEntry::operator ==(const ParameterEntry & iRhs) const
```

AST · строки 118–123

```
120 Возвращает name == iRhs.name && parent == iRhs.parent && header == iRhs.header
```

<a id="sym-1607555"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getShaderParameters

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 137 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getShaderParameters(const std::string & iTarget,const std::string & iShaderType,ParameterEntryVector & oResult)
```

Комментарий исходника

```
! Fills result with the parent compound and property header for
! shader parameters defined for the target and shader type within
! the inheritance hierarchy. Shallower definitions mask deeper ones
! (i.e. you'll only get one entry for a given name)
```

<a id="sym-1607556"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNetworkTerminalTargetNames

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 144 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNetworkTerminalTargetNames(std::vector<std::string> & iTargetNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607557"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNetworkTerminalShaderTypesForTarget

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 145 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNetworkTerminalShaderTypesForTarget(const std::string & iTargetName,std::vector<std::string> & oShaderTypeNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607558"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNetworkTerminal

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 149 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNetworkTerminal(const std::string & iTarget,const std::string & iShaderType,std::string & oNodeName,std::string & oOutputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607559"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::NetworkNode

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 162 · prototype

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::NetworkNode()
```

Вхождение вызова · строки 162–162

```
162 В теле другой функции вызывается NetworkNode(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1607560"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::valid

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 164 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::valid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607561"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::getName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 166 · prototype

```
std::string Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::getName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607562"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::getTarget

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 167 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::getTarget(std::string & oResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607563"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::getNodeType

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 168 · prototype

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::getNodeType(std::string & oResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607564"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::getParameters

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 169 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::getParameters(ParameterEntryVector & oResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607565"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::Connection::Connection

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 173 · function

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::Connection::Connection(const std::string & iInputName,const std::string & iConnectedNodeName,const std::string & iConnectedOutputName)
```

AST · строки 173–180

```
176 Инициализирует — : inputName( iInputName ) , connectedNodeName( iConnectedNodeName ) , connectedOutputName( iConnectedOutputName )
179 Пустое тело функции.
```

<a id="sym-1607566"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::Connection::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 182 · function

```
bool Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::Connection::operator ==(const Connection & iRhs) const
```

AST · строки 182–187

```
184 Возвращает inputName == iRhs.inputName && connectedNodeName == iRhs.connectedNodeName && connectedOutputName == iRhs.connectedOutputName
```

<a id="sym-1607567"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::getConnections

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 196 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::getConnections(ConnectionVector & oResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607568"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::NetworkNode

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 202 · prototype

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::NetworkNode::NetworkNode(const std::string & iName,SchemaVector & iSchemas,StringMapPtr iInterfaceMappings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607569"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNumNetworkNodes

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 212 · prototype

```
size_t Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNumNetworkNodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607570"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNetworkNode

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 213 · prototype

```
NetworkNode Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNetworkNode(size_t iIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607571"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNetworkNode

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 214 · prototype

```
NetworkNode Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::getNetworkNode(const std::string & iNodeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607572"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::flattenNetwork

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/MaterialFlatten.h, строка 222 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::MaterialFlatten::flattenNetwork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607573"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::OMaterialSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 63 · function

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::OMaterialSchema()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1607574"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::OMaterialSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 65 · prototype

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::OMaterialSchema(Alembic::AbcCoreAbstract::CompoundPropertyWriterPtr iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument (),const Abc::Argument & iArg3=Abc::Argument ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1607575"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::OMaterialSchema

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 73 · prototype

```
Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::OMaterialSchema(Abc::OCompoundProperty iParent,const std::string & iName,const Abc::Argument & iArg0=Abc::Argument (),const Abc::Argument & iArg1=Abc::Argument (),const Abc::Argument & iArg2=Abc::Argument ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1607576"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::setShader

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 90 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::setShader(const std::string & iTarget,const std::string & iShaderType,const std::string & iShaderName)
```

Комментарий исходника

```
! Declare shader for a given target and shaderType.
! "Target's" value is an agreed upon convention for a renderer
! or application (i.e. "prman")
! "ShaderType's" value is an agreed upon convention for shader terminals
! such as "surface," "displacement," "light", "coshader_somename."
! "ShaderName's" value is an identifier meaningful to the target
! application (i.e. "paintedplastic," "fancy_spot_light").
! It's only valid to call this once per target/shaderType combo.
```

<a id="sym-1607577"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::getShaderParameters

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 99 · prototype

```
Abc::OCompoundProperty Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::getShaderParameters(const std::string & iTarget,const std::string & iShaderType)
```

Комментарий исходника

```
! Declare and retrieve a container for storing properties representing
! parameters for the target and shaderType. You put them in there
! yourself since there are no restrictions on type or sampling other
! than what's appropriate and meaningful for the target application.
! Repeated calls will return the same object.
```

<a id="sym-1607578"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::addNetworkNode

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 105 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::addNetworkNode(const std::string & iNodeName,const std::string & iTarget,const std::string & iNodeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607579"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::setNetworkNodeConnection

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 109 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::setNetworkNodeConnection(const std::string & iNodeName,const std::string & iInputName,const std::string & iConnectedNodeName,const std::string & iConnectedOutputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607580"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::getNetworkNodeParameters

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 115 · prototype

```
Abc::OCompoundProperty Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::getNetworkNodeParameters(const std::string & iNodeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607581"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::setNetworkTerminal

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 117 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::setNetworkTerminal(const std::string & iTarget,const std::string & iShaderType,const std::string & iNodeName,const std::string & iOutputName="")
```

Реализация для этой записи пока не установлена.

<a id="sym-1607582"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::setNetworkInterfaceParameterMapping

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 123 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::setNetworkInterfaceParameterMapping(const std::string & iInterfaceParamName,const std::string & iMapToNodeName,const std::string & iMapToParamName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607583"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::getNetworkInterfaceParameters

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 128 · prototype

```
Abc::OCompoundProperty Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::getNetworkInterfaceParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607584"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 132 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607585"></a>

## Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::createNodeCompound

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/AbcMaterial/OMaterial.h, строка 136 · prototype

```
void Alembic::AbcMaterial::ALEMBIC_VERSION_NS::OMaterialSchema::createNodeCompound()
```

Реализация для этой записи пока не установлена.

<a id="sym-1607586"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Digest::Digest

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Digest.h, строка 58 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::Digest::Digest()
```

AST · строки 58–58

```
58 Записывает в words[0] значение words[1] = 0
```

<a id="sym-1607587"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Digest::Digest

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Digest.h, строка 59 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::Digest::Digest(const Digest & copy)
```

AST · строки 59–63

```
61 Записывает в words[0] значение copy.words[0]
62 Записывает в words[1] значение copy.words[1]
```

<a id="sym-1607588"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Digest::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Digest.h, строка 65 · function

```
Digest & Alembic::Util::ALEMBIC_VERSION_NS::Digest::operator =(const Digest & copy)
```

Границы Ctags · строки 65–70

```
67 Записывает в words[0] значение copy.words[0]
68 Записывает в words[1] значение copy.words[1]
69 Возвращает *this
```

<a id="sym-1607589"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Digest::operator []

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Digest.h, строка 72 · function

```
uint8_t & Alembic::Util::ALEMBIC_VERSION_NS::Digest::operator [](size_t i)
```

Возвращает результат индексирования d значением i. Проверка допустимости индекса внутри оператора [] зависит от типа d.

Границы Ctags · строки 72–72

```
72 Возвращает d[i]
```

<a id="sym-1607590"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Digest::operator []

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Digest.h, строка 73 · function

```
uint8_t Alembic::Util::ALEMBIC_VERSION_NS::Digest::operator [](size_t i) const
```

Возвращает результат индексирования d значением i. Проверка допустимости индекса внутри оператора [] зависит от типа d.

AST · строки 73–73

```
73 Возвращает d[i]
```

<a id="sym-1607591"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Digest::print

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Digest.h, строка 75 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::Digest::print(std::ostream & ostr) const
```

AST · строки 75–82

```
77 Цикл — for ( int i = 0; i < 16; ++i )
79   Операция — ostr << std::setfill( '0' ) << std::setw( 2 ) << std::hex << std::noshowbase << ( int ) d[i]
```

<a id="sym-1607592"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Digest::str

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Digest.h, строка 84 · function

```
std::string Alembic::Util::ALEMBIC_VERSION_NS::Digest::str() const
```

AST · строки 84–89

```
86 Объявляет — std::stringstream sstr;
87 Вызывает print( sstr )
88 Возвращает sstr.str()
```

<a id="sym-1607593"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Digest::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Digest.h, строка 94 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::Digest::operator ==(const Digest & iRhs) const
```

AST · строки 94–98

```
96 Возвращает ( ( words[0] == iRhs.words[0] ) && ( words[1] == iRhs.words[1] ) )
```

<a id="sym-1607594"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Digest::operator <

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Digest.h, строка 100 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::Digest::operator <(const Digest & iRhs) const
```

AST · строки 100–105

```
102 Возвращает ( words[0] < iRhs.words[0] ? true : ( words[0] > iRhs.words[0] ? false : ( words[1] < iRhs.words[1] ) ) )
```

<a id="sym-1607595"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator <<

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Digest.h, строка 109 · function

```
std::ostream & Alembic::Util::ALEMBIC_VERSION_NS::operator <<(std::ostream & ostr,const Digest & a)
```

Границы Ctags · строки 109–113

```
111 Вызывает a.print( ostr )
112 Возвращает ostr
```

<a id="sym-1607596"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::BaseDimensions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 56 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::BaseDimensions()
```

AST · строки 56–58

```
57 Инициализирует — : m_vector()
58 Пустое тело функции.
```

<a id="sym-1607597"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::BaseDimensions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 62 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::BaseDimensions(const T & t)
```

AST · строки 62–64

```
63 Инициализирует — : m_vector( 1, t )
64 Пустое тело функции.
```

<a id="sym-1607598"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::BaseDimensions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 66 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::BaseDimensions(const BaseDimensions & copy)
```

AST · строки 66–68

```
67 Инициализирует — : m_vector( copy.m_vector )
68 Пустое тело функции.
```

<a id="sym-1607599"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::BaseDimensions

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 71 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::BaseDimensions(const BaseDimensions<Y> & copy)
```

AST · строки 71–79

```
73 Вызывает m_vector.resize( copy.rank() )
74 Цикл — for ( size_t i = 0; i < copy.rank(); ++i )
76   Объявляет — Y val = copy[i];
77   Записывает в m_vector[i] значение static_cast<T>( val )
```

<a id="sym-1607600"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 81 · function

```
BaseDimensions & Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::operator =(const BaseDimensions & copy)
```

Границы Ctags · строки 81–85

```
83 Записывает в m_vector значение copy.m_vector
84 Возвращает *this
```

<a id="sym-1607601"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 88 · function

```
BaseDimensions & Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::operator =(const BaseDimensions<Y> & copy)
```

Границы Ctags · строки 88–97

```
90 Вызывает m_vector.resize( copy.rank() )
91 Цикл — for ( size_t i = 0; i < copy.rank(); ++i )
93   Объявляет — Y val = copy[i];
94   Записывает в m_vector[i] значение static_cast<T>( val )
96 Возвращает *this
```

<a id="sym-1607602"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::rank

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 99 · function

```
size_t Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::rank() const
```

Возвращает результат m_vector.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает m_vector.size()
```

<a id="sym-1607603"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::setRank

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 100 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::setRank(size_t r)
```

AST · строки 100–108

```
102 Объявляет — size_t oldSize = m_vector.size();
103 Вызывает m_vector.resize( r )
104 Цикл — for ( size_t s = oldSize; s < r; ++s )
106   Записывает в m_vector[s] значение ( T )0
```

<a id="sym-1607604"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::operator []

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 110 · function

```
T & Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::operator [](size_t i)
```

Возвращает результат индексирования m_vector значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_vector.

Границы Ctags · строки 110–111

```
111 Возвращает m_vector[i]
```

<a id="sym-1607605"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::operator []

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 113 · function

```
const T & Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::operator [](size_t i) const
```

Возвращает результат индексирования m_vector значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_vector.

Границы Ctags · строки 113–114

```
114 Возвращает m_vector[i]
```

<a id="sym-1607606"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::rootPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 116 · function

```
T * Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::rootPtr()
```

AST · строки 116–116

```
116 Возвращает ( T * )( &( m_vector.front() ) )
```

<a id="sym-1607607"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::rootPtr

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 117 · function

```
const T * Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::rootPtr() const
```

AST · строки 117–118

```
118 Возвращает ( const T * )( &( m_vector.front() ) )
```

<a id="sym-1607608"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::numPoints

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 120 · function

```
size_t Alembic::Util::ALEMBIC_VERSION_NS::BaseDimensions::numPoints() const
```

AST · строки 120–132

```
122 Если ( m_vector.size() == 0 )
122   Возвращает 0
123 Иначе
125   Объявляет — size_t npoints = 1;
126   Цикл — for ( size_t i = 0 ; i < m_vector.size() ; i++ )
128     Обновляет npoints операцией *= с (size_t)m_vector[i]
130   Возвращает npoints
```

<a id="sym-1607609"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 137 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator ==(const BaseDimensions<T> & a,const BaseDimensions<Y> & b)
```

AST · строки 137–161

```
139 Объявляет — size_t aRank = a.rank();
140 Объявляет — size_t bRank = b.rank();
141 Если ( aRank != bRank )
141   Возвращает false
143 Если ( sizeof( Y ) > sizeof( T ) )
145   Цикл — for ( size_t d = 0; d < aRank; ++d )
147     Если ( static_cast<Y>( a[d] ) != static_cast<Y>( b[d] ) )
148       Возвращает false
151 Иначе
153   Цикл — for ( size_t d = 0; d < aRank; ++d )
155     Если ( static_cast<T>( a[d] ) != static_cast<T>( b[d] ) )
156       Возвращает false
160 Возвращает true
```

<a id="sym-1607610"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator !=

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 165 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator !=(const BaseDimensions<T> & a,const BaseDimensions<Y> & b)
```

AST · строки 165–169

```
168 Возвращает !( a == b )
```

<a id="sym-1607611"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator <<

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Dimensions.h, строка 173 · function

```
std::ostream & Alembic::Util::ALEMBIC_VERSION_NS::operator <<(std::ostream & ostr,const BaseDimensions<T> & a)
```

Границы Ctags · строки 173–186

```
175 Операция — ostr << "{"
176 Цикл — for ( size_t i = 0; i < a.rank(); ++i )
178   Операция — ostr << a[i]
179   Если ( i != a.rank()-1 )
181     Операция — ostr << ", "
184 Операция — ostr << "}"
185 Возвращает ostr
```

<a id="sym-1607612"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Exception::Exception

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Exception.h, строка 62 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::Exception::Exception()
```

AST · строки 62–62

```
62 Инициализирует — : std::string( "" ), std::exception()
62 Пустое тело функции.
```

<a id="sym-1607613"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Exception::Exception

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Exception.h, строка 66 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::Exception::Exception(const std::string & str)
```

AST · строки 66–67

```
67 Инициализирует — : std::string( str ), std::exception()
67 Пустое тело функции.
```

<a id="sym-1607614"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Exception::Exception

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Exception.h, строка 71 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::Exception::Exception(const Exception & exc)
```

AST · строки 71–72

```
72 Инициализирует — : std::string( exc.c_str() ), std::exception()
72 Пустое тело функции.
```

<a id="sym-1607615"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Exception::~Exception

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Exception.h, строка 76 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::Exception::~Exception()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1607616"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::Exception::what

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Exception.h, строка 80 · function

```
const char * Alembic::Util::ALEMBIC_VERSION_NS::Exception::what() const
```

Возвращает результат c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает c_str()
```

<a id="sym-1607617"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::noncopyable::noncopyable

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 100 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::noncopyable::noncopyable()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1607618"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::noncopyable::~noncopyable

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 101 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::noncopyable::~noncopyable()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1607619"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::noncopyable::noncopyable

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 104 · prototype

```
Alembic::Util::ALEMBIC_VERSION_NS::noncopyable::noncopyable(const noncopyable &)
```

Вхождение вызова · строки 104–104

```
104 В теле другой функции вызывается noncopyable( const noncopyable& ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1607620"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::noncopyable::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 105 · prototype

```
const noncopyable & Alembic::Util::ALEMBIC_VERSION_NS::noncopyable::operator =(const noncopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607621"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator >

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 121 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator >(const T & x,const T & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 121–124

```
123 Возвращает y < x
```

<a id="sym-1607622"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator <=

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 126 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator <=(const T & x,const T & y)
```

AST · строки 126–129

```
128 Возвращает !( y < x )
```

<a id="sym-1607623"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator >=

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 131 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator >=(const T & x,const T & y)
```

AST · строки 131–134

```
133 Возвращает !( x < y )
```

<a id="sym-1607624"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator !=

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 136 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator !=(const T & x,const T & y)
```

AST · строки 136–139

```
138 Возвращает !( x == y )
```

<a id="sym-1607625"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::mutex::mutex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 148 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::mutex::mutex()
```

Передаёт управление InitializeCriticalSection с аргументами &cs. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает InitializeCriticalSection(&cs)
```

<a id="sym-1607626"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::mutex::~mutex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 153 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::mutex::~mutex()
```

Передаёт управление DeleteCriticalSection с аргументами &cs. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает DeleteCriticalSection(&cs)
```

<a id="sym-1607627"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::mutex::lock

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 158 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::mutex::lock()
```

Передаёт управление EnterCriticalSection с аргументами &cs. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает EnterCriticalSection(&cs)
```

<a id="sym-1607628"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::mutex::unlock

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 163 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::mutex::unlock()
```

Передаёт управление LeaveCriticalSection с аргументами &cs. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает LeaveCriticalSection(&cs)
```

<a id="sym-1607629"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::mutex::mutex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 178 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::mutex::mutex()
```

Передаёт управление pthread_mutex_init с аргументами  &m, NULL . Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает pthread_mutex_init( &m, NULL )
```

<a id="sym-1607630"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::mutex::~mutex

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 183 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::mutex::~mutex()
```

Передаёт управление pthread_mutex_destroy с аргументами  &m . Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает pthread_mutex_destroy( &m )
```

<a id="sym-1607631"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::mutex::lock

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 188 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::mutex::lock()
```

Передаёт управление pthread_mutex_lock с аргументами  &m . Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает pthread_mutex_lock( &m )
```

<a id="sym-1607632"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::mutex::unlock

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 193 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::mutex::unlock()
```

Передаёт управление pthread_mutex_unlock с аргументами  &m . Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает pthread_mutex_unlock( &m )
```

<a id="sym-1607633"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::scoped_lock::scoped_lock

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 207 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::scoped_lock::scoped_lock(mutex & l)
```

AST · строки 207–210

```
207 Инициализирует — : m( l )
209 Вызывает m.lock()
```

<a id="sym-1607634"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::scoped_lock::~scoped_lock

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Foundation.h, строка 212 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::scoped_lock::~scoped_lock()
```

Передаёт управление m.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает m.unlock()
```

<a id="sym-1607635"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::MurmurHash3_x64_128

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Murmur3.h, строка 50 · prototype

```
ALEMBIC_EXPORT void Alembic::Util::ALEMBIC_VERSION_NS::MurmurHash3_x64_128(const void * key,const size_t len,const size_t podSize,void * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607636"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::isStandardName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Naming.h, строка 54 · prototype

```
ALEMBIC_EXPORT bool Alembic::Util::ALEMBIC_VERSION_NS::isStandardName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607637"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::makeStandardName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/Naming.h, строка 56 · prototype

```
ALEMBIC_EXPORT void Alembic::Util::ALEMBIC_VERSION_NS::makeStandardName(std::string & name,const char fixChar='_')
```

Реализация для этой записи пока не установлена.

<a id="sym-1607638"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::bool_t::bool_t

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 67 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::bool_t::bool_t()
```

AST · строки 67–67

```
67 Инициализирует — : m_byte( 0 )
67 Пустое тело функции.
```

<a id="sym-1607639"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::bool_t::bool_t

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 69 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::bool_t::bool_t(bool tf)
```

AST · строки 69–69

```
69 Инициализирует — : m_byte( static_cast<byte_t>( tf ) )
69 Пустое тело функции.
```

<a id="sym-1607640"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::bool_t::bool_t

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 70 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::bool_t::bool_t(byte_t b)
```

AST · строки 70–70

```
70 Инициализирует — : m_byte( b )
70 Пустое тело функции.
```

<a id="sym-1607641"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::bool_t::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 79 · function

```
bool_t & Alembic::Util::ALEMBIC_VERSION_NS::bool_t::operator =(bool tf)
```

Границы Ctags · строки 79–83

```
81 Записывает в m_byte значение static_cast<byte_t>( tf )
82 Возвращает *this
```

<a id="sym-1607642"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::bool_t::operator =

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 85 · function

```
bool_t & Alembic::Util::ALEMBIC_VERSION_NS::bool_t::operator =(byte_t b)
```

Границы Ctags · строки 85–89

```
87 Записывает в m_byte значение b
88 Возвращает *this
```

<a id="sym-1607643"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::bool_t::operator !

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 91 · function

```
bool_t Alembic::Util::ALEMBIC_VERSION_NS::bool_t::operator !(void)
```

Возвращает результат bool_t с аргументами  m_byte == 0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает bool_t( m_byte == 0 )
```

<a id="sym-1607644"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::bool_t::asBool

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 96 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::bool_t::asBool() const
```

AST · строки 96–96

```
96 Возвращает ( m_byte != 0 )
```

<a id="sym-1607645"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::bool_t::operator bool

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 97 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::bool_t::operator bool() const
```

Границы Ctags · строки 97–97

```
97 Возвращает ( m_byte != 0 )
```

<a id="sym-1607646"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 104 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator ==(const bool_t & a,const bool_t & b)
```

AST · строки 104–107

```
106 Возвращает a.asBool() == b.asBool()
```

<a id="sym-1607647"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 110 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator ==(const bool_t & a,bool b)
```

AST · строки 110–113

```
112 Возвращает a.asBool() == b
```

<a id="sym-1607648"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 116 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator ==(bool a,const bool_t & b)
```

AST · строки 116–119

```
118 Возвращает a == b.asBool()
```

<a id="sym-1607649"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator !=

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 122 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator !=(const bool_t & a,const bool_t & b)
```

AST · строки 122–125

```
124 Возвращает a.asBool() != b.asBool()
```

<a id="sym-1607650"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator !=

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 128 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator !=(const bool_t & a,bool b)
```

AST · строки 128–131

```
130 Возвращает a.asBool() != b
```

<a id="sym-1607651"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator !=

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 134 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator !=(bool a,const bool_t & b)
```

AST · строки 134–137

```
136 Возвращает a != b.asBool()
```

<a id="sym-1607652"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::PODNumBytes

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 332 · function

```
size_t Alembic::Util::ALEMBIC_VERSION_NS::PODNumBytes(PlainOldDataType pod)
```

AST · строки 332–355

```
334 Выбор ветви — switch ( pod )
336   Ветка kBooleanPOD
336     Возвращает BooleanPODTraits::numBytes()
337   Ветка kUint8POD
337     Возвращает Uint8PODTraits::numBytes()
338   Ветка kInt8POD
338     Возвращает Int8PODTraits::numBytes()
339   Ветка kUint16POD
339     Возвращает Uint16PODTraits::numBytes()
340   Ветка kInt16POD
340     Возвращает Int16PODTraits::numBytes()
341   Ветка kUint32POD
341     Возвращает Uint32PODTraits::numBytes()
342   Ветка kInt32POD
342     Возвращает Int32PODTraits::numBytes()
343   Ветка kUint64POD
343     Возвращает Uint64PODTraits::numBytes()
344   Ветка kInt64POD
344     Возвращает Int64PODTraits::numBytes()
345   Ветка kFloat16POD
345     Возвращает Float16PODTraits::numBytes()
346   Ветка kFloat32POD
346     Возвращает Float32PODTraits::numBytes()
347   Ветка kFloat64POD
347     Возвращает Float64PODTraits::numBytes()
348   Ветка kStringPOD
348     Возвращает StringPODTraits::numBytes()
349   Ветка kWstringPOD
349     Возвращает WstringPODTraits::numBytes()
350   Ветка default
352     Вызывает assert( false )
353     Возвращает 0
354 Операция — ;
```

<a id="sym-1607653"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::PODName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 358 · function

```
const char * Alembic::Util::ALEMBIC_VERSION_NS::PODName(PlainOldDataType pod)
```

AST · строки 358–382

```
360 Выбор ветви — switch ( pod )
362   Ветка kBooleanPOD
362     Возвращает BooleanPODTraits::name()
363   Ветка kUint8POD
363     Возвращает Uint8PODTraits::name()
364   Ветка kInt8POD
364     Возвращает Int8PODTraits::name()
365   Ветка kUint16POD
365     Возвращает Uint16PODTraits::name()
366   Ветка kInt16POD
366     Возвращает Int16PODTraits::name()
367   Ветка kUint32POD
367     Возвращает Uint32PODTraits::name()
368   Ветка kInt32POD
368     Возвращает Int32PODTraits::name()
369   Ветка kUint64POD
369     Возвращает Uint64PODTraits::name()
370   Ветка kInt64POD
370     Возвращает Int64PODTraits::name()
371   Ветка kFloat16POD
371     Возвращает Float16PODTraits::name()
372   Ветка kFloat32POD
372     Возвращает Float32PODTraits::name()
373   Ветка kFloat64POD
373     Возвращает Float64PODTraits::name()
374   Ветка kStringPOD
374     Возвращает StringPODTraits::name()
375   Ветка kWstringPOD
375     Возвращает WstringPODTraits::name()
376   Ветка default
379     Возвращает "UNKNOWN"
381 Операция — ;
```

<a id="sym-1607654"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::PODFromName

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 385 · function

```
PlainOldDataType Alembic::Util::ALEMBIC_VERSION_NS::PODFromName(const std::string & n)
```

AST · строки 385–402

```
387 Если ( n == BooleanPODTraits::name() )
387   Возвращает BooleanPODTraits::pod_enum
388 Иначе
388   Если ( n == Uint8PODTraits::name() )
388     Возвращает Uint8PODTraits::pod_enum
389   Иначе
389     Если ( n == Int8PODTraits::name() )
389       Возвращает Int8PODTraits::pod_enum
390     Иначе
390       Если ( n == Uint16PODTraits::name() )
390         Возвращает Uint16PODTraits::pod_enum
391       Иначе
391         Если ( n == Int16PODTraits::name() )
391           Возвращает Int16PODTraits::pod_enum
392         Иначе
392           Если ( n == Uint32PODTraits::name() )
392             Возвращает Uint32PODTraits::pod_enum
393           Иначе
393             Если ( n == Int32PODTraits::name() )
393               Возвращает Int32PODTraits::pod_enum
394             Иначе
394               Если ( n == Uint64PODTraits::name() )
394                 Возвращает Uint64PODTraits::pod_enum
395               Иначе
395                 Если ( n == Int64PODTraits::name() )
395                   Возвращает Int64PODTraits::pod_enum
396                 Иначе
396                   Если ( n == Float16PODTraits::name() )
396                     Возвращает Float16PODTraits::pod_enum
397                   Иначе
397                     Если ( n == Float32PODTraits::name() )
397                       Возвращает Float32PODTraits::pod_enum
398                     Иначе
398                       Если ( n == Float64PODTraits::name() )
398                         Возвращает Float64PODTraits::pod_enum
399                       Иначе
399                         Если ( n == StringPODTraits::name() )
399                           Возвращает StringPODTraits::pod_enum
400                         Иначе
400                           Если ( n == WstringPODTraits::name() )
400                             Возвращает WstringPODTraits::pod_enum
401                           Иначе
401                             Возвращает kUnknownPOD
```

<a id="sym-1607655"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::PODSetDefaultPOD

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 407 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::PODSetDefaultPOD(void * addr)
```

AST · строки 407–412

```
409 Операция — typedef typename PODTraitsFromEnum<POD>::value_type value_type;
410 Объявляет — value_type *valPtr = reinterpret_cast<value_type*>( addr );
411 Если ( valPtr )
411   Записывает в *valPtr значение PODTraitsFromEnum<POD>::default_value()
```

<a id="sym-1607656"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::PODSetDefault

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/PlainOldDataType.h, строка 415 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::PODSetDefault(PlainOldDataType pod,void * bytes)
```

AST · строки 415–439

```
417 Выбор ветви — switch ( pod )
419   Ветка kBooleanPOD
419     Вызывает PODSetDefaultPOD<kBooleanPOD>( bytes )
419     Завершает вызов без значения
420   Ветка kUint8POD
420     Вызывает PODSetDefaultPOD<kUint8POD>( bytes )
420     Завершает вызов без значения
421   Ветка kInt8POD
421     Вызывает PODSetDefaultPOD<kInt8POD>( bytes )
421     Завершает вызов без значения
422   Ветка kUint16POD
422     Вызывает PODSetDefaultPOD<kUint16POD>( bytes )
422     Завершает вызов без значения
423   Ветка kInt16POD
423     Вызывает PODSetDefaultPOD<kInt16POD>( bytes )
423     Завершает вызов без значения
424   Ветка kUint32POD
424     Вызывает PODSetDefaultPOD<kUint32POD>( bytes )
424     Завершает вызов без значения
425   Ветка kInt32POD
425     Вызывает PODSetDefaultPOD<kInt32POD>( bytes )
425     Завершает вызов без значения
426   Ветка kUint64POD
426     Вызывает PODSetDefaultPOD<kUint64POD>( bytes )
426     Завершает вызов без значения
427   Ветка kInt64POD
427     Вызывает PODSetDefaultPOD<kInt64POD>( bytes )
427     Завершает вызов без значения
428   Ветка kFloat16POD
428     Вызывает PODSetDefaultPOD<kFloat16POD>( bytes )
428     Завершает вызов без значения
429   Ветка kFloat32POD
429     Вызывает PODSetDefaultPOD<kFloat32POD>( bytes )
429     Завершает вызов без значения
430   Ветка kFloat64POD
430     Вызывает PODSetDefaultPOD<kFloat64POD>( bytes )
430     Завершает вызов без значения
433   Ветка kStringPOD
433     Вызывает PODSetDefaultPOD<kStringPOD>( bytes )
433     Завершает вызов без значения
434   Ветка kWstringPOD
434     Вызывает PODSetDefaultPOD<kWstringPOD>( bytes )
434     Завершает вызов без значения
435   Ветка default
437     Вызывает assert( false )
438 Операция — ;
```

<a id="sym-1607657"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Hash128

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 80 · prototype

```
void Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Hash128(const void * message,size_t length,uint64_t * hash1,uint64_t * hash2)
```

Комментарий исходника

```

SpookyHash: hash a single message in one call, produce 128-bit output
```

<a id="sym-1607658"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Hash64

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 89 · function

```
uint64_t Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Hash64(const void * message,size_t length,uint64_t seed)
```

AST · строки 89–97

```
94 Объявляет — uint64_t hash1 = seed;
95 Вызывает Hash128(message, length, &hash1, &seed)
96 Возвращает hash1
```

<a id="sym-1607659"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Hash32

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 102 · function

```
uint32_t Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Hash32(const void * message,size_t length,uint32_t seed)
```

AST · строки 102–110

```
107 Объявляет — uint64_t hash1 = seed, hash2 = seed;
108 Вызывает Hash128(message, length, &hash1, &hash2)
109 Возвращает (uint32_t)hash1
```

<a id="sym-1607660"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Init

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 115 · prototype

```
void Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Init(uint64_t seed1,uint64_t seed2)
```

Комментарий исходника

```

Init: initialize the context of a SpookyHash
```

<a id="sym-1607661"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Update

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 122 · prototype

```
void Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Update(const void * message,size_t length)
```

Комментарий исходника

```

Update: add a piece of a message to a SpookyHash state
```

<a id="sym-1607662"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Final

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 135 · prototype

```
void Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Final(uint64_t * hash1,uint64_t * hash2)
```

Комментарий исходника

```

Final: compute the hash for the current SpookyHash state

This does not modify the state; you can keep updating it afterward

The result is the same as if SpookyHash() had been called with
all the pieces concatenated into one message.
```

<a id="sym-1607663"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Rot64

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 142 · function

```
uint64_t Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Rot64(uint64_t x,int k)
```

AST · строки 142–145

```
144 Возвращает (x << k) | (x >> (64 - k))
```

<a id="sym-1607664"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Mix

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 160 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Mix(const uint64_t * data,uint64_t & s0,uint64_t & s1,uint64_t & s2,uint64_t & s3,uint64_t & s4,uint64_t & s5,uint64_t & s6,uint64_t & s7,uint64_t & s8,uint64_t & s9,uint64_t & s10,uint64_t & s11)
```

AST · строки 160–178

```
166 Обновляет s0 операцией += с data[0]
166 Обновляет s2 операцией ^= с s10
166 Обновляет s11 операцией ^= с s0
166 Записывает в s0 значение Rot64(s0,11)
166 Обновляет s11 операцией += с s1
167 Обновляет s1 операцией += с data[1]
167 Обновляет s3 операцией ^= с s11
167 Обновляет s0 операцией ^= с s1
167 Записывает в s1 значение Rot64(s1,32)
167 Обновляет s0 операцией += с s2
168 Обновляет s2 операцией += с data[2]
168 Обновляет s4 операцией ^= с s0
168 Обновляет s1 операцией ^= с s2
168 Записывает в s2 значение Rot64(s2,43)
168 Обновляет s1 операцией += с s3
169 Обновляет s3 операцией += с data[3]
169 Обновляет s5 операцией ^= с s1
169 Обновляет s2 операцией ^= с s3
169 Записывает в s3 значение Rot64(s3,31)
169 Обновляет s2 операцией += с s4
170 Обновляет s4 операцией += с data[4]
170 Обновляет s6 операцией ^= с s2
170 Обновляет s3 операцией ^= с s4
170 Записывает в s4 значение Rot64(s4,17)
170 Обновляет s3 операцией += с s5
171 Обновляет s5 операцией += с data[5]
171 Обновляет s7 операцией ^= с s3
171 Обновляет s4 операцией ^= с s5
171 Записывает в s5 значение Rot64(s5,28)
171 Обновляет s4 операцией += с s6
172 Обновляет s6 операцией += с data[6]
172 Обновляет s8 операцией ^= с s4
172 Обновляет s5 операцией ^= с s6
172 Записывает в s6 значение Rot64(s6,39)
172 Обновляет s5 операцией += с s7
173 Обновляет s7 операцией += с data[7]
173 Обновляет s9 операцией ^= с s5
173 Обновляет s6 операцией ^= с s7
173 Записывает в s7 значение Rot64(s7,57)
173 Обновляет s6 операцией += с s8
174 Обновляет s8 операцией += с data[8]
174 Обновляет s10 операцией ^= с s6
174 Обновляет s7 операцией ^= с s8
174 Записывает в s8 значение Rot64(s8,55)
174 Обновляет s7 операцией += с s9
175 Обновляет s9 операцией += с data[9]
175 Обновляет s11 операцией ^= с s7
175 Обновляет s8 операцией ^= с s9
175 Записывает в s9 значение Rot64(s9,54)
175 Обновляет s8 операцией += с s10
176 Обновляет s10 операцией += с data[10]
176 Обновляет s0 операцией ^= с s8
176 Обновляет s9 операцией ^= с s10
176 Записывает в s10 значение Rot64(s10,22)
176 Обновляет s9 операцией += с s11
177 Обновляет s11 операцией += с data[11]
177 Обновляет s1 операцией ^= с s9
177 Обновляет s10 операцией ^= с s11
177 Записывает в s11 значение Rot64(s11,46)
177 Обновляет s10 операцией += с s0
```

<a id="sym-1607665"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::EndPartial

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 196 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::EndPartial(uint64_t & h0,uint64_t & h1,uint64_t & h2,uint64_t & h3,uint64_t & h4,uint64_t & h5,uint64_t & h6,uint64_t & h7,uint64_t & h8,uint64_t & h9,uint64_t & h10,uint64_t & h11)
```

AST · строки 196–213

```
201 Обновляет h11 операцией += с h1
201 Обновляет h2 операцией ^= с h11
201 Записывает в h1 значение Rot64(h1,44)
202 Обновляет h0 операцией += с h2
202 Обновляет h3 операцией ^= с h0
202 Записывает в h2 значение Rot64(h2,15)
203 Обновляет h1 операцией += с h3
203 Обновляет h4 операцией ^= с h1
203 Записывает в h3 значение Rot64(h3,34)
204 Обновляет h2 операцией += с h4
204 Обновляет h5 операцией ^= с h2
204 Записывает в h4 значение Rot64(h4,21)
205 Обновляет h3 операцией += с h5
205 Обновляет h6 операцией ^= с h3
205 Записывает в h5 значение Rot64(h5,38)
206 Обновляет h4 операцией += с h6
206 Обновляет h7 операцией ^= с h4
206 Записывает в h6 значение Rot64(h6,33)
207 Обновляет h5 операцией += с h7
207 Обновляет h8 операцией ^= с h5
207 Записывает в h7 значение Rot64(h7,10)
208 Обновляет h6 операцией += с h8
208 Обновляет h9 операцией ^= с h6
208 Записывает в h8 значение Rot64(h8,13)
209 Обновляет h7 операцией += с h9
209 Обновляет h10 операцией ^= с h7
209 Записывает в h9 значение Rot64(h9,38)
210 Обновляет h8 операцией += с h10
210 Обновляет h11 операцией ^= с h8
210 Записывает в h10 значение Rot64(h10,53)
211 Обновляет h9 операцией += с h11
211 Обновляет h0 операцией ^= с h9
211 Записывает в h11 значение Rot64(h11,42)
212 Обновляет h10 операцией += с h0
212 Обновляет h1 операцией ^= с h10
212 Записывает в h0 значение Rot64(h0,54)
```

<a id="sym-1607666"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::End

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 215 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::End(const uint64_t * data,uint64_t & h0,uint64_t & h1,uint64_t & h2,uint64_t & h3,uint64_t & h4,uint64_t & h5,uint64_t & h6,uint64_t & h7,uint64_t & h8,uint64_t & h9,uint64_t & h10,uint64_t & h11)
```

AST · строки 215–227

```
221 Обновляет h0 операцией += с data[0]
221 Обновляет h1 операцией += с data[1]
221 Обновляет h2 операцией += с data[2]
221 Обновляет h3 операцией += с data[3]
222 Обновляет h4 операцией += с data[4]
222 Обновляет h5 операцией += с data[5]
222 Обновляет h6 операцией += с data[6]
222 Обновляет h7 операцией += с data[7]
223 Обновляет h8 операцией += с data[8]
223 Обновляет h9 операцией += с data[9]
223 Обновляет h10 операцией += с data[10]
223 Обновляет h11 операцией += с data[11]
224 Вызывает EndPartial(h0,h1,h2,h3,h4,h5,h6,h7,h8,h9,h10,h11)
225 Вызывает EndPartial(h0,h1,h2,h3,h4,h5,h6,h7,h8,h9,h10,h11)
226 Вызывает EndPartial(h0,h1,h2,h3,h4,h5,h6,h7,h8,h9,h10,h11)
```

<a id="sym-1607667"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::ShortMix

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 244 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::ShortMix(uint64_t & h0,uint64_t & h1,uint64_t & h2,uint64_t & h3)
```

AST · строки 244–259

```
247 Записывает в h2 значение Rot64(h2,50)
247 Обновляет h2 операцией += с h3
247 Обновляет h0 операцией ^= с h2
248 Записывает в h3 значение Rot64(h3,52)
248 Обновляет h3 операцией += с h0
248 Обновляет h1 операцией ^= с h3
249 Записывает в h0 значение Rot64(h0,30)
249 Обновляет h0 операцией += с h1
249 Обновляет h2 операцией ^= с h0
250 Записывает в h1 значение Rot64(h1,41)
250 Обновляет h1 операцией += с h2
250 Обновляет h3 операцией ^= с h1
251 Записывает в h2 значение Rot64(h2,54)
251 Обновляет h2 операцией += с h3
251 Обновляет h0 операцией ^= с h2
252 Записывает в h3 значение Rot64(h3,48)
252 Обновляет h3 операцией += с h0
252 Обновляет h1 операцией ^= с h3
253 Записывает в h0 значение Rot64(h0,38)
253 Обновляет h0 операцией += с h1
253 Обновляет h2 операцией ^= с h0
254 Записывает в h1 значение Rot64(h1,37)
254 Обновляет h1 операцией += с h2
254 Обновляет h3 операцией ^= с h1
255 Записывает в h2 значение Rot64(h2,62)
255 Обновляет h2 операцией += с h3
255 Обновляет h0 операцией ^= с h2
256 Записывает в h3 значение Rot64(h3,34)
256 Обновляет h3 операцией += с h0
256 Обновляет h1 операцией ^= с h3
257 Записывает в h0 значение Rot64(h0,5)
257 Обновляет h0 операцией += с h1
257 Обновляет h2 операцией ^= с h0
258 Записывает в h1 значение Rot64(h1,36)
258 Обновляет h1 операцией += с h2
258 Обновляет h3 операцией ^= с h1
```

<a id="sym-1607668"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::ShortEnd

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 273 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::ShortEnd(uint64_t & h0,uint64_t & h1,uint64_t & h2,uint64_t & h3)
```

AST · строки 273–287

```
276 Обновляет h3 операцией ^= с h2
276 Записывает в h2 значение Rot64(h2,15)
276 Обновляет h3 операцией += с h2
277 Обновляет h0 операцией ^= с h3
277 Записывает в h3 значение Rot64(h3,52)
277 Обновляет h0 операцией += с h3
278 Обновляет h1 операцией ^= с h0
278 Записывает в h0 значение Rot64(h0,26)
278 Обновляет h1 операцией += с h0
279 Обновляет h2 операцией ^= с h1
279 Записывает в h1 значение Rot64(h1,51)
279 Обновляет h2 операцией += с h1
280 Обновляет h3 операцией ^= с h2
280 Записывает в h2 значение Rot64(h2,28)
280 Обновляет h3 операцией += с h2
281 Обновляет h0 операцией ^= с h3
281 Записывает в h3 значение Rot64(h3,9)
281 Обновляет h0 операцией += с h3
282 Обновляет h1 операцией ^= с h0
282 Записывает в h0 значение Rot64(h0,47)
282 Обновляет h1 операцией += с h0
283 Обновляет h2 операцией ^= с h1
283 Записывает в h1 значение Rot64(h1,54)
283 Обновляет h2 операцией += с h1
284 Обновляет h3 операцией ^= с h2
284 Записывает в h2 значение Rot64(h2,32)
284 Обновляет h3 операцией += с h2
285 Обновляет h0 операцией ^= с h3
285 Записывает в h3 значение Rot64(h3,25)
285 Обновляет h0 операцией += с h3
286 Обновляет h1 операцией ^= с h0
286 Записывает в h0 значение Rot64(h0,63)
286 Обновляет h1 операцией += с h0
```

<a id="sym-1607669"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Short

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/SpookyV2.h, строка 297 · prototype

```
void Alembic::Util::ALEMBIC_VERSION_NS::SpookyHash::Short(const void * message,size_t length,uint64_t * hash1,uint64_t * hash2)
```

Комментарий исходника

```

Short is used for messages under 192 bytes in length
Short has a low startup cost, the normal mode is good for long
keys, the cost crossover is at about 192 bytes.  The two modes were
held to the same quality bar.
```

<a id="sym-1607670"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::TokenMap

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 113 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::TokenMap()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1607671"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::TokenMap

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 121 · function

```
Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::TokenMap(const std::string & config,char pairSeparator=';',char assignSeparator='=',bool unique=false,bool quiet=true)
```

AST · строки 121–135

```
127 Если ( unique )
129   Вызывает setUnique( config, pairSeparator, assignSeparator, quiet )
131 Иначе
133   Вызывает set( config, pairSeparator, assignSeparator )
```

<a id="sym-1607672"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::set

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 156 · prototype

```
void Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::set(const std::string & config,char pairSeparator=';',char assignSeparator='=')
```

Комментарий исходника

```
-*************************************************************************
SET
! \brief This function sets the token/value pairs in the map by
!     deserializing them from a doubly-delimited string.
!
! \details The delimiter scheme defaults to:
!     "token=value;token=value;token=value" but may be overridden
!     using the optional separator arguments. Values are added to the
!     map one-by-one, overwriting any values that were there before.
!     To avoid overwriting, use the \ref setUnique function, which can
!     silently or rigidly deal with conflicts
```

<a id="sym-1607673"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::setUnique

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 171 · prototype

```
void Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::setUnique(const std::string & config,char pairSeparator=';',char assignSeparator='=',bool quiet=true)
```

Комментарий исходника

```
-*************************************************************************
SET UNIQUE
! \brief This function sets only unique (not already stored) token/value
!     pairs by deserializing them from a doubly-delimited string.
!
! \details The delimiter scheme and rules are the same as \ref set ,
!     the main difference here is that the class will not overwrite
!     values that already exist. If the function is called with
!     the default value of 'true' for the 'quiet' parameter, it will
!     simply not write those values. Otherwise, it will throw a
!     \ref Alembic::Util::Exception
```

<a id="sym-1607674"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::get

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 186 · prototype

```
std::string Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::get(char pairSeparator=';',char assignSeparator='=',bool check=false) const
```

Комментарий исходника

```
-*************************************************************************
GET
! \brief This function turns the map back into a doubly-tokenized string.
!
! \details The passed delimiters are used to delimit the string, and
!     they have default values. Checking is optionally performed
!     (based on the 'check' bool) to make sure neither the tokens nor
!     values contain the delimiter characters, and an
!     \ref Alembic::Util::Exception is thrown if a conflict is detected.
```

<a id="sym-1607675"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::clear

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 193 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::clear()
```

Передаёт управление m_map.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 193–193

```
193 Вызывает m_map.clear()
```

<a id="sym-1607676"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::size

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 201 · function

```
size_t Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::size() const
```

Возвращает результат m_map.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает m_map.size()
```

<a id="sym-1607677"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::tokenExists

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 205 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::tokenExists(const std::string & token) const
```

AST · строки 205–208

```
207 Возвращает ( m_map.count( token ) > 0 )
```

<a id="sym-1607678"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::value

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 213 · function

```
std::string Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::value(const std::string & token) const
```

AST · строки 213–224

```
215 Объявляет — const_iterator fiter = m_map.find( token );
216 Если ( fiter != m_map.end() )
218   Возвращает (*fiter).second
220 Иначе
222   Возвращает ""
```

<a id="sym-1607679"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::operator []

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 229 · function

```
std::string Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::operator [](const std::string & token) const
```

Возвращает результат value с аргументами  token . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает value( token )
```

<a id="sym-1607680"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::setValue

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 239 · function

```
void Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::setValue(const std::string & keyStr,const std::string & valueStr)
```

AST · строки 239–243

```
242 Записывает в m_map[keyStr] значение valueStr
```

<a id="sym-1607681"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::begin

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 252 · function

```
iterator Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::begin()
```

Возвращает результат m_map.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает m_map.begin()
```

<a id="sym-1607682"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::begin

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 257 · function

```
const_iterator Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::begin() const
```

Возвращает результат m_map.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает m_map.begin()
```

<a id="sym-1607683"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::end

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 261 · function

```
iterator Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::end()
```

Возвращает результат m_map.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает m_map.end()
```

<a id="sym-1607684"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::end

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 265 · function

```
const_iterator Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::end() const
```

Возвращает результат m_map.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает m_map.end()
```

<a id="sym-1607685"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::rbegin

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 275 · function

```
reverse_iterator Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::rbegin()
```

Возвращает результат m_map.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–275

```
275 Возвращает m_map.rbegin()
```

<a id="sym-1607686"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::rbegin

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 280 · function

```
const_reverse_iterator Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::rbegin() const
```

Возвращает результат m_map.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает m_map.rbegin()
```

<a id="sym-1607687"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::rend

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 285 · function

```
reverse_iterator Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::rend()
```

Возвращает результат m_map.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает m_map.rend()
```

<a id="sym-1607688"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::rend

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 290 · function

```
const_reverse_iterator Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::rend() const
```

Возвращает результат m_map.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает m_map.rend()
```

<a id="sym-1607689"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::exactMatch

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 298 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::TokenMap::exactMatch(const TokenMap & iOther) const
```

Результат определяет оператор == для левого операнда m_map и правого операнда iOther.m_map.

AST · строки 298–301

```
300 Возвращает m_map == iOther.m_map
```

<a id="sym-1607690"></a>

## Alembic::Util::ALEMBIC_VERSION_NS::operator ==

Source/ThirdParty/Alembic/Deploy/alembic-1.8.9/include/Alembic/Util/TokenMap.h, строка 308 · function

```
bool Alembic::Util::ALEMBIC_VERSION_NS::operator ==(const TokenMap & iA,const TokenMap & iB)
```

Возвращает результат iA.exactMatch с аргументами  iB . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает iA.exactMatch( iB )
```

<a id="sym-1607691"></a>

## IMPLEMENT_MODULE

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(Fdetex,detex)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1607692"></a>

## Fdetex::Fdetex

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 28 · function

```
Fdetex::Fdetex()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1607693"></a>

## Fdetex::~Fdetex

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 32 · function

```
Fdetex::~Fdetex()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1607694"></a>

## Fdetex::StartupModule

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 36 · function

```
void Fdetex::StartupModule()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1607695"></a>

## Fdetex::ShutdownModule

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 40 · function

```
void Fdetex::ShutdownModule()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1607696"></a>

## detexMatchConversion

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1050 · prototype

```
int detexMatchConversion(uint32_t source_pixel_format,uint32_t target_pixel_format,uint32_t * conversion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607697"></a>

## detexBlock128ExtractBits

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1052 · function

```
uint32_t detexBlock128ExtractBits(FDetexBlock128 * block,int nu_bits)
```

AST · строки 1052–1078

```
1054 Объявляет — uint32_t value = 0;
1055 Цикл — for (int i = 0; i < nu_bits; i++)
1057   Если (block->index < 64)
1059     Объявляет — int shift = block->index - i;
1060     Если (shift < 0)
1061       Обновляет value операцией |= с (block->data0 & ((uint64_t)1 << block->index)) << (-shift)
1062     Иначе
1063       Обновляет value операцией |= с (block->data0 & ((uint64_t)1 << block->index)) >> shift
1065   Иначе
1067     Объявляет — int shift = ((block->index - 64) - i);
1068     Если (shift < 0)
1069       Обновляет value операцией |= с (block->data1 & ((uint64_t)1 << (block->index - 64))) << (-shift)
1070     Иначе
1071       Обновляет value операцией |= с (block->data1 & ((uint64_t)1 << (block->index - 64))) >> shift
1073   Операция — block->index++
1077 Возвращает value
```

<a id="sym-1607698"></a>

## detexGetCompressedFormat

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1081 · function

```
DETEX_INLINE_ONLY uint32_t detexGetCompressedFormat(uint32_t texture_format)
```

AST · строки 1081–1084

```
1083 Возвращает texture_format >> 24
```

<a id="sym-1607699"></a>

## detexGetCompressedBlockSize

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1087 · function

```
DETEX_INLINE_ONLY uint32_t detexGetCompressedBlockSize(uint32_t texture_format)
```

AST · строки 1087–1090

```
1089 Возвращает 8 + ((texture_format & DETEX_TEXTURE_FORMAT_128BIT_BLOCK_BIT) >> 20)
```

<a id="sym-1607700"></a>

## detexGetPixelFormat

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1093 · function

```
DETEX_INLINE_ONLY uint32_t detexGetPixelFormat(uint32_t texture_format)
```

AST · строки 1093–1096

```
1095 Возвращает texture_format & DETEX_TEXTURE_FORMAT_PIXEL_FORMAT_MASK
```

<a id="sym-1607701"></a>

## detexDivide0To767By3

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1101 · function

```
DETEX_INLINE_ONLY uint32_t detexDivide0To767By3(uint32_t value)
```

Возвращает результат индексирования detex_division_by_3_table значением value. Проверка допустимости индекса внутри оператора [] зависит от типа detex_division_by_3_table.

AST · строки 1101–1104

```
1103 Возвращает detex_division_by_3_table[value]
```

<a id="sym-1607702"></a>

## detexDivide0To1791By7

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1106 · function

```
DETEX_INLINE_ONLY uint32_t detexDivide0To1791By7(uint32_t value)
```

Возвращает результат индексирования detex_division_by_7_table значением value. Проверка допустимости индекса внутри оператора [] зависит от типа detex_division_by_7_table.

AST · строки 1106–1109

```
1108 Возвращает detex_division_by_7_table[value]
```

<a id="sym-1607703"></a>

## detexSignInt32

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1111 · function

```
DETEX_INLINE_ONLY int8_t detexSignInt32(int v)
```

AST · строки 1111–1114

```
1113 Возвращает (int8_t)((v >> 31) | -(-v >> 31))
```

<a id="sym-1607704"></a>

## detexDivideMinus895To895By7

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1116 · function

```
DETEX_INLINE_ONLY int detexDivideMinus895To895By7(int value)
```

AST · строки 1116–1119

```
1118 Возвращает (int8_t)detex_division_by_7_table[abs(value)] * detexSignInt32(value)
```

<a id="sym-1607705"></a>

## detexDivide0To1279By5

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1121 · function

```
DETEX_INLINE_ONLY uint32_t detexDivide0To1279By5(uint32_t value)
```

Возвращает результат индексирования detex_division_by_5_table значением value. Проверка допустимости индекса внутри оператора [] зависит от типа detex_division_by_5_table.

AST · строки 1121–1124

```
1123 Возвращает detex_division_by_5_table[value]
```

<a id="sym-1607706"></a>

## detexDivideMinus639To639By5

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1126 · function

```
DETEX_INLINE_ONLY int detexDivideMinus639To639By5(int value)
```

AST · строки 1126–1129

```
1128 Возвращает (int8_t)detex_division_by_5_table[abs(value)] * detexSignInt32(value)
```

<a id="sym-1607707"></a>

## detexGetBits64

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1132 · function

```
DETEX_INLINE_ONLY uint32_t detexGetBits64(uint64_t data,int bit0,int bit1)
```

AST · строки 1132–1135

```
1134 Возвращает (data & (((uint64_t)1 << (bit1 + 1)) - 1)) >> bit0
```

<a id="sym-1607708"></a>

## detexGetBits64Reversed

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1138 · function

```
DETEX_INLINE_ONLY uint32_t detexGetBits64Reversed(uint64_t data,int bit0,int bit1)
```

AST · строки 1138–1152

```
1142 Объявляет — uint32_t val = 0;
1143 Цикл — for (int i = 0; i <= bit0 - bit1; i++)
1145   Объявляет — int shift_right = bit0 - 2 * i;
1146   Если (shift_right >= 0)
1147     Обновляет val операцией |= с (data & ((uint64_t)1 << (bit0 - i))) >> shift_right
1148   Иначе
1149     Обновляет val операцией |= с (data & ((uint64_t)1 << (bit0 - i))) << (-shift_right)
1151 Возвращает val
```

<a id="sym-1607709"></a>

## detexDecompressBlockBC1

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1155 · function

```
bool detexDecompressBlockBC1(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 1155–1195

```
1157 Ветка препроцессора — #if __BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__ || !defined(__BYTE_ORDER__)
1158   Объявляет — uint32_t colors = *(uint32_t *)&bitstring[0];
1159   Ветка препроцессора — #else
1160     Объявляет — uint32_t colors = ((uint32_t)bitstring[0] << 24) | ((uint32_t)bitstring[1] << 16) | ((uint32_t)bitstring[2] << 8) | bitstring[3];
1165 Объявляет — int color_r[4], color_g[4], color_b[4];
1166 Записывает в color_b[0] значение (colors & 0x0000001F) << 3
1167 Записывает в color_g[0] значение (colors & 0x000007E0) >> (5 - 2)
1168 Записывает в color_r[0] значение (colors & 0x0000F800) >> (11 - 3)
1169 Записывает в color_b[1] значение (colors & 0x001F0000) >> (16 - 3)
1170 Записывает в color_g[1] значение (colors & 0x07E00000) >> (21 - 2)
1171 Записывает в color_r[1] значение (colors & 0xF8000000) >> (27 - 3)
1172 Если ((colors & 0xFFFF) > ((colors & 0xFFFF0000) >> 16))
1174   Записывает в color_r[2] значение detexDivide0To767By3(2 * color_r[0] + color_r[1])
1175   Записывает в color_g[2] значение detexDivide0To767By3(2 * color_g[0] + color_g[1])
1176   Записывает в color_b[2] значение detexDivide0To767By3(2 * color_b[0] + color_b[1])
1177   Записывает в color_r[3] значение detexDivide0To767By3(color_r[0] + 2 * color_r[1])
1178   Записывает в color_g[3] значение detexDivide0To767By3(color_g[0] + 2 * color_g[1])
1179   Записывает в color_b[3] значение detexDivide0To767By3(color_b[0] + 2 * color_b[1])
1181 Иначе
1183   Записывает в color_r[2] значение (color_r[0] + color_r[1]) / 2
1184   Записывает в color_g[2] значение (color_g[0] + color_g[1]) / 2
1185   Записывает в color_b[2] значение (color_b[0] + color_b[1]) / 2
1186   Записывает в color_r[3] значение color_g[3] = color_b[3] = 0
1188 Объявляет — uint32_t pixels = *(uint32_t *)&bitstring[4];
1189 Цикл — for (int i = 0; i < 16; i++)
1191   Объявляет — int pixel = (pixels >> (i * 2)) & 0x3;
1192   Записывает в *(uint32_t *)(pixel_buffer + i * 4) значение detexPack32RGB8Alpha0xFF(color_r[pixel], color_g[pixel], color_b[pixel])
1194 Возвращает true
```

<a id="sym-1607710"></a>

## detexGetModeBC1

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1197 · function

```
uint32_t detexGetModeBC1(const uint8_t * bitstring)
```

AST · строки 1197–1204

```
1199 Объявляет — uint32_t colors = *(uint32_t *)bitstring;
1200 Если ((colors & 0xFFFF) > ((colors & 0xFFFF0000) >> 16))
1201   Возвращает 0
1202 Иначе
1203   Возвращает 1
```

<a id="sym-1607711"></a>

## detexSetModeBC1

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1206 · function

```
void detexSetModeBC1(uint8_t * bitstring,uint32_t mode,uint32_t flags,uint32_t * colors)
```

AST · строки 1206–1219

```
1208 Объявляет — uint32_t colorbits = *(uint32_t *)bitstring;
1209 Объявляет — uint32_t current_mode;
1210 Если ((colorbits & 0xFFFF) > ((colorbits & 0xFFFF0000) >> 16))
1211   Записывает в current_mode значение 0
1212 Иначе
1213   Записывает в current_mode значение 1
1214 Если (current_mode != mode)
1216   Записывает в colorbits значение ((colorbits & 0xFFFF) << 16) | (colorbits >> 16)
1217   Записывает в *(uint32_t *)bitstring значение colorbits
```

<a id="sym-1607712"></a>

## detexDecompressBlockBC1A

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1222 · function

```
bool detexDecompressBlockBC1A(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 1222–1268

```
1224 Ветка препроцессора — #if __BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__ || !defined(__BYTE_ORDER__)
1225   Объявляет — uint32_t colors = *(uint32_t *)&bitstring[0];
1226   Ветка препроцессора — #else
1227     Объявляет — uint32_t colors = ((uint32_t)bitstring[0] << 24) | ((uint32_t)bitstring[1] << 16) | ((uint32_t)bitstring[2] << 8) | bitstring[3];
1231 Объявляет — bool opaque = ((colors & 0xFFFF) > ((colors & 0xFFFF0000) >> 16));
1232 Если (opaque && (flags & DETEX_DECOMPRESS_FLAG_NON_OPAQUE_ONLY))
1233   Возвращает false
1234 Если (!opaque && (flags & DETEX_DECOMPRESS_FLAG_OPAQUE_ONLY))
1235   Возвращает false
1237 Объявляет — int color_r[4], color_g[4], color_b[4], color_a[4];
1238 Записывает в color_b[0] значение (colors & 0x0000001F) << 3
1239 Записывает в color_g[0] значение (colors & 0x000007E0) >> (5 - 2)
1240 Записывает в color_r[0] значение (colors & 0x0000F800) >> (11 - 3)
1241 Записывает в color_b[1] значение (colors & 0x001F0000) >> (16 - 3)
1242 Записывает в color_g[1] значение (colors & 0x07E00000) >> (21 - 2)
1243 Записывает в color_r[1] значение (colors & 0xF8000000) >> (27 - 3)
1244 Записывает в color_a[0] значение color_a[1] = color_a[2] = color_a[3] = 0xFF
1245 Если (opaque)
1247   Записывает в color_r[2] значение detexDivide0To767By3(2 * color_r[0] + color_r[1])
1248   Записывает в color_g[2] значение detexDivide0To767By3(2 * color_g[0] + color_g[1])
1249   Записывает в color_b[2] значение detexDivide0To767By3(2 * color_b[0] + color_b[1])
1250   Записывает в color_r[3] значение detexDivide0To767By3(color_r[0] + 2 * color_r[1])
1251   Записывает в color_g[3] значение detexDivide0To767By3(color_g[0] + 2 * color_g[1])
1252   Записывает в color_b[3] значение detexDivide0To767By3(color_b[0] + 2 * color_b[1])
1254 Иначе
1256   Записывает в color_r[2] значение (color_r[0] + color_r[1]) / 2
1257   Записывает в color_g[2] значение (color_g[0] + color_g[1]) / 2
1258   Записывает в color_b[2] значение (color_b[0] + color_b[1]) / 2
1259   Записывает в color_r[3] значение color_g[3] = color_b[3] = color_a[3] = 0
1261 Объявляет — uint32_t pixels = *(uint32_t *)&bitstring[4];
1262 Цикл — for (int i = 0; i < 16; i++)
1264   Объявляет — int pixel = (pixels >> (i * 2)) & 0x3;
1265   Записывает в *(uint32_t *)(pixel_buffer + i * 4) значение detexPack32RGBA8(color_r[pixel], color_g[pixel], color_b[pixel], color_a[pixel])
1267 Возвращает true
```

<a id="sym-1607713"></a>

## detexDecompressBlockBC2

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1271 · function

```
bool detexDecompressBlockBC2(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 1271–1306

```
1273 Ветка препроцессора — #if __BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__ || !defined(__BYTE_ORDER__)
1274   Объявляет — uint32_t colors = *(uint32_t *)&bitstring[8];
1275   Ветка препроцессора — #else
1276     Объявляет — uint32_t colors = ((uint32_t)bitstring[8] << 24) | ((uint32_t)bitstring[9] << 16) | ((uint32_t)bitstring[10] << 8) | bitstring[11];
1280 Если ((colors & 0xFFFF) <= ((colors & 0xFFFF0000) >> 16) && (flags & DETEX_DECOMPRESS_FLAG_ENCODE))
1283   Возвращает false
1284 Объявляет — int color_r[4], color_g[4], color_b[4];
1285 Записывает в color_b[0] значение (colors & 0x0000001F) << 3
1286 Записывает в color_g[0] значение (colors & 0x000007E0) >> (5 - 2)
1287 Записывает в color_r[0] значение (colors & 0x0000F800) >> (11 - 3)
1288 Записывает в color_b[1] значение (colors & 0x001F0000) >> (16 - 3)
1289 Записывает в color_g[1] значение (colors & 0x07E00000) >> (21 - 2)
1290 Записывает в color_r[1] значение (colors & 0xF8000000) >> (27 - 3)
1291 Записывает в color_r[2] значение detexDivide0To767By3(2 * color_r[0] + color_r[1])
1292 Записывает в color_g[2] значение detexDivide0To767By3(2 * color_g[0] + color_g[1])
1293 Записывает в color_b[2] значение detexDivide0To767By3(2 * color_b[0] + color_b[1])
1294 Записывает в color_r[3] значение detexDivide0To767By3(color_r[0] + 2 * color_r[1])
1295 Записывает в color_g[3] значение detexDivide0To767By3(color_g[0] + 2 * color_g[1])
1296 Записывает в color_b[3] значение detexDivide0To767By3(color_b[0] + 2 * color_b[1])
1297 Объявляет — uint32_t pixels = *(uint32_t *)&bitstring[12];
1298 Объявляет — uint64_t alpha_pixels = *(uint64_t *)&bitstring[0];
1299 Цикл — for (int i = 0; i < 16; i++)
1301   Объявляет — int pixel = (pixels >> (i * 2)) & 0x3;
1302   Объявляет — int alpha = ((alpha_pixels >> (i * 4)) & 0xF) * 255 / 15;
1303   Записывает в *(uint32_t *)(pixel_buffer + i * 4) значение detexPack32RGBA8(color_r[pixel], color_g[pixel], color_b[pixel], alpha)
1305 Возвращает true
```

<a id="sym-1607714"></a>

## detexDecompressBlockBC3

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1309 · function

```
bool detexDecompressBlockBC3(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 1309–1378

```
1311 Объявляет — int alpha0 = bitstring[0];
1312 Объявляет — int alpha1 = bitstring[1];
1313 Если (alpha0 > alpha1 && (flags & DETEX_DECOMPRESS_FLAG_OPAQUE_ONLY))
1314   Возвращает false
1315 Ветка препроцессора — #if __BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__ || !defined(__BYTE_ORDER__)
1316   Объявляет — uint32_t colors = *(uint32_t *)&bitstring[8];
1317   Ветка препроцессора — #else
1318     Объявляет — uint32_t colors = ((uint32_t)bitstring[8] << 24) | ((uint32_t)bitstring[9] << 16) | ((uint32_t)bitstring[10] << 8) | bitstring[11];
1322 Если ((colors & 0xFFFF) <= ((colors & 0xFFFF0000) >> 16) && (flags & DETEX_DECOMPRESS_FLAG_ENCODE))
1325   Возвращает false
1326 Объявляет — int color_r[4], color_g[4], color_b[4];
1328 Записывает в color_b[0] значение (colors & 0x0000001F) << 3
1329 Записывает в color_g[0] значение (colors & 0x000007E0) >> (5 - 2)
1330 Записывает в color_r[0] значение (colors & 0x0000F800) >> (11 - 3)
1331 Записывает в color_b[1] значение (colors & 0x001F0000) >> (16 - 3)
1332 Записывает в color_g[1] значение (colors & 0x07E00000) >> (21 - 2)
1333 Записывает в color_r[1] значение (colors & 0xF8000000) >> (27 - 3)
1334 Записывает в color_r[2] значение detexDivide0To767By3(2 * color_r[0] + color_r[1])
1335 Записывает в color_g[2] значение detexDivide0To767By3(2 * color_g[0] + color_g[1])
1336 Записывает в color_b[2] значение detexDivide0To767By3(2 * color_b[0] + color_b[1])
1337 Записывает в color_r[3] значение detexDivide0To767By3(color_r[0] + 2 * color_r[1])
1338 Записывает в color_g[3] значение detexDivide0To767By3(color_g[0] + 2 * color_g[1])
1339 Записывает в color_b[3] значение detexDivide0To767By3(color_b[0] + 2 * color_b[1])
1340 Объявляет — uint32_t pixels = *(uint32_t *)&bitstring[12];
1341 Объявляет — uint64_t alpha_bits = (uint32_t)bitstring[2] | ((uint32_t)bitstring[3] << 8) | ((uint64_t)*(uint32_t *)&bitstring[4] << 16);
1342 Цикл — for (int i = 0; i < 16; i++)
1344   Объявляет — int pixel = (pixels >> (i * 2)) & 0x3;
1345   Объявляет — int code = (alpha_bits >> (i * 3)) & 0x7;
1346   Объявляет — int alpha;
1347   Если (alpha0 > alpha1)
1349     Выбор ветви — switch (code)
1351       Ветка 0
1351         Записывает в alpha значение alpha0
1351         Выходит из ближайшего цикла или switch — break;
1352       Ветка 1
1352         Записывает в alpha значение alpha1
1352         Выходит из ближайшего цикла или switch — break;
1353       Ветка 2
1353         Записывает в alpha значение detexDivide0To1791By7(6 * alpha0 + 1 * alpha1)
1353         Выходит из ближайшего цикла или switch — break;
1354       Ветка 3
1354         Записывает в alpha значение detexDivide0To1791By7(5 * alpha0 + 2 * alpha1)
1354         Выходит из ближайшего цикла или switch — break;
1355       Ветка 4
1355         Записывает в alpha значение detexDivide0To1791By7(4 * alpha0 + 3 * alpha1)
1355         Выходит из ближайшего цикла или switch — break;
1356       Ветка 5
1356         Записывает в alpha значение detexDivide0To1791By7(3 * alpha0 + 4 * alpha1)
1356         Выходит из ближайшего цикла или switch — break;
1357       Ветка 6
1357         Записывает в alpha значение detexDivide0To1791By7(2 * alpha0 + 5 * alpha1)
1357         Выходит из ближайшего цикла или switch — break;
1358       Ветка 7
1358         Записывает в alpha значение detexDivide0To1791By7(1 * alpha0 + 6 * alpha1)
1358         Выходит из ближайшего цикла или switch — break;
1361   Иначе
1363     Выбор ветви — switch (code)
1365       Ветка 0
1365         Записывает в alpha значение alpha0
1365         Выходит из ближайшего цикла или switch — break;
1366       Ветка 1
1366         Записывает в alpha значение alpha1
1366         Выходит из ближайшего цикла или switch — break;
1367       Ветка 2
1367         Записывает в alpha значение detexDivide0To1279By5(4 * alpha0 + 1 * alpha1)
1367         Выходит из ближайшего цикла или switch — break;
1368       Ветка 3
1368         Записывает в alpha значение detexDivide0To1279By5(3 * alpha0 + 2 * alpha1)
1368         Выходит из ближайшего цикла или switch — break;
1369       Ветка 4
1369         Записывает в alpha значение detexDivide0To1279By5(2 * alpha0 + 3 * alpha1)
1369         Выходит из ближайшего цикла или switch — break;
1370       Ветка 5
1370         Записывает в alpha значение detexDivide0To1279By5(1 * alpha0 + 4 * alpha1)
1370         Выходит из ближайшего цикла или switch — break;
1371       Ветка 6
1371         Записывает в alpha значение 0
1371         Выходит из ближайшего цикла или switch — break;
1372       Ветка 7
1372         Записывает в alpha значение 0xFF
1372         Выходит из ближайшего цикла или switch — break;
1375   Записывает в *(uint32_t *)(pixel_buffer + i * 4) значение detexPack32RGBA8(color_r[pixel], color_g[pixel], color_b[pixel], alpha)
1377 Возвращает true
```

<a id="sym-1607715"></a>

## DecodeBlockRGTC

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1387 · function

```
DETEX_INLINE_ONLY void DecodeBlockRGTC(const uint8_t * DETEX_RESTRICT bitstring,int shift,int offset,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 1387–1428

```
1390 Объявляет — uint64_t bits = (*(uint64_t *)&bitstring[0]) >> 16;
1391 Объявляет — int lum0 = bitstring[0];
1392 Объявляет — int lum1 = bitstring[1];
1393 Цикл — for (int i = 0; i < 16; i++)
1395   Объявляет — int control_code = bits & 0x7;
1396   Объявляет — uint8_t output;
1397   Если (lum0 > lum1)
1399     Выбор ветви — switch (control_code)
1401       Ветка 0
1401         Записывает в output значение lum0
1401         Выходит из ближайшего цикла или switch — break;
1402       Ветка 1
1402         Записывает в output значение lum1
1402         Выходит из ближайшего цикла или switch — break;
1403       Ветка 2
1403         Записывает в output значение detexDivide0To1791By7(6 * lum0 + lum1)
1403         Выходит из ближайшего цикла или switch — break;
1404       Ветка 3
1404         Записывает в output значение detexDivide0To1791By7(5 * lum0 + 2 * lum1)
1404         Выходит из ближайшего цикла или switch — break;
1405       Ветка 4
1405         Записывает в output значение detexDivide0To1791By7(4 * lum0 + 3 * lum1)
1405         Выходит из ближайшего цикла или switch — break;
1406       Ветка 5
1406         Записывает в output значение detexDivide0To1791By7(3 * lum0 + 4 * lum1)
1406         Выходит из ближайшего цикла или switch — break;
1407       Ветка 6
1407         Записывает в output значение detexDivide0To1791By7(2 * lum0 + 5 * lum1)
1407         Выходит из ближайшего цикла или switch — break;
1408       Ветка 7
1408         Записывает в output значение detexDivide0To1791By7(lum0 + 6 * lum1)
1408         Выходит из ближайшего цикла или switch — break;
1411   Иначе
1413     Выбор ветви — switch (control_code)
1415       Ветка 0
1415         Записывает в output значение lum0
1415         Выходит из ближайшего цикла или switch — break;
1416       Ветка 1
1416         Записывает в output значение lum1
1416         Выходит из ближайшего цикла или switch — break;
1417       Ветка 2
1417         Записывает в output значение detexDivide0To1279By5(4 * lum0 + lum1)
1417         Выходит из ближайшего цикла или switch — break;
1418       Ветка 3
1418         Записывает в output значение detexDivide0To1279By5(3 * lum0 + 2 * lum1)
1418         Выходит из ближайшего цикла или switch — break;
1419       Ветка 4
1419         Записывает в output значение detexDivide0To1279By5(2 * lum0 + 3 * lum1)
1419         Выходит из ближайшего цикла или switch — break;
1420       Ветка 5
1420         Записывает в output значение detexDivide0To1279By5(lum0 + 4 * lum1)
1420         Выходит из ближайшего цикла или switch — break;
1421       Ветка 6
1421         Записывает в output значение 0
1421         Выходит из ближайшего цикла или switch — break;
1422       Ветка 7
1422         Записывает в output значение 0xFF
1422         Выходит из ближайшего цикла или switch — break;
1425   Записывает в pixel_buffer[(i << shift) + offset] значение output
1426   Обновляет bits операцией >>= с 3
```

<a id="sym-1607716"></a>

## detexDecompressBlockRGTC1

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1431 · function

```
bool detexDecompressBlockRGTC1(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 1431–1435

```
1433 Вызывает DecodeBlockRGTC(bitstring, 0, 0, pixel_buffer)
1434 Возвращает true
```

<a id="sym-1607717"></a>

## detexDecompressBlockRGTC2

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1438 · function

```
bool detexDecompressBlockRGTC2(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 1438–1443

```
1440 Вызывает DecodeBlockRGTC(bitstring, 1, 0, pixel_buffer)
1441 Вызывает DecodeBlockRGTC(&bitstring[8], 1, 1, pixel_buffer)
1442 Возвращает true
```

<a id="sym-1607718"></a>

## DecodeBlockSignedRGTC

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1452 · function

```
DETEX_INLINE_ONLY bool DecodeBlockSignedRGTC(const uint8_t * DETEX_RESTRICT bitstring,int shift,int offset,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 1452–1505

```
1455 Объявляет — uint64_t bits = (*(uint64_t *)&bitstring[0]) >> 16;
1456 Объявляет — int lum0 = (int8_t)bitstring[0];
1457 Объявляет — int lum1 = (int8_t)bitstring[1];
1458 Если (lum0 == - 127 && lum1 == - 128)
1460   Возвращает false
1461 Если (lum0 == - 128)
1462   Записывает в lum0 значение - 127
1463 Если (lum1 == - 128)
1464   Записывает в lum1 значение - 127
1466 Объявляет — uint16_t *pixel16_buffer = (uint16_t *)pixel_buffer;
1467 Цикл — for (int i = 0; i < 16; i++)
1469   Объявляет — int control_code = bits & 0x7;
1470   Объявляет — int32_t result;
1471   Если (lum0 > lum1)
1473     Выбор ветви — switch (control_code)
1475       Ветка 0
1475         Записывает в result значение lum0
1475         Выходит из ближайшего цикла или switch — break;
1476       Ветка 1
1476         Записывает в result значение lum1
1476         Выходит из ближайшего цикла или switch — break;
1477       Ветка 2
1477         Записывает в result значение detexDivideMinus895To895By7(6 * lum0 + lum1)
1477         Выходит из ближайшего цикла или switch — break;
1478       Ветка 3
1478         Записывает в result значение detexDivideMinus895To895By7(5 * lum0 + 2 * lum1)
1478         Выходит из ближайшего цикла или switch — break;
1479       Ветка 4
1479         Записывает в result значение detexDivideMinus895To895By7(4 * lum0 + 3 * lum1)
1479         Выходит из ближайшего цикла или switch — break;
1480       Ветка 5
1480         Записывает в result значение detexDivideMinus895To895By7(3 * lum0 + 4 * lum1)
1480         Выходит из ближайшего цикла или switch — break;
1481       Ветка 6
1481         Записывает в result значение detexDivideMinus895To895By7(2 * lum0 + 5 * lum1)
1481         Выходит из ближайшего цикла или switch — break;
1482       Ветка 7
1482         Записывает в result значение detexDivideMinus895To895By7(lum0 + 6 * lum1)
1482         Выходит из ближайшего цикла или switch — break;
1485   Иначе
1487     Выбор ветви — switch (control_code)
1489       Ветка 0
1489         Записывает в result значение lum0
1489         Выходит из ближайшего цикла или switch — break;
1490       Ветка 1
1490         Записывает в result значение lum1
1490         Выходит из ближайшего цикла или switch — break;
1491       Ветка 2
1491         Записывает в result значение detexDivideMinus639To639By5(4 * lum0 + lum1)
1491         Выходит из ближайшего цикла или switch — break;
1492       Ветка 3
1492         Записывает в result значение detexDivideMinus639To639By5(3 * lum0 + 2 * lum1)
1492         Выходит из ближайшего цикла или switch — break;
1493       Ветка 4
1493         Записывает в result значение detexDivideMinus639To639By5(2 * lum0 + 3 * lum1)
1493         Выходит из ближайшего цикла или switch — break;
1494       Ветка 5
1494         Записывает в result значение detexDivideMinus639To639By5(lum0 + 4 * lum1)
1494         Выходит из ближайшего цикла или switch — break;
1495       Ветка 6
1495         Записывает в result значение - 127
1495         Выходит из ближайшего цикла или switch — break;
1496       Ветка 7
1496         Записывает в result значение 127
1496         Выходит из ближайшего цикла или switch — break;
1500   Записывает в pixel16_buffer[(i << shift) + offset] значение (uint16_t)(int16_t) ((result + 127) * 65535 / 254 - 32768)
1502   Обновляет bits операцией >>= с 3
1504 Возвращает true
```

<a id="sym-1607719"></a>

## detexDecompressBlockSIGNED_RGTC1

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1508 · function

```
bool detexDecompressBlockSIGNED_RGTC1(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

Возвращает результат DecodeBlockSignedRGTC с аргументами bitstring, 0, 0, pixel_buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1508–1511

```
1510 Возвращает DecodeBlockSignedRGTC(bitstring, 0, 0, pixel_buffer)
```

<a id="sym-1607720"></a>

## detexDecompressBlockSIGNED_RGTC2

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1514 · function

```
bool detexDecompressBlockSIGNED_RGTC2(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 1514–1520

```
1516 Объявляет — bool r = DecodeBlockSignedRGTC(bitstring, 1, 0, pixel_buffer);
1517 Если (!r)
1518   Возвращает false
1519 Возвращает DecodeBlockSignedRGTC(&bitstring[8], 1, 1, pixel_buffer)
```

<a id="sym-1607721"></a>

## ExtractMode

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1524 · function

```
int ExtractMode(FDetexBlock128 * block)
```

AST · строки 1524–1530

```
1526 Объявляет — uint32_t mode = detexBlock128ExtractBits(block, 2);
1527 Если (mode < 2)
1528   Возвращает mode
1529 Возвращает map_mode_table[mode | (detexBlock128ExtractBits(block, 3) << 2)]
```

<a id="sym-1607722"></a>

## GetPartitionIndex

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1532 · function

```
int GetPartitionIndex(int nu_subsets,int partition_set_id,int i)
```

AST · строки 1532–1538

```
1534 Если (nu_subsets == 1)
1535   Возвращает 0
1537 Возвращает detex_bptc_table_P2[partition_set_id * 16 + i]
```

<a id="sym-1607723"></a>

## GetAnchorIndex

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1540 · function

```
DETEX_INLINE_ONLY int GetAnchorIndex(int partition_set_id,int partition,int nu_subsets)
```

AST · строки 1540–1546

```
1542 Если (partition == 0)
1543   Возвращает 0
1545 Возвращает detex_bptc_table_anchor_index_second_subset[partition_set_id]
```

<a id="sym-1607724"></a>

## Unquantize

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1548 · function

```
uint32_t Unquantize(uint16_t x,int mode)
```

AST · строки 1548–1560

```
1550 Объявляет — int32_t unq;
1551 Если (mode == 13)
1552   Записывает в unq значение x
1553 Иначе
1553   Если (x == 0)
1554     Записывает в unq значение 0
1555   Иначе
1555     Если (x == (((int32_t)1 << bptc_float_EPB[mode]) - 1))
1556       Записывает в unq значение 0xFFFF
1557     Иначе
1558       Записывает в unq значение (((int32_t)x << 15) + 0x4000) >> (bptc_float_EPB[mode] - 1)
1559 Возвращает unq
```

<a id="sym-1607725"></a>

## UnquantizeSigned

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1562 · function

```
int32_t UnquantizeSigned(int16_t x,int mode)
```

AST · строки 1562–1585

```
1564 Объявляет — int s = 0;
1565 Объявляет — int32_t unq;
1566 Если (bptc_float_EPB[mode] >= 16)
1567   Записывает в unq значение x
1568 Иначе
1570   Если (x < 0)
1571     Записывает в s значение 1
1572     Записывает в x значение -x
1574   Если (x == 0)
1575     Записывает в unq значение 0
1576   Иначе
1577     Если (x >= (((int32_t)1 << (bptc_float_EPB[mode] - 1)) - 1))
1578       Записывает в unq значение 0x7FFF
1579     Иначе
1580       Записывает в unq значение (((int32_t)x << 15) + 0x4000) >> (bptc_float_EPB[mode] - 1)
1581   Если (s)
1582     Записывает в unq значение -unq
1584 Возвращает unq
```

<a id="sym-1607726"></a>

## SignExtend

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1587 · function

```
int SignExtend(int value,int source_nu_bits,int target_nu_bits)
```

AST · строки 1587–1595

```
1589 Объявляет — uint32_t sign_bit = value & (1 << (source_nu_bits - 1));
1590 Если (!sign_bit)
1591   Возвращает value
1592 Объявляет — uint32_t sign_extend_bits = 0xFFFFFFFF ^ ((1 << source_nu_bits) - 1);
1593 Обновляет sign_extend_bits операцией &= с ((uint64_t)1 << target_nu_bits) - 1
1594 Возвращает value | sign_extend_bits
```

<a id="sym-1607727"></a>

## InterpolateFloat

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1597 · function

```
int32_t InterpolateFloat(int32_t e0,int32_t e1,int16_t index,uint8_t indexprecision)
```

AST · строки 1597–1605

```
1599 Если (indexprecision == 2)
1600   Возвращает (((64 - detex_bptc_table_aWeight2[index]) * e0 + detex_bptc_table_aWeight2[index] * e1 + 32) >> 6)
1601 Иначе
1601   Если (indexprecision == 3)
1602     Возвращает (((64 - detex_bptc_table_aWeight3[index]) * e0 + detex_bptc_table_aWeight3[index] * e1 + 32) >> 6)
1603   Иначе
1604     Возвращает (((64 - detex_bptc_table_aWeight4[index]) * e0 + detex_bptc_table_aWeight4[index] * e1 + 32) >> 6)
```

<a id="sym-1607728"></a>

## DecompressBlockBPTCFloatShared

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 1607 · function

```
bool DecompressBlockBPTCFloatShared(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,bool signed_flag,const uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 1607–2144

```
1609 Объявляет — FDetexBlock128 block;
1610 Записывает в block.data0 значение *(uint64_t *)&bitstring[0]
1611 Записывает в block.data1 значение *(uint64_t *)&bitstring[8]
1612 Записывает в block.index значение 0
1613 Объявляет — uint32_t mode = ExtractMode(&block);
1614 Если (mode == - 1)
1615   Возвращает false
1617 Если (!(mode_mask & ((int)1 << mode)))
1618   Возвращает false
1619 Объявляет — int32_t r[4], g[4], b[4];
1620 Объявляет — int partition_set_id = 0;
1621 Объявляет — int delta_bits_r, delta_bits_g, delta_bits_b;
1622 Объявляет — uint64_t data0 = block.data0;
1623 Объявляет — uint64_t data1 = block.data1;
1624 Выбор ветви — switch (mode)
1626   Ветка 0
1629     Записывает в g[2] значение detexGetBits64(data0, 2, 2) << 4
1630     Записывает в b[2] значение detexGetBits64(data0, 3, 3) << 4
1631     Записывает в b[3] значение detexGetBits64(data0, 4, 4) << 4
1632     Записывает в r[0] значение detexGetBits64(data0, 5, 14)
1633     Записывает в g[0] значение detexGetBits64(data0, 15, 24)
1634     Записывает в b[0] значение detexGetBits64(data0, 25, 34)
1635     Записывает в r[1] значение detexGetBits64(data0, 35, 39)
1636     Записывает в g[3] значение detexGetBits64(data0, 40, 40) << 4
1637     Обновляет g[2] операцией |= с detexGetBits64(data0, 41, 44)
1638     Записывает в g[1] значение detexGetBits64(data0, 45, 49)
1639     Обновляет b[3] операцией |= с detexGetBits64(data0, 50, 50)
1640     Обновляет g[3] операцией |= с detexGetBits64(data0, 51, 54)
1641     Записывает в b[1] значение detexGetBits64(data0, 55, 59)
1642     Обновляет b[3] операцией |= с detexGetBits64(data0, 60, 60) << 1
1643     Обновляет b[2] операцией |= с detexGetBits64(data0, 61, 63)
1644     Обновляет b[2] операцией |= с detexGetBits64(data1, 0, 0) << 3
1645     Записывает в r[2] значение detexGetBits64(data1, 1, 5)
1646     Обновляет b[3] операцией |= с detexGetBits64(data1, 6, 6) << 2
1647     Записывает в r[3] значение detexGetBits64(data1, 7, 11)
1648     Обновляет b[3] операцией |= с detexGetBits64(data1, 12, 12) << 3
1649     Записывает в partition_set_id значение detexGetBits64(data1, 13, 17)
1650     Записывает в block.index значение 64 + 18
1651     Записывает в delta_bits_r значение delta_bits_g = delta_bits_b = 5
1652     Выходит из ближайшего цикла или switch — break;
1653   Ветка 1
1657     Записывает в g[2] значение detexGetBits64(data0, 2, 2) << 5
1658     Записывает в g[3] значение detexGetBits64(data0, 3, 3) << 4
1659     Обновляет g[3] операцией |= с detexGetBits64(data0, 4, 4) << 5
1660     Записывает в r[0] значение detexGetBits64(data0, 5, 11)
1661     Записывает в b[3] значение detexGetBits64(data0, 12, 12)
1662     Обновляет b[3] операцией |= с detexGetBits64(data0, 13, 13) << 1
1663     Записывает в b[2] значение detexGetBits64(data0, 14, 14) << 4
1664     Записывает в g[0] значение detexGetBits64(data0, 15, 21)
1665     Обновляет b[2] операцией |= с detexGetBits64(data0, 22, 22) << 5
1666     Обновляет b[3] операцией |= с detexGetBits64(data0, 23, 23) << 2
1667     Обновляет g[2] операцией |= с detexGetBits64(data0, 24, 24) << 4
1668     Записывает в b[0] значение detexGetBits64(data0, 25, 31)
1669     Обновляет b[3] операцией |= с detexGetBits64(data0, 32, 32) << 3
1670     Обновляет b[3] операцией |= с detexGetBits64(data0, 33, 33) << 5
1671     Обновляет b[3] операцией |= с detexGetBits64(data0, 34, 34) << 4
1672     Записывает в r[1] значение detexGetBits64(data0, 35, 40)
1673     Обновляет g[2] операцией |= с detexGetBits64(data0, 41, 44)
1674     Записывает в g[1] значение detexGetBits64(data0, 45, 50)
1675     Обновляет g[3] операцией |= с detexGetBits64(data0, 51, 54)
1676     Записывает в b[1] значение detexGetBits64(data0, 55, 60)
1677     Обновляет b[2] операцией |= с detexGetBits64(data0, 61, 63)
1678     Обновляет b[2] операцией |= с detexGetBits64(data1, 0, 0) << 3
1679     Записывает в r[2] значение detexGetBits64(data1, 1, 6)
1680     Записывает в r[3] значение detexGetBits64(data1, 7, 12)
1681     Записывает в partition_set_id значение detexGetBits64(data1, 13, 17)
1682     Записывает в block.index значение 64 + 18
1683     Записывает в delta_bits_r значение delta_bits_g = delta_bits_b = 6
1684     Выходит из ближайшего цикла или switch — break;
1685   Ветка 2
1688     Записывает в r[0] значение detexGetBits64(data0, 5, 14)
1689     Записывает в g[0] значение detexGetBits64(data0, 15, 24)
1690     Записывает в b[0] значение detexGetBits64(data0, 25, 34)
1691     Записывает в r[1] значение detexGetBits64(data0, 35, 39)
1692     Обновляет r[0] операцией |= с detexGetBits64(data0, 40, 40) << 10
1693     Записывает в g[2] значение detexGetBits64(data0, 41, 44)
1694     Записывает в g[1] значение detexGetBits64(data0, 45, 48)
1695     Обновляет g[0] операцией |= с detexGetBits64(data0, 49, 49) << 10
1696     Записывает в b[3] значение detexGetBits64(data0, 50, 50)
1697     Записывает в g[3] значение detexGetBits64(data0, 51, 54)
1698     Записывает в b[1] значение detexGetBits64(data0, 55, 58)
1699     Обновляет b[0] операцией |= с detexGetBits64(data0, 59, 59) << 10
1700     Обновляет b[3] операцией |= с detexGetBits64(data0, 60, 60) << 1
1701     Записывает в b[2] значение detexGetBits64(data0, 61, 63)
1702     Обновляет b[2] операцией |= с detexGetBits64(data1, 0, 0) << 3
1703     Записывает в r[2] значение detexGetBits64(data1, 1, 5)
1704     Обновляет b[3] операцией |= с detexGetBits64(data1, 6, 6) << 2
1705     Записывает в r[3] значение detexGetBits64(data1, 7, 11)
1706     Обновляет b[3] операцией |= с detexGetBits64(data1, 12, 12) << 3
1707     Записывает в partition_set_id значение detexGetBits64(data1, 13, 17)
1708     Записывает в block.index значение 64 + 18
1709     Записывает в delta_bits_r значение 5
1710     Записывает в delta_bits_g значение delta_bits_b = 4
1711     Выходит из ближайшего цикла или switch — break;
1712   Ветка 3
1716     Записывает в r[0] значение detexGetBits64(data0, 5, 14)
1717     Записывает в g[0] значение detexGetBits64(data0, 15, 24)
1718     Записывает в b[0] значение detexGetBits64(data0, 25, 34)
1719     Записывает в r[1] значение detexGetBits64(data0, 35, 38)
1720     Обновляет r[0] операцией |= с detexGetBits64(data0, 39, 39) << 10
1721     Записывает в g[3] значение detexGetBits64(data0, 40, 40) << 4
1722     Записывает в g[2] значение detexGetBits64(data0, 41, 44)
1723     Записывает в g[1] значение detexGetBits64(data0, 45, 49)
1724     Обновляет g[0] операцией |= с detexGetBits64(data0, 50, 50) << 10
1725     Обновляет g[3] операцией |= с detexGetBits64(data0, 51, 54)
1726     Записывает в b[1] значение detexGetBits64(data0, 55, 58)
1727     Обновляет b[0] операцией |= с detexGetBits64(data0, 59, 59) << 10
1728     Записывает в b[3] значение detexGetBits64(data0, 60, 60) << 1
1729     Записывает в b[2] значение detexGetBits64(data0, 61, 63)
1730     Обновляет b[2] операцией |= с detexGetBits64(data1, 0, 0) << 3
1731     Записывает в r[2] значение detexGetBits64(data1, 1, 4)
1732     Обновляет b[3] операцией |= с detexGetBits64(data1, 5, 5)
1733     Обновляет b[3] операцией |= с detexGetBits64(data1, 6, 6) << 2
1734     Записывает в r[3] значение detexGetBits64(data1, 7, 10)
1735     Обновляет g[2] операцией |= с detexGetBits64(data1, 11, 11) << 4
1736     Обновляет b[3] операцией |= с detexGetBits64(data1, 12, 12) << 3
1737     Записывает в partition_set_id значение detexGetBits64(data1, 13, 17)
1738     Записывает в block.index значение 64 + 18
1739     Записывает в delta_bits_r значение delta_bits_b = 4
1740     Записывает в delta_bits_g значение 5
1741     Выходит из ближайшего цикла или switch — break;
1742   Ветка 4
1746     Записывает в r[0] значение detexGetBits64(data0, 5, 14)
1747     Записывает в g[0] значение detexGetBits64(data0, 15, 24)
1748     Записывает в b[0] значение detexGetBits64(data0, 25, 34)
1749     Записывает в r[1] значение detexGetBits64(data0, 35, 38)
1750     Обновляет r[0] операцией |= с detexGetBits64(data0, 39, 39) << 10
1751     Записывает в b[2] значение detexGetBits64(data0, 40, 40) << 4
1752     Записывает в g[2] значение detexGetBits64(data0, 41, 44)
1753     Записывает в g[1] значение detexGetBits64(data0, 45, 48)
1754     Обновляет g[0] операцией |= с detexGetBits64(data0, 49, 49) << 10
1755     Записывает в b[3] значение detexGetBits64(data0, 50, 50)
1756     Записывает в g[3] значение detexGetBits64(data0, 51, 54)
1757     Записывает в b[1] значение detexGetBits64(data0, 55, 59)
1758     Обновляет b[0] операцией |= с detexGetBits64(data0, 60, 60) << 10
1759     Обновляет b[2] операцией |= с detexGetBits64(data0, 61, 63)
1760     Обновляет b[2] операцией |= с detexGetBits64(data1, 0, 0) << 3
1761     Записывает в r[2] значение detexGetBits64(data1, 1, 4)
1762     Обновляет b[3] операцией |= с detexGetBits64(data1, 5, 5) << 1
1763     Обновляет b[3] операцией |= с detexGetBits64(data1, 6, 6) << 2
1764     Записывает в r[3] значение detexGetBits64(data1, 7, 10)
1765     Обновляет b[3] операцией |= с detexGetBits64(data1, 11, 11) << 4
1766     Обновляет b[3] операцией |= с detexGetBits64(data1, 12, 12) << 3
1767     Записывает в partition_set_id значение detexGetBits64(data1, 13, 17)
1768     Записывает в block.index значение 64 + 18
1769     Записывает в delta_bits_r значение delta_bits_g = 4
1770     Записывает в delta_bits_b значение 5
1771     Выходит из ближайшего цикла или switch — break;
1772   Ветка 5
1775     Записывает в r[0] значение detexGetBits64(data0, 5, 13)
1776     Записывает в b[2] значение detexGetBits64(data0, 14, 14) << 4
1777     Записывает в g[0] значение detexGetBits64(data0, 15, 23)
1778     Записывает в g[2] значение detexGetBits64(data0, 24, 24) << 4
1779     Записывает в b[0] значение detexGetBits64(data0, 25, 33)
1780     Записывает в b[3] значение detexGetBits64(data0, 34, 34) << 4
1781     Записывает в r[1] значение detexGetBits64(data0, 35, 39)
1782     Записывает в g[3] значение detexGetBits64(data0, 40, 40) << 4
1783     Обновляет g[2] операцией |= с detexGetBits64(data0, 41, 44)
1784     Записывает в g[1] значение detexGetBits64(data0, 45, 49)
1785     Обновляет b[3] операцией |= с detexGetBits64(data0, 50, 50)
1786     Обновляет g[3] операцией |= с detexGetBits64(data0, 51, 54)
1787     Записывает в b[1] значение detexGetBits64(data0, 55, 59)
1788     Обновляет b[3] операцией |= с detexGetBits64(data0, 60, 60) << 1
1789     Обновляет b[2] операцией |= с detexGetBits64(data0, 61, 63)
1790     Обновляет b[2] операцией |= с detexGetBits64(data1, 0, 0) << 3
1791     Записывает в r[2] значение detexGetBits64(data1, 1, 5)
1792     Обновляет b[3] операцией |= с detexGetBits64(data1, 6, 6) << 2
1793     Записывает в r[3] значение detexGetBits64(data1, 7, 11)
1794     Обновляет b[3] операцией |= с detexGetBits64(data1, 12, 12) << 3
1795     Записывает в partition_set_id значение detexGetBits64(data1, 13, 17)
1796     Записывает в block.index значение 64 + 18
1797     Записывает в delta_bits_r значение delta_bits_g = delta_bits_b = 5
1798     Выходит из ближайшего цикла или switch — break;
1799   Ветка 6
1802     Записывает в r[0] значение detexGetBits64(data0, 5, 12)
1803     Записывает в g[3] значение detexGetBits64(data0, 13, 13) << 4
1804     Записывает в b[2] значение detexGetBits64(data0, 14, 14) << 4
1805     Записывает в g[0] значение detexGetBits64(data0, 15, 22)
1806     Записывает в b[3] значение detexGetBits64(data0, 23, 23) << 2
1807     Записывает в g[2] значение detexGetBits64(data0, 24, 24) << 4
1808     Записывает в b[0] значение detexGetBits64(data0, 25, 32)
1809     Обновляет b[3] операцией |= с detexGetBits64(data0, 33, 33) << 3
1810     Обновляет b[3] операцией |= с detexGetBits64(data0, 34, 34) << 4
1811     Записывает в r[1] значение detexGetBits64(data0, 35, 40)
1812     Обновляет g[2] операцией |= с detexGetBits64(data0, 41, 44)
1813     Записывает в g[1] значение detexGetBits64(data0, 45, 49)
1814     Обновляет b[3] операцией |= с detexGetBits64(data0, 50, 50)
1815     Обновляет g[3] операцией |= с detexGetBits64(data0, 51, 54)
1816     Записывает в b[1] значение detexGetBits64(data0, 55, 59)
1817     Обновляет b[3] операцией |= с detexGetBits64(data0, 60, 60) << 1
1818     Обновляет b[2] операцией |= с detexGetBits64(data0, 61, 63)
1819     Обновляет b[2] операцией |= с detexGetBits64(data1, 0, 0) << 3
1820     Записывает в r[2] значение detexGetBits64(data1, 1, 6)
1821     Записывает в r[3] значение detexGetBits64(data1, 7, 12)
1822     Записывает в partition_set_id значение detexGetBits64(data1, 13, 17)
1823     Записывает в block.index значение 64 + 18
1824     Записывает в delta_bits_r значение 6
1825     Записывает в delta_bits_g значение delta_bits_b = 5
1826     Выходит из ближайшего цикла или switch — break;
1827   Ветка 7
1831     Записывает в r[0] значение detexGetBits64(data0, 5, 12)
1832     Записывает в b[3] значение detexGetBits64(data0, 13, 13)
1833     Записывает в b[2] значение detexGetBits64(data0, 14, 14) << 4
1834     Записывает в g[0] значение detexGetBits64(data0, 15, 22)
1835     Записывает в g[2] значение detexGetBits64(data0, 23, 23) << 5
1836     Обновляет g[2] операцией |= с detexGetBits64(data0, 24, 24) << 4
1837     Записывает в b[0] значение detexGetBits64(data0, 25, 32)
1838     Записывает в g[3] значение detexGetBits64(data0, 33, 33) << 5
1839     Обновляет b[3] операцией |= с detexGetBits64(data0, 34, 34) << 4
1840     Записывает в r[1] значение detexGetBits64(data0, 35, 39)
1841     Обновляет g[3] операцией |= с detexGetBits64(data0, 40, 40) << 4
1842     Обновляет g[2] операцией |= с detexGetBits64(data0, 41, 44)
1843     Записывает в g[1] значение detexGetBits64(data0, 45, 50)
1844     Обновляет g[3] операцией |= с detexGetBits64(data0, 51, 54)
1845     Записывает в b[1] значение detexGetBits64(data0, 55, 59)
1846     Обновляет b[3] операцией |= с detexGetBits64(data0, 60, 60) << 1
1847     Обновляет b[2] операцией |= с detexGetBits64(data0, 61, 63)
1848     Обновляет b[2] операцией |= с detexGetBits64(data1, 0, 0) << 3
1849     Записывает в r[2] значение detexGetBits64(data1, 1, 5)
1850     Обновляет b[3] операцией |= с detexGetBits64(data1, 6, 6) << 2
1851     Записывает в r[3] значение detexGetBits64(data1, 7, 11)
1852     Обновляет b[3] операцией |= с detexGetBits64(data1, 12, 12) << 3
1853     Записывает в partition_set_id значение detexGetBits64(data1, 13, 17)
1854     Записывает в block.index значение 64 + 18
1855     Записывает в delta_bits_r значение delta_bits_b = 5
1856     Записывает в delta_bits_g значение 6
1857     Выходит из ближайшего цикла или switch — break;
1858   Ветка 8
1862     Записывает в r[0] значение detexGetBits64(data0, 5, 12)
1863     Записывает в b[3] значение detexGetBits64(data0, 13, 13) << 1
1864     Записывает в b[2] значение detexGetBits64(data0, 14, 14) << 4
1865     Записывает в g[0] значение detexGetBits64(data0, 15, 22)
1866     Обновляет b[2] операцией |= с detexGetBits64(data0, 23, 23) << 5
1867     Записывает в g[2] значение detexGetBits64(data0, 24, 24) << 4
1868     Записывает в b[0] значение detexGetBits64(data0, 25, 32)
1869     Обновляет b[3] операцией |= с detexGetBits64(data0, 33, 33) << 5
1870     Обновляет b[3] операцией |= с detexGetBits64(data0, 34, 34) << 4
1871     Записывает в r[1] значение detexGetBits64(data0, 35, 39)
1872     Записывает в g[3] значение detexGetBits64(data0, 40, 40) << 4
1873     Обновляет g[2] операцией |= с detexGetBits64(data0, 41, 44)
1874     Записывает в g[1] значение detexGetBits64(data0, 45, 49)
1875     Обновляет b[3] операцией |= с detexGetBits64(data0, 50, 50)
1876     Обновляет g[3] операцией |= с detexGetBits64(data0, 51, 54)
1877     Записывает в b[1] значение detexGetBits64(data0, 55, 60)
1878     Обновляет b[2] операцией |= с detexGetBits64(data0, 61, 63)
1879     Обновляет b[2] операцией |= с detexGetBits64(data1, 0, 0) << 3
1880     Записывает в r[2] значение detexGetBits64(data1, 1, 5)
1881     Обновляет b[3] операцией |= с detexGetBits64(data1, 6, 6) << 2
1882     Записывает в r[3] значение detexGetBits64(data1, 7, 11)
1883     Обновляет b[3] операцией |= с detexGetBits64(data1, 12, 12) << 3
1884     Записывает в partition_set_id значение detexGetBits64(data1, 13, 17)
1885     Записывает в block.index значение 64 + 18
1886     Записывает в delta_bits_r значение delta_bits_g = 5
1887     Записывает в delta_bits_b значение 6
1888     Выходит из ближайшего цикла или switch — break;
1889   Ветка 9
1893     Записывает в r[0] значение detexGetBits64(data0, 5, 10)
1894     Записывает в g[3] значение detexGetBits64(data0, 11, 11) << 4
1895     Записывает в b[3] значение detexGetBits64(data0, 12, 13)
1896     Записывает в b[2] значение detexGetBits64(data0, 14, 14) << 4
1897     Записывает в g[0] значение detexGetBits64(data0, 15, 20)
1898     Записывает в g[2] значение detexGetBits64(data0, 21, 21) << 5
1899     Обновляет b[2] операцией |= с detexGetBits64(data0, 22, 22) << 5
1900     Обновляет b[3] операцией |= с detexGetBits64(data0, 23, 23) << 2
1901     Обновляет g[2] операцией |= с detexGetBits64(data0, 24, 24) << 4
1902     Записывает в b[0] значение detexGetBits64(data0, 25, 30)
1903     Обновляет g[3] операцией |= с detexGetBits64(data0, 31, 31) << 5
1904     Обновляет b[3] операцией |= с detexGetBits64(data0, 32, 32) << 3
1905     Обновляет b[3] операцией |= с detexGetBits64(data0, 33, 33) << 5
1906     Обновляет b[3] операцией |= с detexGetBits64(data0, 34, 34) << 4
1907     Записывает в r[1] значение detexGetBits64(data0, 35, 40)
1908     Обновляет g[2] операцией |= с detexGetBits64(data0, 41, 44)
1909     Записывает в g[1] значение detexGetBits64(data0, 45, 50)
1910     Обновляет g[3] операцией |= с detexGetBits64(data0, 51, 54)
1911     Записывает в b[1] значение detexGetBits64(data0, 55, 60)
1912     Обновляет b[2] операцией |= с detexGetBits64(data0, 61, 63)
1913     Обновляет b[2] операцией |= с detexGetBits64(data1, 0, 0) << 3
1914     Записывает в r[2] значение detexGetBits64(data1, 1, 6)
1915     Записывает в r[3] значение detexGetBits64(data1, 7, 12)
1916     Записывает в partition_set_id значение detexGetBits64(data1, 13, 17)
1917     Записывает в block.index значение 64 + 18
1919     Выходит из ближайшего цикла или switch — break;
1920   Ветка 10
1922     Записывает в r[0] значение detexGetBits64(data0, 5, 14)
1923     Записывает в g[0] значение detexGetBits64(data0, 15, 24)
1924     Записывает в b[0] значение detexGetBits64(data0, 25, 34)
1925     Записывает в r[1] значение detexGetBits64(data0, 35, 44)
1926     Записывает в g[1] значение detexGetBits64(data0, 45, 54)
1927     Записывает в b[1] значение detexGetBits64(data0, 55, 63)
1928     Обновляет b[1] операцией |= с detexGetBits64(data1, 0, 0) << 9
1929     Записывает в partition_set_id значение 0
1930     Записывает в block.index значение 65
1932     Выходит из ближайшего цикла или switch — break;
1933   Ветка 11
1935     Записывает в r[0] значение detexGetBits64(data0, 5, 14)
1936     Записывает в g[0] значение detexGetBits64(data0, 15, 24)
1937     Записывает в b[0] значение detexGetBits64(data0, 25, 34)
1938     Записывает в r[1] значение detexGetBits64(data0, 35, 43)
1939     Обновляет r[0] операцией |= с detexGetBits64(data0, 44, 44) << 10
1940     Записывает в g[1] значение detexGetBits64(data0, 45, 53)
1941     Обновляет g[0] операцией |= с detexGetBits64(data0, 54, 54) << 10
1942     Записывает в b[1] значение detexGetBits64(data0, 55, 63)
1943     Обновляет b[0] операцией |= с detexGetBits64(data1, 0, 0) << 10
1944     Записывает в partition_set_id значение 0
1945     Записывает в block.index значение 65
1946     Записывает в delta_bits_r значение delta_bits_g = delta_bits_b = 9
1947     Выходит из ближайшего цикла или switch — break;
1948   Ветка 12
1951     Записывает в r[0] значение detexGetBits64(data0, 5, 14)
1952     Записывает в g[0] значение detexGetBits64(data0, 15, 24)
1953     Записывает в b[0] значение detexGetBits64(data0, 25, 34)
1954     Записывает в r[1] значение detexGetBits64(data0, 35, 42)
1955     Обновляет r[0] операцией |= с detexGetBits64Reversed(data0, 44, 43) << 10
1956     Записывает в g[1] значение detexGetBits64(data0, 45, 52)
1957     Обновляет g[0] операцией |= с detexGetBits64Reversed(data0, 54, 53) << 10
1958     Записывает в b[1] значение detexGetBits64(data0, 55, 62)
1959     Обновляет b[0] операцией |= с detexGetBits64(data0, 63, 63) << 11
1960     Обновляет b[0] операцией |= с detexGetBits64(data1, 0, 0) << 10
1961     Записывает в partition_set_id значение 0
1962     Записывает в block.index значение 65
1963     Записывает в delta_bits_r значение delta_bits_g = delta_bits_b = 8
1964     Выходит из ближайшего цикла или switch — break;
1965   Ветка 13
1968     Записывает в r[0] значение detexGetBits64(data0, 5, 14)
1969     Записывает в g[0] значение detexGetBits64(data0, 15, 24)
1970     Записывает в b[0] значение detexGetBits64(data0, 25, 34)
1971     Записывает в r[1] значение detexGetBits64(data0, 35, 38)
1972     Обновляет r[0] операцией |= с detexGetBits64Reversed(data0, 44, 39) << 10
1973     Записывает в g[1] значение detexGetBits64(data0, 45, 48)
1974     Обновляет g[0] операцией |= с detexGetBits64Reversed(data0, 54, 49) << 10
1975     Записывает в b[1] значение detexGetBits64(data0, 55, 58)
1976     Обновляет b[0] операцией |= с detexGetBits64Reversed(data0, 63, 59) << 11
1977     Обновляет b[0] операцией |= с detexGetBits64(data1, 0, 0) << 10
1978     Записывает в partition_set_id значение 0
1979     Записывает в block.index значение 65
1980     Записывает в delta_bits_r значение delta_bits_g = delta_bits_b = 4
1981     Выходит из ближайшего цикла или switch — break;
1983 Объявляет — int nu_subsets;
1984 Если (mode >= 10)
1985   Записывает в nu_subsets значение 1
1986 Иначе
1987   Записывает в nu_subsets значение 2
1988 Если (signed_flag)
1990   Записывает в r[0] значение SignExtend(r[0], bptc_float_EPB[mode], 32)
1991   Записывает в g[0] значение SignExtend(g[0], bptc_float_EPB[mode], 32)
1992   Записывает в b[0] значение SignExtend(b[0], bptc_float_EPB[mode], 32)
1994 Если (mode != 9 && mode != 10)
1997   Цикл — for (int i = 1; i < nu_subsets * 2; i++)
1999     Записывает в r[i] значение SignExtend(r[i], delta_bits_r, 32)
2000     Записывает в r[i] значение (r[0] + r[i]) & (((uint32_t)1 << bptc_float_EPB[mode]) - 1)
2001     Записывает в g[i] значение SignExtend(g[i], delta_bits_g, 32)
2002     Записывает в g[i] значение (g[0] + g[i]) & (((uint32_t)1 << bptc_float_EPB[mode]) - 1)
2003     Записывает в b[i] значение SignExtend(b[i], delta_bits_b, 32)
2004     Записывает в b[i] значение (b[0] + b[i]) & (((uint32_t)1 << bptc_float_EPB[mode]) - 1)
2005     Если (signed_flag)
2007       Записывает в r[i] значение SignExtend(r[i], bptc_float_EPB[mode], 32)
2008       Записывает в g[i] значение SignExtend(g[i], bptc_float_EPB[mode], 32)
2009       Записывает в b[i] значение SignExtend(b[i], bptc_float_EPB[mode], 32)
2013 Иначе
2015   Если (signed_flag)
2017     Цикл — for (int i = 1; i < nu_subsets * 2; i++)
2019       Записывает в r[i] значение SignExtend(r[i], bptc_float_EPB[mode], 32)
2020       Записывает в g[i] значение SignExtend(g[i], bptc_float_EPB[mode], 32)
2021       Записывает в b[i] значение SignExtend(b[i], bptc_float_EPB[mode], 32)
2027 Если (signed_flag)
2029   Цикл — for (int i = 0; i < 2 * nu_subsets; i++)
2031     Записывает в r[i] значение UnquantizeSigned(r[i], mode)
2032     Записывает в g[i] значение UnquantizeSigned(g[i], mode)
2033     Записывает в b[i] значение UnquantizeSigned(b[i], mode)
2036 Иначе
2038   Цикл — for (int i = 0; i < 2 * nu_subsets; i++)
2040     Записывает в r[i] значение Unquantize(r[i], mode)
2041     Записывает в g[i] значение Unquantize(g[i], mode)
2042     Записывает в b[i] значение Unquantize(b[i], mode)
2046 Объявляет — uint8_t subset_index[16];
2047 Цикл — for (int i = 0; i < 16; i++)
2050   Записывает в subset_index[i] значение GetPartitionIndex(nu_subsets, partition_set_id, i)
2052 Объявляет — uint8_t anchor_index[4];
2053 Цикл — for (int i = 0; i < nu_subsets; i++)
2055   Записывает в anchor_index[i] значение GetAnchorIndex(partition_set_id, i, nu_subsets)
2057 Объявляет — uint8_t color_index[16];
2059 Объявляет — int color_index_bit_count = 3;
2060 Если ((bitstring[0] & 3) == 3)
2061   Записывает в color_index_bit_count значение 4
2064 Обновляет data1 операцией >>= с (block.index - 64)
2065 Объявляет — uint8_t mask1 = (1 << color_index_bit_count) - 1;
2066 Объявляет — uint8_t mask2 = (1 << (color_index_bit_count - 1)) - 1;
2067 Цикл — for (int i = 0; i < 16; i++)
2069   Если (i == anchor_index[subset_index[i]])
2073     Записывает в color_index[i] значение data1 & mask2
2074     Обновляет data1 операцией >>= с color_index_bit_count - 1
2076   Иначе
2079     Записывает в color_index[i] значение data1 & mask1
2080     Обновляет data1 операцией >>= с color_index_bit_count
2084 Цикл — for (int i = 0; i < 16; i++)
2086   Объявляет — int32_t endpoint_start_r, endpoint_start_g, endpoint_start_b;
2087   Объявляет — int32_t endpoint_end_r, endpoint_end_g, endpoint_end_b;
2088   Записывает в endpoint_start_r значение r[2 * subset_index[i]]
2089   Записывает в endpoint_end_r значение r[2 * subset_index[i] + 1]
2090   Записывает в endpoint_start_g значение g[2 * subset_index[i]]
2091   Записывает в endpoint_end_g значение g[2 * subset_index[i] + 1]
2092   Записывает в endpoint_start_b значение b[2 * subset_index[i]]
2093   Записывает в endpoint_end_b значение b[2 * subset_index[i] + 1]
2094   Объявляет — uint64_t output;
2095   Если (signed_flag)
2097     Объявляет — int32_t r16 = InterpolateFloat(endpoint_start_r, endpoint_end_r, color_index[i], color_index_bit_count);
2098     Если (r16 < 0)
2099       Записывает в r16 значение - (((- r16) * 31) >> 5)
2100     Иначе
2101       Записывает в r16 значение (r16 * 31) >> 5
2102     Объявляет — int s = 0;
2103     Если (r16 < 0)
2105       Записывает в s значение 0x8000
2106       Записывает в r16 значение - r16
2108     Обновляет r16 операцией |= с s
2109     Объявляет — int32_t g16 = InterpolateFloat(endpoint_start_g, endpoint_end_g, color_index[i], color_index_bit_count);
2110     Если (g16 < 0)
2111       Записывает в g16 значение - (((- g16) * 31) >> 5)
2112     Иначе
2113       Записывает в g16 значение (g16 * 31) >> 5
2114     Записывает в s значение 0
2115     Если (g16 < 0)
2117       Записывает в s значение 0x8000
2118       Записывает в g16 значение - g16
2120     Обновляет g16 операцией |= с s
2121     Объявляет — int32_t b16 = InterpolateFloat(endpoint_start_b, endpoint_end_b, color_index[i], color_index_bit_count);
2122     Если (b16 < 0)
2123       Записывает в b16 значение - (((- b16) * 31) >> 5)
2124     Иначе
2125       Записывает в b16 значение (b16 * 31) >> 5
2126     Записывает в s значение 0
2127     Если (b16 < 0)
2129       Записывает в s значение 0x8000
2130       Записывает в b16 значение - b16
2132     Обновляет b16 операцией |= с s
2133     Записывает в output значение detexPack64RGB16(r16, g16, b16)
2135   Иначе
2137     Записывает в output значение detexPack64R16(InterpolateFloat(endpoint_start_r, endpoint_end_r, color_index[i], color_index_bit_count) * 31 / 64)
2138     Обновляет output операцией |= с detexPack64G16(InterpolateFloat(endpoint_start_g, endpoint_end_g, color_index[i], color_index_bit_count) * 31 / 64)
2139     Обновляет output операцией |= с detexPack64B16(InterpolateFloat(endpoint_start_b, endpoint_end_b, color_index[i], color_index_bit_count) * 31 / 64)
2141   Записывает в *(uint64_t *)&pixel_buffer[i * 8] значение output
2143 Возвращает true
```

<a id="sym-1607729"></a>

## Interpolate

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2146 · function

```
uint8_t Interpolate(uint8_t e0,uint8_t e1,uint8_t index,uint8_t indexprecision)
```

AST · строки 2146–2155

```
2148 Если (indexprecision == 2)
2149   Возвращает (uint8_t)(((64 - detex_bptc_table_aWeight2[index]) * (uint16_t)e0 + detex_bptc_table_aWeight2[index] * (uint16_t)e1 + 32) >> 6)
2150 Иначе
2151   Если (indexprecision == 3)
2152     Возвращает (uint8_t)(((64 - detex_bptc_table_aWeight3[index]) * (uint16_t)e0 + detex_bptc_table_aWeight3[index] * (uint16_t)e1 + 32) >> 6)
2153   Иначе
2154     Возвращает (uint8_t)(((64 - detex_bptc_table_aWeight4[index]) * (uint16_t)e0 + detex_bptc_table_aWeight4[index] * (uint16_t)e1 + 32) >> 6)
```

<a id="sym-1607730"></a>

## GetColorIndexBitcount

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2163 · function

```
DETEX_INLINE_ONLY int GetColorIndexBitcount(int mode,int index_selection_bit)
```

AST · строки 2163–2167

```
2166 Возвращает bptc_color_index_bitcount[mode] + index_selection_bit
```

<a id="sym-1607731"></a>

## GetAlphaIndexBitcount

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2171 · function

```
DETEX_INLINE_ONLY int GetAlphaIndexBitcount(int mode,int index_selection_bit)
```

AST · строки 2171–2175

```
2174 Возвращает bptc_alpha_index_bitcount[mode] - index_selection_bit
```

<a id="sym-1607732"></a>

## GetNumberOfSubsets

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2179 · function

```
DETEX_INLINE_ONLY int GetNumberOfSubsets(int mode)
```

Возвращает результат индексирования bptc_NS значением mode. Проверка допустимости индекса внутри оператора [] зависит от типа bptc_NS.

AST · строки 2179–2182

```
2181 Возвращает bptc_NS[mode]
```

<a id="sym-1607733"></a>

## GetNumberOfPartitionBits

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2186 · function

```
DETEX_INLINE_ONLY int GetNumberOfPartitionBits(int mode)
```

Возвращает результат индексирования PB значением mode. Проверка допустимости индекса внутри оператора [] зависит от типа PB.

AST · строки 2186–2189

```
2188 Возвращает PB[mode]
```

<a id="sym-1607734"></a>

## GetNumberOfRotationBits

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2193 · function

```
DETEX_INLINE_ONLY int GetNumberOfRotationBits(int mode)
```

Возвращает результат индексирования RB значением mode. Проверка допустимости индекса внутри оператора [] зависит от типа RB.

AST · строки 2193–2196

```
2195 Возвращает RB[mode]
```

<a id="sym-1607735"></a>

## ExtractPartitionSetID

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2198 · function

```
DETEX_INLINE_ONLY int ExtractPartitionSetID(FDetexBlock128 * block,int mode)
```

AST · строки 2198–2201

```
2200 Возвращает detexBlock128ExtractBits(block, GetNumberOfPartitionBits(mode))
```

<a id="sym-1607736"></a>

## ExtractRotationBits

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2203 · function

```
DETEX_INLINE_ONLY int ExtractRotationBits(FDetexBlock128 * block,int mode)
```

AST · строки 2203–2206

```
2205 Возвращает detexBlock128ExtractBits(block, GetNumberOfRotationBits(mode))
```

<a id="sym-1607737"></a>

## GetColorComponentPrecision

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2215 · function

```
DETEX_INLINE_ONLY uint8_t GetColorComponentPrecision(int mode)
```

Возвращает результат индексирования color_precision_table значением mode. Проверка допустимости индекса внутри оператора [] зависит от типа color_precision_table.

AST · строки 2215–2218

```
2217 Возвращает color_precision_table[mode]
```

<a id="sym-1607738"></a>

## GetColorComponentPrecisionPlusPbit

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2220 · function

```
DETEX_INLINE_ONLY uint8_t GetColorComponentPrecisionPlusPbit(int mode)
```

Возвращает результат индексирования color_precision_plus_pbit_table значением mode. Проверка допустимости индекса внутри оператора [] зависит от типа color_precision_plus_pbit_table.

AST · строки 2220–2223

```
2222 Возвращает color_precision_plus_pbit_table[mode]
```

<a id="sym-1607739"></a>

## GetAlphaComponentPrecision

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2230 · function

```
DETEX_INLINE_ONLY uint8_t GetAlphaComponentPrecision(int mode)
```

Возвращает результат индексирования alpha_precision_table значением mode. Проверка допустимости индекса внутри оператора [] зависит от типа alpha_precision_table.

AST · строки 2230–2233

```
2232 Возвращает alpha_precision_table[mode]
```

<a id="sym-1607740"></a>

## GetAlphaComponentPrecisionPlusPbit

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2235 · function

```
DETEX_INLINE_ONLY uint8_t GetAlphaComponentPrecisionPlusPbit(int mode)
```

Возвращает результат индексирования alpha_precision_plus_pbit_table значением mode. Проверка допустимости индекса внутри оператора [] зависит от типа alpha_precision_plus_pbit_table.

AST · строки 2235–2238

```
2237 Возвращает alpha_precision_plus_pbit_table[mode]
```

<a id="sym-1607741"></a>

## ExtractEndpoints

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2241 · function

```
void ExtractEndpoints(int mode,int nu_subsets,FDetexBlock128 * DETEX_RESTRICT block,uint8_t * DETEX_RESTRICT endpoint_array)
```

AST · строки 2241–2316

```
2244 Объявляет — int components_in_qword0 = components_in_qword0_table[mode];
2245 Объявляет — uint64_t data = block->data0 >> block->index;
2246 Объявляет — uint8_t precision = GetColorComponentPrecision(mode);
2247 Объявляет — uint8_t mask = (1 << precision) - 1;
2248 Объявляет — int total_bits_per_component = nu_subsets * 2 * precision;
2249 Цикл — for (int i = 0; i < components_in_qword0; i++) // For each color component.
2251   Цикл — for (int j = 0; j < nu_subsets; j++) // For each subset.
2253     Цикл — for (int k = 0; k < 2; k++)
2255       Записывает в endpoint_array[j * 8 + k * 4 + i] значение data & mask
2256       Обновляет data операцией >>= с precision
2260 Обновляет block->index операцией += с components_in_qword0 * total_bits_per_component
2261 Если (components_in_qword0 < 3)
2264   Записывает в data значение block->data0 >> block->index
2265   Обновляет data операцией |= с block->data1 << (64 - block->index)
2266   Объявляет — int i = components_in_qword0;
2267   Цикл — for (int j = 0; j < nu_subsets; j++) // For each subset.
2269     Цикл — for (int k = 0; k < 2; k++)
2271       Записывает в endpoint_array[j * 8 + k * 4 + i] значение data & mask
2272       Обновляет data операцией >>= с precision
2275   Обновляет block->index операцией += с total_bits_per_component
2277 Если (components_in_qword0 < 2)
2280   Записывает в data значение block->data1 >> (block->index - 64)
2281   Объявляет — int i = 2;
2282   Цикл — for (int j = 0; j < nu_subsets; j++) // For each subset.
2284     Цикл — for (int k = 0; k < 2; k++)
2286       Записывает в endpoint_array[j * 8 + k * 4 + i] значение data & mask
2287       Обновляет data операцией >>= с precision
2290   Обновляет block->index операцией += с total_bits_per_component
2293 Если (GetAlphaComponentPrecision(mode) > 0)
2298   Если (mode == 7)
2299     Записывает в data значение block->data1 >> (block->index - 64)
2300   Иначе
2300     Если (mode == 5)
2301       Записывает в data значение (block->data0 >> block->index) | ((block->data1 & 0x3) << 14)
2302     Иначе
2303       Записывает в data значение block->data0 >> block->index
2304   Объявляет — uint8_t alpha_precision = GetAlphaComponentPrecision(mode);
2305   Объявляет — uint8_t amask = (1 << alpha_precision) - 1;
2306   Цикл — for (int j = 0; j < nu_subsets; j++)
2308     Цикл — for (int k = 0; k < 2; k++)
2310       Записывает в endpoint_array[j * 8 + k * 4 + 3] значение data & amask
2311       Обновляет data операцией >>= с alpha_precision
2314   Обновляет block->index операцией += с nu_subsets * 2 * alpha_precision
```

<a id="sym-1607742"></a>

## FullyDecodeEndpoints

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2320 · function

```
void FullyDecodeEndpoints(uint8_t * DETEX_RESTRICT endpoint_array,int nu_subsets,int mode,FDetexBlock128 * DETEX_RESTRICT block)
```

AST · строки 2320–2368

```
2322 Если (mode_has_p_bits[mode])
2327   Объявляет — uint32_t bits;
2328   Если (block->index < 64)
2329     Записывает в bits значение block->data0 >> block->index
2330   Иначе
2331     Записывает в bits значение block->data1 >> (block->index - 64)
2332   Цикл — for (int i = 0; i < nu_subsets * 2; i++)
2334     Обновляет endpoint_array[i * 4 + 0] операцией <<= с 1
2335     Обновляет endpoint_array[i * 4 + 1] операцией <<= с 1
2336     Обновляет endpoint_array[i * 4 + 2] операцией <<= с 1
2337     Обновляет endpoint_array[i * 4 + 3] операцией <<= с 1
2338     Обновляет endpoint_array[i * 4 + 0] операцией |= с (bits & 1)
2339     Обновляет endpoint_array[i * 4 + 1] операцией |= с (bits & 1)
2340     Обновляет endpoint_array[i * 4 + 2] операцией |= с (bits & 1)
2341     Обновляет endpoint_array[i * 4 + 3] операцией |= с (bits & 1)
2342     Обновляет bits операцией >>= с 1
2344   Обновляет block->index операцией += с nu_subsets * 2
2346 Объявляет — int color_prec = GetColorComponentPrecisionPlusPbit(mode);
2347 Объявляет — int alpha_prec = GetAlphaComponentPrecisionPlusPbit(mode);
2348 Цикл — for (int i = 0; i < nu_subsets * 2; i++)
2352   Обновляет endpoint_array[i * 4 + 0] операцией <<= с (8 - color_prec)
2353   Обновляет endpoint_array[i * 4 + 1] операцией <<= с (8 - color_prec)
2354   Обновляет endpoint_array[i * 4 + 2] операцией <<= с (8 - color_prec)
2355   Обновляет endpoint_array[i * 4 + 3] операцией <<= с (8 - alpha_prec)
2358   Обновляет endpoint_array[i * 4 + 0] операцией |= с (endpoint_array[i * 4 + 0] >> color_prec)
2359   Обновляет endpoint_array[i * 4 + 1] операцией |= с (endpoint_array[i * 4 + 1] >> color_prec)
2360   Обновляет endpoint_array[i * 4 + 2] операцией |= с (endpoint_array[i * 4 + 2] >> color_prec)
2361   Обновляет endpoint_array[i * 4 + 3] операцией |= с (endpoint_array[i * 4 + 3] >> alpha_prec)
2363 Если (mode <= 3)
2365   Цикл — for (int i = 0; i < nu_subsets * 2; i++)
2366     Записывает в endpoint_array[i * 4 + 3] значение 0xFF
```

<a id="sym-1607743"></a>

## DecompressBlockBPTCMode1

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2372 · function

```
bool DecompressBlockBPTCMode1(FDetexBlock128 * DETEX_RESTRICT block,uint8_t * DETEX_RESTRICT pixel_buffer)
```

Границы Ctags · строки 2372–2460

```
2374 Объявляет — uint64_t data0 = block->data0;
2375 Объявляет — uint64_t data1 = block->data1;
2376 Объявляет — int partition_set_id = detexGetBits64(data0, 2, 7);
2377 Объявляет — uint8_t endpoint[2 * 2 * 3];
2378 Записывает в endpoint[0] значение detexGetBits64(data0, 8, 13)
2379 Записывает в endpoint[3] значение detexGetBits64(data0, 14, 19)
2380 Записывает в endpoint[6] значение detexGetBits64(data0, 20, 25)
2381 Записывает в endpoint[9] значение detexGetBits64(data0, 26, 31)
2382 Записывает в endpoint[1] значение detexGetBits64(data0, 32, 37)
2383 Записывает в endpoint[4] значение detexGetBits64(data0, 38, 43)
2384 Записывает в endpoint[7] значение detexGetBits64(data0, 44, 49)
2385 Записывает в endpoint[10] значение detexGetBits64(data0, 50, 55)
2386 Записывает в endpoint[2] значение detexGetBits64(data0, 56, 61)
2387 Записывает в endpoint[5] значение detexGetBits64(data0, 62, 63) // blue, subset 0, endpoint 1 | (detexGetBits64(data1, 0, 3) << 2)
2389 Записывает в endpoint[8] значение detexGetBits64(data1, 4, 9)
2390 Записывает в endpoint[11] значение detexGetBits64(data1, 10, 15)
2392 Цикл — for (int i = 0; i < 2 * 2; i++)
2395   Обновляет endpoint[i * 3 + 0] операцией <<= с 2
2396   Обновляет endpoint[i * 3 + 1] операцией <<= с 2
2397   Обновляет endpoint[i * 3 + 2] операцией <<= с 2
2400 Объявляет — uint8_t pbit_zero = detexGetBits64(data1, 16, 16) << 1;
2401 Объявляет — uint8_t pbit_one = detexGetBits64(data1, 17, 17) << 1;
2403 Цикл — for (int j = 0; j < 3; j++)
2405   Обновляет endpoint[0 * 3 + j] операцией |= с pbit_zero
2406   Обновляет endpoint[1 * 3 + j] операцией |= с pbit_zero
2407   Обновляет endpoint[2 * 3 + j] операцией |= с pbit_one
2408   Обновляет endpoint[3 * 3 + j] операцией |= с pbit_one
2410 Цикл — for (int i = 0; i < 2 * 2; i++)
2413   Обновляет endpoint[i * 3 + 0] операцией |= с endpoint[i * 3 + 0] >> 7
2414   Обновляет endpoint[i * 3 + 1] операцией |= с endpoint[i * 3 + 1] >> 7
2415   Обновляет endpoint[i * 3 + 2] операцией |= с endpoint[i * 3 + 2] >> 7
2418 Объявляет — uint8_t subset_index[16];
2419 Цикл — for (int i = 0; i < 16; i++) // subset_index[i] is a number from 0 to 1.
2421   Записывает в subset_index[i] значение detex_bptc_table_P2[partition_set_id * 16 + i]
2422 Объявляет — uint8_t anchor_index[2];
2423 Записывает в anchor_index[0] значение 0
2424 Записывает в anchor_index[1] значение detex_bptc_table_anchor_index_second_subset[partition_set_id]
2425 Объявляет — uint8_t color_index[16];
2427 Обновляет data1 операцией >>= с 18
2428 Цикл — for (int i = 0; i < 16; i++)
2430   Если (i == anchor_index[subset_index[i]])
2433     Записывает в color_index[i] значение data1 & 3
2434     Обновляет data1 операцией >>= с 2
2436   Иначе
2438     Записывает в color_index[i] значение data1 & 7
2439     Обновляет data1 операцией >>= с 3
2442 Объявляет — uint32_t *pixel32_buffer = (uint32_t *)pixel_buffer;
2443 Цикл — for (int i = 0; i < 16; i++)
2445   Объявляет — uint8_t endpoint_start[3];
2446   Объявляет — uint8_t endpoint_end[3];
2447   Цикл — for (int j = 0; j < 3; j++)
2449     Записывает в endpoint_start[j] значение endpoint[2 * subset_index[i] * 3 + j]
2450     Записывает в endpoint_end[j] значение endpoint[(2 * subset_index[i] + 1) * 3 + j]
2452   Объявляет — uint32_t output;
2453   Записывает в output значение detexPack32R8(Interpolate(endpoint_start[0], endpoint_end[0], color_index[i], 3))
2454   Обновляет output операцией |= с detexPack32G8(Interpolate(endpoint_start[1], endpoint_end[1], color_index[i], 3))
2455   Обновляет output операцией |= с detexPack32B8(Interpolate(endpoint_start[2], endpoint_end[2], color_index[i], 3))
2456   Обновляет output операцией |= с detexPack32A8(0xFF)
2457   Записывает в pixel32_buffer[i] значение output
2459 Возвращает true
```

<a id="sym-1607744"></a>

## detexDecompressBlockBPTC

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2464 · function

```
bool detexDecompressBlockBPTC(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 2464–2648

```
2466 Объявляет — FDetexBlock128 block;
2467 Записывает в block.data0 значение *(uint64_t *)&bitstring[0]
2468 Записывает в block.data1 значение *(uint64_t *)&bitstring[8]
2469 Записывает в block.index значение 0
2470 Объявляет — int mode = ExtractMode(&block);
2471 Если (mode == -1)
2472   Возвращает 0
2474 Если (!(mode_mask & ((int)1 << mode)))
2475   Возвращает 0
2476 Если (mode >= 4 && (flags & DETEX_DECOMPRESS_FLAG_OPAQUE_ONLY))
2477   Возвращает 0
2478 Если (mode < 4 && (flags & DETEX_DECOMPRESS_FLAG_NON_OPAQUE_ONLY))
2479   Возвращает 0
2480 Если (mode == 1)
2481   Возвращает DecompressBlockBPTCMode1(&block, pixel_buffer)
2483 Объявляет — int nu_subsets = 1;
2484 Объявляет — int partition_set_id = 0;
2485 Если (mode_has_partition_bits[mode])
2487   Записывает в nu_subsets значение GetNumberOfSubsets(mode)
2488   Записывает в partition_set_id значение ExtractPartitionSetID(&block, mode)
2490 Объявляет — int rotation = ExtractRotationBits(&block, mode);
2491 Объявляет — int index_selection_bit = 0;
2492 Если (mode == 4)
2493   Записывает в index_selection_bit значение detexBlock128ExtractBits(&block, 1)
2495 Объявляет — int alpha_index_bitcount = GetAlphaIndexBitcount(mode, index_selection_bit);
2496 Объявляет — int color_index_bitcount = GetColorIndexBitcount(mode, index_selection_bit);
2498 Объявляет — uint8_t endpoint_array[3 * 2 * 4];
2499 Вызывает ExtractEndpoints(mode, nu_subsets, &block, endpoint_array)
2500 Вызывает FullyDecodeEndpoints(endpoint_array, nu_subsets, mode, &block)
2502 Объявляет — uint8_t subset_index[16];
2503 Цикл — for (int i = 0; i < 16; i++) // subset_index[i] is a number from 0 to 2, or 0 to 1, or 0 depending on the number of subsets.
2505   Записывает в subset_index[i] значение GetPartitionIndex(nu_subsets, partition_set_id, i)
2506 Объявляет — uint8_t anchor_index[4];
2507 Цикл — for (int i = 0; i < nu_subsets; i++)
2508   Записывает в anchor_index[i] значение GetAnchorIndex(partition_set_id, i, nu_subsets)
2509 Объявляет — uint8_t color_index[16];
2510 Объявляет — uint8_t alpha_index[16];
2512 Объявляет — uint64_t data1;
2513 Если (block.index >= 64)
2518   Записывает в data1 значение block.data1 >> (block.index - 64)
2519   Объявляет — uint8_t mask1 = (1 << IB[mode]) - 1;
2520   Объявляет — uint8_t mask2 = (1 << (IB[mode] - 1)) - 1;
2521   Цикл — for (int i = 0; i < 16; i++)
2523     Если (i == anchor_index[subset_index[i]])
2526       Записывает в color_index[i] значение data1 & mask2
2527       Обновляет data1 операцией >>= с IB[mode] - 1
2528       Записывает в alpha_index[i] значение color_index[i]
2530     Иначе
2532       Записывает в color_index[i] значение data1 & mask1
2533       Обновляет data1 операцией >>= с IB[mode]
2534       Записывает в alpha_index[i] значение color_index[i]
2538 Иначе
2542   Объявляет — uint64_t data = block.data0 >> 50;
2543   Обновляет data операцией |= с block.data1 << 14
2544   Цикл — for (int i = 0; i < 16; i++)
2546     Если (i == anchor_index[subset_index[i]])
2549       Если (index_selection_bit)
2550         Записывает в alpha_index[i] значение data & 0x1
2551         Обновляет data операцией >>= с 1
2553       Иначе
2555         Записывает в color_index[i] значение data & 0x1
2556         Обновляет data операцией >>= с 1
2559     Иначе
2561       Если (index_selection_bit)
2563         Записывает в alpha_index[i] значение data & 0x3
2564         Обновляет data операцией >>= с 2
2566       Иначе
2568         Записывает в color_index[i] значение data & 0x3
2569         Обновляет data операцией >>= с 2
2573     Записывает в data1 значение block.data1 >> (81 - 64)
2577 Если (IB2[mode] > 0)
2579   Объявляет — uint8_t mask1 = (1 << IB2[mode]) - 1;
2580   Объявляет — uint8_t mask2 = (1 << (IB2[mode] - 1)) - 1;
2581   Цикл — for (int i = 0; i < 16; i++)
2583     Если (i == anchor_index[subset_index[i]])
2586       Если (index_selection_bit)
2588         Записывает в color_index[i] значение data1 & 0x3
2589         Обновляет data1 операцией >>= с 2
2591       Иначе
2594         Записывает в alpha_index[i] значение data1 & mask2
2595         Обновляет data1 операцией >>= с IB2[mode] - 1
2598     Иначе
2600       Если (index_selection_bit)
2602         Записывает в color_index[i] значение data1 & 0x7
2603         Обновляет data1 операцией >>= с 3
2605       Иначе
2608         Записывает в alpha_index[i] значение data1 & mask1
2609         Обновляет data1 операцией >>= с IB2[mode]
2615 Объявляет — uint32_t *pixel32_buffer = (uint32_t *)pixel_buffer;
2616 Цикл — for (int i = 0; i < 16; i++)
2618   Объявляет — uint8_t endpoint_start[4];
2619   Объявляет — uint8_t endpoint_end[4];
2620   Цикл — for (int j = 0; j < 4; j++)
2622     Записывает в endpoint_start[j] значение endpoint_array[2 * subset_index[i] * 4 + j]
2623     Записывает в endpoint_end[j] значение endpoint_array[(2 * subset_index[i] + 1) * 4 + j]
2626   Объявляет — uint32_t output = 0;
2627   Записывает в output значение detexPack32R8(Interpolate(endpoint_start[0], endpoint_end[0], color_index[i], color_index_bitcount))
2628   Обновляет output операцией |= с detexPack32G8(Interpolate(endpoint_start[1], endpoint_end[1], color_index[i], color_index_bitcount))
2629   Обновляет output операцией |= с detexPack32B8(Interpolate(endpoint_start[2], endpoint_end[2], color_index[i], color_index_bitcount))
2630   Обновляет output операцией |= с detexPack32A8(Interpolate(endpoint_start[3], endpoint_end[3], alpha_index[i], alpha_index_bitcount))
2632   Если (rotation > 0)
2634     Если (rotation == 1)
2635       Записывает в output значение detexPack32RGBA8(detexPixel32GetA8(output), detexPixel32GetG8(output), detexPixel32GetB8(output), detexPixel32GetR8(output))
2636     Иначе
2638       Если (rotation == 2)
2639         Записывает в output значение detexPack32RGBA8(detexPixel32GetR8(output), detexPixel32GetA8(output), detexPixel32GetB8(output), detexPixel32GetG8(output))
2640       Иначе
2641         Записывает в output значение detexPack32RGBA8(detexPixel32GetR8(output), detexPixel32GetG8(output), detexPixel32GetA8(output), detexPixel32GetB8(output))
2644   Записывает в pixel32_buffer[i] значение output
2647 Возвращает true
```

<a id="sym-1607745"></a>

## detexDecompressBlockBPTC_FLOAT

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2655 · function

```
bool detexDecompressBlockBPTC_FLOAT(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

Возвращает результат DecompressBlockBPTCFloatShared с аргументами bitstring, mode_mask, flags, false, pixel_buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2655–2658

```
2657 Возвращает DecompressBlockBPTCFloatShared(bitstring, mode_mask, flags, false, pixel_buffer)
```

<a id="sym-1607746"></a>

## detexDecompressBlockBPTC_SIGNED_FLOAT

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2665 · function

```
bool detexDecompressBlockBPTC_SIGNED_FLOAT(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

Возвращает результат DecompressBlockBPTCFloatShared с аргументами bitstring, mode_mask, flags, true, pixel_buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2665–2668

```
2667 Возвращает DecompressBlockBPTCFloatShared(bitstring, mode_mask, flags, true, pixel_buffer)
```

<a id="sym-1607747"></a>

## clamp2047

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2671 · function

```
DETEX_INLINE_ONLY int clamp2047(int x)
```

AST · строки 2671–2678

```
2673 Если (x < 0)
2674   Возвращает 0
2675 Если (x > 2047)
2676   Возвращает 2047
2677 Возвращает x
```

<a id="sym-1607748"></a>

## clamp1023_signed

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2680 · function

```
DETEX_INLINE_ONLY int clamp1023_signed(int x)
```

AST · строки 2680–2687

```
2682 Если (x < -1023)
2683   Возвращает -1023
2684 Если (x > 1023)
2685   Возвращает 1023
2686 Возвращает x
```

<a id="sym-1607749"></a>

## detexClamp0To255

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2690 · function

```
DETEX_INLINE_ONLY uint8_t detexClamp0To255(int x)
```

AST · строки 2690–2693

```
2692 Возвращает detex_clamp0to255_table[x + 255]
```

<a id="sym-1607750"></a>

## complement3bitshifted

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2697 · function

```
DETEX_INLINE_ONLY int complement3bitshifted(int x)
```

Возвращает результат индексирования complement3bitshifted_table значением x. Проверка допустимости индекса внутри оператора [] зависит от типа complement3bitshifted_table.

AST · строки 2697–2700

```
2699 Возвращает complement3bitshifted_table[x]
```

<a id="sym-1607751"></a>

## complement3bitshifted_slow

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2702 · function

```
DETEX_INLINE_ONLY int complement3bitshifted_slow(int x)
```

AST · строки 2702–2707

```
2704 Если (x & 4)
2705   Возвращает ((x & 3) - 4) << 3
2706 Возвращает x << 3
```

<a id="sym-1607752"></a>

## complement3bit

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2709 · function

```
DETEX_INLINE_ONLY int complement3bit(int x)
```

AST · строки 2709–2714

```
2711 Если (x & 4)
2712   Возвращает ((x & 3) - 4)
2713 Возвращает x
```

<a id="sym-1607753"></a>

## ProcessPixelETC1

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2718 · function

```
DETEX_INLINE_ONLY void ProcessPixelETC1(uint8_t i,uint32_t pixel_index_word,uint32_t table_codeword,int * DETEX_RESTRICT base_color_subblock,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 2718–2728

```
2720 Объявляет — int pixel_index = ((pixel_index_word & (1 << i)) >> i) | ((pixel_index_word & (0x10000 << i)) >> (16 + i - 1));
2721 Объявляет — int r, g, b;
2722 Объявляет — int modifier = modifier_table[table_codeword][pixel_index];
2723 Записывает в r значение detexClamp0To255(base_color_subblock[0] + modifier)
2724 Записывает в g значение detexClamp0To255(base_color_subblock[1] + modifier)
2725 Записывает в b значение detexClamp0To255(base_color_subblock[2] + modifier)
2726 Объявляет — uint32_t *buffer = (uint32_t *)pixel_buffer;
2727 Записывает в buffer[(i & 3) * 4 + ((i & 12) >> 2)] значение detexPack32RGB8Alpha0xFF(r, g, b)
```

<a id="sym-1607754"></a>

## detexDecompressBlockETC1

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2732 · function

```
bool detexDecompressBlockETC1(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 2732–2829

```
2734 Объявляет — int differential_mode = bitstring[3] & 2;
2735 Если (differential_mode)
2737   Если ((mode_mask & DETEX_MODE_MASK_ETC_DIFFERENTIAL) == 0)
2738     Возвращает false
2740 Иначе
2742   Если ((mode_mask & DETEX_MODE_MASK_ETC_INDIVIDUAL) == 0)
2743     Возвращает false
2745 Объявляет — int flipbit = bitstring[3] & 1;
2746 Объявляет — int base_color_subblock1[3];
2747 Объявляет — int base_color_subblock2[3];
2748 Если (differential_mode)
2750   Записывает в base_color_subblock1[0] значение (bitstring[0] & 0xF8)
2751   Обновляет base_color_subblock1[0] операцией |= с ((base_color_subblock1[0] & 224) >> 5)
2752   Записывает в base_color_subblock1[1] значение (bitstring[1] & 0xF8)
2753   Обновляет base_color_subblock1[1] операцией |= с (base_color_subblock1[1] & 224) >> 5
2754   Записывает в base_color_subblock1[2] значение (bitstring[2] & 0xF8)
2755   Обновляет base_color_subblock1[2] операцией |= с (base_color_subblock1[2] & 224) >> 5
2756   Записывает в base_color_subblock2[0] значение (bitstring[0] & 0xF8)
2757   Обновляет base_color_subblock2[0] операцией += с complement3bitshifted(bitstring[0] & 7)
2758   Если (base_color_subblock2[0] & 0xFF07)
2759     Возвращает false
2760   Обновляет base_color_subblock2[0] операцией |= с (base_color_subblock2[0] & 224) >> 5
2761   Записывает в base_color_subblock2[1] значение (bitstring[1] & 0xF8)
2762   Обновляет base_color_subblock2[1] операцией += с complement3bitshifted(bitstring[1] & 7)
2763   Если (base_color_subblock2[1] & 0xFF07)
2764     Возвращает false
2765   Обновляет base_color_subblock2[1] операцией |= с (base_color_subblock2[1] & 224) >> 5
2766   Записывает в base_color_subblock2[2] значение (bitstring[2] & 0xF8)
2767   Обновляет base_color_subblock2[2] операцией += с complement3bitshifted(bitstring[2] & 7)
2768   Если (base_color_subblock2[2] & 0xFF07)
2769     Возвращает false
2770   Обновляет base_color_subblock2[2] операцией |= с (base_color_subblock2[2] & 224) >> 5
2772 Иначе
2774   Записывает в base_color_subblock1[0] значение (bitstring[0] & 0xF0)
2775   Обновляет base_color_subblock1[0] операцией |= с base_color_subblock1[0] >> 4
2776   Записывает в base_color_subblock1[1] значение (bitstring[1] & 0xF0)
2777   Обновляет base_color_subblock1[1] операцией |= с base_color_subblock1[1] >> 4
2778   Записывает в base_color_subblock1[2] значение (bitstring[2] & 0xF0)
2779   Обновляет base_color_subblock1[2] операцией |= с base_color_subblock1[2] >> 4
2780   Записывает в base_color_subblock2[0] значение (bitstring[0] & 0x0F)
2781   Обновляет base_color_subblock2[0] операцией |= с base_color_subblock2[0] << 4
2782   Записывает в base_color_subblock2[1] значение (bitstring[1] & 0x0F)
2783   Обновляет base_color_subblock2[1] операцией |= с base_color_subblock2[1] << 4
2784   Записывает в base_color_subblock2[2] значение (bitstring[2] & 0x0F)
2785   Обновляет base_color_subblock2[2] операцией |= с base_color_subblock2[2] << 4
2787 Объявляет — uint32_t table_codeword1 = (bitstring[3] & 224) >> 5;
2788 Объявляет — uint32_t table_codeword2 = (bitstring[3] & 28) >> 2;
2789 Объявляет — uint32_t pixel_index_word = ((uint32_t)bitstring[4] << 24) | ((uint32_t)bitstring[5] << 16) | ((uint32_t)bitstring[6] << 8) | bitstring[7];
2790 Если (flipbit == 0)
2792   Вызывает ProcessPixelETC1(0, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2793   Вызывает ProcessPixelETC1(1, pixel_index_word, table_codeword1,base_color_subblock1, pixel_buffer)
2794   Вызывает ProcessPixelETC1(2, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2795   Вызывает ProcessPixelETC1(3, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2796   Вызывает ProcessPixelETC1(4, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2797   Вызывает ProcessPixelETC1(5, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2798   Вызывает ProcessPixelETC1(6, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2799   Вызывает ProcessPixelETC1(7, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2800   Вызывает ProcessPixelETC1(8, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2801   Вызывает ProcessPixelETC1(9, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2802   Вызывает ProcessPixelETC1(10, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2803   Вызывает ProcessPixelETC1(11, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2804   Вызывает ProcessPixelETC1(12, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2805   Вызывает ProcessPixelETC1(13, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2806   Вызывает ProcessPixelETC1(14, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2807   Вызывает ProcessPixelETC1(15, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2809 Иначе
2811   Вызывает ProcessPixelETC1(0, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2812   Вызывает ProcessPixelETC1(1, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2813   Вызывает ProcessPixelETC1(2, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2814   Вызывает ProcessPixelETC1(3, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2815   Вызывает ProcessPixelETC1(4, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2816   Вызывает ProcessPixelETC1(5, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2817   Вызывает ProcessPixelETC1(6, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2818   Вызывает ProcessPixelETC1(7, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2819   Вызывает ProcessPixelETC1(8, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2820   Вызывает ProcessPixelETC1(9, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2821   Вызывает ProcessPixelETC1(10, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2822   Вызывает ProcessPixelETC1(11, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2823   Вызывает ProcessPixelETC1(12, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2824   Вызывает ProcessPixelETC1(13, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
2825   Вызывает ProcessPixelETC1(14, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2826   Вызывает ProcessPixelETC1(15, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
2828 Возвращает true
```

<a id="sym-1607755"></a>

## ProcessBlockETC2TOrHMode

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2833 · function

```
void ProcessBlockETC2TOrHMode(const uint8_t * DETEX_RESTRICT bitstring,int mode,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 2833–2917

```
2835 Объявляет — int base_color1_R, base_color1_G, base_color1_B;
2836 Объявляет — int base_color2_R, base_color2_G, base_color2_B;
2837 Объявляет — int paint_color_R[4], paint_color_G[4], paint_color_B[4];
2838 Объявляет — int distance;
2839 Если (mode == DETEX_MODE_MASK_ETC_T)
2842   Записывает в base_color1_R значение ((bitstring[0] & 0x18) >> 1) | (bitstring[0] & 0x3)
2843   Обновляет base_color1_R операцией |= с base_color1_R << 4
2844   Записывает в base_color1_G значение bitstring[1] & 0xF0
2845   Обновляет base_color1_G операцией |= с base_color1_G >> 4
2846   Записывает в base_color1_B значение bitstring[1] & 0x0F
2847   Обновляет base_color1_B операцией |= с base_color1_B << 4
2848   Записывает в base_color2_R значение bitstring[2] & 0xF0
2849   Обновляет base_color2_R операцией |= с base_color2_R >> 4
2850   Записывает в base_color2_G значение bitstring[2] & 0x0F
2851   Обновляет base_color2_G операцией |= с base_color2_G << 4
2852   Записывает в base_color2_B значение bitstring[3] & 0xF0
2853   Обновляет base_color2_B операцией |= с base_color2_B >> 4
2855   Записывает в distance значение etc2_distance_table[((bitstring[3] & 0x0C) >> 1) | (bitstring[3] & 0x1)]
2856   Записывает в paint_color_R[0] значение base_color1_R
2857   Записывает в paint_color_G[0] значение base_color1_G
2858   Записывает в paint_color_B[0] значение base_color1_B
2859   Записывает в paint_color_R[2] значение base_color2_R
2860   Записывает в paint_color_G[2] значение base_color2_G
2861   Записывает в paint_color_B[2] значение base_color2_B
2862   Записывает в paint_color_R[1] значение detexClamp0To255(base_color2_R + distance)
2863   Записывает в paint_color_G[1] значение detexClamp0To255(base_color2_G + distance)
2864   Записывает в paint_color_B[1] значение detexClamp0To255(base_color2_B + distance)
2865   Записывает в paint_color_R[3] значение detexClamp0To255(base_color2_R - distance)
2866   Записывает в paint_color_G[3] значение detexClamp0To255(base_color2_G - distance)
2867   Записывает в paint_color_B[3] значение detexClamp0To255(base_color2_B - distance)
2869 Иначе
2872   Записывает в base_color1_R значение (bitstring[0] & 0x78) >> 3
2873   Обновляет base_color1_R операцией |= с base_color1_R << 4
2874   Записывает в base_color1_G значение ((bitstring[0] & 0x07) << 1) | ((bitstring[1] & 0x10) >> 4)
2875   Обновляет base_color1_G операцией |= с base_color1_G << 4
2876   Записывает в base_color1_B значение (bitstring[1] & 0x08) | ((bitstring[1] & 0x03) << 1) | ((bitstring[2] & 0x80) >> 7)
2877   Обновляет base_color1_B операцией |= с base_color1_B << 4
2878   Записывает в base_color2_R значение (bitstring[2] & 0x78) >> 3
2879   Обновляет base_color2_R операцией |= с base_color2_R << 4
2880   Записывает в base_color2_G значение ((bitstring[2] & 0x07) << 1) | ((bitstring[3] & 0x80) >> 7)
2881   Обновляет base_color2_G операцией |= с base_color2_G << 4
2882   Записывает в base_color2_B значение (bitstring[3] & 0x78) >> 3
2883   Обновляет base_color2_B операцией |= с base_color2_B << 4
2886   Объявляет — int base_color1_value = (base_color1_R << 16) + (base_color1_G << 8) + base_color1_B;
2887   Объявляет — int base_color2_value = (base_color2_R << 16) + (base_color2_G << 8) + base_color2_B;
2888   Объявляет — int bit;
2889   Если (base_color1_value >= base_color2_value)
2890     Записывает в bit значение 1
2891   Иначе
2892     Записывает в bit значение 0
2893   Записывает в distance значение etc2_distance_table[(bitstring[3] & 0x04) | ((bitstring[3] & 0x01) << 1) | bit]
2894   Записывает в paint_color_R[0] значение detexClamp0To255(base_color1_R + distance)
2895   Записывает в paint_color_G[0] значение detexClamp0To255(base_color1_G + distance)
2896   Записывает в paint_color_B[0] значение detexClamp0To255(base_color1_B + distance)
2897   Записывает в paint_color_R[1] значение detexClamp0To255(base_color1_R - distance)
2898   Записывает в paint_color_G[1] значение detexClamp0To255(base_color1_G - distance)
2899   Записывает в paint_color_B[1] значение detexClamp0To255(base_color1_B - distance)
2900   Записывает в paint_color_R[2] значение detexClamp0To255(base_color2_R + distance)
2901   Записывает в paint_color_G[2] значение detexClamp0To255(base_color2_G + distance)
2902   Записывает в paint_color_B[2] значение detexClamp0To255(base_color2_B + distance)
2903   Записывает в paint_color_R[3] значение detexClamp0To255(base_color2_R - distance)
2904   Записывает в paint_color_G[3] значение detexClamp0To255(base_color2_G - distance)
2905   Записывает в paint_color_B[3] значение detexClamp0To255(base_color2_B - distance)
2907 Объявляет — uint32_t pixel_index_word = ((uint32_t)bitstring[4] << 24) | ((uint32_t)bitstring[5] << 16) | ((uint32_t)bitstring[6] << 8) | bitstring[7];
2908 Объявляет — uint32_t *buffer = (uint32_t *)pixel_buffer;
2909 Цикл — for (int i = 0; i < 16; i++)
2911   Объявляет — int pixel_index = ((pixel_index_word & (1 << i)) >> i) | ((pixel_index_word & (0x10000 << i)) >> (16 + i - 1));
2912   Объявляет — int r = paint_color_R[pixel_index];
2913   Объявляет — int g = paint_color_G[pixel_index];
2914   Объявляет — int b = paint_color_B[pixel_index];
2915   Записывает в buffer[(i & 3) * 4 + ((i & 12) >> 2)] значение detexPack32RGB8Alpha0xFF(r, g, b)
```

<a id="sym-1607756"></a>

## ProcessBlockETC2PlanarMode

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2919 · function

```
void ProcessBlockETC2PlanarMode(const uint8_t * DETEX_RESTRICT bitstring,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 2919–2951

```
2922 Объявляет — int RO = (bitstring[0] & 0x7E) >> 1;
2923 Объявляет — int GO = ((bitstring[0] & 0x1) << 6) | ((bitstring[1] & 0x7E) >> 1);
2924 Объявляет — int BO = ((bitstring[1] & 0x1) << 5) | (bitstring[2] & 0x18) | ((bitstring[2] & 0x03) << 1) | ((bitstring[3] & 0x80) >> 7);
2925 Объявляет — int RH = ((bitstring[3] & 0x7C) >> 1) | (bitstring[3] & 0x1);
2926 Объявляет — int GH = (bitstring[4] & 0xFE) >> 1;
2927 Объявляет — int BH = ((bitstring[4] & 0x1) << 5) | ((bitstring[5] & 0xF8) >> 3);
2928 Объявляет — int RV = ((bitstring[5] & 0x7) << 3) | ((bitstring[6] & 0xE0) >> 5);
2929 Объявляет — int GV = ((bitstring[6] & 0x1F) << 2) | ((bitstring[7] & 0xC0) >> 6);
2930 Объявляет — int BV = bitstring[7] & 0x3F;
2931 Записывает в RO значение (RO << 2) | ((RO & 0x30) >> 4)
2932 Записывает в GO значение (GO << 1) | ((GO & 0x40) >> 6)
2933 Записывает в BO значение (BO << 2) | ((BO & 0x30) >> 4)
2934 Записывает в RH значение (RH << 2) | ((RH & 0x30) >> 4)
2935 Записывает в GH значение (GH << 1) | ((GH & 0x40) >> 6)
2936 Записывает в BH значение (BH << 2) | ((BH & 0x30) >> 4)
2937 Записывает в RV значение (RV << 2) | ((RV & 0x30) >> 4)
2938 Записывает в GV значение (GV << 1) | ((GV & 0x40) >> 6)
2939 Записывает в BV значение (BV << 2) | ((BV & 0x30) >> 4)
2940 Объявляет — uint32_t *buffer = (uint32_t *)pixel_buffer;
2941 Цикл — for (int y = 0; y < 4; y++)
2943   Цикл — for (int x = 0; x < 4; x++)
2945     Объявляет — int r = detexClamp0To255((x * (RH - RO) + y * (RV - RO) + 4 * RO + 2) >> 2);
2946     Объявляет — int g = detexClamp0To255((x * (GH - GO) + y * (GV - GO) + 4 * GO + 2) >> 2);
2947     Объявляет — int b = detexClamp0To255((x * (BH - BO) + y * (BV - BO) + 4 * BO + 2) >> 2);
2948     Записывает в buffer[y * 4 + x] значение detexPack32RGB8Alpha0xFF(r, g, b)
```

<a id="sym-1607757"></a>

## detexDecompressBlockETC2

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 2954 · function

```
bool detexDecompressBlockETC2(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 2954–3000

```
2957 Если ((bitstring[3] & 2) == 0)
2960   Возвращает detexDecompressBlockETC1(bitstring, mode_mask, flags, pixel_buffer)
2962 Если ((mode_mask & (~DETEX_MODE_MASK_ETC_INDIVIDUAL)) == 0)
2963   Возвращает false
2964 Объявляет — int R = (bitstring[0] & 0xF8);
2965 Обновляет R операцией += с complement3bitshifted(bitstring[0] & 7)
2966 Объявляет — int G = (bitstring[1] & 0xF8);
2967 Обновляет G операцией += с complement3bitshifted(bitstring[1] & 7)
2968 Объявляет — int B = (bitstring[2] & 0xF8);
2969 Обновляет B операцией += с complement3bitshifted(bitstring[2] & 7)
2970 Если (R & 0xFF07)
2973   Если ((mode_mask & DETEX_MODE_MASK_ETC_T) == 0)
2974     Возвращает false
2975   Вызывает ProcessBlockETC2TOrHMode(bitstring, DETEX_MODE_MASK_ETC_T, pixel_buffer)
2976   Возвращает true
2978 Иначе
2978   Если (G & 0xFF07)
2981     Если ((mode_mask & DETEX_MODE_MASK_ETC_H) == 0)
2982       Возвращает false
2983     Вызывает ProcessBlockETC2TOrHMode(bitstring, DETEX_MODE_MASK_ETC_H, pixel_buffer)
2985     Возвращает true
2987   Иначе
2987     Если (B & 0xFF07)
2990       Если ((mode_mask & DETEX_MODE_MASK_ETC_PLANAR) == 0)
2991         Возвращает false
2992       Вызывает ProcessBlockETC2PlanarMode(bitstring, pixel_buffer)
2993       Возвращает true
2995     Иначе
2998       Возвращает detexDecompressBlockETC1(bitstring, mode_mask, flags, pixel_buffer)
```

<a id="sym-1607758"></a>

## ProcessPixelETC2Punchthrough

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3015 · function

```
DETEX_INLINE_ONLY void ProcessPixelETC2Punchthrough(uint8_t i,uint32_t pixel_index_word,uint32_t table_codeword,int * DETEX_RESTRICT base_color_subblock,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 3015–3026

```
3017 Объявляет — int pixel_index = ((pixel_index_word & (1 << i)) >> i) | ((pixel_index_word & (0x10000 << i)) >> (16 + i - 1));
3018 Объявляет — int r, g, b;
3019 Объявляет — int modifier = punchthrough_modifier_table[table_codeword][pixel_index];
3020 Записывает в r значение detexClamp0To255(base_color_subblock[0] + modifier)
3021 Записывает в g значение detexClamp0To255(base_color_subblock[1] + modifier)
3022 Записывает в b значение detexClamp0To255(base_color_subblock[2] + modifier)
3023 Объявляет — uint32_t mask = punchthrough_mask_table[pixel_index];
3024 Объявляет — uint32_t *buffer = (uint32_t *)pixel_buffer;
3025 Записывает в buffer[(i & 3) * 4 + ((i & 12) >> 2)] значение detexPack32RGB8Alpha0xFF(r, g, b) & mask
```

<a id="sym-1607759"></a>

## ProcessBlockETC2PunchthroughDifferentialMode

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3029 · function

```
void ProcessBlockETC2PunchthroughDifferentialMode(const uint8_t * DETEX_RESTRICT bitstring,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 3029–3090

```
3031 Объявляет — int flipbit = bitstring[3] & 1;
3032 Объявляет — int base_color_subblock1[3];
3033 Объявляет — int base_color_subblock2[3];
3034 Записывает в base_color_subblock1[0] значение (bitstring[0] & 0xF8)
3035 Обновляет base_color_subblock1[0] операцией |= с ((base_color_subblock1[0] & 224) >> 5)
3036 Записывает в base_color_subblock1[1] значение (bitstring[1] & 0xF8)
3037 Обновляет base_color_subblock1[1] операцией |= с (base_color_subblock1[1] & 224) >> 5
3038 Записывает в base_color_subblock1[2] значение (bitstring[2] & 0xF8)
3039 Обновляет base_color_subblock1[2] операцией |= с (base_color_subblock1[2] & 224) >> 5
3040 Записывает в base_color_subblock2[0] значение (bitstring[0] & 0xF8)
3041 Обновляет base_color_subblock2[0] операцией += с complement3bitshifted(bitstring[0] & 7)
3042 Обновляет base_color_subblock2[0] операцией |= с (base_color_subblock2[0] & 224) >> 5
3043 Записывает в base_color_subblock2[1] значение (bitstring[1] & 0xF8)
3044 Обновляет base_color_subblock2[1] операцией += с complement3bitshifted(bitstring[1] & 7)
3045 Обновляет base_color_subblock2[1] операцией |= с (base_color_subblock2[1] & 224) >> 5
3046 Записывает в base_color_subblock2[2] значение (bitstring[2] & 0xF8)
3047 Обновляет base_color_subblock2[2] операцией += с complement3bitshifted(bitstring[2] & 7)
3048 Обновляет base_color_subblock2[2] операцией |= с (base_color_subblock2[2] & 224) >> 5
3049 Объявляет — uint32_t table_codeword1 = (bitstring[3] & 224) >> 5;
3050 Объявляет — uint32_t table_codeword2 = (bitstring[3] & 28) >> 2;
3051 Объявляет — uint32_t pixel_index_word = ((uint32_t)bitstring[4] << 24) | ((uint32_t)bitstring[5] << 16) | ((uint32_t)bitstring[6] << 8) | bitstring[7];
3052 Если (flipbit == 0)
3054   Вызывает ProcessPixelETC2Punchthrough(0, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3055   Вызывает ProcessPixelETC2Punchthrough(1, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3056   Вызывает ProcessPixelETC2Punchthrough(2, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3057   Вызывает ProcessPixelETC2Punchthrough(3, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3058   Вызывает ProcessPixelETC2Punchthrough(4, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3059   Вызывает ProcessPixelETC2Punchthrough(5, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3060   Вызывает ProcessPixelETC2Punchthrough(6, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3061   Вызывает ProcessPixelETC2Punchthrough(7, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3062   Вызывает ProcessPixelETC2Punchthrough(8, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3063   Вызывает ProcessPixelETC2Punchthrough(9, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3064   Вызывает ProcessPixelETC2Punchthrough(10, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3065   Вызывает ProcessPixelETC2Punchthrough(11, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3066   Вызывает ProcessPixelETC2Punchthrough(12, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3067   Вызывает ProcessPixelETC2Punchthrough(13, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3068   Вызывает ProcessPixelETC2Punchthrough(14, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3069   Вызывает ProcessPixelETC2Punchthrough(15, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3071 Иначе
3073   Вызывает ProcessPixelETC2Punchthrough(0, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3074   Вызывает ProcessPixelETC2Punchthrough(1, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3075   Вызывает ProcessPixelETC2Punchthrough(2, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3076   Вызывает ProcessPixelETC2Punchthrough(3, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3077   Вызывает ProcessPixelETC2Punchthrough(4, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3078   Вызывает ProcessPixelETC2Punchthrough(5, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3079   Вызывает ProcessPixelETC2Punchthrough(6, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3080   Вызывает ProcessPixelETC2Punchthrough(7, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3081   Вызывает ProcessPixelETC2Punchthrough(8, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3082   Вызывает ProcessPixelETC2Punchthrough(9, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3083   Вызывает ProcessPixelETC2Punchthrough(10, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3084   Вызывает ProcessPixelETC2Punchthrough(11, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3085   Вызывает ProcessPixelETC2Punchthrough(12, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3086   Вызывает ProcessPixelETC2Punchthrough(13, pixel_index_word, table_codeword1, base_color_subblock1, pixel_buffer)
3087   Вызывает ProcessPixelETC2Punchthrough(14, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
3088   Вызывает ProcessPixelETC2Punchthrough(15, pixel_index_word, table_codeword2, base_color_subblock2, pixel_buffer)
```

<a id="sym-1607760"></a>

## ProcessBlockETC2PunchthroughTOrHMode

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3092 · function

```
void ProcessBlockETC2PunchthroughTOrHMode(const uint8_t * DETEX_RESTRICT bitstring,int mode,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 3092–3177

```
3094 Объявляет — int base_color1_R, base_color1_G, base_color1_B;
3095 Объявляет — int base_color2_R, base_color2_G, base_color2_B;
3096 Объявляет — int paint_color_R[4], paint_color_G[4], paint_color_B[4];
3097 Объявляет — int distance;
3098 Если (mode == DETEX_MODE_MASK_ETC_T)
3101   Записывает в base_color1_R значение ((bitstring[0] & 0x18) >> 1) | (bitstring[0] & 0x3)
3102   Обновляет base_color1_R операцией |= с base_color1_R << 4
3103   Записывает в base_color1_G значение bitstring[1] & 0xF0
3104   Обновляет base_color1_G операцией |= с base_color1_G >> 4
3105   Записывает в base_color1_B значение bitstring[1] & 0x0F
3106   Обновляет base_color1_B операцией |= с base_color1_B << 4
3107   Записывает в base_color2_R значение bitstring[2] & 0xF0
3108   Обновляет base_color2_R операцией |= с base_color2_R >> 4
3109   Записывает в base_color2_G значение bitstring[2] & 0x0F
3110   Обновляет base_color2_G операцией |= с base_color2_G << 4
3111   Записывает в base_color2_B значение bitstring[3] & 0xF0
3112   Обновляет base_color2_B операцией |= с base_color2_B >> 4
3114   Записывает в distance значение etc2_distance_table[((bitstring[3] & 0x0C) >> 1) | (bitstring[3] & 0x1)]
3115   Записывает в paint_color_R[0] значение base_color1_R
3116   Записывает в paint_color_G[0] значение base_color1_G
3117   Записывает в paint_color_B[0] значение base_color1_B
3118   Записывает в paint_color_R[2] значение base_color2_R
3119   Записывает в paint_color_G[2] значение base_color2_G
3120   Записывает в paint_color_B[2] значение base_color2_B
3121   Записывает в paint_color_R[1] значение detexClamp0To255(base_color2_R + distance)
3122   Записывает в paint_color_G[1] значение detexClamp0To255(base_color2_G + distance)
3123   Записывает в paint_color_B[1] значение detexClamp0To255(base_color2_B + distance)
3124   Записывает в paint_color_R[3] значение detexClamp0To255(base_color2_R - distance)
3125   Записывает в paint_color_G[3] значение detexClamp0To255(base_color2_G - distance)
3126   Записывает в paint_color_B[3] значение detexClamp0To255(base_color2_B - distance)
3128 Иначе
3131   Записывает в base_color1_R значение (bitstring[0] & 0x78) >> 3
3132   Обновляет base_color1_R операцией |= с base_color1_R << 4
3133   Записывает в base_color1_G значение ((bitstring[0] & 0x07) << 1) | ((bitstring[1] & 0x10) >> 4)
3134   Обновляет base_color1_G операцией |= с base_color1_G << 4
3135   Записывает в base_color1_B значение (bitstring[1] & 0x08) | ((bitstring[1] & 0x03) << 1) | ((bitstring[2] & 0x80) >> 7)
3136   Обновляет base_color1_B операцией |= с base_color1_B << 4
3137   Записывает в base_color2_R значение (bitstring[2] & 0x78) >> 3
3138   Обновляет base_color2_R операцией |= с base_color2_R << 4
3139   Записывает в base_color2_G значение ((bitstring[2] & 0x07) << 1) | ((bitstring[3] & 0x80) >> 7)
3140   Обновляет base_color2_G операцией |= с base_color2_G << 4
3141   Записывает в base_color2_B значение (bitstring[3] & 0x78) >> 3
3142   Обновляет base_color2_B операцией |= с base_color2_B << 4
3145   Объявляет — int base_color1_value = (base_color1_R << 16) + (base_color1_G << 8) + base_color1_B;
3146   Объявляет — int base_color2_value = (base_color2_R << 16) + (base_color2_G << 8) + base_color2_B;
3147   Объявляет — int bit;
3148   Если (base_color1_value >= base_color2_value)
3149     Записывает в bit значение 1
3150   Иначе
3151     Записывает в bit значение 0
3152   Записывает в distance значение etc2_distance_table[(bitstring[3] & 0x04) | ((bitstring[3] & 0x01) << 1) | bit]
3153   Записывает в paint_color_R[0] значение detexClamp0To255(base_color1_R + distance)
3154   Записывает в paint_color_G[0] значение detexClamp0To255(base_color1_G + distance)
3155   Записывает в paint_color_B[0] значение detexClamp0To255(base_color1_B + distance)
3156   Записывает в paint_color_R[1] значение detexClamp0To255(base_color1_R - distance)
3157   Записывает в paint_color_G[1] значение detexClamp0To255(base_color1_G - distance)
3158   Записывает в paint_color_B[1] значение detexClamp0To255(base_color1_B - distance)
3159   Записывает в paint_color_R[2] значение detexClamp0To255(base_color2_R + distance)
3160   Записывает в paint_color_G[2] значение detexClamp0To255(base_color2_G + distance)
3161   Записывает в paint_color_B[2] значение detexClamp0To255(base_color2_B + distance)
3162   Записывает в paint_color_R[3] значение detexClamp0To255(base_color2_R - distance)
3163   Записывает в paint_color_G[3] значение detexClamp0To255(base_color2_G - distance)
3164   Записывает в paint_color_B[3] значение detexClamp0To255(base_color2_B - distance)
3166 Объявляет — uint32_t pixel_index_word = ((uint32_t)bitstring[4] << 24) | ((uint32_t)bitstring[5] << 16) | ((uint32_t)bitstring[6] << 8) | bitstring[7];
3167 Объявляет — uint32_t *buffer = (uint32_t *)pixel_buffer;
3168 Цикл — for (int i = 0; i < 16; i++)
3170   Объявляет — int pixel_index = ((pixel_index_word & (1 << i)) >> i) | ((pixel_index_word & (0x10000 << i)) >> (16 + i - 1));
3171   Объявляет — int r = paint_color_R[pixel_index];
3172   Объявляет — int g = paint_color_G[pixel_index];
3173   Объявляет — int b = paint_color_B[pixel_index];
3174   Объявляет — uint32_t mask = punchthrough_mask_table[pixel_index];
3175   Записывает в buffer[(i & 3) * 4 + ((i & 12) >> 2)] значение (detexPack32RGB8Alpha0xFF(r, g, b)) & mask
```

<a id="sym-1607761"></a>

## detexDecompressBlockETC2_PUNCHTHROUGH

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3180 · function

```
bool detexDecompressBlockETC2_PUNCHTHROUGH(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 3180–3243

```
3182 Объявляет — int R = (bitstring[0] & 0xF8);
3183 Обновляет R операцией += с complement3bitshifted(bitstring[0] & 7)
3184 Объявляет — int G = (bitstring[1] & 0xF8);
3185 Обновляет G операцией += с complement3bitshifted(bitstring[1] & 7)
3186 Объявляет — int B = (bitstring[2] & 0xF8);
3187 Обновляет B операцией += с complement3bitshifted(bitstring[2] & 7)
3188 Объявляет — int opaque = bitstring[3] & 2;
3189 Если (opaque && (flags & DETEX_DECOMPRESS_FLAG_NON_OPAQUE_ONLY))
3190   Возвращает false
3191 Если (!opaque && (flags & DETEX_DECOMPRESS_FLAG_OPAQUE_ONLY))
3192   Возвращает false
3193 Если (R & 0xFF07)
3196   Если ((mode_mask & DETEX_MODE_MASK_ETC_T) == 0)
3197     Возвращает false
3198   Если (opaque)
3200     Вызывает ProcessBlockETC2TOrHMode(bitstring, DETEX_MODE_MASK_ETC_T, pixel_buffer)
3201     Возвращает true
3204   Вызывает ProcessBlockETC2PunchthroughTOrHMode(bitstring, DETEX_MODE_MASK_ETC_T, pixel_buffer)
3205   Возвращает true
3207 Иначе
3207   Если (G & 0xFF07)
3210     Если ((mode_mask & DETEX_MODE_MASK_ETC_H) == 0)
3211       Возвращает false
3212     Если (opaque)
3214       Вызывает ProcessBlockETC2TOrHMode(bitstring, DETEX_MODE_MASK_ETC_H, pixel_buffer)
3215       Возвращает true
3218     Вызывает ProcessBlockETC2PunchthroughTOrHMode(bitstring, DETEX_MODE_MASK_ETC_H, pixel_buffer)
3219     Возвращает true
3221   Иначе
3221     Если (B & 0xFF07)
3224       Если ((mode_mask & DETEX_MODE_MASK_ETC_PLANAR) == 0)
3225         Возвращает false
3227       Если (flags & DETEX_DECOMPRESS_FLAG_NON_OPAQUE_ONLY)
3228         Возвращает false
3229       Вызывает ProcessBlockETC2PlanarMode(bitstring, pixel_buffer)
3230       Возвращает true
3232     Иначе
3235       Если (opaque)
3236         Возвращает detexDecompressBlockETC1(bitstring, mode_mask, flags, pixel_buffer)
3238       Если ((mode_mask & DETEX_MODE_MASK_ETC_DIFFERENTIAL) == 0)
3239         Возвращает false
3240       Вызывает ProcessBlockETC2PunchthroughDifferentialMode(bitstring, pixel_buffer)
3241       Возвращает true
```

<a id="sym-1607762"></a>

## modifier_times_multiplier

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3264 · function

```
DETEX_INLINE_ONLY int modifier_times_multiplier(int modifier,int multiplier)
```

AST · строки 3264–3267

```
3266 Возвращает modifier * multiplier
```

<a id="sym-1607763"></a>

## ProcessPixelEAC

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3269 · function

```
DETEX_INLINE_ONLY void ProcessPixelEAC(uint8_t i,uint64_t pixels,const int8_t * DETEX_RESTRICT _modifier_table,int base_codeword,int multiplier,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 3269–3273

```
3271 Объявляет — int modifier = _modifier_table[(pixels >> (45 - i * 3)) & 7];
3272 Записывает в pixel_buffer[((i & 3) * 4 + ((i & 12) >> 2)) * 4 + DETEX_PIXEL32_ALPHA_BYTE_OFFSET] значение detexClamp0To255(base_codeword + modifier_times_multiplier(modifier, multiplier))
```

<a id="sym-1607764"></a>

## detexDecompressBlockETC2_EAC

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3276 · function

```
bool detexDecompressBlockETC2_EAC(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 3276–3306

```
3278 Объявляет — bool r = detexDecompressBlockETC2(&bitstring[8], mode_mask, flags, pixel_buffer);
3279 Если (!r)
3280   Возвращает false
3282 Объявляет — int base_codeword = bitstring[0];
3283 Объявляет — const int8_t *_modifier_table = eac_modifier_table[(bitstring[1] & 0x0F)];
3284 Объявляет — int multiplier = (bitstring[1] & 0xF0) >> 4;
3285 Если (multiplier == 0 && (flags & DETEX_DECOMPRESS_FLAG_ENCODE))
3287   Возвращает false
3288 Объявляет — uint64_t pixels = ((uint64_t)bitstring[2] << 40) | ((uint64_t)bitstring[3] << 32) | ((uint64_t)bitstring[4] << 24) | ((uint64_t)bitstring[5] << 16) | ((uint64_t)bitstring[6] << 8) | bitstring[7];
3289 Вызывает ProcessPixelEAC(0, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3290 Вызывает ProcessPixelEAC(1, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3291 Вызывает ProcessPixelEAC(2, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3292 Вызывает ProcessPixelEAC(3, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3293 Вызывает ProcessPixelEAC(4, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3294 Вызывает ProcessPixelEAC(5, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3295 Вызывает ProcessPixelEAC(6, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3296 Вызывает ProcessPixelEAC(7, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3297 Вызывает ProcessPixelEAC(8, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3298 Вызывает ProcessPixelEAC(9, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3299 Вызывает ProcessPixelEAC(10, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3300 Вызывает ProcessPixelEAC(11, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3301 Вызывает ProcessPixelEAC(12, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3302 Вызывает ProcessPixelEAC(13, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3303 Вызывает ProcessPixelEAC(14, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3304 Вызывает ProcessPixelEAC(15, pixels, _modifier_table, base_codeword, multiplier, pixel_buffer)
3305 Возвращает true
```

<a id="sym-1607765"></a>

## DecodeBlockEAC11Bit

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3315 · function

```
DETEX_INLINE_ONLY void DecodeBlockEAC11Bit(uint64_t qword,int shift,int offset,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 3315–3331

```
3317 Объявляет — int base_codeword_times_8_plus_4 = ((qword & 0xFF00000000000000) >> (56 - 3)) | 0x4;
3318 Объявляет — int modifier_index = (qword & 0x000F000000000000) >> 48;
3319 Объявляет — const int8_t *_modifier_table = eac_modifier_table[modifier_index];
3320 Объявляет — int multiplier_times_8 = (qword & 0x00F0000000000000) >> (52 - 3);
3321 Если (multiplier_times_8 == 0)
3322   Записывает в multiplier_times_8 значение 1
3323 Объявляет — uint16_t *buffer = (uint16_t *)pixel_buffer;
3324 Цикл — for (int i = 0; i < 16; i++)
3326   Объявляет — int pixel_index = (qword & (0x0000E00000000000 >> (i * 3))) >> (45 - i * 3);
3327   Объявляет — int modifier = _modifier_table[pixel_index];
3328   Объявляет — uint32_t value = clamp2047(base_codeword_times_8_plus_4 + modifier * multiplier_times_8);
3329   Записывает в buffer[(((i & 3) * 4 + ((i & 12) >> 2)) << shift) + offset] значение (value << 5) | (value >> 6)
```

<a id="sym-1607766"></a>

## detexDecompressBlockEAC_R11

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3334 · function

```
bool detexDecompressBlockEAC_R11(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 3334–3339

```
3336 Объявляет — uint64_t qword = ((uint64_t)bitstring[0] << 56) | ((uint64_t)bitstring[1] << 48) | ((uint64_t)bitstring[2] << 40) | ((uint64_t)bitstring[3] << 32) | ((uint64_t)bitstring[4] << 24) | ((uint64_t)bitstring[5] << 16) | ((uint64_t)bitstring[6] << 8) | bitstring[7];
3337 Вызывает DecodeBlockEAC11Bit(qword, 0, 0, pixel_buffer)
3338 Возвращает true
```

<a id="sym-1607767"></a>

## detexDecompressBlockEAC_RG11

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3342 · function

```
bool detexDecompressBlockEAC_RG11(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 3342–3349

```
3344 Объявляет — uint64_t red_qword = ((uint64_t)bitstring[0] << 56) | ((uint64_t)bitstring[1] << 48) | ((uint64_t)bitstring[2] << 40) | ((uint64_t)bitstring[3] << 32) | ((uint64_t)bitstring[4] << 24) | ((uint64_t)bitstring[5] << 16) | ((uint64_t)bitstring[6] << 8) | bitstring[7];
3345 Вызывает DecodeBlockEAC11Bit(red_qword, 1, 0, pixel_buffer)
3346 Объявляет — uint64_t green_qword = ((uint64_t)bitstring[8] << 56) | ((uint64_t)bitstring[9] << 48) | ((uint64_t)bitstring[10] << 40) | ((uint64_t)bitstring[11] << 32) | ((uint64_t)bitstring[12] << 24) | ((uint64_t)bitstring[13] << 16) | ((uint64_t)bitstring[14] << 8) | bitstring[15];
3347 Вызывает DecodeBlockEAC11Bit(green_qword, 1, 1, pixel_buffer)
3348 Возвращает true
```

<a id="sym-1607768"></a>

## ReplicateSigned11BitsTo16Bits

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3351 · function

```
DETEX_INLINE_ONLY uint32_t ReplicateSigned11BitsTo16Bits(int value)
```

AST · строки 3351–3358

```
3353 Если (value >= 0)
3354   Возвращает (value << 5) | (value >> 5)
3355 Записывает в value значение - value
3356 Записывает в value значение (value << 5) | (value >> 5)
3357 Возвращает - value
```

<a id="sym-1607769"></a>

## DecodeBlockEACSigned11Bit

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3367 · function

```
DETEX_INLINE_ONLY bool DecodeBlockEACSigned11Bit(uint64_t qword,int shift,int offset,uint8_t * pixel_buffer)
```

AST · строки 3367–3389

```
3369 Объявляет — int base_codeword = (int8_t)((qword & 0xFF00000000000000) >> 56);
3370 Если (base_codeword == - 128)
3372   Возвращает false
3373 Объявляет — int base_codeword_times_8 = base_codeword << 3;
3374 Объявляет — int modifier_index = (qword & 0x000F000000000000) >> 48;
3375 Объявляет — const int8_t *_modifier_table = eac_modifier_table[modifier_index];
3376 Объявляет — int multiplier_times_8 = (qword & 0x00F0000000000000) >> (52 - 3);
3377 Если (multiplier_times_8 == 0)
3378   Записывает в multiplier_times_8 значение 1
3379 Объявляет — uint16_t *buffer = (uint16_t *)pixel_buffer;
3380 Цикл — for (int i = 0; i < 16; i++)
3382   Объявляет — int pixel_index = (qword & (0x0000E00000000000 >> (i * 3))) >> (45 - i * 3);
3383   Объявляет — int modifier = _modifier_table[pixel_index];
3384   Объявляет — int value = clamp1023_signed(base_codeword_times_8 + modifier * multiplier_times_8);
3385   Объявляет — uint32_t bits = ReplicateSigned11BitsTo16Bits(value);
3386   Записывает в buffer[(((i & 3) * 4 + ((i & 12) >> 2)) << shift) + offset] значение bits
3388 Возвращает true
```

<a id="sym-1607770"></a>

## detexDecompressBlockEAC_SIGNED_R11

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3392 · function

```
bool detexDecompressBlockEAC_SIGNED_R11(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 3392–3396

```
3394 Объявляет — uint64_t qword = ((uint64_t)bitstring[0] << 56) | ((uint64_t)bitstring[1] << 48) | ((uint64_t)bitstring[2] << 40) | ((uint64_t)bitstring[3] << 32) | ((uint64_t)bitstring[4] << 24) | ((uint64_t)bitstring[5] << 16) | ((uint64_t)bitstring[6] << 8) | bitstring[7];
3395 Возвращает DecodeBlockEACSigned11Bit(qword, 0, 0, pixel_buffer)
```

<a id="sym-1607771"></a>

## detexDecompressBlockEAC_SIGNED_RG11

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3399 · function

```
bool detexDecompressBlockEAC_SIGNED_RG11(const uint8_t * DETEX_RESTRICT bitstring,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer)
```

AST · строки 3399–3407

```
3401 Объявляет — uint64_t red_qword = ((uint64_t)bitstring[0] << 56) | ((uint64_t)bitstring[1] << 48) | ((uint64_t)bitstring[2] << 40) | ((uint64_t)bitstring[3] << 32) | ((uint64_t)bitstring[4] << 24) | ((uint64_t)bitstring[5] << 16) | ((uint64_t)bitstring[6] << 8) | bitstring[7];
3402 Объявляет — int r = DecodeBlockEACSigned11Bit(red_qword, 1, 0, pixel_buffer);
3403 Если (!r)
3404   Возвращает false
3405 Объявляет — uint64_t green_qword = ((uint64_t)bitstring[8] << 56) | ((uint64_t)bitstring[9] << 48) | ((uint64_t)bitstring[10] << 40) | ((uint64_t)bitstring[11] << 32) | ((uint64_t)bitstring[12] << 24) | ((uint64_t)bitstring[13] << 16) | ((uint64_t)bitstring[14] << 8) | bitstring[15];
3406 Возвращает DecodeBlockEACSigned11Bit(green_qword, 1, 1, pixel_buffer)
```

<a id="sym-1607772"></a>

## detexDecompressBlock

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3438 · function

```
bool detexDecompressBlock(const uint8_t * DETEX_RESTRICT bitstring,uint32_t texture_format,uint32_t mode_mask,uint32_t flags,uint8_t * DETEX_RESTRICT pixel_buffer,uint32_t pixel_format)
```

AST · строки 3438–3451

```
3440 Объявляет — uint8_t block_buffer[DETEX_MAX_BLOCK_SIZE];
3441 Объявляет — uint32_t compressed_format = detexGetCompressedFormat(texture_format);
3442 Объявляет — bool r = decompress_function[compressed_format](bitstring, mode_mask, flags, block_buffer);
3444 Если (!r)
3446   Вызывает detexSetErrorMessage("detexDecompressBlock: Decompress function for format returned error")
3447   Возвращает false
3450 Возвращает detexConvertPixels(block_buffer, 16, detexGetPixelFormat(texture_format), pixel_buffer, pixel_format)
```

<a id="sym-1607773"></a>

## detexLookupKTXFileInfo

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3454 · function

```
const detexTextureFileInfo * detexLookupKTXFileInfo(int gl_internal_format)
```

AST · строки 3454–3464

```
3456 Цикл — for (int i = 0; i < DETEX_NU_TEXTURE_INFO_ENTRIES; i++)
3458   Если (texture_info[i].gl_internal_format == gl_internal_format)
3460     Возвращает &texture_info[i]
3463 Возвращает NULL
```

<a id="sym-1607774"></a>

## detexDecompressTextureLinear

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3471 · function

```
bool detexDecompressTextureLinear(const FDetexTexture * texture,uint8_t * pixel_buffer,uint32_t pixel_format)
```

AST · строки 3471–3516

```
3473 Объявляет — uint8_t block_buffer[DETEX_MAX_BLOCK_SIZE];
3475 Объявляет — const uint8_t *data = texture->data;
3476 Объявляет — int pixel_size = detexGetPixelSize(pixel_format);
3477 Объявляет — bool result = true;
3478 Цикл — for (int y = 0; y < texture->height_in_blocks; y++)
3480   Объявляет — int nu_rows;
3481   Если (y * 4 + 3 >= texture->height)
3483     Записывает в nu_rows значение texture->height - y * 4
3485   Иначе
3487     Записывает в nu_rows значение 4
3489   Цикл — for (int x = 0; x < texture->width_in_blocks; x++)
3491     Объявляет — bool r = detexDecompressBlock(data, texture->format, DETEX_MODE_MASK_ALL, 0, block_buffer, pixel_format);
3492     Объявляет — uint32_t block_size = detexGetPixelSize(pixel_format) * 16;
3493     Если (!r)
3495       Записывает в result значение false
3496       Вызывает memset(block_buffer, 0, block_size)
3498     Объявляет — uint8_t *pixelp = pixel_buffer + y * 4 * texture->width * pixel_size + x * 4 * pixel_size;
3499     Объявляет — int nu_columns;
3500     Если (x * 4 + 3 >= texture->width)
3502       Записывает в nu_columns значение texture->width - x * 4
3504     Иначе
3506       Записывает в nu_columns значение 4
3508     Цикл — for (int row = 0; row < nu_rows; row++)
3510       Вызывает memcpy(pixelp + row * texture->width * pixel_size, block_buffer + row * 4 * pixel_size, nu_columns * pixel_size)
3512     Обновляет data операцией += с detexGetCompressedBlockSize(texture->format)
3515 Возвращает result
```

<a id="sym-1607775"></a>

## DecompressTexture

Source/ThirdParty/Android/detex/AndroidETC.cpp, строка 3518 · function

```
bool DecompressTexture(uint8_t * data,const uint32_t SizeX,const uint32_t SizeY,uint32_t InternalFormat,uint8_t ** decompressedData)
```

AST · строки 3518–3536

```
3520 Объявляет — FDetexTexture dexTexture;
3521 Записывает в dexTexture.data значение data
3522 Записывает в dexTexture.width значение SizeX
3523 Записывает в dexTexture.height значение SizeY
3524 Объявляет — const int32 BlockSizeX = 4;
3525 Объявляет — const int32 BlockSizeY = 4;
3526 Записывает в dexTexture.width_in_blocks значение FMath::Max(SizeX / BlockSizeX, (uint32_t)1)
3527 Записывает в dexTexture.height_in_blocks значение FMath::Max(SizeY / BlockSizeY, (uint32_t)1)
3528 Объявляет — const detexTextureFileInfo *DetexTFI = detexLookupKTXFileInfo(InternalFormat);
3529 Объявляет — uint32_t pixel_format = detexGetPixelFormat(DetexTFI->texture_format);
3530 Записывает в dexTexture.format значение DetexTFI->texture_format
3532 Объявляет — uint32_t decompressSize = SizeX * SizeY * detexGetPixelSize(pixel_format);
3533 Записывает в (*decompressedData) значение (uint8_t *)malloc(decompressSize)
3535 Возвращает detexDecompressTextureLinear(&dexTexture, *decompressedData, pixel_format)
```

<a id="sym-1607776"></a>

## ConvertNoop

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 34 · function

```
void ConvertNoop(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1607777"></a>

## ConvertPixel32RGBA8ToPixel32BGRA8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 40 · function

```
void ConvertPixel32RGBA8ToPixel32BGRA8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 40–56

```
42 Объявляет — uint32_t *source_pixel32_buffer = (uint32_t *)source_pixel_buffer;
43 Цикл — for (int i = 0; i < nu_pixels; i++)
46   Объявляет — uint32_t pixel = *source_pixel32_buffer;
47   Записывает в pixel значение detexPack32RGBA8( detexPixel32GetB8(pixel), detexPixel32GetG8(pixel), detexPixel32GetR8(pixel), detexPixel32GetA8(pixel) )
53   Записывает в *source_pixel32_buffer значение pixel
54   Операция — source_pixel32_buffer++
```

<a id="sym-1607778"></a>

## ConvertPixel64RGBX16ToPixel64BGRX16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 58 · function

```
void ConvertPixel64RGBX16ToPixel64BGRX16(uint8_t * source_pixel_buffer,int nu_pixels,uint8_t * target_pixel_buffer)
```

AST · строки 58–74

```
60 Объявляет — uint64_t *source_pixel64_buffer = (uint64_t *)source_pixel_buffer;
61 Цикл — for (int i = 0; i < nu_pixels; i++)
64   Объявляет — uint64_t pixel = *source_pixel64_buffer;
65   Записывает в pixel значение detexPack64RGBA16( detexPixel64GetB16(pixel), detexPixel64GetG16(pixel), detexPixel64GetR16(pixel), detexPixel64GetA16(pixel) )
71   Записывает в *source_pixel64_buffer значение pixel
72   Операция — source_pixel64_buffer++
```

<a id="sym-1607779"></a>

## ConvertPixel24RGB8ToPixel32BGRX8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 78 · function

```
void ConvertPixel24RGB8ToPixel32BGRX8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 78–92

```
80 Объявляет — uint32_t *target_pixel32_buffer = (uint32_t *)target_pixel_buffer;
81 Цикл — for (int i = 0; i < nu_pixels; i++)
84   Объявляет — uint32_t red = source_pixel_buffer[0];
85   Объявляет — uint32_t green = source_pixel_buffer[1];
86   Объявляет — uint32_t blue = source_pixel_buffer[2];
87   Объявляет — uint32_t pixel = detexPack32RGB8Alpha0xFF(blue, green, red);
88   Записывает в *target_pixel32_buffer значение pixel
89   Обновляет source_pixel_buffer операцией += с 3
90   Операция — target_pixel32_buffer++
```

<a id="sym-1607780"></a>

## ConvertPixel8R8ToPixel8SignedR8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 96 · function

```
void ConvertPixel8R8ToPixel8SignedR8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 96–105

```
98 Цикл — for (int i = 0; i < nu_pixels; i++)
100   Объявляет — int32_t red = *source_pixel_buffer;
101   Обновляет red операцией -= с 128
102   Записывает в *source_pixel_buffer значение red
103   Операция — source_pixel_buffer++
```

<a id="sym-1607781"></a>

## ConvertPixel16RG8ToPixel16SignedRG8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 107 · function

```
void ConvertPixel16RG8ToPixel16SignedRG8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 107–118

```
109 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
110 Цикл — for (int i = 0; i < nu_pixels; i++)
112   Объявляет — uint32_t pixel = *source_pixel16_buffer;
113   Объявляет — uint32_t red = (uint8_t)((int)detexPixel32GetR8(pixel) - 128);
114   Объявляет — uint32_t green = (uint8_t)((int)detexPixel32GetG8(pixel) - 128);
115   Записывает в *source_pixel16_buffer значение detexPack32RG8(red, green)
116   Операция — source_pixel16_buffer++
```

<a id="sym-1607782"></a>

## ConvertPixel8SignedR8ToPixel8R8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 120 · function

```
void ConvertPixel8SignedR8ToPixel8R8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 120–128

```
122 Цикл — for (int i = 0; i < nu_pixels; i++)
124   Объявляет — int32_t red = *(int8_t *)source_pixel_buffer + 128;
125   Записывает в *source_pixel_buffer значение (uint8_t)red
126   Операция — source_pixel_buffer++
```

<a id="sym-1607783"></a>

## ConvertPixel16SignedRG8ToPixel16RG8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 130 · function

```
void ConvertPixel16SignedRG8ToPixel16RG8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 130–141

```
132 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
133 Цикл — for (int i = 0; i < nu_pixels; i++)
135   Объявляет — uint32_t pixel = *source_pixel16_buffer;
136   Объявляет — uint32_t red = (uint8_t)(detexPixel32GetSignedR8(pixel) + 128);
137   Объявляет — uint32_t green = (uint8_t)(detexPixel32GetSignedG8(pixel) + 128);
138   Записывает в *source_pixel16_buffer значение detexPack32RG8(red, green)
139   Операция — source_pixel16_buffer++
```

<a id="sym-1607784"></a>

## ConvertPixel16R16ToPixel16SignedR16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 145 · function

```
void ConvertPixel16R16ToPixel16SignedR16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 145–155

```
147 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
148 Цикл — for (int i = 0; i < nu_pixels; i++)
150   Объявляет — int32_t red = *source_pixel16_buffer;
151   Обновляет red операцией -= с 32768
152   Записывает в *(int16_t *)source_pixel16_buffer значение (int16_t)red
153   Операция — source_pixel16_buffer++
```

<a id="sym-1607785"></a>

## ConvertPixel32RG16ToPixel32SignedRG16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 157 · function

```
void ConvertPixel32RG16ToPixel32SignedRG16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 157–168

```
159 Объявляет — uint32_t *source_pixel32_buffer = (uint32_t *)source_pixel_buffer;
160 Цикл — for (int i = 0; i < nu_pixels; i++)
162   Объявляет — uint32_t pixel = *source_pixel32_buffer;
163   Объявляет — uint32_t red = (uint16_t)((int)detexPixel32GetR16(pixel) - 32768);
164   Объявляет — uint32_t green = (uint16_t)((int)detexPixel32GetG16(pixel) - 32768);
165   Записывает в *source_pixel32_buffer значение detexPack32RG16(red, green)
166   Операция — source_pixel32_buffer++
```

<a id="sym-1607786"></a>

## ConvertPixel16SignedR16ToPixel16R16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 170 · function

```
void ConvertPixel16SignedR16ToPixel16R16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 170–180

```
172 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
173 Цикл — for (int i = 0; i < nu_pixels; i++)
175   Объявляет — int32_t red = *(int16_t *)source_pixel16_buffer;
176   Обновляет red операцией += с 32768
177   Записывает в *source_pixel16_buffer значение (uint16_t)red
178   Операция — source_pixel16_buffer++
```

<a id="sym-1607787"></a>

## ConvertPixel32SignedRG16ToPixel32RG16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 182 · function

```
void ConvertPixel32SignedRG16ToPixel32RG16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 182–193

```
184 Объявляет — uint32_t *source_pixel32_buffer = (uint32_t *)source_pixel_buffer;
185 Цикл — for (int i = 0; i < nu_pixels; i++)
187   Объявляет — uint32_t pixel = *source_pixel32_buffer;
188   Объявляет — uint32_t red = (uint16_t)(detexPixel32GetSignedR16(pixel) + 32768);
189   Объявляет — uint32_t green = (uint16_t)(detexPixel32GetSignedG16(pixel) + 32768);
190   Записывает в *source_pixel32_buffer значение detexPack32RG16(red, green)
191   Операция — source_pixel32_buffer++
```

<a id="sym-1607788"></a>

## ConvertPixel32RGBA8ToPixel8R8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 197 · function

```
void ConvertPixel32RGBA8ToPixel8R8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 197–207

```
199 Объявляет — uint32_t *source_pixel32_buffer = (uint32_t *)source_pixel_buffer;
200 Цикл — for (int i = 0; i < nu_pixels; i++)
202   Объявляет — uint32_t pixel = *source_pixel32_buffer;
203   Записывает в *target_pixel_buffer значение detexPixel32GetR8(pixel)
204   Операция — source_pixel32_buffer++
205   Операция — target_pixel_buffer++
```

<a id="sym-1607789"></a>

## ConvertPixel32RGBA8ToPixel16RG8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 209 · function

```
void ConvertPixel32RGBA8ToPixel16RG8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 209–220

```
211 Объявляет — uint32_t *source_pixel32_buffer = (uint32_t *)source_pixel_buffer;
212 Объявляет — uint16_t *target_pixel16_buffer = (uint16_t *)target_pixel_buffer;
213 Цикл — for (int i = 0; i < nu_pixels; i++)
215   Объявляет — uint32_t pixel = *source_pixel32_buffer;
216   Записывает в *target_pixel16_buffer значение (uint16_t)detexPack32RG8(detexPixel32GetR8(pixel), detexPixel32GetG8(pixel))
217   Операция — source_pixel32_buffer++
218   Операция — target_pixel16_buffer++
```

<a id="sym-1607790"></a>

## ConvertPixel24RGB8ToPixel8R8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 222 · function

```
void ConvertPixel24RGB8ToPixel8R8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 222–231

```
224 Цикл — for (int i = 0; i < nu_pixels; i++)
226   Объявляет — uint32_t red = source_pixel_buffer[0];
227   Записывает в *target_pixel_buffer значение red
228   Обновляет source_pixel_buffer операцией += с 3
229   Операция — target_pixel_buffer++
```

<a id="sym-1607791"></a>

## ConvertPixel24RGB8ToPixel16RG8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 233 · function

```
void ConvertPixel24RGB8ToPixel16RG8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 233–244

```
235 Цикл — for (int i = 0; i < nu_pixels; i++)
237   Объявляет — uint32_t red = source_pixel_buffer[0];
238   Объявляет — uint32_t green = source_pixel_buffer[1];
239   Записывает в target_pixel_buffer[0] значение red
240   Записывает в target_pixel_buffer[1] значение green
241   Обновляет source_pixel_buffer операцией += с 3
242   Обновляет target_pixel_buffer операцией += с 2
```

<a id="sym-1607792"></a>

## ConvertPixel8R8ToPixel32RGBX8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 248 · function

```
void ConvertPixel8R8ToPixel32RGBX8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 248–258

```
250 Объявляет — uint32_t *target_pixel32_buffer = (uint32_t *)target_pixel_buffer;
251 Цикл — for (int i = 0; i < nu_pixels; i++)
253   Объявляет — uint32_t red = *source_pixel_buffer;
254   Записывает в *target_pixel32_buffer значение detexPack32RGB8Alpha0xFF(red, 0, 0)
255   Операция — source_pixel_buffer++
256   Операция — target_pixel32_buffer++
```

<a id="sym-1607793"></a>

## ConvertPixel16RG8ToPixel32RGBX8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 260 · function

```
void ConvertPixel16RG8ToPixel32RGBX8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 260–273

```
262 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
263 Объявляет — uint32_t *target_pixel32_buffer = (uint32_t *)target_pixel_buffer;
264 Цикл — for (int i = 0; i < nu_pixels; i++)
266   Объявляет — uint32_t pixel = *source_pixel16_buffer;
267   Объявляет — uint32_t red = detexPixel32GetR8(pixel);
268   Объявляет — uint32_t green = detexPixel32GetG8(pixel);
269   Записывает в *target_pixel32_buffer значение detexPack32RGB8Alpha0xFF(red, green, 0)
270   Операция — source_pixel16_buffer++
271   Операция — target_pixel32_buffer++
```

<a id="sym-1607794"></a>

## ConvertPixel16R16ToPixel8R8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 277 · function

```
void ConvertPixel16R16ToPixel8R8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 277–287

```
279 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
280 Цикл — for (int i = 0; i < nu_pixels; i++)
282   Объявляет — uint32_t pixel = *source_pixel16_buffer;
283   Записывает в *target_pixel_buffer значение (detexPixel32GetR16(pixel) + 127) * 255 / 65535
284   Операция — source_pixel16_buffer++
285   Операция — target_pixel_buffer++
```

<a id="sym-1607795"></a>

## ConvertPixel32RG16ToPixel16RG8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 289 · function

```
void ConvertPixel32RG16ToPixel16RG8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 289–303

```
291 Объявляет — uint32_t *source_pixel32_buffer = (uint32_t *)source_pixel_buffer;
292 Объявляет — uint16_t *target_pixel16_buffer = (uint16_t *)target_pixel_buffer;
293 Цикл — for (int i = 0; i < nu_pixels; i++)
295   Объявляет — uint32_t pixel = *source_pixel32_buffer;
296   Записывает в *target_pixel16_buffer значение (uint16_t)detexPack32RG8( (detexPixel32GetR16(pixel) + 127) * 255 / 65535, (detexPixel32GetG16(pixel) + 127) * 255 / 65535 )
300   Операция — source_pixel32_buffer++
301   Операция — target_pixel16_buffer++
```

<a id="sym-1607796"></a>

## ConvertPixel48RGB16ToPixel24RGB8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 305 · function

```
void ConvertPixel48RGB16ToPixel24RGB8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 305–319

```
307 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
308 Цикл — for (int i = 0; i < nu_pixels; i++)
310   Объявляет — uint32_t red = source_pixel16_buffer[0];
311   Объявляет — uint32_t green = source_pixel16_buffer[1];
312   Объявляет — uint32_t blue = source_pixel16_buffer[2];
313   Записывает в target_pixel_buffer[0] значение (red + 127) * 255 / 65535
314   Записывает в target_pixel_buffer[1] значение (green + 127) * 255 / 65535
315   Записывает в target_pixel_buffer[2] значение (blue + 127) * 255 / 65535
316   Обновляет source_pixel16_buffer операцией += с 3
317   Обновляет target_pixel_buffer операцией += с 3
```

<a id="sym-1607797"></a>

## ConvertPixel64RGBX16ToPixel32RGBX8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 321 · function

```
void ConvertPixel64RGBX16ToPixel32RGBX8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 321–336

```
323 Объявляет — uint64_t *source_pixel64_buffer = (uint64_t *)source_pixel_buffer;
324 Объявляет — uint32_t *target_pixel32_buffer = (uint32_t *)target_pixel_buffer;
325 Цикл — for (int i = 0; i < nu_pixels; i++)
327   Объявляет — uint64_t pixel = *source_pixel64_buffer;
328   Записывает в *target_pixel32_buffer значение (uint32_t)detexPack32RGB8Alpha0xFF( (detexPixel64GetR16(pixel) + 127) * 255 / 65535, (detexPixel64GetG16(pixel) + 127) * 255 / 65535, (detexPixel64GetB16(pixel) + 127) * 255 / 65535 )
333   Операция — source_pixel64_buffer++
334   Операция — target_pixel32_buffer++
```

<a id="sym-1607798"></a>

## ConvertPixel64RGBA16ToPixel32RGBA8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 338 · function

```
void ConvertPixel64RGBA16ToPixel32RGBA8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 338–354

```
340 Объявляет — uint64_t *source_pixel64_buffer = (uint64_t *)source_pixel_buffer;
341 Объявляет — uint32_t *target_pixel32_buffer = (uint32_t *)target_pixel_buffer;
342 Цикл — for (int i = 0; i < nu_pixels; i++)
344   Объявляет — uint64_t pixel = *source_pixel64_buffer;
345   Записывает в *target_pixel32_buffer значение (uint32_t)detexPack32RGBA8( (detexPixel64GetR16(pixel) + 127) * 255 / 65535, (detexPixel64GetG16(pixel) + 127) * 255 / 65535, (detexPixel64GetB16(pixel) + 127) * 255 / 65535, (detexPixel64GetA16(pixel) + 127) * 255 / 65535 )
351   Операция — source_pixel64_buffer++
352   Операция — target_pixel32_buffer++
```

<a id="sym-1607799"></a>

## ConvertPixel8R8ToPixel16R16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 356 · function

```
void ConvertPixel8R8ToPixel16R16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 356–365

```
358 Объявляет — uint16_t *target_pixel16_buffer = (uint16_t *)target_pixel_buffer;
359 Цикл — for (int i = 0; i < nu_pixels; i++)
360   Объявляет — uint32_t pixel = *source_pixel_buffer;
361   Записывает в *target_pixel16_buffer значение pixel * 65535 / 255
362   Операция — source_pixel_buffer++
363   Операция — target_pixel16_buffer++
```

<a id="sym-1607800"></a>

## ConvertPixel16RG8ToPixel32RG16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 367 · function

```
void ConvertPixel16RG8ToPixel32RG16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 367–381

```
369 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
370 Объявляет — uint32_t *target_pixel32_buffer = (uint32_t *)target_pixel_buffer;
371 Цикл — for (int i = 0; i < nu_pixels; i++)
373   Объявляет — uint32_t pixel = *source_pixel16_buffer;
374   Записывает в *target_pixel32_buffer значение detexPack32RG16( detexPixel32GetR8(pixel) * 65535 / 255, detexPixel32GetG8(pixel) * 65535 / 255 )
378   Операция — source_pixel16_buffer++
379   Операция — target_pixel32_buffer++
```

<a id="sym-1607801"></a>

## ConvertPixel24RGB8ToPixel48RGB16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 383 · function

```
void ConvertPixel24RGB8ToPixel48RGB16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 383–397

```
385 Объявляет — uint16_t *target_pixel16_buffer = (uint16_t *)target_pixel_buffer;
386 Цикл — for (int i = 0; i < nu_pixels; i++)
388   Объявляет — uint32_t red = source_pixel_buffer[0];
389   Объявляет — uint32_t green = source_pixel_buffer[1];
390   Объявляет — uint32_t blue = source_pixel_buffer[2];
391   Записывает в target_pixel16_buffer[0] значение red * 65535 / 255
392   Записывает в target_pixel16_buffer[1] значение green * 65535 / 255
393   Записывает в target_pixel16_buffer[2] значение blue * 65535 / 255
394   Обновляет source_pixel_buffer операцией += с 3
395   Обновляет target_pixel16_buffer операцией += с 3
```

<a id="sym-1607802"></a>

## ConvertPixel32RGBX8ToPixel64RGBX16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 399 · function

```
void ConvertPixel32RGBX8ToPixel64RGBX16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 399–415

```
401 Объявляет — uint32_t *source_pixel32_buffer = (uint32_t *)source_pixel_buffer;
402 Объявляет — uint64_t *target_pixel64_buffer = (uint64_t *)target_pixel_buffer;
403 Цикл — for (int i = 0; i < nu_pixels; i++)
405   Объявляет — uint32_t pixel = *source_pixel32_buffer;
406   Записывает в *target_pixel64_buffer значение detexPack64RGBA16( detexPixel32GetR8(pixel) * 65535 / 255, detexPixel32GetG8(pixel) * 65535 / 255, detexPixel32GetB8(pixel) * 65535 / 255, 0xFFFF )
412   Операция — source_pixel32_buffer++
413   Операция — target_pixel64_buffer++
```

<a id="sym-1607803"></a>

## ConvertPixel32RGBA8ToPixel64RGBA16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 417 · function

```
void ConvertPixel32RGBA8ToPixel64RGBA16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 417–433

```
419 Объявляет — uint32_t *source_pixel32_buffer = (uint32_t *)source_pixel_buffer;
420 Объявляет — uint64_t *target_pixel64_buffer = (uint64_t *)target_pixel_buffer;
421 Цикл — for (int i = 0; i < nu_pixels; i++)
423   Объявляет — uint32_t pixel = *source_pixel32_buffer;
424   Записывает в *target_pixel64_buffer значение detexPack64RGBA16( detexPixel32GetR8(pixel) * 65535 / 255, detexPixel32GetG8(pixel) * 65535 / 255, detexPixel32GetB8(pixel) * 65535 / 255, detexPixel32GetA8(pixel) * 65535 / 255 )
430   Операция — source_pixel32_buffer++
431   Операция — target_pixel64_buffer++
```

<a id="sym-1607804"></a>

## ConvertPixel32FloatR32ToPixel16FloatR16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 437 · function

```
void ConvertPixel32FloatR32ToPixel16FloatR16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 437–440

```
439 Вызывает detexConvertFloatToHalfFloat((float *)source_pixel_buffer, nu_pixels, (uint16_t *)target_pixel_buffer)
```

<a id="sym-1607805"></a>

## ConvertPixel64FloatRG32ToPixel32FloatRG16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 442 · function

```
void ConvertPixel64FloatRG32ToPixel32FloatRG16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 442–445

```
444 Вызывает detexConvertFloatToHalfFloat((float *)source_pixel_buffer, nu_pixels * 2, (uint16_t *)target_pixel_buffer)
```

<a id="sym-1607806"></a>

## ConvertPixel96FloatRGB32ToPixel48FloatRGB16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 447 · function

```
void ConvertPixel96FloatRGB32ToPixel48FloatRGB16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 447–450

```
449 Вызывает detexConvertFloatToHalfFloat((float *)source_pixel_buffer, nu_pixels * 3, (uint16_t *)target_pixel_buffer)
```

<a id="sym-1607807"></a>

## ConvertPixel128FloatRGBX32ToPixel64FloatRGBX16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 452 · function

```
void ConvertPixel128FloatRGBX32ToPixel64FloatRGBX16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 452–455

```
454 Вызывает detexConvertFloatToHalfFloat((float *)source_pixel_buffer, nu_pixels * 4, (uint16_t *)target_pixel_buffer)
```

<a id="sym-1607808"></a>

## ConvertPixel32FloatR32ToPixel16R16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 459 · function

```
void ConvertPixel32FloatR32ToPixel16R16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 459–462

```
461 Вызывает detexConvertNormalizedFloatToUInt16((float *)source_pixel_buffer, nu_pixels, (uint16_t *)target_pixel_buffer)
```

<a id="sym-1607809"></a>

## ConvertPixel64FloatRG32ToPixel32RG16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 464 · function

```
void ConvertPixel64FloatRG32ToPixel32RG16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 464–467

```
466 Вызывает detexConvertNormalizedFloatToUInt16((float *)source_pixel_buffer, nu_pixels * 2, (uint16_t *)target_pixel_buffer)
```

<a id="sym-1607810"></a>

## ConvertPixel96FloatRGB32ToPixel48RGB16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 469 · function

```
void ConvertPixel96FloatRGB32ToPixel48RGB16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 469–472

```
471 Вызывает detexConvertNormalizedFloatToUInt16((float *)source_pixel_buffer, nu_pixels * 3, (uint16_t *)target_pixel_buffer)
```

<a id="sym-1607811"></a>

## ConvertPixel128FloatRGBX32ToPixel64RGBX16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 474 · function

```
void ConvertPixel128FloatRGBX32ToPixel64RGBX16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 474–477

```
476 Вызывает detexConvertNormalizedFloatToUInt16((float *)source_pixel_buffer, nu_pixels * 4, (uint16_t *)target_pixel_buffer)
```

<a id="sym-1607812"></a>

## ConvertPixel16FloatR16ToPixel32FloatR32

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 481 · function

```
void ConvertPixel16FloatR16ToPixel32FloatR32(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 481–484

```
483 Вызывает detexConvertHalfFloatToFloat((uint16_t *)source_pixel_buffer, nu_pixels, (float *)target_pixel_buffer)
```

<a id="sym-1607813"></a>

## ConvertPixel32FloatRG16ToPixel64FloatRG32

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 486 · function

```
void ConvertPixel32FloatRG16ToPixel64FloatRG32(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 486–489

```
488 Вызывает detexConvertHalfFloatToFloat((uint16_t *)source_pixel_buffer, nu_pixels * 2, (float *)target_pixel_buffer)
```

<a id="sym-1607814"></a>

## ConvertPixel48FloatRGB16ToPixel96FloatRGB32

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 491 · function

```
void ConvertPixel48FloatRGB16ToPixel96FloatRGB32(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 491–494

```
493 Вызывает detexConvertHalfFloatToFloat((uint16_t *)source_pixel_buffer, nu_pixels * 3, (float *)target_pixel_buffer)
```

<a id="sym-1607815"></a>

## ConvertPixel64FloatRGBX16ToPixel128FloatRGBX32

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 496 · function

```
void ConvertPixel64FloatRGBX16ToPixel128FloatRGBX32(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 496–499

```
498 Вызывает detexConvertHalfFloatToFloat((uint16_t *)source_pixel_buffer, nu_pixels * 4, (float *)target_pixel_buffer)
```

<a id="sym-1607816"></a>

## ConvertPixel16R16ToPixel16FloatR16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 503 · function

```
void ConvertPixel16R16ToPixel16FloatR16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 503–525

```
505 Объявляет — float float_buffer[64];
506 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
508 Цикл — for (int i = 0; i < nu_pixels; i += 64)
510   Объявляет — float *target_pixelf_buffer = (float *)float_buffer;
511   Объявляет — int nu_stage_pixels = 64;
512   Если (i + 64 > nu_pixels)
513     Записывает в nu_stage_pixels значение nu_pixels - i
514   Цикл — for (int j = 0; j < nu_stage_pixels; j++)
516     Объявляет — int red = *source_pixel16_buffer;
517     Объявляет — float redf = red * (1.0f / 65535.0f);
518     Записывает в *target_pixelf_buffer значение redf
519     Операция — source_pixel16_buffer++
520     Операция — target_pixelf_buffer++
522   Вызывает ConvertPixel32FloatR32ToPixel16FloatR16((uint8_t *)float_buffer, nu_stage_pixels, source_pixel_buffer)
523   Обновляет source_pixel_buffer операцией += с nu_stage_pixels * 2
```

<a id="sym-1607817"></a>

## ConvertPixel32RG16ToPixel32FloatRG16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 527 · function

```
void ConvertPixel32RG16ToPixel32FloatRG16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 527–554

```
529 Объявляет — float float_buffer[128];
530 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
532 Цикл — for (int i = 0; i < nu_pixels; i += 64)
534   Объявляет — float *target_pixelf_buffer = (float *)float_buffer;
535   Объявляет — int nu_stage_pixels = 64;
536   Если (i + 64 > nu_pixels)
538     Записывает в nu_stage_pixels значение nu_pixels - i
540   Цикл — for (int j = 0; j < nu_stage_pixels; j++)
542     Объявляет — int red = source_pixel16_buffer[0];
543     Объявляет — int green = source_pixel16_buffer[1];
544     Объявляет — float redf = red * (1.0f / 65535.0f);
545     Объявляет — float greenf = green * (1.0f / 65535.0f);
546     Записывает в target_pixelf_buffer[0] значение redf
547     Записывает в target_pixelf_buffer[1] значение greenf
548     Обновляет source_pixel16_buffer операцией += с 2
549     Обновляет target_pixelf_buffer операцией += с 2
551   Вызывает ConvertPixel64FloatRG32ToPixel32FloatRG16((uint8_t *)float_buffer, nu_stage_pixels, source_pixel_buffer)
552   Обновляет source_pixel_buffer операцией += с nu_stage_pixels * 4
```

<a id="sym-1607818"></a>

## ConvertPixel48RGB16ToPixel48FloatRGB16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 556 · function

```
void ConvertPixel48RGB16ToPixel48FloatRGB16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 556–586

```
558 Объявляет — float float_buffer[192];
559 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
561 Цикл — for (int i = 0; i < nu_pixels; i += 64)
563   Объявляет — float *target_pixelf_buffer = (float *)float_buffer;
564   Объявляет — int nu_stage_pixels = 64;
565   Если (i + 64 > nu_pixels)
567     Записывает в nu_stage_pixels значение nu_pixels - i
569   Цикл — for (int j = 0; j < nu_stage_pixels; j++)
571     Объявляет — int red = source_pixel16_buffer[0];
572     Объявляет — int green = source_pixel16_buffer[1];
573     Объявляет — int blue = source_pixel16_buffer[2];
574     Объявляет — float redf = red * (1.0f / 65535.0f);
575     Объявляет — float greenf = green * (1.0f / 65535.0f);
576     Объявляет — float bluef = blue * (1.0f / 65535.0f);
577     Записывает в target_pixelf_buffer[0] значение redf
578     Записывает в target_pixelf_buffer[1] значение greenf
579     Записывает в target_pixelf_buffer[2] значение bluef
580     Обновляет source_pixel16_buffer операцией += с 3
581     Обновляет target_pixelf_buffer операцией += с 3
583   Вызывает ConvertPixel96FloatRGB32ToPixel48FloatRGB16((uint8_t *)float_buffer, nu_stage_pixels, source_pixel_buffer)
584   Обновляет source_pixel_buffer операцией += с nu_stage_pixels * 6
```

<a id="sym-1607819"></a>

## ConvertPixel64RGBX16ToPixel64FloatRGBX16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 588 · function

```
void ConvertPixel64RGBX16ToPixel64FloatRGBX16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 588–619

```
590 Объявляет — float float_buffer[128];
591 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
593 Цикл — for (int i = 0; i < nu_pixels; i += 32)
595   Объявляет — float *target_pixelf_buffer = (float *)float_buffer;
596   Объявляет — int nu_stage_pixels = 32;
597   Если (i + 32 > nu_pixels)
599     Записывает в nu_stage_pixels значение nu_pixels - i
601   Цикл — for (int j = 0; j < nu_stage_pixels; j++)
603     Объявляет — int16_t red = source_pixel16_buffer[0];
604     Объявляет — int16_t green = source_pixel16_buffer[1];
605     Объявляет — int16_t blue = source_pixel16_buffer[2];
606     Объявляет — float redf = red * (1.0f / 65535.0f);
607     Объявляет — float greenf = green * (1.0f / 65535.0f);
608     Объявляет — float bluef = blue * (1.0f / 65535.0f);
609     Записывает в target_pixelf_buffer[0] значение redf
610     Записывает в target_pixelf_buffer[1] значение greenf
611     Записывает в target_pixelf_buffer[2] значение bluef
612     Записывает в target_pixelf_buffer[3] значение 1.0f
613     Обновляет source_pixel16_buffer операцией += с 4
614     Обновляет target_pixelf_buffer операцией += с 4
616   Вызывает ConvertPixel128FloatRGBX32ToPixel64FloatRGBX16((uint8_t *)float_buffer, nu_stage_pixels, source_pixel_buffer)
617   Обновляет source_pixel_buffer операцией += с nu_stage_pixels * 8
```

<a id="sym-1607820"></a>

## ConvertPixel16FloatR16ToPixel16R16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 623 · function

```
void ConvertPixel16FloatR16ToPixel16R16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 623–626

```
625 Вызывает detexConvertNormalizedHalfFloatToUInt16((uint16_t *)source_pixel_buffer, nu_pixels)
```

<a id="sym-1607821"></a>

## ConvertPixel32FloatRG16ToPixel32RG16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 628 · function

```
void ConvertPixel32FloatRG16ToPixel32RG16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 628–631

```
630 Вызывает detexConvertNormalizedHalfFloatToUInt16((uint16_t *)source_pixel_buffer, nu_pixels * 2)
```

<a id="sym-1607822"></a>

## ConvertPixel48FloatRGB16ToPixel48RGB16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 633 · function

```
void ConvertPixel48FloatRGB16ToPixel48RGB16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 633–636

```
635 Вызывает detexConvertNormalizedHalfFloatToUInt16((uint16_t *)source_pixel_buffer, nu_pixels * 3)
```

<a id="sym-1607823"></a>

## ConvertPixel64FloatRGBX16ToPixel64RGBX16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 638 · function

```
void ConvertPixel64FloatRGBX16ToPixel64RGBX16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 638–641

```
640 Вызывает detexConvertNormalizedHalfFloatToUInt16((uint16_t *)source_pixel_buffer, nu_pixels * 4)
```

<a id="sym-1607824"></a>

## ConvertPixel64FloatRGBA16ToPixel64RGBA16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 643 · function

```
void ConvertPixel64FloatRGBA16ToPixel64RGBA16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 643–646

```
645 Вызывает detexConvertNormalizedHalfFloatToUInt16((uint16_t *)source_pixel_buffer, nu_pixels * 4)
```

<a id="sym-1607825"></a>

## ConvertPixel16FloatR16HDRToPixel16R16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 650 · function

```
void ConvertPixel16FloatR16HDRToPixel16R16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 650–654

```
652 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
653 Вызывает detexConvertHDRHalfFloatToUInt16(source_pixel16_buffer, nu_pixels)
```

<a id="sym-1607826"></a>

## ConvertPixel32FloatRG16HDRToPixel32RG16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 656 · function

```
void ConvertPixel32FloatRG16HDRToPixel32RG16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 656–660

```
658 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
659 Вызывает detexConvertHDRHalfFloatToUInt16(source_pixel16_buffer, nu_pixels * 2)
```

<a id="sym-1607827"></a>

## ConvertPixel64FloatRGBX16HDRToPixel64RGBX16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 662 · function

```
void ConvertPixel64FloatRGBX16HDRToPixel64RGBX16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 662–666

```
664 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
665 Вызывает detexConvertHDRHalfFloatToUInt16(source_pixel16_buffer, nu_pixels * 4)
```

<a id="sym-1607828"></a>

## ConvertPixel32FloatR32HDRToPixel32FloatR32

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 670 · function

```
void ConvertPixel32FloatR32HDRToPixel32FloatR32(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 670–674

```
672 Объявляет — float *source_pixelf_buffer = (float *)source_pixel_buffer;
673 Вызывает detexConvertHDRFloatToFloat(source_pixelf_buffer, nu_pixels)
```

<a id="sym-1607829"></a>

## ConvertPixel64FloatRG32HDRToPixel64FloatRG32

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 676 · function

```
void ConvertPixel64FloatRG32HDRToPixel64FloatRG32(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 676–680

```
678 Объявляет — float *source_pixelf_buffer = (float *)source_pixel_buffer;
679 Вызывает detexConvertHDRFloatToFloat(source_pixelf_buffer, nu_pixels * 2)
```

<a id="sym-1607830"></a>

## ConvertPixel96FloatRGB32HDRToPixel96FloatRGB32

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 682 · function

```
void ConvertPixel96FloatRGB32HDRToPixel96FloatRGB32(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 682–686

```
684 Объявляет — float *source_pixelf_buffer = (float *)source_pixel_buffer;
685 Вызывает detexConvertHDRFloatToFloat(source_pixelf_buffer, nu_pixels * 3)
```

<a id="sym-1607831"></a>

## ConvertPixel128FloatRGBX32HDRToPixel128FloatRGBX32

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 688 · function

```
void ConvertPixel128FloatRGBX32HDRToPixel128FloatRGBX32(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 688–692

```
690 Объявляет — float *source_pixelf_buffer = (float *)source_pixel_buffer;
691 Вызывает detexConvertHDRFloatToFloat(source_pixelf_buffer, nu_pixels * 4)
```

<a id="sym-1607832"></a>

## ConvertPixel24RGB8ToPixel32RGBX8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 696 · function

```
void ConvertPixel24RGB8ToPixel32RGBX8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 696–708

```
698 Объявляет — uint32_t *target_pixel32_buffer = (uint32_t *)target_pixel_buffer;
699 Цикл — for (int i = 0; i < nu_pixels; i++)
701   Объявляет — uint32_t red = source_pixel_buffer[0];
702   Объявляет — uint32_t green = source_pixel_buffer[1];
703   Объявляет — uint32_t blue = source_pixel_buffer[2];
704   Записывает в *target_pixel32_buffer значение detexPack32RGB8Alpha0xFF(red, green, blue)
705   Обновляет source_pixel_buffer операцией += с 3
706   Операция — target_pixel32_buffer++
```

<a id="sym-1607833"></a>

## ConvertPixel32RGBX8ToPixel24RGB8

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 710 · function

```
void ConvertPixel32RGBX8ToPixel24RGB8(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 710–722

```
712 Объявляет — uint32_t *source_pixel32_buffer = (uint32_t *)source_pixel_buffer;
713 Цикл — for (int i = 0; i < nu_pixels; i++)
715   Объявляет — uint32_t pixel = *source_pixel32_buffer;
716   Записывает в target_pixel_buffer[0] значение detexPixel32GetR8(pixel)
717   Записывает в target_pixel_buffer[1] значение detexPixel32GetG8(pixel)
718   Записывает в target_pixel_buffer[2] значение detexPixel32GetB8(pixel)
719   Операция — source_pixel32_buffer++
720   Обновляет target_pixel_buffer операцией += с 3
```

<a id="sym-1607834"></a>

## ConvertPixel48RGB16ToPixel64RGBX16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 726 · function

```
void ConvertPixel48RGB16ToPixel64RGBX16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 726–743

```
728 Объявляет — uint16_t hf[1];
729 Объявляет — float f[1];
730 Записывает в f[0] значение 1.0f
731 Вызывает detexConvertFloatToHalfFloat(&f[0], 1, &hf[0])
732 Объявляет — uint16_t *source_pixel16_buffer = (uint16_t *)source_pixel_buffer;
733 Объявляет — uint64_t *target_pixel64_buffer = (uint64_t *)target_pixel_buffer;
734 Цикл — for (int i = 0; i < nu_pixels; i++)
736   Объявляет — uint32_t red = source_pixel16_buffer[0];
737   Объявляет — uint32_t green = source_pixel16_buffer[1];
738   Объявляет — uint32_t blue = source_pixel16_buffer[2];
739   Записывает в *target_pixel64_buffer значение detexPack64RGBA16(red, green, blue, hf[0])
740   Обновляет source_pixel16_buffer операцией += с 3
741   Операция — target_pixel64_buffer++
```

<a id="sym-1607835"></a>

## ConvertPixel64RGBX16ToPixel48RGB16

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 745 · function

```
void ConvertPixel64RGBX16ToPixel48RGB16(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 745–758

```
747 Объявляет — uint64_t *source_pixel64_buffer = (uint64_t *)source_pixel_buffer;
748 Объявляет — uint16_t *target_pixel16_buffer = (uint16_t *)target_pixel_buffer;
749 Цикл — for (int i = 0; i < nu_pixels; i++)
751   Объявляет — uint64_t pixel = *source_pixel64_buffer;
752   Записывает в target_pixel16_buffer[0] значение detexPixel64GetR16(pixel)
753   Записывает в target_pixel16_buffer[1] значение detexPixel64GetG16(pixel)
754   Записывает в target_pixel16_buffer[2] значение detexPixel64GetB16(pixel)
755   Операция — source_pixel64_buffer++
756   Обновляет target_pixel16_buffer операцией += с 3
```

<a id="sym-1607836"></a>

## ConvertPixel96RGB32ToPixel128RGBX32

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 762 · function

```
void ConvertPixel96RGB32ToPixel128RGBX32(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 762–778

```
764 Объявляет — float *source_pixelf_buffer = (float *)source_pixel_buffer;
765 Объявляет — float *target_pixelf_buffer = (float *)target_pixel_buffer;
766 Цикл — for (int i = 0; i < nu_pixels; i++)
768   Объявляет — float red = source_pixelf_buffer[0];
769   Объявляет — float green = source_pixelf_buffer[1];
770   Объявляет — float blue = source_pixelf_buffer[2];
771   Записывает в target_pixelf_buffer[0] значение red
772   Записывает в target_pixelf_buffer[1] значение green
773   Записывает в target_pixelf_buffer[2] значение blue
774   Записывает в target_pixelf_buffer[3] значение 1.0f
775   Обновляет source_pixelf_buffer операцией += с 3
776   Обновляет target_pixelf_buffer операцией += с 4
```

<a id="sym-1607837"></a>

## ConvertPixel128RGBX32ToPixel96RGB32

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 780 · function

```
void ConvertPixel128RGBX32ToPixel96RGB32(uint8_t * DETEX_RESTRICT source_pixel_buffer,int nu_pixels,uint8_t * DETEX_RESTRICT target_pixel_buffer)
```

AST · строки 780–795

```
782 Объявляет — float *source_pixelf_buffer = (float *)source_pixel_buffer;
783 Объявляет — float *target_pixelf_buffer = (float *)target_pixel_buffer;
784 Цикл — for (int i = 0; i < nu_pixels; i++)
786   Объявляет — float red = source_pixelf_buffer[0];
787   Объявляет — float green = source_pixelf_buffer[1];
788   Объявляет — float blue = source_pixelf_buffer[2];
789   Записывает в target_pixelf_buffer[0] значение red
790   Записывает в target_pixelf_buffer[1] значение green
791   Записывает в target_pixelf_buffer[2] значение blue
792   Обновляет source_pixelf_buffer операцией += с 4
793   Обновляет target_pixelf_buffer операцией += с 3
```

<a id="sym-1607838"></a>

## detexGetNumberOfComponents

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 914 · function

```
DETEX_INLINE_ONLY int detexGetNumberOfComponents(uint32_t pixel_format)
```

AST · строки 914–917

```
916 Возвращает 1 + ((pixel_format & 0x30) >> 4)
```

<a id="sym-1607839"></a>

## detexGetComponentSize

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 920 · function

```
DETEX_INLINE_ONLY int detexGetComponentSize(uint32_t pixel_format)
```

AST · строки 920–923

```
922 Возвращает 1 << (pixel_format & 0x3)
```

<a id="sym-1607840"></a>

## detexGetComponentPrecision

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 926 · function

```
DETEX_INLINE_ONLY uint32_t detexGetComponentPrecision(uint32_t pixel_format)
```

AST · строки 926–929

```
928 Возвращает detexGetComponentSize(pixel_format) * 8 - ((pixel_format & DETEX_PIXEL_FORMAT_FLOAT_BIT) != 0) * 5 * (1 + (detexGetComponentSize(pixel_format) == 4))
```

<a id="sym-1607841"></a>

## CacheResult

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 936 · function

```
void CacheResult(uint32_t source_format,uint32_t target_format,int n,uint32_t * conversion)
```

AST · строки 936–946

```
938 Записывает в cached_source_format значение source_format
939 Записывает в cached_target_format значение target_format
940 Записывает в cached_nu_conversions значение n
942 Цикл — for (int i = 0; i < n; i++)
944   Записывает в cached_conversion[i] значение conversion[i]
```

<a id="sym-1607842"></a>

## detexMatchConversion

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 949 · function

```
int detexMatchConversion(uint32_t source_pixel_format,uint32_t target_pixel_format,uint32_t * conversion)
```

AST · строки 949–1108

```
952 Если (source_pixel_format == target_pixel_format)
953   Возвращает 0
954 Ветка препроцессора — #ifdef TRACE_MATCH_CONVERSION
955   Вызывает printf("Matching conversion between %s and %s.\n", detexGetTextureFormatText(source_pixel_format), detexGetTextureFormatText(target_pixel_format))
959 Если (source_pixel_format == cached_source_format && target_pixel_format == cached_target_format)
961   Цикл — for (int i = 0; i < cached_nu_conversions; i++)
962     Записывает в conversion[i] значение cached_conversion[i]
963   Возвращает cached_nu_conversions
966 Цикл — for (int i = 0; i < NU_CONVERSION_TYPES; i++)
968   Если (detex_conversion_table[i].target_format == target_pixel_format && detex_conversion_table[i].source_format == source_pixel_format)
970     Записывает в conversion[0] значение i
971     Вызывает CacheResult(source_pixel_format, target_pixel_format, 1, conversion)
972     Возвращает 1
976 Объявляет — int min_components = detexGetNumberOfComponents(source_pixel_format);
977 Объявляет — int n = detexGetNumberOfComponents(target_pixel_format);
978 Если (n < min_components)
979   Записывает в min_components значение n
980 Объявляет — int min_precision = detexGetComponentPrecision(source_pixel_format);
981 Записывает в n значение detexGetComponentPrecision(target_pixel_format)
982 Если (n < min_precision)
983   Записывает в min_precision значение n
984 Цикл — for (int i = 0; i < NU_CONVERSION_TYPES; i++)
986   Если (detex_conversion_table[i].target_format == target_pixel_format)
989     Если (detexGetNumberOfComponents(detex_conversion_table[i].source_format) < min_components)
990       Переходит к следующей итерации — continue;
992     Если (detexGetComponentPrecision(detex_conversion_table[i].source_format) < min_precision)
993       Переходит к следующей итерации — continue;
994     Записывает в conversion[1] значение i
995     Цикл — for (int j = 0; j < NU_CONVERSION_TYPES; j++)
997       Если (detex_conversion_table[j].target_format == detex_conversion_table[i].source_format && detex_conversion_table[j].source_format == source_pixel_format)
999         Записывает в conversion[0] значение j
1000         Вызывает CacheResult(source_pixel_format, target_pixel_format, 2, conversion)
1001         Возвращает 2
1007 Цикл — for (int i = 0; i < NU_CONVERSION_TYPES; i++)
1009   Если (detex_conversion_table[i].source_format == source_pixel_format)
1012     Если (detexGetNumberOfComponents(detex_conversion_table[i].target_format) < min_components)
1013       Переходит к следующей итерации — continue;
1015     Если (detexGetComponentPrecision(detex_conversion_table[i].target_format) < min_precision)
1016       Переходит к следующей итерации — continue;
1017     Записывает в conversion[0] значение i
1018     Ветка препроцессора — #ifdef TRACE_MATCH_CONVERSION
1019       Вызывает printf("Trying conversion ( %d ? ? )\n", conversion[0])
1022     Цикл — for (int j = 0; j < NU_CONVERSION_TYPES; j++)
1024       Если (detex_conversion_table[j].target_format == target_pixel_format)
1027         Если (detexGetNumberOfComponents(detex_conversion_table[j].source_format) < min_components)
1028           Переходит к следующей итерации — continue;
1030         Если (detexGetComponentPrecision(detex_conversion_table[j].source_format) < min_precision)
1031           Переходит к следующей итерации — continue;
1032         Записывает в conversion[2] значение j
1033         Ветка препроцессора — #ifdef TRACE_MATCH_CONVERSION
1034           Вызывает printf("Trying conversion ( %d ? %d )\n", conversion[0], conversion[2])
1036         Цикл — for (int k = 0; k < NU_CONVERSION_TYPES; k++)
1037           Если (detex_conversion_table[k].target_format == detex_conversion_table[j].source_format && detex_conversion_table[k].source_format == detex_conversion_table[i].target_format)
1039             Записывает в conversion[1] значение k
1040             Вызывает CacheResult(source_pixel_format, target_pixel_format, 3, conversion)
1041             Возвращает 3
1048 Цикл — for (int i = 0; i < NU_CONVERSION_TYPES; i++) // Match the first conversion with the source format.
1050   Если (detex_conversion_table[i].source_format == source_pixel_format)
1053     Если (detexGetNumberOfComponents(detex_conversion_table[i].target_format) < min_components)
1054       Переходит к следующей итерации — continue;
1056     Если (detexGetComponentPrecision(detex_conversion_table[i].target_format) < min_precision)
1057       Переходит к следующей итерации — continue;
1058     Записывает в conversion[0] значение i
1059     Ветка препроцессора — #ifdef TRACE_MATCH_CONVERSION
1060       Вызывает printf("Trying conversion ( %d ? ? ? )\n", conversion[0])
1063     Цикл — for (int j = 0; j < NU_CONVERSION_TYPES; j++)
1065       Если (detex_conversion_table[j].target_format == target_pixel_format)
1068         Если (detexGetNumberOfComponents(detex_conversion_table[j].source_format) < min_components)
1069           Переходит к следующей итерации — continue;
1071         Если (detexGetComponentPrecision(detex_conversion_table[j].source_format) < min_precision)
1072           Переходит к следующей итерации — continue;
1073         Записывает в conversion[3] значение j
1074         Ветка препроцессора — #ifdef TRACE_MATCH_CONVERSION
1075           Вызывает printf("Trying conversion ( %d ? ? %d )\n", conversion[0], conversion[3])
1078         Цикл — for (int k = 0; k < NU_CONVERSION_TYPES; k++)
1080           Если (detex_conversion_table[k].source_format == detex_conversion_table[i].target_format)
1083             Если (detexGetNumberOfComponents(detex_conversion_table[k].target_format) < min_components)
1084               Переходит к следующей итерации — continue;
1086             Если (detexGetComponentPrecision(detex_conversion_table[k].target_format) < min_precision)
1087               Переходит к следующей итерации — continue;
1088             Записывает в conversion[1] значение k
1089             Ветка препроцессора — #ifdef TRACE_MATCH_CONVERSION
1090               Вызывает printf("Trying conversion ( %d %d ? %d )\n", conversion[0], conversion[1], conversion[3])
1093             Цикл — for (int l = 0; l < NU_CONVERSION_TYPES; l++)\
1095               Если (detex_conversion_table[l].target_format == detex_conversion_table[j].source_format && detex_conversion_table[l].source_format == detex_conversion_table[k].target_format)
1097                 Записывает в conversion[2] значение l
1098                 Вызывает CacheResult(source_pixel_format, target_pixel_format, 4, conversion)
1099                 Возвращает 4
1107 Возвращает -1
```

<a id="sym-1607843"></a>

## InitTemporaryPixelBuffers

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 1120 · function

```
void InitTemporaryPixelBuffers(TempPixelBufferInfo * info)
```

Выполняет присваивание info->nu_buffers из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1120–1123

```
1122 Записывает в info->nu_buffers значение 0
```

<a id="sym-1607844"></a>

## AllocateTemporaryPixelBuffer

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 1125 · function

```
uint8_t * AllocateTemporaryPixelBuffer(TempPixelBufferInfo * info,uint32_t size)
```

AST · строки 1125–1133

```
1127 Если (info->nu_buffers == DETEX_MAX_TEMP_PIXEL_BUFFERS)
1128   Возвращает NULL
1129 Объявляет — uint8_t *buffer = (uint8_t *)malloc(size);
1130 Записывает в info->pixel_buffer[info->nu_buffers] значение buffer
1131 Операция — info->nu_buffers++
1132 Возвращает buffer
```

<a id="sym-1607845"></a>

## FreeTemporaryPixelBuffers

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 1135 · function

```
void FreeTemporaryPixelBuffers(TempPixelBufferInfo * info)
```

AST · строки 1135–1141

```
1137 Цикл — for (int i = 0; i < info->nu_buffers; i++)
1139   Вызывает free(info->pixel_buffer[i])
```

<a id="sym-1607846"></a>

## detexConvertPixels

Source/ThirdParty/Android/detex/AndroidETCConvert.cpp, строка 1148 · function

```
bool detexConvertPixels(uint8_t * DETEX_RESTRICT source_pixel_buffer,uint32_t nu_pixels,uint32_t source_pixel_format,uint8_t * DETEX_RESTRICT target_pixel_buffer,uint32_t target_pixel_format)
```

AST · строки 1148–1238

```
1152 Если (source_pixel_format == target_pixel_format)
1154   Если (target_pixel_buffer != NULL)
1156     Вызывает memcpy(target_pixel_buffer, source_pixel_buffer, nu_pixels * detexGetPixelSize(source_pixel_format))
1158   Возвращает true
1160 Объявляет — uint32_t conversion[4];
1161 Объявляет — int nu_conversions = detexMatchConversion(source_pixel_format, target_pixel_format, conversion);
1162 Если (nu_conversions < 0)
1164   Вызывает detexSetErrorMessage("detexConvertPixels: Unable to find conversion path")
1165   Возвращает false
1168 Объявляет — int nu_non_in_place_conversions = 0;
1169 Объявляет — int last_non_in_place_conversion = -1;
1170 Объявляет — int first_non_in_place_conversion = -1;
1171 Цикл — for (int i = 0; i < nu_conversions; i++)
1173   Если (detexGetPixelSize(detex_conversion_table[conversion[i]].source_format) != detexGetPixelSize(detex_conversion_table[conversion[i]].target_format))
1175     Операция — nu_non_in_place_conversions++
1176     Записывает в last_non_in_place_conversion значение i
1177     Если (first_non_in_place_conversion < 0)
1179       Записывает в first_non_in_place_conversion значение i
1183 Если (target_pixel_buffer == NULL && nu_non_in_place_conversions > 0)
1185   Вызывает detexSetErrorMessage("Unable to find in-place conversion path")
1186   Возвращает false
1189 Объявляет — TempPixelBufferInfo temp_pixel_buffer_info;
1190 Вызывает InitTemporaryPixelBuffers(&temp_pixel_buffer_info)
1191 Если (first_non_in_place_conversion > 0)
1195   Объявляет — uint8_t *temp_pixel_buffer = AllocateTemporaryPixelBuffer(&temp_pixel_buffer_info, detexGetPixelSize(source_pixel_format) * nu_pixels);
1196   Вызывает memcpy(temp_pixel_buffer, source_pixel_buffer, detexGetPixelSize(source_pixel_format) * nu_pixels)
1197   Записывает в source_pixel_buffer значение temp_pixel_buffer
1199 Если (target_pixel_buffer != NULL && nu_non_in_place_conversions == 0)
1203   Вызывает memcpy(target_pixel_buffer, source_pixel_buffer, detexGetPixelSize(source_pixel_format) * nu_pixels)
1204   Записывает в source_pixel_buffer значение target_pixel_buffer
1206 Цикл — for (int i = 0; i < nu_conversions; i++)
1208   Если (detexGetPixelSize(detex_conversion_table[conversion[i]].source_format) == detexGetPixelSize(detex_conversion_table[conversion[i]].target_format))
1211     Вызывает detex_conversion_table[conversion[i]].conversion_func(source_pixel_buffer, nu_pixels, NULL)
1213   Иначе
1215     Если (i == last_non_in_place_conversion)
1217       Вызывает detex_conversion_table[conversion[i]].conversion_func(source_pixel_buffer, nu_pixels, target_pixel_buffer)
1218       Записывает в source_pixel_buffer значение target_pixel_buffer
1220     Иначе
1222       Объявляет — uint8_t *temp_pixel_buffer = AllocateTemporaryPixelBuffer(&temp_pixel_buffer_info, nu_pixels * detexGetPixelSize(detex_conversion_table[conversion[i]].target_format));
1223       Если (temp_pixel_buffer == NULL)
1226         Вызывает detexSetErrorMessage("detexConvertPixels: Too many temporary buffers needed")
1227         Вызывает FreeTemporaryPixelBuffers(&temp_pixel_buffer_info)
1228         Возвращает false
1230       Вызывает detex_conversion_table[conversion[i]].conversion_func(source_pixel_buffer, nu_pixels, temp_pixel_buffer)
1231       Записывает в source_pixel_buffer значение temp_pixel_buffer
1236 Вызывает FreeTemporaryPixelBuffers(&temp_pixel_buffer_info)
1237 Возвращает true
```

<a id="sym-1607847"></a>

## singles2halfp

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 107 · function

```
DETEX_INLINE_ONLY void singles2halfp(void * DETEX_RESTRICT target,void * DETEX_RESTRICT source,int numel)
```

AST · строки 107–184

```
109 Объявляет — uint16_t *hp = (uint16_t *) target;
110 Объявляет — uint32_t *xp = (uint32_t *) source;
111 Объявляет — uint16_t hs, he, hm;
112 Объявляет — uint32_t x, xs, xe, xm;
113 Объявляет — int hes;
114 Ветка препроцессора — #if 0
115   Объявляет — static int next;
116   Объявляет — static int checkieee = 1;
117   Объявляет — double one = 1.0;
118   Объявляет — uint32_t *ip;
120   Если ( checkieee )
121     Записывает в ip значение (uint32_t *) &one
122     Если ( *ip )
123       Записывает в next значение 0
124     Иначе
125       Записывает в next значение 1
126       Операция — ip++
128     Если ( *ip != 0x3FF00000u )
129       Возвращает 1
131     Если ( sizeof(int16_t) != 2 || sizeof(int32_t) != 4 )
132       Возвращает 1
134     Записывает в checkieee значение 0
137   Если ( source == NULL || target == NULL )
138     Возвращает 0
142 Цикл с условием — while( numel-- )
143   Записывает в x значение *xp++
144   Если ( (x & 0x7FFFFFFFu) == 0 )
145     Записывает в *hp++ значение (uint16_t) (x >> 16)
146   Иначе
147     Записывает в xs значение x & 0x80000000u
148     Записывает в xe значение x & 0x7F800000u
149     Записывает в xm значение x & 0x007FFFFFu
150     Если ( xe == 0 )
151       Записывает в *hp++ значение (uint16_t) (xs >> 16)
152     Иначе
152       Если ( xe == 0x7F800000u )
153         Если ( xm == 0 )
154           Записывает в *hp++ значение (uint16_t) ((xs >> 16) | 0x7C00u)
155         Иначе
156           Записывает в *hp++ значение (uint16_t) 0xFE00u
158       Иначе
159         Записывает в hs значение (uint16_t) (xs >> 16)
160         Записывает в hes значение ((int)(xe >> 23)) - 127 + 15
161         Если ( hes >= 0x1F )
162           Записывает в *hp++ значение (uint16_t) ((xs >> 16) | 0x7C00u)
163         Иначе
163           Если ( hes <= 0 )
164             Если ( (14 - hes) > 24 )
165               Записывает в hm значение (uint16_t) 0u
166             Иначе
167               Обновляет xm операцией |= с 0x00800000u
168               Записывает в hm значение (uint16_t) (xm >> (14 - hes))
169               Если ( (xm >> (13 - hes)) & 0x00000001u )
170                 Обновляет hm операцией += с (uint16_t) 1u
172             Записывает в *hp++ значение (hs | hm)
173           Иначе
174             Записывает в he значение (uint16_t) (hes << 10)
175             Записывает в hm значение (uint16_t) (xm >> 13)
176             Если ( xm & 0x00001000u )
177               Записывает в *hp++ значение (hs | he | hm) + (uint16_t) 1u
178             Иначе
179               Записывает в *hp++ значение (hs | he | hm)
```

<a id="sym-1607848"></a>

## halfp2singles

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 201 · function

```
DETEX_INLINE_ONLY void halfp2singles(void * DETEX_RESTRICT target,void * DETEX_RESTRICT source,int numel)
```

AST · строки 201–280

```
203 Объявляет — uint16_t *hp = (uint16_t *) source;
204 Объявляет — uint32_t *xp = (uint32_t *) target;
205 Объявляет — uint16_t h, hs, he, hm;
206 Объявляет — uint32_t xs, xe, xm;
207 Объявляет — int32_t xes;
208 Объявляет — int e;
209 Ветка препроцессора — #if 0
210   Объявляет — static int next;
211   Объявляет — static int checkieee = 1;
212   Объявляет — double one = 1.0;
213   Объявляет — uint32_t *ip;
215   Если ( checkieee )
216     Записывает в ip значение (uint32_t *) &one
217     Если ( *ip )
218       Записывает в next значение 0
219     Иначе
220       Записывает в next значение 1
221       Операция — ip++
223     Если ( *ip != 0x3FF00000u )
224       Возвращает 1
226     Если ( sizeof(int16_t) != 2 || sizeof(int32_t) != 4 )
227       Возвращает 1
229     Записывает в checkieee значение 0
232   Если ( source == NULL || target == NULL )
233     Возвращает 0
236 Цикл с условием — while( numel-- )
238   Записывает в h значение *hp++
239   Если ( (h & 0x7FFFu) == 0 )
241     Записывает в *xp++ значение ((uint32_t) h) << 16
242   Иначе
244     Записывает в hs значение h & 0x8000u
245     Записывает в he значение h & 0x7C00u
246     Записывает в hm значение h & 0x03FFu
247     Если ( he == 0 )
248       Записывает в e значение -1
249       Тело цикла — do
251         Операция — e++
252         Обновляет hm операцией <<= с 1
249       Условие продолжения — ( (hm & 0x0400u) == 0 )
254       Записывает в xs значение ((uint32_t) hs) << 16
255       Записывает в xes значение ((int32_t) (he >> 10)) - 15 + 127 - e
256       Записывает в xe значение (uint32_t) (xes << 23)
257       Записывает в xm значение ((uint32_t) (hm & 0x03FFu)) << 13
258       Записывает в *xp++ значение (xs | xe | xm)
260     Иначе
260       Если ( he == 0x7C00u )
262         Если ( hm == 0 )
264           Записывает в *xp++ значение (((uint32_t) hs) << 16) | ((uint32_t) 0x7F800000u)
265         Иначе
267           Записывает в *xp++ значение (uint32_t) 0xFFC00000u
270       Иначе
272         Записывает в xs значение ((uint32_t) hs) << 16
273         Записывает в xes значение ((int32_t) (he >> 10)) - 15 + 127
274         Записывает в xe значение (uint32_t) (xes << 23)
275         Записывает в xm значение ((uint32_t) hm) << 13
276         Записывает в *xp++ значение (xs | xe | xm)
```

<a id="sym-1607849"></a>

## detexClamp0To1

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 283 · function

```
DETEX_INLINE_ONLY float detexClamp0To1(float f)
```

AST · строки 283–291

```
285 Если (f < 0.0f)
286   Возвращает 0.0f
287 Иначе
287   Если (f > 1.0f)
288     Возвращает 1.0f
289   Иначе
290     Возвращает f
```

<a id="sym-1607850"></a>

## detexCalculateHalfFloatTable

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 297 · function

```
void detexCalculateHalfFloatTable()
```

AST · строки 297–305

```
299 Записывает в detex_half_float_table значение (float *)malloc(65536 * sizeof(float))
300 Объявляет — uint16_t *hf_buffer = (uint16_t *)malloc(65536 * sizeof(uint16_t));
301 Цикл — for (int i = 0; i <= 0xFFFF; i++)
302   Записывает в hf_buffer[i] значение i
303 Вызывает halfp2singles(detex_half_float_table, hf_buffer, 65536)
304 Вызывает free(hf_buffer)
```

<a id="sym-1607851"></a>

## detexValidateHalfFloatTable

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 309 · function

```
void detexValidateHalfFloatTable()
```

AST · строки 309–315

```
312 Если (detex_half_float_table == NULL)
313   Вызывает detexCalculateHalfFloatTable()
```

<a id="sym-1607852"></a>

## detexConvertHalfFloatToFloat

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 319 · function

```
void detexConvertHalfFloatToFloat(uint16_t * source_buffer,int n,float * target_buffer)
```

AST · строки 319–324

```
321 Вызывает detexValidateHalfFloatTable()
322 Цикл — for (int i = 0; i < n; i++)
323   Записывает в target_buffer[i] значение detexGetFloatFromHalfFloat(source_buffer[i])
```

<a id="sym-1607853"></a>

## detexConvertFloatToHalfFloat

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 326 · function

```
void detexConvertFloatToHalfFloat(float * source_buffer,int n,uint16_t * target_buffer)
```

Передаёт управление singles2halfp с аргументами target_buffer, source_buffer, n. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает singles2halfp(target_buffer, source_buffer, n)
```

<a id="sym-1607854"></a>

## ValidateGammaCorrectedHalfFloatTable

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 332 · function

```
void ValidateGammaCorrectedHalfFloatTable(float gamma)
```

AST · строки 332–347

```
334 Если (detex_gamma_corrected_half_float_table != NULL && detex_corrected_half_float_table_gamma == gamma)
336   Завершает вызов без значения
337 Если (detex_gamma_corrected_half_float_table == NULL)
338   Записывает в detex_gamma_corrected_half_float_table значение (float*)malloc(65536 * sizeof(float))
339 Объявляет — float *float_table = detex_gamma_corrected_half_float_table;
340 Вызывает detexValidateHalfFloatTable()
341 Вызывает memcpy(float_table, detex_half_float_table, 65536 * sizeof(float))
342 Цикл — for (int i = 0; i <= 0xFFFF; i++)
343   Если (float_table[i] >= 0.0f)
344     Записывает в float_table[i] значение powf(float_table[i], 1.0f / gamma)
345   Иначе
346     Записывает в float_table[i] значение -powf(-float_table[i], 1.0f / gamma)
```

<a id="sym-1607855"></a>

## detexConvertNormalizedHalfFloatToUInt16

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 350 · function

```
void detexConvertNormalizedHalfFloatToUInt16(uint16_t * buffer,int n)
```

AST · строки 350–360

```
352 Вызывает detexValidateHalfFloatTable()
353 Вызывает fesetround(FE_DOWNWARD)
354 Цикл — for (int i = 0; i < n; i++)
356   Объявляет — float f = detexGetFloatFromHalfFloat(buffer[i]);
357   Объявляет — int u = lrintf(detexClamp0To1(f) * 65535.0f + 0.5f);
358   Записывает в buffer[i] значение (uint16_t)u
```

<a id="sym-1607856"></a>

## detexConvertNormalizedFloatToUInt16

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 363 · function

```
void detexConvertNormalizedFloatToUInt16(float * DETEX_RESTRICT source_buffer,int n,uint16_t * DETEX_RESTRICT target_buffer)
```

AST · строки 363–371

```
365 Вызывает fesetround(FE_DOWNWARD)
366 Цикл — for (int i = 0; i < n; i++)
368   Объявляет — int u = lrintf(detexClamp0To1(source_buffer[i]) * 65535.0f + 0.5f);
369   Записывает в target_buffer[i] значение (uint16_t)u
```

<a id="sym-1607857"></a>

## detexConvertHDRHalfFloatToUInt16Gamma1

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 374 · function

```
DETEX_INLINE_ONLY void detexConvertHDRHalfFloatToUInt16Gamma1(uint16_t * buffer,int n)
```

AST · строки 374–397

```
376 Вызывает detexValidateHalfFloatTable()
377 Объявляет — float range_min = detex_gamma_range_min;
378 Объявляет — float range_max = detex_gamma_range_max;
379 Вызывает fesetround(FE_DOWNWARD)
380 Если (range_min == 0.0f && range_max == 1.0f)
382   Цикл — for (int i = 0; i < n; i++)
384     Объявляет — float f = detexGetFloatFromHalfFloat(buffer[i]);
385     Объявляет — int u = lrintf(detexClamp0To1(f) * 65535.0f + 0.5f);
386     Записывает в buffer[i] значение (uint16_t)u
388   Завершает вызов без значения
390 Объявляет — float factor = 1.0f / (range_max - range_min);
391 Цикл — for (int i = 0; i < n; i++)
393   Объявляет — float f = detexGetFloatFromHalfFloat(buffer[i]);
394   Объявляет — int u = lrintf(detexClamp0To1((f - range_min) * factor) * 65535.0f + 0.5f);
395   Записывает в buffer[i] значение (uint16_t)u
```

<a id="sym-1607858"></a>

## detexConvertHDRHalfFloatToUInt16SpecialGamma

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 399 · function

```
DETEX_INLINE_ONLY void detexConvertHDRHalfFloatToUInt16SpecialGamma(uint16_t * buffer,int n)
```

AST · строки 399–422

```
401 Объявляет — float gamma = detex_gamma;
402 Объявляет — float range_min = detex_gamma_range_min;
403 Объявляет — float range_max = detex_gamma_range_max;
404 Вызывает ValidateGammaCorrectedHalfFloatTable(gamma)
405 Объявляет — float *corrected_half_float_table = detex_gamma_corrected_half_float_table;
406 Объявляет — float corrected_range_min, corrected_range_max;
407 Если (range_min >= 0.0f)
408   Записывает в corrected_range_min значение powf(range_min, 1.0f / gamma)
409 Иначе
410   Записывает в corrected_range_min значение -powf(-range_min, 1.0f / gamma)
411 Если (range_max >= 0.0f)
412   Записывает в corrected_range_max значение powf(range_max, 1.0f / gamma)
413 Иначе
414   Записывает в corrected_range_max значение -powf(-range_max, 1.0f / gamma)
415 Объявляет — float factor = 1.0f / (corrected_range_max - corrected_range_min);
416 Цикл — for (int i = 0; i < n; i++)
418   Объявляет — float f = corrected_half_float_table[buffer[i]];
419   Объявляет — int u = lrintf(detexClamp0To1((f - corrected_range_min) * factor) * 65535.0f + 0.5f);
420   Записывает в buffer[i] значение (uint16_t)u
```

<a id="sym-1607859"></a>

## detexConvertHDRHalfFloatToUInt16

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 424 · function

```
void detexConvertHDRHalfFloatToUInt16(uint16_t * buffer,int n)
```

AST · строки 424–430

```
426 Если (detex_gamma == 1.0f)
427   Вызывает detexConvertHDRHalfFloatToUInt16Gamma1(buffer, n)
428 Иначе
429   Вызывает detexConvertHDRHalfFloatToUInt16SpecialGamma(buffer, n)
```

<a id="sym-1607860"></a>

## detexConvertHDRFloatToFloatGamma1

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 432 · function

```
DETEX_INLINE_ONLY void detexConvertHDRFloatToFloatGamma1(float * buffer,int n)
```

AST · строки 432–452

```
434 Объявляет — float range_min = detex_gamma_range_min;
435 Объявляет — float range_max = detex_gamma_range_max;
436 Вызывает fesetround(FE_DOWNWARD)
437 Если (range_min == 0.0f && range_max == 1.0f)
439   Цикл — for (int i = 0; i < n; i++)
441     Объявляет — float f = buffer[i];
442     Записывает в buffer[i] значение detexClamp0To1(f)
444   Завершает вызов без значения
446 Объявляет — float factor = 1.0f / (range_max - range_min);
447 Цикл — for (int i = 0; i < n; i++)
449   Объявляет — float f = buffer[i];
450   Записывает в buffer[i] значение detexClamp0To1((f - range_min) * factor)
```

<a id="sym-1607861"></a>

## detexConvertHDRFloatToFloatSpecialGamma

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 454 · function

```
DETEX_INLINE_ONLY void detexConvertHDRFloatToFloatSpecialGamma(float * buffer,int n)
```

AST · строки 454–474

```
456 Объявляет — float gamma = detex_gamma;
457 Объявляет — float range_min = detex_gamma_range_min;
458 Объявляет — float range_max = detex_gamma_range_max;
459 Объявляет — float corrected_range_min, corrected_range_max;
460 Если (range_min >= 0.0f)
461   Записывает в corrected_range_min значение powf(range_min, 1.0f / gamma)
462 Иначе
463   Записывает в corrected_range_min значение -powf(-range_min, 1.0f / gamma)
464 Если (range_max >= 0.0f)
465   Записывает в corrected_range_max значение powf(range_max, 1.0f / gamma)
466 Иначе
467   Записывает в corrected_range_max значение -powf(-range_max, 1.0f / gamma)
468 Объявляет — float factor = 1.0f / (corrected_range_max - corrected_range_min);
469 Цикл — for (int i = 0; i < n; i++)
471   Объявляет — float f = buffer[i];
472   Записывает в buffer[i] значение detexClamp0To1((f - corrected_range_min) * factor)
```

<a id="sym-1607862"></a>

## detexConvertHDRFloatToFloat

Source/ThirdParty/Android/detex/AndroidETCHalfFloat.cpp, строка 476 · function

```
void detexConvertHDRFloatToFloat(float * buffer,int n)
```

AST · строки 476–482

```
478 Если (detex_gamma == 1.0f)
479   Вызывает detexConvertHDRFloatToFloatGamma1(buffer, n)
480 Иначе
481   Вызывает detexConvertHDRFloatToFloatSpecialGamma(buffer, n)
```

<a id="sym-1607863"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1607864"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gcreate_addr_space.c, строка 32 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 32–59

```
34 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
35   Возвращает NULL
36   Ветка препроцессора — #else
37     Объявляет — unw_addr_space_t as;
40     Если (byte_order != 0 && byte_order_is_valid(byte_order) == 0)
41       Возвращает NULL
43     Записывает в as значение malloc (sizeof (*as))
44     Если (!as)
45       Возвращает NULL
47     Вызывает memset (as, 0, sizeof (*as))
49     Записывает в as->acc значение *a
52     Если (byte_order == 0 || byte_order == UNW_LITTLE_ENDIAN)
53       Записывает в as->big_endian значение 0
54     Иначе
55       Записывает в as->big_endian значение 1
57     Возвращает as
```

<a id="sym-1607865"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gget_proc_info.c, строка 28 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 28–39

```
30 Объявляет — struct cursor *c = (struct cursor *) cursor;
31 Объявляет — int ret;
33 Записывает в ret значение dwarf_make_proc_info (&c->dwarf)
34 Если (ret < 0)
35   Возвращает ret
37 Записывает в *pi значение c->dwarf.pi
38 Возвращает 0
```

<a id="sym-1607866"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gget_save_loc.c, строка 30 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 30–100

```
32 Объявляет — struct cursor *c = (struct cursor *) cursor;
33 Объявляет — dwarf_loc_t loc;
35 Выбор ветви — switch (reg)
37   Ветка UNW_AARCH64_X0
38   Ветка UNW_AARCH64_X1
39   Ветка UNW_AARCH64_X2
40   Ветка UNW_AARCH64_X3
41   Ветка UNW_AARCH64_X4
42   Ветка UNW_AARCH64_X5
43   Ветка UNW_AARCH64_X6
44   Ветка UNW_AARCH64_X7
45   Ветка UNW_AARCH64_X8
46   Ветка UNW_AARCH64_X9
47   Ветка UNW_AARCH64_X10
48   Ветка UNW_AARCH64_X11
49   Ветка UNW_AARCH64_X12
50   Ветка UNW_AARCH64_X13
51   Ветка UNW_AARCH64_X14
52   Ветка UNW_AARCH64_X15
53   Ветка UNW_AARCH64_X16
54   Ветка UNW_AARCH64_X17
55   Ветка UNW_AARCH64_X18
56   Ветка UNW_AARCH64_X19
57   Ветка UNW_AARCH64_X20
58   Ветка UNW_AARCH64_X21
59   Ветка UNW_AARCH64_X22
60   Ветка UNW_AARCH64_X23
61   Ветка UNW_AARCH64_X24
62   Ветка UNW_AARCH64_X25
63   Ветка UNW_AARCH64_X26
64   Ветка UNW_AARCH64_X27
65   Ветка UNW_AARCH64_X28
66   Ветка UNW_AARCH64_X29
67   Ветка UNW_AARCH64_X30
68   Ветка UNW_AARCH64_SP
69   Ветка UNW_AARCH64_PC
70   Ветка UNW_AARCH64_PSTATE
71     Записывает в loc значение c->dwarf.loc[reg]
72     Выходит из ближайшего цикла или switch — break;
74   Ветка default
75     Записывает в loc значение DWARF_NULL_LOC
76     Выходит из ближайшего цикла или switch — break;
79 Вызывает memset (sloc, 0, sizeof (*sloc))
81 Если (DWARF_IS_NULL_LOC (loc))
83   Записывает в sloc->type значение UNW_SLT_NONE
84   Возвращает 0
87 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
88   Если (DWARF_IS_REG_LOC (loc))
90     Записывает в sloc->type значение UNW_SLT_REG
91     Записывает в sloc->u.regnum значение DWARF_GET_LOC (loc)
93   Фрагмент с неоднозначным синтаксисом — else
96 Записывает в sloc->type значение UNW_SLT_MEMORY
97 Записывает в sloc->u.addr значение DWARF_GET_LOC (loc)
99 Возвращает 0
```

<a id="sym-1607867"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gglobal.c, строка 30 · prototype

```
HIDDEN define_lock(aarch64_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607868"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gglobal.c, строка 34 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 34–59

```
36 Объявляет — intrmask_t saved_mask;
38 Вызывает sigfillset (&unwi_full_mask)
40 Вызывает lock_acquire (&aarch64_lock, saved_mask)
42 Если (atomic_load(&tdep_init_done))
44   Переходит к метке — goto out;
46 Вызывает mi_init ()
48 Вызывает dwarf_init ()
50 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
51   Вызывает tdep_init_mem_validate ()
53   Вызывает aarch64_local_addr_space_init ()
55 Вызывает atomic_store(&tdep_init_done, 1)
57 Операция — out: lock_release (&aarch64_lock, saved_mask);
```

<a id="sym-1607869"></a>

## uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 47 · function

```
void * uc_addr(unw_tdep_context_t * uc,int reg)
```

AST с фрагментами · строки 47–63

```
49 Если (reg >= UNW_AARCH64_X0 && reg < UNW_AARCH64_V0)
49   Операция — 
50 Ветка препроцессора — #if defined(__FreeBSD__)
51   Возвращает &uc->uc_mcontext.mc_gpregs.gp_x[reg]
52   Ветка препроцессора — #else
53     Возвращает &uc->uc_mcontext.regs[reg]
55 Объявляет — else if (reg >= UNW_AARCH64_V0 && reg <= UNW_AARCH64_V31)
56 Ветка препроцессора — #if defined(__FreeBSD__)
57   Возвращает &GET_FPCTX(uc)->uc_mcontext.mc_fpregs.fp_q[reg - UNW_AARCH64_V0]
58   Ветка препроцессора — #else
59     Возвращает &GET_FPCTX(uc)->vregs[reg - UNW_AARCH64_V0]
61 Объявляет — else return NULL;
```

<a id="sym-1607870"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 68 · function

```
HIDDEN void * tdep_uc_addr(unw_tdep_context_t * uc,int reg)
```

AST · строки 68–71

```
70 Возвращает uc_addr (uc, reg)
```

<a id="sym-1607871"></a>

## put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 76 · function

```
void put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 76–79

```
77 Пустое тело функции.
```

<a id="sym-1607872"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 82 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 82–93

```
85 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
86   Операция — # pragma weak _U_dyn_info_list_addr
87   Если (!_U_dyn_info_list_addr)
88     Возвращает -UNW_ENOINFO
91 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
92 Возвращает 0
```

<a id="sym-1607873"></a>

## do_pipe2

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 100 · function

```
void do_pipe2(int pipefd[2])
```

AST · строки 100–103

```
102 Вызывает pipe2 (pipefd, O_CLOEXEC | O_NONBLOCK)
```

<a id="sym-1607874"></a>

## set_pipe_flags

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 106 · function

```
void set_pipe_flags(int fd)
```

AST · строки 106–116

```
108 Объявляет — int fd_flags = fcntl (fd, F_GETFD, 0);
109 Объявляет — int status_flags = fcntl (fd, F_GETFL, 0);
111 Обновляет fd_flags операцией |= с FD_CLOEXEC
112 Вызывает fcntl (fd, F_SETFD, fd_flags)
114 Обновляет status_flags операцией |= с O_NONBLOCK
115 Вызывает fcntl (fd, F_SETFL, status_flags)
```

<a id="sym-1607875"></a>

## do_pipe2

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 119 · function

```
void do_pipe2(int pipefd[2])
```

AST · строки 119–124

```
121 Вызывает pipe (pipefd)
122 Вызывает set_pipe_flags(pipefd[0])
123 Вызывает set_pipe_flags(pipefd[1])
```

<a id="sym-1607876"></a>

## open_pipe

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 128 · function

```
void open_pipe(void)
```

AST · строки 128–136

```
130 Если (mem_validate_pipe[0] != -1)
131   Вызывает close (mem_validate_pipe[0])
132 Если (mem_validate_pipe[1] != -1)
133   Вызывает close (mem_validate_pipe[1])
135 Вызывает do_pipe2 (mem_validate_pipe)
```

<a id="sym-1607877"></a>

## write_validate

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 140 · function

```
ALWAYS_INLINE int write_validate(void * addr)
```

AST · строки 140–166

```
142 Объявляет — int ret = -1;
143 Объявляет — ssize_t bytes = 0;
145 Тело цикла — do
147   Объявляет — char buf;
148   Записывает в bytes значение read (mem_validate_pipe[0], &buf, 1)
145 Условие продолжения — ( errno == EINTR )
152 Объявляет — int valid_read = (bytes > 0 || errno == EAGAIN || errno == EWOULDBLOCK);
153 Если (!valid_read)
156   Вызывает open_pipe ()
159 Тело цикла — do
161   Записывает в ret значение write (mem_validate_pipe[1], addr, 1)
159 Условие продолжения — ( errno == EINTR )
165 Возвращает ret
```

<a id="sym-1607878"></a>

## msync_validate

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 169 · function

```
int msync_validate(void * addr,size_t len)
```

AST · строки 169–177

```
171 Если (msync (addr, len, MS_ASYNC) != 0)
173   Возвращает -1
176 Возвращает write_validate (addr)
```

<a id="sym-1607879"></a>

## mincore_validate

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 180 · function

```
int mincore_validate(void * addr,size_t len)
```

AST · строки 180–192

```
182 Объявляет — unsigned char mvec[2];
186 Если (mincore (addr, len, (unsigned char *)mvec) != 0)
188   Возвращает -1
191 Возвращает write_validate (addr)
```

<a id="sym-1607880"></a>

## tdep_init_mem_validate

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 200 · function

```
HIDDEN void tdep_init_mem_validate(void)
```

AST с фрагментами · строки 200–225

```
202 Вызывает open_pipe ()
204 Ветка препроцессора — #ifdef HAVE_MINCORE
205   Объявляет — unsigned char present = 1;
206   Объявляет — size_t len = unw_page_size;
207   Объявляет — unw_word_t addr = uwn_page_start((unw_word_t)&present);
208   Объявляет — unsigned char mvec[1];
209   Объявляет — int ret;
210   Цикл с условием — while ((ret = mincore((void *)addr, len, (unsigned char *)mvec)) == -1 && errno == EAGAIN)
214   Если (ret == 0)
216     Вызывает Debug(1, "using mincore to validate memory\n")
217     Записывает в mem_validate_func значение mincore_validate
219   Фрагмент с неоднозначным синтаксисом — else
222 Вызывает Debug(1, "using msync to validate memory\n")
223 Записывает в mem_validate_func значение msync_validate
```

<a id="sym-1607881"></a>

## is_cached_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 235 · function

```
int is_cached_valid_mem(unw_word_t addr)
```

AST · строки 235–244

```
237 Объявляет — int i;
238 Цикл — for (i = 0; i < NLGA; i++)
240   Если (addr == last_good_addr[i])
241     Возвращает 1
243 Возвращает 0
```

<a id="sym-1607882"></a>

## cache_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 247 · function

```
void cache_valid_mem(unw_word_t addr)
```

AST · строки 247–263

```
249 Объявляет — int i, victim;
250 Записывает в victim значение lga_victim
251 Цикл — for (i = 0; i < NLGA; i++)
252   Если (last_good_addr[victim] == 0)
253     Записывает в last_good_addr[victim] значение addr
254     Завершает вызов без значения
256   Записывает в victim значение (victim + 1) % NLGA
260 Записывает в last_good_addr[victim] значение addr
261 Записывает в victim значение (victim + 1) % NLGA
262 Записывает в lga_victim значение victim
```

<a id="sym-1607883"></a>

## is_cached_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 271 · function

```
int is_cached_valid_mem(unw_word_t addr)
```

AST · строки 271–280

```
273 Объявляет — int i;
274 Цикл — for (i = 0; i < NLGA; i++)
276   Если (addr == atomic_load(&last_good_addr[i]))
277     Возвращает 1
279 Возвращает 0
```

<a id="sym-1607884"></a>

## cache_valid_mem

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 283 · function

```
void cache_valid_mem(unw_word_t addr)
```

AST · строки 283–299

```
285 Объявляет — int i, victim;
286 Записывает в victim значение atomic_load(&lga_victim)
287 Объявляет — unw_word_t zero = 0;
288 Цикл — for (i = 0; i < NLGA; i++)
289   Если (atomic_compare_exchange_strong(&last_good_addr[victim], &zero, addr))
290     Завершает вызов без значения
292   Записывает в victim значение (victim + 1) % NLGA
296 Вызывает atomic_store(&last_good_addr[victim], addr)
297 Записывает в victim значение (victim + 1) % NLGA
298 Вызывает atomic_store(&lga_victim, victim)
```

<a id="sym-1607885"></a>

## validate_mem

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 303 · function

```
int validate_mem(unw_word_t addr)
```

AST · строки 303–322

```
305 Объявляет — size_t len;
307 Записывает в len значение unw_page_size
308 Записывает в addr значение uwn_page_start(addr)
310 Если (addr == 0)
311   Возвращает -1
313 Если (is_cached_valid_mem(addr))
314   Возвращает 0
316 Если (mem_validate_func ((void *) addr, len) == -1)
317   Возвращает -1
319 Вызывает cache_valid_mem(addr)
321 Возвращает 0
```

<a id="sym-1607886"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 325 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 325–355

```
328 Если (unlikely (write))
330   Вызывает Debug (16, "mem[%lx] <- %lx\n", addr, *val)
331   Записывает в *(unw_word_t *) addr значение *val
333 Иначе
340   Объявляет — struct cursor *c = (struct cursor *)arg;
342   Если (likely (c != NULL) && unlikely (c->validate) && unlikely (validate_mem (addr)))
344     Вызывает Debug (16, "mem[%016lx] -> invalid\n", addr)
346     Записывает в c->validate_fault значение 1
347     Записывает в c->validate_fault_addr значение addr
349     Возвращает -1
351   Записывает в *val значение *(unw_word_t *) addr
352   Вызывает Debug (16, "mem[%lx] -> %lx\n", addr, *val)
354 Возвращает 0
```

<a id="sym-1607887"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 358 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 358–385

```
361 Объявляет — unw_word_t *addr;
362 Объявляет — unw_tdep_context_t *uc = ((struct cursor *)arg)->uc;
364 Если (unw_is_fpreg (reg))
365   Переходит к метке — goto badreg;
367 Если (!(addr = uc_addr (uc, reg)))
368   Переходит к метке — goto badreg;
370 Если (write)
372   Записывает в *(unw_word_t *) addr значение *val
373   Вызывает Debug (12, "%s <- %lx\n", unw_regname (reg), *val)
375 Иначе
377   Записывает в *val значение *(unw_word_t *) addr
378   Вызывает Debug (12, "%s -> %lx\n", unw_regname (reg), *val)
380 Возвращает 0
382 Операция — badreg: Debug (1, "bad register number %u\n", reg);
384 Возвращает -UNW_EBADREG
```

<a id="sym-1607888"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 388 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 388–418

```
391 Объявляет — unw_tdep_context_t *uc = ((struct cursor *)arg)->uc;
392 Объявляет — unw_fpreg_t *addr;
394 Если (!unw_is_fpreg (reg))
395   Переходит к метке — goto badreg;
397 Если (!(addr = uc_addr (uc, reg)))
398   Переходит к метке — goto badreg;
400 Если (write)
402   Вызывает Debug (12, "%s <- %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
404   Записывает в *(unw_fpreg_t *) addr значение *val
406 Иначе
408   Записывает в *val значение *(unw_fpreg_t *) addr
409   Вызывает Debug (12, "%s -> %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
412 Возвращает 0
414 Операция — badreg: Debug (1, "bad register number %u\n", reg);
417 Возвращает -UNW_EBADREG
```

<a id="sym-1607889"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 421 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 421–426

```
425 Возвращает _Uelf64_get_proc_name (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1607890"></a>

## empty_ptrauth_mask

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 428 · function

```
unw_word_t empty_ptrauth_mask(unw_addr_space_t addr_space_unused,void * as_arg_unused)
```

AST · строки 428–431

```
430 Возвращает 0
```

<a id="sym-1607891"></a>

## aarch64_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 434 · function

```
HIDDEN void aarch64_local_addr_space_init(void)
```

AST · строки 434–449

```
436 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
437 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
438 Записывает в local_addr_space.acc.find_proc_info значение dwarf_find_proc_info
439 Записывает в local_addr_space.acc.put_unwind_info значение put_unwind_info
440 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
441 Записывает в local_addr_space.acc.access_mem значение access_mem
442 Записывает в local_addr_space.acc.access_reg значение access_reg
443 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
444 Записывает в local_addr_space.acc.resume значение aarch64_local_resume
445 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
446 Записывает в local_addr_space.acc.ptrauth_insn_mask значение empty_ptrauth_mask
447 Записывает в local_addr_space.big_endian значение target_is_big_endian()
448 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1607892"></a>

## unw_set_validate

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 458 · function

```
void unw_set_validate(unw_cursor_t * cursor,int v)
```

AST · строки 458–464

```
460 Объявляет — struct cursor *c = (struct cursor *)cursor;
461 Записывает в c->validate значение v
462 Записывает в c->validate_fault значение 0
463 Записывает в c->validate_fault_addr значение 0
```

<a id="sym-1607893"></a>

## unw_check_validate_fault

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 467 · function

```
int unw_check_validate_fault(unw_cursor_t * cursor)
```

AST · строки 467–470

```
469 Возвращает ((struct cursor *)cursor)->validate_fault
```

<a id="sym-1607894"></a>

## unw_get_validate_fault_addr

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit.c, строка 473 · function

```
unw_word_t unw_get_validate_fault_addr(unw_cursor_t * cursor)
```

AST · строки 473–476

```
475 Возвращает ((struct cursor *)cursor)->validate_fault_addr
```

<a id="sym-1607895"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit_local.c, строка 32 · function

```
int unw_init_local(unw_cursor_t * cursor,unw_context_t * uc)
```

AST · строки 32–35

```
34 Возвращает -UNW_EINVAL
```

<a id="sym-1607896"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit_local.c, строка 40 · function

```
int unw_init_local_common(unw_cursor_t * cursor,unw_context_t * uc,unsigned use_prev_instr)
```

AST · строки 40–59

```
42 Объявляет — struct cursor *c = (struct cursor *) cursor;
44 Если (!atomic_load(&tdep_init_done))
45   Вызывает tdep_init ()
47 Вызывает Debug (1, "(cursor=%p)\n", c)
49 Записывает в c->dwarf.as значение unw_local_addr_space
50 Записывает в c->dwarf.as_arg значение c
51 Записывает в c->uc значение uc
52 Записывает в c->validate значение 0
54 Записывает в c->validate_fault значение 0
55 Записывает в c->validate_fault_addr значение 0
58 Возвращает common_init (c, use_prev_instr)
```

<a id="sym-1607897"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit_local.c, строка 62 · function

```
int unw_init_local(unw_cursor_t * cursor,unw_context_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1607898"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit_local.c, строка 68 · function

```
int unw_init_local2(unw_cursor_t * cursor,unw_tdep_context_t * uc,int flag)
```

AST · строки 68–82

```
70 Если (!flag)
72   Возвращает unw_init_local_common(cursor, uc, 1)
74 Иначе
74   Если (flag == UNW_INIT_SIGNAL_FRAME)
76     Возвращает unw_init_local_common(cursor, uc, 0)
78   Иначе
80     Возвращает -UNW_EINVAL
```

<a id="sym-1607899"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Ginit_remote.c, строка 29 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 29–54

```
31 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
32   Возвращает -UNW_EINVAL
33   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
34     Объявляет — struct cursor *c = (struct cursor *) cursor;
36     Если (!atomic_load(&tdep_init_done))
37       Вызывает tdep_init ()
39     Вызывает Debug (1, "(cursor=%p)\n", c)
41     Записывает в c->dwarf.as значение as
42     Если (as == unw_local_addr_space)
44       Записывает в c->dwarf.as_arg значение c
45       Записывает в c->uc значение as_arg
47     Иначе
49       Записывает в c->dwarf.as_arg значение as_arg
50       Записывает в c->uc значение 0
52     Возвращает common_init (c, 0)
```

<a id="sym-1607900"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gis_signal_frame.c, строка 35 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 35–64

```
37 Ветка препроцессора — #ifdef __linux__
38   Объявляет — struct cursor *c = (struct cursor *) cursor;
39   Объявляет — unw_word_t w0, ip;
40   Объявляет — unw_addr_space_t as;
41   Объявляет — unw_accessors_t *a;
42   Объявляет — void *arg;
43   Объявляет — int ret;
45   Записывает в as значение c->dwarf.as
46   Записывает в a значение unw_get_accessors_int (as)
47   Записывает в arg значение c->dwarf.as_arg
49   Записывает в ip значение c->dwarf.ip
51   Записывает в ret значение (*a->access_mem) (as, ip, &w0, 0, arg)
52   Если (ret < 0)
53     Возвращает ret
56   Если (w0 != 0xd4000001d2801168)
57     Возвращает 0
59   Возвращает 1
61   Ветка препроцессора — #else
62     Возвращает -UNW_ENOINFO
```

<a id="sym-1607901"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1607902"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gregs.c, строка 30 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 30–110

```
33 Объявляет — dwarf_loc_t loc = DWARF_NULL_LOC;
34 Объявляет — unsigned int mask;
36 Выбор ветви — switch (reg)
38   Ветка UNW_AARCH64_X0
39   Ветка UNW_AARCH64_X1
40   Ветка UNW_AARCH64_X2
41   Ветка UNW_AARCH64_X3
42     Записывает в mask значение 1 << reg
43     Если (write)
45       Записывает в c->dwarf.eh_args[reg] значение *valp
46       Обновляет c->dwarf.eh_valid_mask операцией |= с mask
47       Возвращает 0
49     Иначе
49       Если ((c->dwarf.eh_valid_mask & mask) != 0)
51         Записывает в *valp значение c->dwarf.eh_args[reg]
52         Возвращает 0
54       Иначе
55         Записывает в loc значение c->dwarf.loc[reg]
56     Выходит из ближайшего цикла или switch — break;
58   Ветка UNW_AARCH64_X30
59     Если (write)
60       Записывает в c->dwarf.ip значение *valp
61   Ветка UNW_AARCH64_X4
62   Ветка UNW_AARCH64_X5
63   Ветка UNW_AARCH64_X6
64   Ветка UNW_AARCH64_X7
65   Ветка UNW_AARCH64_X8
66   Ветка UNW_AARCH64_X9
67   Ветка UNW_AARCH64_X10
68   Ветка UNW_AARCH64_X11
69   Ветка UNW_AARCH64_X12
70   Ветка UNW_AARCH64_X13
71   Ветка UNW_AARCH64_X14
72   Ветка UNW_AARCH64_X15
73   Ветка UNW_AARCH64_X16
74   Ветка UNW_AARCH64_X17
75   Ветка UNW_AARCH64_X18
76   Ветка UNW_AARCH64_X19
77   Ветка UNW_AARCH64_X20
78   Ветка UNW_AARCH64_X21
79   Ветка UNW_AARCH64_X22
80   Ветка UNW_AARCH64_X23
81   Ветка UNW_AARCH64_X24
82   Ветка UNW_AARCH64_X25
83   Ветка UNW_AARCH64_X26
84   Ветка UNW_AARCH64_X27
85   Ветка UNW_AARCH64_X28
86   Ветка UNW_AARCH64_X29
87   Ветка UNW_AARCH64_PC
88   Ветка UNW_AARCH64_PSTATE
89     Записывает в loc значение c->dwarf.loc[reg]
90     Выходит из ближайшего цикла или switch — break;
91   Ветка UNW_AARCH64_RA_SIGN_STATE
92     Вызывает Debug (1, "Reading from ra sign state not supported: %u\n", reg)
93     Возвращает -UNW_EBADREG
95   Ветка UNW_AARCH64_SP
96     Если (write)
97       Возвращает -UNW_EREADONLYREG
98     Записывает в *valp значение c->dwarf.cfa
99     Возвращает 0
101   Ветка default
102     Вызывает Debug (1, "bad register number %u\n", reg)
103     Возвращает -UNW_EBADREG
106 Если (write)
107   Возвращает dwarf_put (&c->dwarf, loc, *valp)
108 Иначе
109   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1607903"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gregs.c, строка 113 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 113–121

```
116 Объявляет — dwarf_loc_t loc = c->dwarf.loc[reg];
117 Если (write)
118   Возвращает dwarf_putfp (&c->dwarf, loc, *valp)
119 Иначе
120   Возвращает dwarf_getfp (&c->dwarf, loc, valp)
```

<a id="sym-1607904"></a>

## aarch64_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gresume.c, строка 33 · function

```
HIDDEN int aarch64_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 33–148

```
35 Ветка препроцессора — #ifdef __linux__
36   Объявляет — struct cursor *c = (struct cursor *) cursor;
37   Объявляет — unw_tdep_context_t *uc = c->uc;
39   Если (c->sigcontext_format == AARCH64_SCF_NONE)
43     Объявляет — unsigned long regs[24];
44     Записывает в regs[0] значение uc->uc_mcontext.regs[0]
45     Записывает в regs[1] значение uc->uc_mcontext.regs[1]
46     Записывает в regs[2] значение uc->uc_mcontext.regs[2]
47     Записывает в regs[3] значение uc->uc_mcontext.regs[3]
48     Записывает в regs[4] значение uc->uc_mcontext.regs[19]
49     Записывает в regs[5] значение uc->uc_mcontext.regs[20]
50     Записывает в regs[6] значение uc->uc_mcontext.regs[21]
51     Записывает в regs[7] значение uc->uc_mcontext.regs[22]
52     Записывает в regs[8] значение uc->uc_mcontext.regs[23]
53     Записывает в regs[9] значение uc->uc_mcontext.regs[24]
54     Записывает в regs[10] значение uc->uc_mcontext.regs[25]
55     Записывает в regs[11] значение uc->uc_mcontext.regs[26]
56     Записывает в regs[12] значение uc->uc_mcontext.regs[27]
57     Записывает в regs[13] значение uc->uc_mcontext.regs[28]
58     Записывает в regs[14] значение uc->uc_mcontext.regs[29]
59     Записывает в regs[15] значение uc->uc_mcontext.regs[30]
60     Записывает в regs[16] значение GET_FPCTX(uc)->vregs[8]
61     Записывает в regs[17] значение GET_FPCTX(uc)->vregs[9]
62     Записывает в regs[18] значение GET_FPCTX(uc)->vregs[10]
63     Записывает в regs[19] значение GET_FPCTX(uc)->vregs[11]
64     Записывает в regs[20] значение GET_FPCTX(uc)->vregs[12]
65     Записывает в regs[21] значение GET_FPCTX(uc)->vregs[13]
66     Записывает в regs[22] значение GET_FPCTX(uc)->vregs[14]
67     Записывает в regs[23] значение GET_FPCTX(uc)->vregs[15]
68     Объявляет — unsigned long sp = uc->uc_mcontext.sp;
70     Операция — struct regs_overlay { char x[sizeof(regs)]; }
74     Операция — __asm__ __volatile__ ( "mov x4, %0\n" "mov x5, %1\n" "ldp x0,  x1,  [x4]\n" "ldp x2,  x3,  [x4,16]\n" "ldp x19, x20, [x4,32]\n" "ldp x21, x22, [x4,48]\n" "ldp x23, x24, [x4,64]\n" "ldp x25, x26, [x4,80]\n" "ldp x27, x28, [x4,96]\n" "ldp x29, x30, [x4,112]\n" "ldp d8, d9,   [x4,128]\n" "ldp d10, d11, [x4,144]\n" "ldp d12, d13, [x4,160]\n" "ldp d14, d15, [x4,176]\n" "mov sp, x5\n" "ret \n" : : "r" (regs), "r" (sp), "m" (*(struct regs_overlay *)regs) )
97   Иначе
99     Объявляет — struct sigcontext *sc = (struct sigcontext *) c->sigcontext_addr;
101     Если (c->dwarf.eh_valid_mask & 0x1)
101       Записывает в sc->regs[0] значение c->dwarf.eh_args[0]
102     Если (c->dwarf.eh_valid_mask & 0x2)
102       Записывает в sc->regs[1] значение c->dwarf.eh_args[1]
103     Если (c->dwarf.eh_valid_mask & 0x4)
103       Записывает в sc->regs[2] значение c->dwarf.eh_args[2]
104     Если (c->dwarf.eh_valid_mask & 0x8)
104       Записывает в sc->regs[3] значение c->dwarf.eh_args[3]
106     Записывает в sc->regs[4] значение uc->uc_mcontext.regs[4]
107     Записывает в sc->regs[5] значение uc->uc_mcontext.regs[5]
108     Записывает в sc->regs[6] значение uc->uc_mcontext.regs[6]
109     Записывает в sc->regs[7] значение uc->uc_mcontext.regs[7]
110     Записывает в sc->regs[8] значение uc->uc_mcontext.regs[8]
111     Записывает в sc->regs[9] значение uc->uc_mcontext.regs[9]
112     Записывает в sc->regs[10] значение uc->uc_mcontext.regs[10]
113     Записывает в sc->regs[11] значение uc->uc_mcontext.regs[11]
114     Записывает в sc->regs[12] значение uc->uc_mcontext.regs[12]
115     Записывает в sc->regs[13] значение uc->uc_mcontext.regs[13]
116     Записывает в sc->regs[14] значение uc->uc_mcontext.regs[14]
117     Записывает в sc->regs[15] значение uc->uc_mcontext.regs[15]
118     Записывает в sc->regs[16] значение uc->uc_mcontext.regs[16]
119     Записывает в sc->regs[17] значение uc->uc_mcontext.regs[17]
120     Записывает в sc->regs[18] значение uc->uc_mcontext.regs[18]
121     Записывает в sc->regs[19] значение uc->uc_mcontext.regs[19]
122     Записывает в sc->regs[20] значение uc->uc_mcontext.regs[20]
123     Записывает в sc->regs[21] значение uc->uc_mcontext.regs[21]
124     Записывает в sc->regs[22] значение uc->uc_mcontext.regs[22]
125     Записывает в sc->regs[23] значение uc->uc_mcontext.regs[23]
126     Записывает в sc->regs[24] значение uc->uc_mcontext.regs[24]
127     Записывает в sc->regs[25] значение uc->uc_mcontext.regs[25]
128     Записывает в sc->regs[26] значение uc->uc_mcontext.regs[26]
129     Записывает в sc->regs[27] значение uc->uc_mcontext.regs[27]
130     Записывает в sc->regs[28] значение uc->uc_mcontext.regs[28]
131     Записывает в sc->regs[29] значение uc->uc_mcontext.regs[29]
132     Записывает в sc->regs[30] значение uc->uc_mcontext.regs[30]
133     Записывает в sc->sp значение uc->uc_mcontext.sp
134     Записывает в sc->pc значение uc->uc_mcontext.pc
135     Записывает в sc->pstate значение uc->uc_mcontext.pstate
137     Операция — __asm__ __volatile__ ( "mov sp, %0\n" "ret %1\n" : : "r" (c->sigcontext_sp), "r" (c->sigcontext_pc) )
143   Вызывает unreachable()
144   Ветка препроцессора — #else
145     Вызывает printf ("%s: implement me\n", __FUNCTION__)
147 Возвращает -UNW_EINVAL
```

<a id="sym-1607905"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gresume.c, строка 153 · function

```
void establish_machine_state(struct cursor * c)
```

AST · строки 153–177

```
155 Объявляет — unw_addr_space_t as = c->dwarf.as;
156 Объявляет — void *arg = c->dwarf.as_arg;
157 Объявляет — unw_fpreg_t fpval;
158 Объявляет — unw_word_t val;
159 Объявляет — int reg;
161 Вызывает Debug (8, "copying out cursor state\n")
163 Цикл — for (reg = 0; reg <= UNW_AARCH64_V31; ++reg)
165   Вызывает Debug (16, "copying %s %d\n", unw_regname (reg), reg)
166   Если (unw_is_fpreg (reg))
168     Если (tdep_access_fpreg (c, reg, &fpval, 0) >= 0)
169       Вызывает as->acc.access_fpreg (as, reg, &fpval, 1, arg)
171   Иначе
173     Если (tdep_access_reg (c, reg, &val, 0) >= 0)
174       Вызывает as->acc.access_reg (as, reg, &val, 1, arg)
```

<a id="sym-1607906"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gresume.c, строка 180 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 180–198

```
182 Объявляет — struct cursor *c = (struct cursor *) cursor;
184 Вызывает Debug (1, "(cursor=%p)\n", c)
186 Если (!c->dwarf.ip)
190   Вызывает Debug (1, "refusing to resume execution at address 0\n")
191   Возвращает -UNW_EINVAL
194 Вызывает establish_machine_state (c)
196 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *) c, c->dwarf.as_arg)
```

<a id="sym-1607907"></a>

## tdep_stash_frame

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gstash_frame.c, строка 30 · function

```
HIDDEN void tdep_stash_frame(struct dwarf_cursor * d,struct dwarf_reg_state * rs)
```

AST · строки 30–89

```
32 Объявляет — struct cursor *c = (struct cursor *) dwarf_to_cursor (d);
33 Объявляет — unw_tdep_frame_t *f = &c->frame_info;
35 Вызывает Debug (4, "ip=0x%lx cfa=0x%lx type %d cfa [where=%d val=%ld] cfaoff=%ld" " ra=0x%lx fp [where=%d val=%ld @0x%lx] lr [where=%d val=%ld @0x%lx] " "sp [where=%d val=%ld @0x%lx]\n", d->ip, d->cfa, f->frame_type, rs->reg.where[DWARF_CFA_REG_COLUMN], rs->reg.val[DWARF_CFA_REG_COLUMN], rs->reg.val[DWARF_CFA_OFF_COLUMN], DWARF_GET_LOC(d->loc[rs->ret_addr_column]), rs->reg.where[FP], rs->reg.val[FP], DWARF_GET_LOC(d->loc[FP]), rs->reg.where[LR], rs->reg.val[LR], DWARF_GET_LOC(d->loc[LR]), rs->reg.where[SP], rs->reg.val[SP], DWARF_GET_LOC(d->loc[SP]))
53 Если (f->frame_type == UNW_AARCH64_FRAME_OTHER && (rs->reg.where[DWARF_CFA_REG_COLUMN] == DWARF_WHERE_REG) && (rs->reg.val[DWARF_CFA_REG_COLUMN] == FP || rs->reg.val[DWARF_CFA_REG_COLUMN] == SP) && labs(rs->reg.val[DWARF_CFA_OFF_COLUMN]) < (1 << 29) && rs->ret_addr_column == LR && (rs->reg.where[FP] == DWARF_WHERE_UNDEF || rs->reg.where[FP] == DWARF_WHERE_SAME || (rs->reg.where[FP] == DWARF_WHERE_CFAREL && labs(rs->reg.val[FP]) < (1 << 29) && rs->reg.val[FP]+1 != 0)) && (rs->reg.where[LR] == DWARF_WHERE_UNDEF || rs->reg.where[LR] == DWARF_WHERE_SAME || (rs->reg.where[LR] == DWARF_WHERE_CFAREL && labs(rs->reg.val[LR]) < (1 << 29) && rs->reg.val[LR]+1 != 0)) && (rs->reg.where[SP] == DWARF_WHERE_UNDEF || rs->reg.where[SP] == DWARF_WHERE_SAME || (rs->reg.where[SP] == DWARF_WHERE_CFAREL && labs(rs->reg.val[SP]) < (1 << 29) && rs->reg.val[SP]+1 != 0)))
76   Записывает в f->frame_type значение UNW_AARCH64_FRAME_STANDARD
77   Записывает в f->cfa_reg_sp значение (rs->reg.val[DWARF_CFA_REG_COLUMN] == SP)
78   Записывает в f->cfa_reg_offset значение rs->reg.val[DWARF_CFA_OFF_COLUMN]
79   Если (rs->reg.where[FP] == DWARF_WHERE_CFAREL)
80     Записывает в f->fp_cfa_offset значение rs->reg.val[FP]
81   Если (rs->reg.where[LR] == DWARF_WHERE_CFAREL)
82     Записывает в f->lr_cfa_offset значение rs->reg.val[LR]
83   Если (rs->reg.where[SP] == DWARF_WHERE_CFAREL)
84     Записывает в f->sp_cfa_offset значение rs->reg.val[SP]
85   Вызывает Debug (4, " standard frame\n")
87 Иначе
88   Вызывает Debug (4, " unusual frame\n")
```

<a id="sym-1607908"></a>

## is_plt_entry

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gstep.c, строка 36 · function

```
int is_plt_entry(struct dwarf_cursor * c)
```

AST · строки 36–52

```
38 Объявляет — unw_word_t w0, w1;
39 Объявляет — unw_accessors_t *a;
40 Объявляет — int ret;
42 Записывает в a значение unw_get_accessors_int (c->as)
43 Если ((ret = (*a->access_mem) (c->as, c->ip, &w0, 0, c->as_arg)) < 0 || (ret = (*a->access_mem) (c->as, c->ip + 8, &w1, 0, c->as_arg)) < 0)
45   Возвращает 0
47 Записывает в ret значение (((w0 & 0xff0000009f000000) == 0xf900000090000000) && ((w1 & 0xffffffffff000000) == 0xd61f022091000000))
50 Вызывает Debug (14, "ip=0x%lx => 0x%016lx 0x%016lx, ret = %d\n", c->ip, w0, w1, ret)
51 Возвращает ret
```

<a id="sym-1607909"></a>

## aarch64_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gstep.c, строка 55 · function

```
int aarch64_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 55–134

```
57 Объявляет — struct cursor *c = (struct cursor *) cursor;
58 Объявляет — int i, ret;
59 Объявляет — unw_word_t sc_addr, sp, sp_addr = c->dwarf.cfa;
60 Объявляет — struct dwarf_loc sp_loc = DWARF_LOC (sp_addr, 0);
62 Если ((ret = dwarf_get (&c->dwarf, sp_loc, &sp)) < 0)
63   Возвращает -UNW_EUNSPEC
65 Записывает в ret значение unw_is_signal_frame (cursor)
66 Вызывает Debug(1, "unw_is_signal_frame()=%d\n", ret)
70 Записывает в c->sigcontext_sp значение c->dwarf.cfa
71 Записывает в c->sigcontext_pc значение c->dwarf.ip
73 Если (ret > 0)
75   Записывает в c->sigcontext_format значение AARCH64_SCF_LINUX_RT_SIGFRAME
76   Записывает в sc_addr значение sp_addr + sizeof (siginfo_t) + LINUX_UC_MCONTEXT_OFF
78 Иначе
79   Возвращает -UNW_EUNSPEC
81 Записывает в c->sigcontext_addr значение sc_addr
82 Записывает в c->frame_info.frame_type значение UNW_AARCH64_FRAME_SIGRETURN
83 Записывает в c->frame_info.cfa_reg_offset значение sc_addr - sp_addr
85 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
86   Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
91 Записывает в c->dwarf.loc[UNW_AARCH64_X0] значение DWARF_LOC (sc_addr + LINUX_SC_X0_OFF, 0)
92 Записывает в c->dwarf.loc[UNW_AARCH64_X1] значение DWARF_LOC (sc_addr + LINUX_SC_X1_OFF, 0)
93 Записывает в c->dwarf.loc[UNW_AARCH64_X2] значение DWARF_LOC (sc_addr + LINUX_SC_X2_OFF, 0)
94 Записывает в c->dwarf.loc[UNW_AARCH64_X3] значение DWARF_LOC (sc_addr + LINUX_SC_X3_OFF, 0)
95 Записывает в c->dwarf.loc[UNW_AARCH64_X4] значение DWARF_LOC (sc_addr + LINUX_SC_X4_OFF, 0)
96 Записывает в c->dwarf.loc[UNW_AARCH64_X5] значение DWARF_LOC (sc_addr + LINUX_SC_X5_OFF, 0)
97 Записывает в c->dwarf.loc[UNW_AARCH64_X6] значение DWARF_LOC (sc_addr + LINUX_SC_X6_OFF, 0)
98 Записывает в c->dwarf.loc[UNW_AARCH64_X7] значение DWARF_LOC (sc_addr + LINUX_SC_X7_OFF, 0)
99 Записывает в c->dwarf.loc[UNW_AARCH64_X8] значение DWARF_LOC (sc_addr + LINUX_SC_X8_OFF, 0)
100 Записывает в c->dwarf.loc[UNW_AARCH64_X9] значение DWARF_LOC (sc_addr + LINUX_SC_X9_OFF, 0)
101 Записывает в c->dwarf.loc[UNW_AARCH64_X10] значение DWARF_LOC (sc_addr + LINUX_SC_X10_OFF, 0)
102 Записывает в c->dwarf.loc[UNW_AARCH64_X11] значение DWARF_LOC (sc_addr + LINUX_SC_X11_OFF, 0)
103 Записывает в c->dwarf.loc[UNW_AARCH64_X12] значение DWARF_LOC (sc_addr + LINUX_SC_X12_OFF, 0)
104 Записывает в c->dwarf.loc[UNW_AARCH64_X13] значение DWARF_LOC (sc_addr + LINUX_SC_X13_OFF, 0)
105 Записывает в c->dwarf.loc[UNW_AARCH64_X14] значение DWARF_LOC (sc_addr + LINUX_SC_X14_OFF, 0)
106 Записывает в c->dwarf.loc[UNW_AARCH64_X15] значение DWARF_LOC (sc_addr + LINUX_SC_X15_OFF, 0)
107 Записывает в c->dwarf.loc[UNW_AARCH64_X16] значение DWARF_LOC (sc_addr + LINUX_SC_X16_OFF, 0)
108 Записывает в c->dwarf.loc[UNW_AARCH64_X17] значение DWARF_LOC (sc_addr + LINUX_SC_X17_OFF, 0)
109 Записывает в c->dwarf.loc[UNW_AARCH64_X18] значение DWARF_LOC (sc_addr + LINUX_SC_X18_OFF, 0)
110 Записывает в c->dwarf.loc[UNW_AARCH64_X19] значение DWARF_LOC (sc_addr + LINUX_SC_X19_OFF, 0)
111 Записывает в c->dwarf.loc[UNW_AARCH64_X20] значение DWARF_LOC (sc_addr + LINUX_SC_X20_OFF, 0)
112 Записывает в c->dwarf.loc[UNW_AARCH64_X21] значение DWARF_LOC (sc_addr + LINUX_SC_X21_OFF, 0)
113 Записывает в c->dwarf.loc[UNW_AARCH64_X22] значение DWARF_LOC (sc_addr + LINUX_SC_X22_OFF, 0)
114 Записывает в c->dwarf.loc[UNW_AARCH64_X23] значение DWARF_LOC (sc_addr + LINUX_SC_X23_OFF, 0)
115 Записывает в c->dwarf.loc[UNW_AARCH64_X24] значение DWARF_LOC (sc_addr + LINUX_SC_X24_OFF, 0)
116 Записывает в c->dwarf.loc[UNW_AARCH64_X25] значение DWARF_LOC (sc_addr + LINUX_SC_X25_OFF, 0)
117 Записывает в c->dwarf.loc[UNW_AARCH64_X26] значение DWARF_LOC (sc_addr + LINUX_SC_X26_OFF, 0)
118 Записывает в c->dwarf.loc[UNW_AARCH64_X27] значение DWARF_LOC (sc_addr + LINUX_SC_X27_OFF, 0)
119 Записывает в c->dwarf.loc[UNW_AARCH64_X28] значение DWARF_LOC (sc_addr + LINUX_SC_X28_OFF, 0)
120 Записывает в c->dwarf.loc[UNW_AARCH64_X29] значение DWARF_LOC (sc_addr + LINUX_SC_X29_OFF, 0)
121 Записывает в c->dwarf.loc[UNW_AARCH64_X30] значение DWARF_LOC (sc_addr + LINUX_SC_X30_OFF, 0)
122 Записывает в c->dwarf.loc[UNW_AARCH64_SP] значение DWARF_LOC (sc_addr + LINUX_SC_SP_OFF, 0)
123 Записывает в c->dwarf.loc[UNW_AARCH64_PC] значение DWARF_LOC (sc_addr + LINUX_SC_PC_OFF, 0)
124 Записывает в c->dwarf.loc[UNW_AARCH64_PSTATE] значение DWARF_LOC (sc_addr + LINUX_SC_PSTATE_OFF, 0)
127 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_AARCH64_SP], &c->dwarf.cfa)
128 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_AARCH64_PC], &c->dwarf.ip)
130 Записывает в c->dwarf.pi_valid значение 0
131 Записывает в c->dwarf.use_prev_instr значение 0
133 Возвращает 1
```

<a id="sym-1607910"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gstep.c, строка 137 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST · строки 137–208

```
139 Объявляет — struct cursor *c = (struct cursor *) cursor;
140 Объявляет — int validate = c->validate;
141 Объявляет — int ret;
143 Вызывает Debug (1, "(cursor=%p, ip=0x%016lx, cfa=0x%016lx))\n", c, c->dwarf.ip, c->dwarf.cfa)
147 Записывает в c->validate значение 1
150 Записывает в ret значение unw_is_signal_frame (cursor)
151 Если (ret > 0)
152   Возвращает aarch64_handle_signal_frame (cursor)
153 Иначе
153   Если (unlikely (ret < 0))
158     Вызывает Debug(1, "Invalid address found in the call stack: 0x%lx\n", c->dwarf.ip)
159     Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_AARCH64_X30], &c->dwarf.ip)
163 Записывает в c->validate значение validate
165 Записывает в ret значение dwarf_step (&c->dwarf)
166 Вызывает Debug(1, "dwarf_step()=%d\n", ret)
168 Если (unlikely (ret == -UNW_ESTOPUNWIND))
169   Возвращает ret
171 Если (unlikely (ret < 0))
174   Если (is_plt_entry (&c->dwarf))
176     Вызывает Debug (2, "found plt entry\n")
177     Записывает в c->frame_info.frame_type значение UNW_AARCH64_FRAME_STANDARD
179   Иначе
181     Вызывает Debug (2, "fallback\n")
182     Записывает в c->frame_info.frame_type значение UNW_AARCH64_FRAME_GUESSED
185   Записывает в c->frame_info.cfa_reg_offset значение 0
186   Записывает в c->frame_info.cfa_reg_sp значение 0
187   Записывает в c->frame_info.fp_cfa_offset значение -1
188   Записывает в c->frame_info.lr_cfa_offset значение -1
189   Записывает в c->frame_info.sp_cfa_offset значение -1
190   Записывает в c->dwarf.loc[UNW_AARCH64_PC] значение c->dwarf.loc[UNW_AARCH64_X30]
191   Записывает в c->dwarf.loc[UNW_AARCH64_X30] значение DWARF_NULL_LOC
192   Если (!DWARF_IS_NULL_LOC (c->dwarf.loc[UNW_AARCH64_PC]))
194     Записывает в ret значение dwarf_get (&c->dwarf, c->dwarf.loc[UNW_AARCH64_PC], &c->dwarf.ip)
195     Если (ret < 0)
197       Вызывает Debug (2, "failed to get pc from link register: %d\n", ret)
198       Возвращает ret
200     Вызывает Debug (2, "link register (x30) = 0x%016lx\n", c->dwarf.ip)
201     Записывает в ret значение 1
203   Иначе
204     Записывает в c->dwarf.ip значение 0
207 Возвращает (c->dwarf.ip == 0) ? 0 : 1
```

<a id="sym-1607911"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gtrace.c, строка 50 · prototype

```
define_lock(trace_init_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607912"></a>

## trace_cache_free

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gtrace.c, строка 60 · function

```
void trace_cache_free(void * arg)
```

AST · строки 60–76

```
62 Объявляет — unw_trace_cache_t *cache = arg;
63 Если (++cache->dtor_count < PTHREAD_DESTRUCTOR_ITERATIONS)
66   Вызывает pthread_setspecific(trace_cache_key, cache)
67   Вызывает Debug(5, "delayed freeing cache %p (%zx to go)\n", cache, PTHREAD_DESTRUCTOR_ITERATIONS - cache->dtor_count)
69   Завершает вызов без значения
71 Записывает в tls_cache_destroyed значение 1
72 Записывает в tls_cache значение NULL
73 Вызывает munmap (cache->frames, (1u << cache->log_size) * sizeof(unw_tdep_frame_t))
74 Вызывает mempool_free (&trace_cache_pool, cache)
75 Вызывает Debug(5, "freed cache %p\n", cache)
```

<a id="sym-1607913"></a>

## trace_cache_init_once

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gtrace.c, строка 80 · function

```
void trace_cache_init_once(void)
```

AST · строки 80–85

```
82 Вызывает pthread_key_create (&trace_cache_key, &trace_cache_free)
83 Вызывает mempool_init (&trace_cache_pool, sizeof (unw_trace_cache_t), 0)
84 Записывает в trace_cache_once_happen значение 1
```

<a id="sym-1607914"></a>

## trace_cache_buckets

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gtrace.c, строка 88 · function

```
unw_tdep_frame_t * trace_cache_buckets(size_t n)
```

AST · строки 88–99

```
90 Объявляет — unw_tdep_frame_t *frames;
91 Объявляет — size_t i;
93 Вызывает GET_MEMORY(frames, n * sizeof (unw_tdep_frame_t))
94 Если (likely(frames != NULL))
95   Цикл — for (i = 0; i < n; ++i)
96     Записывает в frames[i] значение empty_frame
98 Возвращает frames
```

<a id="sym-1607915"></a>

## trace_cache_create

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gtrace.c, строка 105 · function

```
unw_trace_cache_t * trace_cache_create(void)
```

AST · строки 105–137

```
107 Объявляет — unw_trace_cache_t *cache;
109 Если (tls_cache_destroyed)
113   Вызывает Debug(5, "refusing to reallocate cache: " "thread-locals are being deallocated\n")
115   Возвращает NULL
118 Если (! (cache = mempool_alloc(&trace_cache_pool)))
120   Вызывает Debug(5, "failed to allocate cache\n")
121   Возвращает NULL
124 Если (! (cache->frames = trace_cache_buckets(1u << HASH_MIN_BITS)))
126   Вызывает Debug(5, "failed to allocate buckets\n")
127   Вызывает mempool_free(&trace_cache_pool, cache)
128   Возвращает NULL
131 Записывает в cache->log_size значение HASH_MIN_BITS
132 Записывает в cache->used значение 0
133 Записывает в cache->dtor_count значение 0
134 Записывает в tls_cache_destroyed значение 0
135 Вызывает Debug(5, "allocated cache %p\n", cache)
136 Возвращает cache
```

<a id="sym-1607916"></a>

## trace_cache_expand

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gtrace.c, строка 142 · function

```
int trace_cache_expand(unw_trace_cache_t * cache)
```

AST · строки 142–160

```
144 Объявляет — size_t old_size = (1u << cache->log_size);
145 Объявляет — size_t new_log_size = cache->log_size + 2;
146 Объявляет — unw_tdep_frame_t *new_frames = trace_cache_buckets (1u << new_log_size);
148 Если (unlikely(! new_frames))
150   Вызывает Debug(5, "failed to expand cache to 2^%lu buckets\n", new_log_size)
151   Возвращает -UNW_ENOMEM
154 Вызывает Debug(5, "expanded cache from 2^%lu to 2^%lu buckets\n", cache->log_size, new_log_size)
155 Вызывает munmap(cache->frames, old_size * sizeof(unw_tdep_frame_t))
156 Записывает в cache->frames значение new_frames
157 Записывает в cache->log_size значение new_log_size
158 Записывает в cache->used значение 0
159 Возвращает 0
```

<a id="sym-1607917"></a>

## trace_cache_get_unthreaded

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gtrace.c, строка 163 · function

```
unw_trace_cache_t * trace_cache_get_unthreaded(void)
```

AST · строки 163–178

```
165 Объявляет — unw_trace_cache_t *cache;
166 Объявляет — intrmask_t saved_mask;
167 Объявляет — static unw_trace_cache_t *global_cache = NULL;
168 Вызывает lock_acquire (&trace_init_lock, saved_mask)
169 Если (! global_cache)
171   Вызывает mempool_init (&trace_cache_pool, sizeof (unw_trace_cache_t), 0)
172   Записывает в global_cache значение trace_cache_create ()
174 Записывает в cache значение global_cache
175 Вызывает lock_release (&trace_init_lock, saved_mask)
176 Вызывает Debug(5, "using cache %p\n", cache)
177 Возвращает cache
```

<a id="sym-1607918"></a>

## trace_cache_get

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gtrace.c, строка 182 · function

```
unw_trace_cache_t * trace_cache_get(void)
```

AST · строки 182–205

```
184 Объявляет — unw_trace_cache_t *cache;
185 Если (likely (pthread_once != NULL))
187   Вызывает pthread_once(&trace_cache_once, &trace_cache_init_once)
188   Если (!trace_cache_once_happen)
190     Возвращает trace_cache_get_unthreaded()
192   Если (! (cache = tls_cache))
194     Записывает в cache значение trace_cache_create()
195     Вызывает pthread_setspecific(trace_cache_key, cache)
196     Записывает в tls_cache значение cache
198   Вызывает Debug(5, "using cache %p\n", cache)
199   Возвращает cache
201 Иначе
203   Возвращает trace_cache_get_unthreaded()
```

<a id="sym-1607919"></a>

## trace_init_addr

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gtrace.c, строка 216 · function

```
unw_tdep_frame_t * trace_init_addr(unw_tdep_frame_t * f,unw_cursor_t * cursor,unw_word_t cfa,unw_word_t pc,unw_word_t fp,unw_word_t sp)
```

AST · строки 216–269

```
223 Объявляет — struct cursor *c = (struct cursor *) cursor;
224 Объявляет — struct dwarf_cursor *d = &c->dwarf;
225 Объявляет — int ret = -UNW_EINVAL;
228 Записывает в f->virtual_address значение pc
229 Записывает в f->frame_type значение UNW_AARCH64_FRAME_OTHER
230 Записывает в f->last_frame значение 0
231 Записывает в f->cfa_reg_sp значение -1
232 Записывает в f->cfa_reg_offset значение 0
233 Записывает в f->fp_cfa_offset значение -1
234 Записывает в f->lr_cfa_offset значение -1
235 Записывает в f->sp_cfa_offset значение -1
241 Записывает в d->ip значение pc + d->use_prev_instr
242 Записывает в d->cfa значение cfa
243 Записывает в d->loc[UNW_AARCH64_X29] значение DWARF_REG_LOC (d, UNW_AARCH64_X29)
244 Записывает в d->loc[UNW_AARCH64_SP] значение DWARF_REG_LOC (d, UNW_AARCH64_SP)
245 Записывает в d->loc[UNW_AARCH64_PC] значение DWARF_REG_LOC (d, UNW_AARCH64_PC)
246 Записывает в c->frame_info значение *f
248 Если (likely(dwarf_put (d, d->loc[UNW_AARCH64_X29], fp) >= 0) && likely(dwarf_put (d, d->loc[UNW_AARCH64_SP], sp) >= 0) && likely(dwarf_put (d, d->loc[UNW_AARCH64_PC], pc) >= 0) && likely((ret = unw_step (cursor)) >= 0))
252   Записывает в *f значение c->frame_info
260 Если (ret == 0)
261   Записывает в f->last_frame значение -1
263 Вызывает Debug (3, "frame va %lx type %d last %d cfa %s+%d fp @ cfa%+d lr @ cfa%+d sp @ cfa%+d\n", f->virtual_address, f->frame_type, f->last_frame, f->cfa_reg_sp ? "sp" : "fp", f->cfa_reg_offset, f->fp_cfa_offset, f->lr_cfa_offset, f->sp_cfa_offset)
268 Возвращает f
```

<a id="sym-1607920"></a>

## trace_lookup

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gtrace.c, строка 276 · function

```
unw_tdep_frame_t * trace_lookup(unw_cursor_t * cursor,unw_trace_cache_t * cache,unw_word_t cfa,unw_word_t pc,unw_word_t fp,unw_word_t sp)
```

AST · строки 276–334

```
288 Объявляет — uint64_t i, addr;
289 Объявляет — uint64_t cache_size = 1u << cache->log_size;
290 Объявляет — uint64_t slot = ((pc * 0x9e3779b97f4a7c16) >> 43) & (cache_size-1);
291 Объявляет — unw_tdep_frame_t *frame;
293 Цикл — for (i = 0; i < 16; ++i)
295   Записывает в frame значение &cache->frames[slot]
296   Записывает в addr значение frame->virtual_address
299   Если (likely(addr == pc))
301     Вызывает Debug (4, "found address after %ld steps\n", i)
302     Возвращает frame
306   Если (likely(! addr))
307     Выходит из ближайшего цикла или switch — break;
310   Если (++slot >= cache_size)
311     Обновляет slot операцией -= с cache_size
318 Вызывает Debug (4, "updating slot %lu after %ld steps, replacing 0x%lx\n", slot, i, addr)
319 Если (unlikely(addr || cache->used >= cache_size / 2))
321   Если (unlikely(trace_cache_expand (cache) < 0))
322     Возвращает NULL
324   Записывает в cache_size значение 1u << cache->log_size
325   Записывает в slot значение ((pc * 0x9e3779b97f4a7c16) >> 43) & (cache_size-1)
326   Записывает в frame значение &cache->frames[slot]
327   Записывает в addr значение frame->virtual_address
330 Если (! addr)
331   Операция — ++cache->used
333 Возвращает trace_init_addr (frame, cursor, cfa, pc, fp, sp)
```

<a id="sym-1607921"></a>

## tdep_trace

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/Gtrace.c, строка 400 · function

```
HIDDEN int tdep_trace(unw_cursor_t * cursor,void ** buffer,int * size)
```

AST · строки 400–548

```
402 Объявляет — struct cursor *c = (struct cursor *) cursor;
403 Объявляет — struct dwarf_cursor *d = &c->dwarf;
404 Объявляет — unw_trace_cache_t *cache;
405 Объявляет — unw_word_t fp, sp, pc, cfa, lr;
406 Объявляет — int maxdepth = 0;
407 Объявляет — int depth = 0;
408 Объявляет — int ret;
411 Если (unlikely(! cursor || ! buffer || ! size || (maxdepth = *size) <= 0))
412   Возвращает -UNW_EINVAL
414 Вызывает Debug (1, "begin ip 0x%lx cfa 0x%lx\n", d->ip, d->cfa)
417 Записывает в d->stash_frames значение 1
421 Записывает в pc значение d->ip
422 Записывает в sp значение cfa = d->cfa
423 Вызывает ACCESS_MEM_FAST(ret, 0, d, DWARF_GET_LOC(d->loc[UNW_AARCH64_X29]), fp)
424 Вызывает assert(ret == 0)
425 Записывает в lr значение 0
428 Если (unlikely(! (cache = trace_cache_get())))
430   Вызывает Debug (1, "returning %d, cannot get trace cache\n", -UNW_ENOMEM)
431   Записывает в *size значение 0
432   Записывает в d->stash_frames значение 0
433   Возвращает -UNW_ENOMEM
440 Цикл с условием — while (depth < maxdepth)
442   Обновляет pc операцией -= с d->use_prev_instr
443   Вызывает Debug (2, "depth %d cfa 0x%lx pc 0x%lx sp 0x%lx fp 0x%lx\n", depth, cfa, pc, sp, fp)
451   Объявляет — unw_tdep_frame_t *f = trace_lookup (cursor, cache, cfa, pc, fp, sp);
454   Если (unlikely(! f))
456     Записывает в ret значение -UNW_ENOINFO
457     Выходит из ближайшего цикла или switch — break;
460   Вызывает Debug (3, "frame va %lx type %d last %d cfa %s+%d fp @ cfa%+d lr @ cfa%+d sp @ cfa%+d\n", f->virtual_address, f->frame_type, f->last_frame, f->cfa_reg_sp ? "sp" : "fp", f->cfa_reg_offset, f->fp_cfa_offset, f->lr_cfa_offset, f->sp_cfa_offset)
465   Вызывает assert (f->virtual_address == pc)
472   Если (f->last_frame)
473     Выходит из ближайшего цикла или switch — break;
476   Выбор ветви — switch (f->frame_type)
478     Ветка UNW_AARCH64_FRAME_GUESSED
480       Записывает в c->validate значение 1
482     Ветка UNW_AARCH64_FRAME_STANDARD
484       Записывает в cfa значение (f->cfa_reg_sp ? sp : fp) + f->cfa_reg_offset
485       Если (likely(f->lr_cfa_offset != -1))
486         Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + f->lr_cfa_offset, pc)
487       Иначе
487         Если (lr != 0)
490           Записывает в pc значение lr
491           Записывает в lr значение 0
493       Если (likely(ret >= 0) && likely(f->fp_cfa_offset != -1))
494         Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + f->fp_cfa_offset, fp)
497       Записывает в sp значение cfa
500       Записывает в d->use_prev_instr значение 1
501       Выходит из ближайшего цикла или switch — break;
503     Ветка UNW_AARCH64_FRAME_SIGRETURN
504       Записывает в cfa значение cfa + f->cfa_reg_offset
506       Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + LINUX_SC_PC_OFF, pc)
507       Если (likely(ret >= 0))
508         Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + LINUX_SC_X29_OFF, fp)
509       Если (likely(ret >= 0))
510         Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + LINUX_SC_SP_OFF, sp)
513       Если (likely(ret >= 0))
514         Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + LINUX_SC_X30_OFF, lr)
518       Записывает в cfa значение sp
521       Записывает в d->use_prev_instr значение 0
522       Выходит из ближайшего цикла или switch — break;
524     Ветка default
528       Записывает в ret значение -UNW_ESTOPUNWIND
529       Выходит из ближайшего цикла или switch — break;
532   Вызывает Debug (4, "new cfa 0x%lx pc 0x%lx sp 0x%lx fp 0x%lx\n", cfa, pc, sp, fp)
536   Если (unlikely(ret < 0 || pc < 0x4000))
537     Выходит из ближайшего цикла или switch — break;
540   Записывает в buffer[depth++] значение (void *) (pc - d->use_prev_instr)
543 Ветка препроцессора — #if UNW_DEBUG
544   Вызывает Debug (1, "returning %d, depth %d\n", ret, depth)
546 Записывает в *size значение depth
547 Возвращает ret
```

<a id="sym-1607922"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/gen-offsets.c, строка 13 · function

```
int main(void)
```

AST · строки 13–68

```
15 Вызывает printf ( "/* Linux-specific definitions: */\n\n" "/* Define various structure offsets to simplify cross-compilation.  */\n\n" "/* Offsets for AArch64 Linux \"ucontext_t\":  */\n\n")
22 Вызывает UC ("FLAGS", uc_flags)
23 Вызывает UC ("LINK", uc_link)
24 Вызывает UC ("STACK", uc_stack)
25 Вызывает UC ("MCONTEXT", uc_mcontext)
26 Вызывает UC ("SIGMASK", uc_sigmask)
28 Вызывает printf ("\n/* Offsets for AArch64 Linux \"struct sigcontext\":  */\n\n")
30 Вызывает SC ("R0", regs[0])
31 Вызывает SC ("R1", regs[1])
32 Вызывает SC ("R2", regs[2])
33 Вызывает SC ("R3", regs[3])
34 Вызывает SC ("R4", regs[4])
35 Вызывает SC ("R5", regs[5])
36 Вызывает SC ("R6", regs[6])
37 Вызывает SC ("R7", regs[7])
38 Вызывает SC ("R8", regs[8])
39 Вызывает SC ("R9", regs[9])
40 Вызывает SC ("R10", regs[10])
41 Вызывает SC ("R11", regs[11])
42 Вызывает SC ("R12", regs[12])
43 Вызывает SC ("R13", regs[13])
44 Вызывает SC ("R14", regs[14])
45 Вызывает SC ("R15", regs[15])
46 Вызывает SC ("R16", regs[16])
47 Вызывает SC ("R17", regs[17])
48 Вызывает SC ("R18", regs[18])
49 Вызывает SC ("R19", regs[19])
50 Вызывает SC ("R20", regs[20])
51 Вызывает SC ("R21", regs[21])
52 Вызывает SC ("R22", regs[22])
53 Вызывает SC ("R23", regs[23])
54 Вызывает SC ("R24", regs[24])
55 Вызывает SC ("R25", regs[25])
56 Вызывает SC ("R26", regs[26])
57 Вызывает SC ("R27", regs[27])
58 Вызывает SC ("R28", regs[28])
59 Вызывает SC ("R29", regs[29])
60 Вызывает SC ("R30", regs[30])
61 Вызывает SC ("R31", regs[31])
63 Вызывает SC ("PC", pc)
64 Вызывает SC ("SP", sp)
65 Вызывает SC ("Fault", fault_address)
66 Вызывает SC ("state", pstate)
67 Возвращает 0
```

<a id="sym-1607923"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/is_fpreg.c, строка 29 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 29–32

```
31 Возвращает (regnum >= UNW_AARCH64_V0 && regnum <= UNW_AARCH64_V31)
```

<a id="sym-1607924"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/aarch64/regname.c, строка 100 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 100–106

```
102 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname) && regname[reg] != NULL)
103   Возвращает regname[reg]
104 Иначе
105   Возвращает "???"
```

<a id="sym-1607925"></a>

## unw_apply_reg_state

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gapply_reg_state.c, строка 31 · function

```
int unw_apply_reg_state(unw_cursor_t * cursor,void * reg_states_data)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_apply_reg_state (&c->dwarf, (dwarf_reg_state_t *)reg_states_data)
```

<a id="sym-1607926"></a>

## unw_create_addr_space

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gcreate_addr_space.c, строка 30 · function

```
unw_addr_space_t unw_create_addr_space(unw_accessors_t * a,int byte_order)
```

AST · строки 30–59

```
32 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
33   Возвращает NULL
34   Ветка препроцессора — #else
35     Объявляет — unw_addr_space_t as;
40     Если (byte_order != 0 && byte_order_is_valid(byte_order) == 0)
41       Возвращает NULL
43     Записывает в as значение malloc (sizeof (*as))
44     Если (!as)
45       Возвращает NULL
47     Вызывает memset (as, 0, sizeof (*as))
49     Записывает в as->acc значение *a
52     Если (byte_order == 0 || byte_order == UNW_LITTLE_ENDIAN)
53       Записывает в as->big_endian значение 0
54     Иначе
55       Записывает в as->big_endian значение 1
57     Возвращает as
```

<a id="sym-1607927"></a>

## prel31_read

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gex_tables.c, строка 57 · function

```
uint32_t CONST_ATTR prel31_read(uint32_t prel31)
```

AST · строки 57–60

```
59 Возвращает ((int32_t)prel31 << 1) >> 1
```

<a id="sym-1607928"></a>

## prel31_to_addr

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gex_tables.c, строка 63 · function

```
int prel31_to_addr(unw_addr_space_t as,void * arg,unw_word_t prel31,unw_word_t * val)
```

AST · строки 63–75

```
66 Объявляет — unw_word_t offset;
68 Если ((*as->acc.access_mem)(as, prel31, &offset, 0, arg) < 0)
69   Возвращает -UNW_EINVAL
71 Записывает в offset значение ((long)offset << 1) >> 1
72 Записывает в *val значение prel31 + offset
74 Возвращает 0
```

<a id="sym-1607929"></a>

## arm_exidx_apply_cmd

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gex_tables.c, строка 81 · function

```
HIDDEN int arm_exidx_apply_cmd(struct arm_exbuf_data * edata,struct dwarf_cursor * c)
```

AST · строки 81–145

```
83 Объявляет — int ret = 0;
84 Объявляет — unsigned i;
86 Выбор ветви — switch (edata->cmd)
88   Ветка ARM_EXIDX_CMD_FINISH
90     Если (DWARF_IS_NULL_LOC (c->loc[UNW_ARM_R15]))
91       Записывает в c->loc[UNW_ARM_R15] значение c->loc[UNW_ARM_R14]
93     Вызывает dwarf_get (c, c->loc[UNW_ARM_R15], &c->ip)
94     Выходит из ближайшего цикла или switch — break;
95   Ветка ARM_EXIDX_CMD_DATA_PUSH
96     Вызывает Debug (2, "vsp = vsp - %d\n", edata->data)
97     Обновляет c->cfa операцией -= с edata->data
98     Выходит из ближайшего цикла или switch — break;
99   Ветка ARM_EXIDX_CMD_DATA_POP
100     Вызывает Debug (2, "vsp = vsp + %d\n", edata->data)
101     Обновляет c->cfa операцией += с edata->data
102     Выходит из ближайшего цикла или switch — break;
103   Ветка ARM_EXIDX_CMD_REG_POP
104     Цикл — for (i = 0; i < 16; i++)
105       Если (edata->data & (1 << i))
107         Вызывает Debug (2, "pop {r%d}\n", i)
108         Записывает в c->loc[UNW_ARM_R0 + i] значение DWARF_LOC (c->cfa, 0)
109         Обновляет c->cfa операцией += с 4
112     Если (edata->data & (1 << 13))
113       Вызывает dwarf_get (c, c->loc[UNW_ARM_R13], &c->cfa)
114     Выходит из ближайшего цикла или switch — break;
115   Ветка ARM_EXIDX_CMD_REG_TO_SP
116     Вызывает assert (edata->data < 16)
117     Вызывает Debug (2, "vsp = r%d\n", edata->data)
118     Записывает в c->loc[UNW_ARM_R13] значение c->loc[UNW_ARM_R0 + edata->data]
119     Вызывает dwarf_get (c, c->loc[UNW_ARM_R13], &c->cfa)
120     Выходит из ближайшего цикла или switch — break;
121   Ветка ARM_EXIDX_CMD_VFP_POP
123     Цикл — for (i = ARM_EXBUF_START (edata->data); i <= ARM_EXBUF_END (edata->data); i++)
125       Обновляет c->cfa операцией += с 8
126     Если (!(edata->data & ARM_EXIDX_VFP_DOUBLE))
127       Обновляет c->cfa операцией += с 4
128     Выходит из ближайшего цикла или switch — break;
129   Ветка ARM_EXIDX_CMD_WREG_POP
130     Цикл — for (i = ARM_EXBUF_START (edata->data); i <= ARM_EXBUF_END (edata->data); i++)
132       Обновляет c->cfa операцией += с 8
133     Выходит из ближайшего цикла или switch — break;
134   Ветка ARM_EXIDX_CMD_WCGR_POP
135     Цикл — for (i = 0; i < 4; i++)
136       Если (edata->data & (1 << i))
137         Обновляет c->cfa операцией += с 4
138     Выходит из ближайшего цикла или switch — break;
139   Ветка ARM_EXIDX_CMD_REFUSED
140   Ветка ARM_EXIDX_CMD_RESERVED
141     Записывает в ret значение -1
142     Выходит из ближайшего цикла или switch — break;
144 Возвращает ret
```

<a id="sym-1607930"></a>

## arm_exidx_decode

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gex_tables.c, строка 152 · function

```
HIDDEN int arm_exidx_decode(const uint8_t * buf,uint8_t len,struct dwarf_cursor * c)
```

AST · строки 152–281

```
154 Операция — #define READ_OP() *buf++
155 Вызывает assert(buf != NULL)
156 Вызывает assert(len > 0)
158 Объявляет — const uint8_t *end = buf + len;
159 Объявляет — int ret;
160 Объявляет — struct arm_exbuf_data edata;
162 Цикл с условием — while (buf < end)
164   Объявляет — uint8_t op = READ_OP ();
165   Если ((op & 0xc0) == 0x00)
167     Записывает в edata.cmd значение ARM_EXIDX_CMD_DATA_POP
168     Записывает в edata.data значение (((int)op & 0x3f) << 2) + 4
170   Иначе
170     Если ((op & 0xc0) == 0x40)
172       Записывает в edata.cmd значение ARM_EXIDX_CMD_DATA_PUSH
173       Записывает в edata.data значение (((int)op & 0x3f) << 2) + 4
175     Иначе
175       Если ((op & 0xf0) == 0x80)
177         Объявляет — uint8_t op2 = READ_OP ();
178         Если (op == 0x80 && op2 == 0x00)
179           Записывает в edata.cmd значение ARM_EXIDX_CMD_REFUSED
180         Иначе
182           Записывает в edata.cmd значение ARM_EXIDX_CMD_REG_POP
183           Записывает в edata.data значение ((op & 0xf) << 8) | op2
184           Записывает в edata.data значение edata.data << 4
187       Иначе
187         Если ((op & 0xf0) == 0x90)
189           Если (op == 0x9d || op == 0x9f)
190             Записывает в edata.cmd значение ARM_EXIDX_CMD_RESERVED
191           Иначе
193             Записывает в edata.cmd значение ARM_EXIDX_CMD_REG_TO_SP
194             Записывает в edata.data значение op & 0x0f
197         Иначе
197           Если ((op & 0xf0) == 0xa0)
199             Объявляет — unsigned end = (op & 0x07);
200             Записывает в edata.data значение (1 << (end + 1)) - 1
201             Записывает в edata.data значение edata.data << 4
202             Если (op & 0x08)
203               Обновляет edata.data операцией |= с 1 << 14
204             Записывает в edata.cmd значение ARM_EXIDX_CMD_REG_POP
206           Иначе
206             Если (op == ARM_EXTBL_OP_FINISH)
208               Записывает в edata.cmd значение ARM_EXIDX_CMD_FINISH
209               Записывает в buf значение end
211             Иначе
211               Если (op == 0xb1)
213                 Объявляет — uint8_t op2 = READ_OP ();
214                 Если (op2 == 0 || (op2 & 0xf0))
215                   Записывает в edata.cmd значение ARM_EXIDX_CMD_RESERVED
216                 Иначе
218                   Записывает в edata.cmd значение ARM_EXIDX_CMD_REG_POP
219                   Записывает в edata.data значение op2 & 0x0f
222               Иначе
222                 Если (op == 0xb2)
224                   Объявляет — uint32_t offset = 0;
225                   Объявляет — uint8_t byte, shift = 0;
226                   Тело цикла — do
228                     Записывает в byte значение READ_OP ()
229                     Обновляет offset операцией |= с (byte & 0x7f) << shift
230                     Обновляет shift операцией += с 7
226                   Условие продолжения — (byte & 0x80)
233                   Записывает в edata.data значение offset * 4 + 0x204
234                   Записывает в edata.cmd значение ARM_EXIDX_CMD_DATA_POP
236                 Иначе
236                   Если (op == 0xb3 || op == 0xc8 || op == 0xc9)
238                     Записывает в edata.cmd значение ARM_EXIDX_CMD_VFP_POP
239                     Записывает в edata.data значение READ_OP ()
240                     Если (op == 0xc8)
241                       Обновляет edata.data операцией |= с ARM_EXIDX_VFP_SHIFT_16
242                     Если (op != 0xb3)
243                       Обновляет edata.data операцией |= с ARM_EXIDX_VFP_DOUBLE
245                   Иначе
245                     Если ((op & 0xf8) == 0xb8 || (op & 0xf8) == 0xd0)
247                       Записывает в edata.cmd значение ARM_EXIDX_CMD_VFP_POP
248                       Записывает в edata.data значение 0x80 | (op & 0x07)
249                       Если ((op & 0xf8) == 0xd0)
250                         Обновляет edata.data операцией |= с ARM_EXIDX_VFP_DOUBLE
252                     Иначе
252                       Если (op >= 0xc0 && op <= 0xc5)
254                         Записывает в edata.cmd значение ARM_EXIDX_CMD_WREG_POP
255                         Записывает в edata.data значение 0xa0 | (op & 0x07)
257                       Иначе
257                         Если (op == 0xc6)
259                           Записывает в edata.cmd значение ARM_EXIDX_CMD_WREG_POP
260                           Записывает в edata.data значение READ_OP ()
262                         Иначе
262                           Если (op == 0xc7)
264                             Объявляет — uint8_t op2 = READ_OP ();
265                             Если (op2 == 0 || (op2 & 0xf0))
266                               Записывает в edata.cmd значение ARM_EXIDX_CMD_RESERVED
267                             Иначе
269                               Записывает в edata.cmd значение ARM_EXIDX_CMD_WCGR_POP
270                               Записывает в edata.data значение op2 & 0x0f
273                           Иначе
274                             Записывает в edata.cmd значение ARM_EXIDX_CMD_RESERVED
276   Записывает в ret значение arm_exidx_apply_cmd (&edata, c)
277   Если (ret < 0)
278     Возвращает ret
280 Возвращает 0
```

<a id="sym-1607931"></a>

## arm_exidx_extract

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gex_tables.c, строка 290 · function

```
HIDDEN int arm_exidx_extract(struct dwarf_cursor * c,uint8_t * buf)
```

AST · строки 290–382

```
292 Объявляет — int nbuf = 0;
293 Объявляет — unw_word_t entry = (unw_word_t) c->pi.unwind_info;
294 Объявляет — unw_word_t addr;
295 Объявляет — uint32_t data;
303 Если (prel31_to_addr(c->as, c->as_arg, entry, &addr) < 0)
304   Возвращает -UNW_EINVAL
306 Если ((*c->as->acc.access_mem)(c->as, entry + 4, &data, 0, c->as_arg) < 0)
307   Возвращает -UNW_EINVAL
309 Если (data == ARM_EXIDX_CANT_UNWIND)
311   Вызывает Debug (2, "0x1 [can't unwind]\n")
312   Записывает в nbuf значение -UNW_ESTOPUNWIND
314 Иначе
314   Если (data & ARM_EXIDX_COMPACT)
316     Вызывает Debug (2, "%p compact model %d [%8.8x]\n", (void *)addr, (data >> 24) & 0x7f, data)
318     Записывает в buf[nbuf++] значение data >> 16
319     Записывает в buf[nbuf++] значение data >> 8
320     Записывает в buf[nbuf++] значение data
322   Иначе
324     Объявляет — unw_word_t extbl_data;
325     Объявляет — unsigned int n_table_words = 0;
327     Если (prel31_to_addr(c->as, c->as_arg, entry + 4, &extbl_data) < 0)
328       Возвращает -UNW_EINVAL
330     Если ((*c->as->acc.access_mem)(c->as, extbl_data, &data, 0, c->as_arg) < 0)
331       Возвращает -UNW_EINVAL
333     Если (data & ARM_EXIDX_COMPACT)
335       Объявляет — int pers = (data >> 24) & 0x0f;
336       Вызывает Debug (2, "%p compact model %d [%8.8x]\n", (void *)addr, pers, data)
337       Если (pers == 1 || pers == 2)
339         Записывает в n_table_words значение (data >> 16) & 0xff
340         Обновляет extbl_data операцией += с 4
342       Иначе
343         Записывает в buf[nbuf++] значение data >> 16
344       Записывает в buf[nbuf++] значение data >> 8
345       Записывает в buf[nbuf++] значение data
347     Иначе
349       Объявляет — unw_word_t pers;
350       Если (prel31_to_addr (c->as, c->as_arg, extbl_data, &pers) < 0)
351         Возвращает -UNW_EINVAL
352       Вызывает Debug (2, "%p Personality routine: %8p\n", (void *)addr, (void *)pers)
354       Если ((*c->as->acc.access_mem)(c->as, extbl_data + 4, &data, 0, c->as_arg) < 0)
356         Возвращает -UNW_EINVAL
357       Записывает в n_table_words значение data >> 24
358       Записывает в buf[nbuf++] значение data >> 16
359       Записывает в buf[nbuf++] значение data >> 8
360       Записывает в buf[nbuf++] значение data
361       Обновляет extbl_data операцией += с 8
363     Вызывает assert (n_table_words <= 5)
364     Объявляет — unsigned j;
365     Цикл — for (j = 0; j < n_table_words; j++)
367       Если ((*c->as->acc.access_mem)(c->as, extbl_data, &data, 0, c->as_arg) < 0)
369         Возвращает -UNW_EINVAL
370       Обновляет extbl_data операцией += с 4
371       Записывает в buf[nbuf++] значение data >> 24
372       Записывает в buf[nbuf++] значение data >> 16
373       Записывает в buf[nbuf++] значение data >> 8
374       Записывает в buf[nbuf++] значение data >> 0
378 Если (nbuf > 0 && buf[nbuf - 1] != ARM_EXTBL_OP_FINISH)
379   Записывает в buf[nbuf++] значение ARM_EXTBL_OP_FINISH
381 Возвращает nbuf
```

<a id="sym-1607932"></a>

## arm_search_unwind_table

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gex_tables.c, строка 385 · function

```
int arm_search_unwind_table(unw_addr_space_t as,unw_word_t ip,unw_dyn_info_t * di,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 385–445

```
393 Объявляет — unw_word_t first = di->u.rti.table_data;
394 Объявляет — unw_word_t last = di->u.rti.table_data + di->u.rti.table_len - 8;
395 Объявляет — unw_word_t entry, val;
397 Если (prel31_to_addr (as, arg, first, &val) < 0 || ip < val)
398   Возвращает -UNW_ENOINFO
400 Если (prel31_to_addr (as, arg, last, &val) < 0)
401   Возвращает -UNW_EINVAL
403 Если (ip >= val)
405   Записывает в entry значение last
407   Если (prel31_to_addr (as, arg, last, &pi->start_ip) < 0)
408     Возвращает -UNW_EINVAL
410   Записывает в pi->end_ip значение di->end_ip -1
412 Иначе
414   Цикл с условием — while (first < last - 8)
416     Записывает в entry значение first + (((last - first) / 8 + 1) >> 1) * 8
418     Если (prel31_to_addr (as, arg, entry, &val) < 0)
419       Возвращает -UNW_EINVAL
421     Если (ip < val)
422       Записывает в last значение entry
423     Иначе
424       Записывает в first значение entry
427   Записывает в entry значение first
429   Если (prel31_to_addr (as, arg, entry, &pi->start_ip) < 0)
430     Возвращает -UNW_EINVAL
432   Если (prel31_to_addr (as, arg, entry + 8, &pi->end_ip) < 0)
433     Возвращает -UNW_EINVAL
435   Операция — pi->end_ip--
438 Если (need_unwind_info)
440   Записывает в pi->unwind_info_size значение 8
441   Записывает в pi->unwind_info значение (void *) entry
442   Записывает в pi->format значение UNW_INFO_FORMAT_ARM_EXIDX
444 Возвращает 0
```

<a id="sym-1607933"></a>

## tdep_search_unwind_table

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gex_tables.c, строка 448 · function

```
int tdep_search_unwind_table(unw_addr_space_t as,unw_word_t ip,unw_dyn_info_t * di,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 448–460

```
452 Если (UNW_TRY_METHOD (UNW_ARM_METHOD_EXIDX) && di->format == UNW_INFO_FORMAT_ARM_EXIDX)
454   Возвращает arm_search_unwind_table (as, ip, di, pi, need_unwind_info, arg)
455 Иначе
455   Если (UNW_TRY_METHOD(UNW_ARM_METHOD_DWARF) && di->format != UNW_INFO_FORMAT_ARM_EXIDX)
457     Возвращает dwarf_search_unwind_table (as, ip, di, pi, need_unwind_info, arg)
459 Возвращает -UNW_ENOINFO
```

<a id="sym-1607934"></a>

## arm_phdr_cb

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gex_tables.c, строка 467 · function

```
int arm_phdr_cb(struct dl_phdr_info * info,size_t size,void * data)
```

AST с фрагментами · строки 467–506

```
469 Объявляет — struct arm_cb_data *cb_data = data;
470 Объявляет — const Elf_W(Phdr) *p_text = NULL;
471 Объявляет — const Elf_W(Phdr) *p_arm_exidx = NULL;
472 Объявляет — const Elf_W(Phdr) *phdr = info->dlpi_phdr;
473 Объявляет — long n;
475 Цикл — for (n = info->dlpi_phnum; --n >= 0; phdr++)
477   Выбор ветви — switch (phdr->p_type)
479     Ветка PT_LOAD
480       Если (cb_data->ip >= phdr->p_vaddr + info->dlpi_addr && cb_data->ip < phdr->p_vaddr + info->dlpi_addr + phdr->p_memsz)
482         Записывает в p_text значение phdr
483       Выходит из ближайшего цикла или switch — break;
485     Ветка PT_ARM_EXIDX
486       Записывает в p_arm_exidx значение phdr
487       Выходит из ближайшего цикла или switch — break;
489     Ветка default
490       Выходит из ближайшего цикла или switch — break;
494 Если (p_text && p_arm_exidx)
496   Записывает в cb_data->di.format значение UNW_INFO_FORMAT_ARM_EXIDX
497   Записывает в cb_data->di.start_ip значение p_text->p_vaddr + info->dlpi_addr
498   Записывает в cb_data->di.end_ip значение cb_data->di.start_ip + p_text->p_memsz
499   Записывает в cb_data->di.u.rti.name_ptr значение (unw_word_t) info->dlpi_name
500   Записывает в cb_data->di.u.rti.table_data значение p_arm_exidx->p_vaddr + info->dlpi_addr
501   Записывает в cb_data->di.u.rti.table_len значение p_arm_exidx->p_memsz
502   Возвращает 1
505 Возвращает 0
```

<a id="sym-1607935"></a>

## arm_find_proc_info2

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gex_tables.c, строка 509 · function

```
HIDDEN int arm_find_proc_info2(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg,int methods)
```

AST · строки 509–543

```
513 Объявляет — int ret = -1;
514 Объявляет — intrmask_t saved_mask;
516 Вызывает Debug (14, "looking for IP=0x%lx\n", (long) ip)
518 Если (UNW_TRY_METHOD (UNW_ARM_METHOD_DWARF) && (methods & UNW_ARM_METHOD_DWARF))
519   Записывает в ret значение dwarf_find_proc_info (as, ip, pi, need_unwind_info, arg)
521 Если (ret < 0 && UNW_TRY_METHOD (UNW_ARM_METHOD_EXIDX) && (methods & UNW_ARM_METHOD_EXIDX))
524   Объявляет — struct arm_cb_data cb_data;
526   Вызывает memset (&cb_data, 0, sizeof (cb_data))
527   Записывает в cb_data.ip значение ip
528   Записывает в cb_data.pi значение pi
529   Записывает в cb_data.di.format значение -1
531   Вызывает SIGPROCMASK (SIG_SETMASK, &unwi_full_mask, &saved_mask)
532   Записывает в ret значение dl_iterate_phdr (arm_phdr_cb, &cb_data)
533   Вызывает SIGPROCMASK (SIG_SETMASK, &saved_mask, NULL)
535   Если (cb_data.di.format != -1)
536     Записывает в ret значение arm_search_unwind_table (as, ip, &cb_data.di, pi, need_unwind_info, arg)
538   Иначе
539     Записывает в ret значение -UNW_ENOINFO
542 Возвращает ret
```

<a id="sym-1607936"></a>

## arm_find_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gex_tables.c, строка 546 · function

```
HIDDEN int arm_find_proc_info(unw_addr_space_t as,unw_word_t ip,unw_proc_info_t * pi,int need_unwind_info,void * arg)
```

AST · строки 546–551

```
549 Возвращает arm_find_proc_info2 (as, ip, pi, need_unwind_info, arg, UNW_ARM_METHOD_ALL)
```

<a id="sym-1607937"></a>

## arm_put_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gex_tables.c, строка 554 · function

```
HIDDEN void arm_put_unwind_info(unw_addr_space_t as,unw_proc_info_t * proc_info,void * arg)
```

AST · строки 554–557

```
555 Пустое тело функции.
```

<a id="sym-1607938"></a>

## unw_get_proc_info

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gget_proc_info.c, строка 28 · function

```
int unw_get_proc_info(unw_cursor_t * cursor,unw_proc_info_t * pi)
```

AST · строки 28–41

```
30 Объявляет — struct cursor *c = (struct cursor *) cursor;
31 Объявляет — int ret;
35 Записывает в ret значение dwarf_make_proc_info (&c->dwarf)
36 Если (ret < 0)
37   Возвращает ret
39 Записывает в *pi значение c->dwarf.pi
40 Возвращает 0
```

<a id="sym-1607939"></a>

## unw_get_save_loc

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gget_save_loc.c, строка 28 · function

```
int unw_get_save_loc(unw_cursor_t * cursor,int reg,unw_save_loc_t * sloc)
```

AST с фрагментами · строки 28–81

```
30 Объявляет — struct cursor *c = (struct cursor *) cursor;
31 Объявляет — dwarf_loc_t loc;
33 Записывает в loc значение DWARF_NULL_LOC
35 Выбор ветви — switch (reg)
37   Ветка UNW_ARM_R0
38   Ветка UNW_ARM_R1
39   Ветка UNW_ARM_R2
40   Ветка UNW_ARM_R3
41   Ветка UNW_ARM_R4
42   Ветка UNW_ARM_R5
43   Ветка UNW_ARM_R6
44   Ветка UNW_ARM_R7
45   Ветка UNW_ARM_R8
46   Ветка UNW_ARM_R9
47   Ветка UNW_ARM_R10
48   Ветка UNW_ARM_R11
49   Ветка UNW_ARM_R12
50   Ветка UNW_ARM_R13
51   Ветка UNW_ARM_R14
52   Ветка UNW_ARM_R15
53     Записывает в loc значение c->dwarf.loc[reg - UNW_ARM_R0]
54     Выходит из ближайшего цикла или switch — break;
56   Ветка default
57     Выходит из ближайшего цикла или switch — break;
60 Вызывает memset (sloc, 0, sizeof (*sloc))
62 Если (DWARF_IS_NULL_LOC (loc))
64   Записывает в sloc->type значение UNW_SLT_NONE
65   Возвращает 0
68 Ветка препроцессора — #if !defined(UNW_LOCAL_ONLY)
69   Если (DWARF_IS_REG_LOC (loc))
71     Записывает в sloc->type значение UNW_SLT_REG
72     Записывает в sloc->u.regnum значение DWARF_GET_LOC (loc)
74   Фрагмент с неоднозначным синтаксисом — else
77 Записывает в sloc->type значение UNW_SLT_MEMORY
78 Записывает в sloc->u.addr значение DWARF_GET_LOC (loc)
80 Возвращает 0
```

<a id="sym-1607940"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gglobal.c, строка 28 · prototype

```
HIDDEN define_lock(arm_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607941"></a>

## tdep_init

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gglobal.c, строка 40 · function

```
HIDDEN void tdep_init(void)
```

AST · строки 40–70

```
42 Объявляет — intrmask_t saved_mask;
44 Вызывает sigfillset (&unwi_full_mask)
46 Вызывает lock_acquire (&arm_lock, saved_mask)
48 Если (atomic_load(&tdep_init_done))
50   Переходит к метке — goto out;
53 Объявляет — const char* str = getenv ("UNW_ARM_UNWIND_METHOD");
54 Если (str)
56   Записывает в unwi_unwind_method значение atoi (str)
59 Вызывает mi_init ()
61 Вызывает dwarf_init ()
63 Ветка препроцессора — #ifndef UNW_REMOTE_ONLY
64   Вызывает arm_local_addr_space_init ()
66 Вызывает atomic_store(&tdep_init_done, 1)
68 Операция — out: lock_release (&arm_lock, saved_mask);
```

<a id="sym-1607942"></a>

## uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit.c, строка 42 · function

```
void * uc_addr(unw_tdep_context_t * uc,int reg)
```

AST · строки 42–48

```
44 Если (reg >= UNW_ARM_R0 && reg < UNW_ARM_R0 + 16)
45   Возвращает &uc->regs[reg - UNW_ARM_R0]
46 Иначе
47   Возвращает NULL
```

<a id="sym-1607943"></a>

## tdep_uc_addr

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit.c, строка 53 · function

```
HIDDEN void * tdep_uc_addr(unw_tdep_context_t * uc,int reg)
```

AST · строки 53–56

```
55 Возвращает uc_addr (uc, reg)
```

<a id="sym-1607944"></a>

## get_dyn_info_list_addr

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit.c, строка 61 · function

```
int get_dyn_info_list_addr(unw_addr_space_t as,unw_word_t * dyn_info_list_addr,void * arg)
```

AST · строки 61–72

```
64 Ветка препроцессора — #ifndef UNW_LOCAL_ONLY
65   Операция — # pragma weak _U_dyn_info_list_addr
66   Если (!_U_dyn_info_list_addr)
67     Возвращает -UNW_ENOINFO
70 Записывает в *dyn_info_list_addr значение _U_dyn_info_list_addr ()
71 Возвращает 0
```

<a id="sym-1607945"></a>

## validate_mem

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit.c, строка 80 · function

```
int validate_mem(unw_word_t addr)
```

AST · строки 80–113

```
82 Объявляет — int i, victim;
83 Объявляет — size_t len = unw_page_size;
84 Записывает в addr значение uwn_page_start(addr)
86 Если (addr == 0)
87   Возвращает -1
89 Цикл — for (i = 0; i < NLGA; i++)
91   Если (last_good_addr[i] && (addr == last_good_addr[i]))
92     Возвращает 0
95 Если (msync ((void *) addr, len, MS_ASYNC) == -1)
96   Возвращает -1
98 Записывает в victim значение lga_victim
99 Цикл — for (i = 0; i < NLGA; i++)
100   Если (!last_good_addr[victim])
101     Записывает в last_good_addr[victim++] значение addr
102     Возвращает 0
104   Записывает в victim значение (victim + 1) % NLGA
108 Записывает в last_good_addr[victim] значение addr
109 Записывает в victim значение (victim + 1) % NLGA
110 Записывает в lga_victim значение victim
112 Возвращает 0
```

<a id="sym-1607946"></a>

## access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit.c, строка 116 · function

```
int access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST · строки 116–135

```
120 Объявляет — const struct cursor *c = (const struct cursor *) arg;
121 Если (c && validate_mem(addr))
122   Возвращает -1
124 Если (write)
126   Вызывает Debug (16, "mem[%x] <- %x\n", addr, *val)
127   Записывает в *(unw_word_t *) addr значение *val
129 Иначе
131   Записывает в *val значение *(unw_word_t *) addr
132   Вызывает Debug (16, "mem[%x] -> %x\n", addr, *val)
134 Возвращает 0
```

<a id="sym-1607947"></a>

## access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit.c, строка 138 · function

```
int access_reg(unw_addr_space_t as,unw_regnum_t reg,unw_word_t * val,int write,void * arg)
```

AST · строки 138–166

```
141 Объявляет — unw_word_t *addr;
142 Объявляет — unw_tdep_context_t *uc = arg;
144 Если (unw_is_fpreg (reg))
145   Переходит к метке — goto badreg;
147 Вызывает Debug (16, "reg = %s\n", unw_regname (reg))
148 Если (!(addr = uc_addr (uc, reg)))
149   Переходит к метке — goto badreg;
151 Если (write)
153   Записывает в *(unw_word_t *) addr значение *val
154   Вызывает Debug (12, "%s <- %x\n", unw_regname (reg), *val)
156 Иначе
158   Записывает в *val значение *(unw_word_t *) addr
159   Вызывает Debug (12, "%s -> %x\n", unw_regname (reg), *val)
161 Возвращает 0
163 Операция — badreg: Debug (1, "bad register number %u\n", reg);
165 Возвращает -UNW_EBADREG
```

<a id="sym-1607948"></a>

## access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit.c, строка 169 · function

```
int access_fpreg(unw_addr_space_t as,unw_regnum_t reg,unw_fpreg_t * val,int write,void * arg)
```

AST · строки 169–199

```
172 Объявляет — unw_tdep_context_t *uc = arg;
173 Объявляет — unw_fpreg_t *addr;
175 Если (!unw_is_fpreg (reg))
176   Переходит к метке — goto badreg;
178 Если (!(addr = uc_addr (uc, reg)))
179   Переходит к метке — goto badreg;
181 Если (write)
183   Вызывает Debug (12, "%s <- %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
185   Записывает в *(unw_fpreg_t *) addr значение *val
187 Иначе
189   Записывает в *val значение *(unw_fpreg_t *) addr
190   Вызывает Debug (12, "%s -> %08lx.%08lx.%08lx\n", unw_regname (reg), ((long *)val)[0], ((long *)val)[1], ((long *)val)[2])
193 Возвращает 0
195 Операция — badreg: Debug (1, "bad register number %u\n", reg);
198 Возвращает -UNW_EBADREG
```

<a id="sym-1607949"></a>

## get_static_proc_name

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit.c, строка 202 · function

```
int get_static_proc_name(unw_addr_space_t as,unw_word_t ip,char * buf,size_t buf_len,unw_word_t * offp,void * arg)
```

AST · строки 202–207

```
206 Возвращает _Uelf32_get_proc_name (as, getpid (), ip, buf, buf_len, offp)
```

<a id="sym-1607950"></a>

## arm_local_addr_space_init

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit.c, строка 210 · function

```
HIDDEN void arm_local_addr_space_init(void)
```

AST · строки 210–223

```
212 Вызывает memset (&local_addr_space, 0, sizeof (local_addr_space))
213 Записывает в local_addr_space.caching_policy значение UNWI_DEFAULT_CACHING_POLICY
214 Записывает в local_addr_space.acc.find_proc_info значение arm_find_proc_info
215 Записывает в local_addr_space.acc.put_unwind_info значение arm_put_unwind_info
216 Записывает в local_addr_space.acc.get_dyn_info_list_addr значение get_dyn_info_list_addr
217 Записывает в local_addr_space.acc.access_mem значение access_mem
218 Записывает в local_addr_space.acc.access_reg значение access_reg
219 Записывает в local_addr_space.acc.access_fpreg значение access_fpreg
220 Записывает в local_addr_space.acc.resume значение arm_local_resume
221 Записывает в local_addr_space.acc.get_proc_name значение get_static_proc_name
222 Вызывает unw_flush_cache (&local_addr_space, 0, 0)
```

<a id="sym-1607951"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit_local.c, строка 32 · function

```
int unw_init_local(unw_cursor_t * cursor,unw_context_t * uc)
```

AST · строки 32–35

```
34 Возвращает -UNW_EINVAL
```

<a id="sym-1607952"></a>

## unw_init_local_common

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit_local.c, строка 40 · function

```
int unw_init_local_common(unw_cursor_t * cursor,unw_context_t * uc,unsigned use_prev_instr)
```

AST · строки 40–53

```
42 Объявляет — struct cursor *c = (struct cursor *) cursor;
44 Если (!atomic_load(&tdep_init_done))
45   Вызывает tdep_init ()
47 Вызывает Debug (1, "(cursor=%p)\n", c)
49 Записывает в c->dwarf.as значение unw_local_addr_space
50 Записывает в c->dwarf.as_arg значение uc
52 Возвращает common_init (c, use_prev_instr)
```

<a id="sym-1607953"></a>

## unw_init_local

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit_local.c, строка 56 · function

```
int unw_init_local(unw_cursor_t * cursor,unw_context_t * uc)
```

Возвращает результат unw_init_local_common с аргументами cursor, uc, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает unw_init_local_common(cursor, uc, 1)
```

<a id="sym-1607954"></a>

## unw_init_local2

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit_local.c, строка 62 · function

```
int unw_init_local2(unw_cursor_t * cursor,unw_context_t * uc,int flag)
```

AST · строки 62–76

```
64 Если (!flag)
66   Возвращает unw_init_local_common(cursor, uc, 1)
68 Иначе
68   Если (flag == UNW_INIT_SIGNAL_FRAME)
70     Возвращает unw_init_local_common(cursor, uc, 0)
72   Иначе
74     Возвращает -UNW_EINVAL
```

<a id="sym-1607955"></a>

## unw_init_remote

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Ginit_remote.c, строка 29 · function

```
int unw_init_remote(unw_cursor_t * cursor,unw_addr_space_t as,void * as_arg)
```

AST · строки 29–45

```
31 Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
32   Возвращает -UNW_EINVAL
33   Ветка препроцессора — #else /* !UNW_LOCAL_ONLY */
34     Объявляет — struct cursor *c = (struct cursor *) cursor;
36     Если (!atomic_load(&tdep_init_done))
37       Вызывает tdep_init ()
39     Вызывает Debug (1, "(cursor=%p)\n", c)
41     Записывает в c->dwarf.as значение as
42     Записывает в c->dwarf.as_arg значение as_arg
43     Возвращает common_init (c, 0)
```

<a id="sym-1607956"></a>

## arm_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gos-freebsd.c, строка 38 · function

```
HIDDEN int arm_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 38–93

```
40 Объявляет — struct cursor *c = (struct cursor *) cursor;
41 Объявляет — int i, ret, fmt;
42 Объявляет — unw_word_t sc_addr, sp, sp_addr = c->dwarf.cfa;
43 Объявляет — struct dwarf_loc sp_loc = DWARF_LOC (sp_addr, 0);
45 Если ((ret = dwarf_get (&c->dwarf, sp_loc, &sp)) < 0)
46   Возвращает -UNW_EUNSPEC
47 Записывает в fmt значение unw_is_signal_frame(cursor)
49 Записывает в c->dwarf.pi_valid значение 0
51 Если (fmt == UNW_ARM_FRAME_SYSCALL)
53   Записывает в c->sigcontext_format значение ARM_SCF_FREEBSD_SYSCALL
54   Записывает в c->frame_info.frame_type значение UNW_ARM_FRAME_SYSCALL
55   Записывает в c->frame_info.cfa_reg_offset значение 0
56   Записывает в c->dwarf.loc[UNW_ARM_R7] значение c->dwarf.loc[UNW_ARM_R12]
57   Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_ARM_R14], &c->dwarf.ip)
58   Возвращает 1
61 Записывает в c->sigcontext_format значение ARM_SCF_FREEBSD_SIGFRAME
62 Записывает в sc_addr значение sp_addr
66 Записывает в c->sigcontext_sp значение c->dwarf.cfa
67 Записывает в c->sigcontext_pc значение c->dwarf.ip
69 Записывает в c->sigcontext_addr значение sc_addr
70 Записывает в c->frame_info.frame_type значение UNW_ARM_FRAME_SIGRETURN
71 Записывает в c->frame_info.cfa_reg_offset значение sc_addr - sp_addr
73 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
74   Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
79 Операция — #define ROFF(n) (FREEBSD_SC_UCONTEXT_OFF + FREEBSD_UC_MCONTEXT_OFF + \ FREEBSD_MC_R0_OFF + (n) * 4)
81 Операция — #define SL(n) \ c->dwarf.loc[UNW_ARM_R ## n] = DWARF_LOC (sc_addr + ROFF(n), 0);
83 Вызывает SL(0)
83 Вызывает SL(1)
83 Вызывает SL(2)
83 Вызывает SL(3)
83 Вызывает SL(4)
83 Вызывает SL(5)
83 Вызывает SL(6)
83 Вызывает SL(7)
84 Вызывает SL(8)
84 Вызывает SL(9)
84 Вызывает SL(10)
84 Вызывает SL(11)
84 Вызывает SL(12)
84 Вызывает SL(13)
84 Вызывает SL(14)
84 Вызывает SL(15)
85 Операция — #undef SL
86 Операция — #undef ROFF
89 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_ARM_R13], &c->dwarf.cfa)
90 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_ARM_R15], &c->dwarf.ip)
92 Возвращает 1
```

<a id="sym-1607957"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gos-freebsd.c, строка 98 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 98–132

```
100 Объявляет — struct cursor *c = (struct cursor *) cursor;
101 Объявляет — unw_word_t w0, w1, w2, w3, ip;
102 Объявляет — unw_addr_space_t as;
103 Объявляет — unw_accessors_t *a;
104 Объявляет — void *arg;
105 Объявляет — int ret;
107 Записывает в as значение c->dwarf.as
108 Записывает в a значение unw_get_accessors_int (as)
109 Записывает в arg значение c->dwarf.as_arg
111 Записывает в ip значение c->dwarf.ip
113 Если ((ret = (*a->access_mem) (as, ip, &w0, 0, arg)) < 0)
114   Возвращает ret
115 Если ((ret = (*a->access_mem) (as, ip + 4, &w1, 0, arg)) < 0)
116   Возвращает ret
117 Если ((ret = (*a->access_mem) (as, ip + 8, &w2, 0, arg)) < 0)
118   Возвращает ret
119 Если ((ret = (*a->access_mem) (as, ip + 12, &w3, 0, arg)) < 0)
120   Возвращает ret
122 Если (w0 == 0xe1a0000d && w1 == 0xe2800040 && w2 == 0xe59f700c && w3 == 0xef0001a1)
124   Возвращает UNW_ARM_FRAME_SIGRETURN
126 Если ((ret = (*a->access_mem) (as, ip - 4, &w0, 0, arg)) < 0)
127   Возвращает ret
128 Если (w0 == 0xef000000)
129   Возвращает UNW_ARM_FRAME_SYSCALL
131 Возвращает 0
```

<a id="sym-1607958"></a>

## arm_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gos-linux.c, строка 33 · function

```
HIDDEN int arm_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 33–126

```
35 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Объявляет — int i, ret;
37 Объявляет — unw_word_t sc_addr, sp, sp_addr = c->dwarf.cfa;
38 Объявляет — struct dwarf_loc sp_loc = DWARF_LOC (sp_addr, 0);
40 Если ((ret = dwarf_get (&c->dwarf, sp_loc, &sp)) < 0)
41   Возвращает -UNW_EUNSPEC
44 Записывает в ret значение unw_is_signal_frame (cursor)
48 Записывает в c->sigcontext_sp значение c->dwarf.cfa
49 Записывает в c->sigcontext_pc значение c->dwarf.ip
59 Если (ret == 1)
63   Если (sp == 0x5ac3c35a)
65     Записывает в c->sigcontext_format значение ARM_SCF_LINUX_SIGFRAME
66     Записывает в sc_addr значение sp_addr + LINUX_UC_MCONTEXT_OFF
68   Иначе
70     Записывает в c->sigcontext_format значение ARM_SCF_LINUX_OLD_SIGFRAME
71     Записывает в sc_addr значение sp_addr
74 Иначе
74   Если (ret == 2)
78     Если (sp == sp_addr + 8)
80       Записывает в c->sigcontext_format значение ARM_SCF_LINUX_OLD_RT_SIGFRAME
81       Записывает в sc_addr значение sp_addr + 8 + sizeof (siginfo_t) + LINUX_UC_MCONTEXT_OFF
83     Иначе
85       Записывает в c->sigcontext_format значение ARM_SCF_LINUX_RT_SIGFRAME
86       Записывает в sc_addr значение sp_addr + sizeof (siginfo_t) + LINUX_UC_MCONTEXT_OFF
89   Иначе
90     Возвращает -UNW_EUNSPEC
92 Записывает в c->sigcontext_addr значение sc_addr
93 Записывает в c->frame_info.frame_type значение UNW_ARM_FRAME_SIGRETURN
94 Записывает в c->frame_info.cfa_reg_offset значение sc_addr - sp_addr
96 Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
97   Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
102 Записывает в c->dwarf.loc[UNW_ARM_R0] значение DWARF_LOC (sc_addr + LINUX_SC_R0_OFF, 0)
103 Записывает в c->dwarf.loc[UNW_ARM_R1] значение DWARF_LOC (sc_addr + LINUX_SC_R1_OFF, 0)
104 Записывает в c->dwarf.loc[UNW_ARM_R2] значение DWARF_LOC (sc_addr + LINUX_SC_R2_OFF, 0)
105 Записывает в c->dwarf.loc[UNW_ARM_R3] значение DWARF_LOC (sc_addr + LINUX_SC_R3_OFF, 0)
106 Записывает в c->dwarf.loc[UNW_ARM_R4] значение DWARF_LOC (sc_addr + LINUX_SC_R4_OFF, 0)
107 Записывает в c->dwarf.loc[UNW_ARM_R5] значение DWARF_LOC (sc_addr + LINUX_SC_R5_OFF, 0)
108 Записывает в c->dwarf.loc[UNW_ARM_R6] значение DWARF_LOC (sc_addr + LINUX_SC_R6_OFF, 0)
109 Записывает в c->dwarf.loc[UNW_ARM_R7] значение DWARF_LOC (sc_addr + LINUX_SC_R7_OFF, 0)
110 Записывает в c->dwarf.loc[UNW_ARM_R8] значение DWARF_LOC (sc_addr + LINUX_SC_R8_OFF, 0)
111 Записывает в c->dwarf.loc[UNW_ARM_R9] значение DWARF_LOC (sc_addr + LINUX_SC_R9_OFF, 0)
112 Записывает в c->dwarf.loc[UNW_ARM_R10] значение DWARF_LOC (sc_addr + LINUX_SC_R10_OFF, 0)
113 Записывает в c->dwarf.loc[UNW_ARM_R11] значение DWARF_LOC (sc_addr + LINUX_SC_FP_OFF, 0)
114 Записывает в c->dwarf.loc[UNW_ARM_R12] значение DWARF_LOC (sc_addr + LINUX_SC_IP_OFF, 0)
115 Записывает в c->dwarf.loc[UNW_ARM_R13] значение DWARF_LOC (sc_addr + LINUX_SC_SP_OFF, 0)
116 Записывает в c->dwarf.loc[UNW_ARM_R14] значение DWARF_LOC (sc_addr + LINUX_SC_LR_OFF, 0)
117 Записывает в c->dwarf.loc[UNW_ARM_R15] значение DWARF_LOC (sc_addr + LINUX_SC_PC_OFF, 0)
120 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_ARM_R13], &c->dwarf.cfa)
121 Вызывает dwarf_get (&c->dwarf, c->dwarf.loc[UNW_ARM_R15], &c->dwarf.ip)
123 Записывает в c->dwarf.pi_valid значение 0
125 Возвращает 1
```

<a id="sym-1607959"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gos-linux.c, строка 156 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 156–185

```
158 Объявляет — struct cursor *c = (struct cursor *) cursor;
159 Объявляет — unw_word_t w0, ip;
160 Объявляет — unw_addr_space_t as;
161 Объявляет — unw_accessors_t *a;
162 Объявляет — void *arg;
163 Объявляет — int ret;
165 Записывает в as значение c->dwarf.as
166 Записывает в a значение unw_get_accessors_int (as)
167 Записывает в arg значение c->dwarf.as_arg
170 Записывает в ip значение c->dwarf.ip & ~0x1
172 Если ((ret = (*a->access_mem) (as, ip, &w0, 0, arg)) < 0)
173   Возвращает ret
176 Если (w0 == MOV_R7_SIGRETURN || w0 == ARM_SIGRETURN || w0 == THUMB_SIGRETURN || w0 == THUMB2_SIGRETURN)
178   Возвращает 1
180 Иначе
180   Если (w0 == MOV_R7_RT_SIGRETURN || w0 == ARM_RT_SIGRETURN || w0 == THUMB_RT_SIGRETURN || w0 == THUMB2_RT_SIGRETURN)
182     Возвращает 2
184 Возвращает 0
```

<a id="sym-1607960"></a>

## arm_handle_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gos-other.c, строка 33 · function

```
HIDDEN int arm_handle_signal_frame(unw_cursor_t * cursor)
```

AST · строки 33–36

```
35 Возвращает -UNW_EUNSPEC
```

<a id="sym-1607961"></a>

## unw_is_signal_frame

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gos-other.c, строка 39 · function

```
int unw_is_signal_frame(unw_cursor_t * cursor)
```

AST · строки 39–48

```
41 Ветка препроцессора — #if defined(__QNX__)
43   Возвращает 0
44   Ветка препроцессора — #else
45     Вызывает printf ("%s: implement me\n", __FUNCTION__)
46     Возвращает -UNW_ENOINFO
```

<a id="sym-1607962"></a>

## unw_reg_states_iterate

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Greg_states_iterate.c, строка 31 · function

```
int unw_reg_states_iterate(unw_cursor_t * cursor,unw_reg_states_callback cb,void * token)
```

AST · строки 31–37

```
34 Объявляет — struct cursor *c = (struct cursor *) cursor;
36 Возвращает dwarf_reg_states_iterate (&c->dwarf, cb, token)
```

<a id="sym-1607963"></a>

## tdep_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gregs.c, строка 28 · function

```
HIDDEN int tdep_access_reg(struct cursor * c,unw_regnum_t reg,unw_word_t * valp,int write)
```

AST · строки 28–73

```
31 Объявляет — dwarf_loc_t loc = DWARF_NULL_LOC;
33 Выбор ветви — switch (reg)
35   Ветка UNW_ARM_R15
36     Если (write)
37       Записывает в c->dwarf.ip значение *valp
38   Ветка UNW_ARM_R0
39   Ветка UNW_ARM_R1
40   Ветка UNW_ARM_R2
41   Ветка UNW_ARM_R3
42   Ветка UNW_ARM_R4
43   Ветка UNW_ARM_R5
44   Ветка UNW_ARM_R6
45   Ветка UNW_ARM_R7
46   Ветка UNW_ARM_R8
47   Ветка UNW_ARM_R9
48   Ветка UNW_ARM_R10
49   Ветка UNW_ARM_R11
50   Ветка UNW_ARM_R12
51   Ветка UNW_ARM_R14
52     Записывает в loc значение c->dwarf.loc[reg - UNW_ARM_R0]
53     Выходит из ближайшего цикла или switch — break;
55   Ветка UNW_ARM_R13
56   Ветка UNW_ARM_CFA
57     Если (write)
58       Возвращает -UNW_EREADONLYREG
59     Записывает в *valp значение c->dwarf.cfa
60     Возвращает 0
64   Ветка default
65     Вызывает Debug (1, "bad register number %u\n", reg)
66     Возвращает -UNW_EBADREG
69 Если (write)
70   Возвращает dwarf_put (&c->dwarf, loc, *valp)
71 Иначе
72   Возвращает dwarf_get (&c->dwarf, loc, valp)
```

<a id="sym-1607964"></a>

## tdep_access_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gregs.c, строка 78 · function

```
HIDDEN int tdep_access_fpreg(struct cursor * c,unw_regnum_t reg,unw_fpreg_t * valp,int write)
```

AST · строки 78–83

```
81 Вызывает Debug (1, "bad register number %u\n", reg)
82 Возвращает -UNW_EBADREG
```

<a id="sym-1607965"></a>

## arm_local_resume

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gresume.c, строка 33 · function

```
HIDDEN int arm_local_resume(unw_addr_space_t as,unw_cursor_t * cursor,void * arg)
```

AST · строки 33–104

```
35 Ветка препроцессора — #ifdef __linux__
36   Объявляет — struct cursor *c = (struct cursor *) cursor;
37   Объявляет — unw_tdep_context_t *uc = c->dwarf.as_arg;
39   Если (c->sigcontext_format == ARM_SCF_NONE)
43     Объявляет — unsigned long regs[10];
44     Записывает в regs[0] значение uc->regs[4]
45     Записывает в regs[1] значение uc->regs[5]
46     Записывает в regs[2] значение uc->regs[6]
47     Записывает в regs[3] значение uc->regs[7]
48     Записывает в regs[4] значение uc->regs[8]
49     Записывает в regs[5] значение uc->regs[9]
50     Записывает в regs[6] значение uc->regs[10]
51     Записывает в regs[7] значение uc->regs[11]
52     Записывает в regs[8] значение uc->regs[13]
53     Записывает в regs[9] значение uc->regs[15]
55     Операция — struct regs_overlay { char x[sizeof(regs)]; }
59     Операция — __asm__ __volatile__ ( "ldmia %0, {r4-r12, lr}\n" "mov sp, r12\n" "bx lr\n" : : "r" (regs), "m" (*(struct regs_overlay *)regs) )
67   Иначе
71     Объявляет — struct sigcontext *sc = (struct sigcontext *) c->sigcontext_addr;
72     Записывает в sc->arm_r0 значение uc->regs[0]
73     Записывает в sc->arm_r1 значение uc->regs[1]
74     Записывает в sc->arm_r2 значение uc->regs[2]
75     Записывает в sc->arm_r3 значение uc->regs[3]
76     Записывает в sc->arm_r4 значение uc->regs[4]
77     Записывает в sc->arm_r5 значение uc->regs[5]
78     Записывает в sc->arm_r6 значение uc->regs[6]
79     Записывает в sc->arm_r7 значение uc->regs[7]
80     Записывает в sc->arm_r8 значение uc->regs[8]
81     Записывает в sc->arm_r9 значение uc->regs[9]
82     Записывает в sc->arm_r10 значение uc->regs[10]
83     Записывает в sc->arm_fp значение uc->regs[11]
84     Записывает в sc->arm_ip значение uc->regs[12]
85     Записывает в sc->arm_sp значение uc->regs[13]
86     Записывает в sc->arm_lr значение uc->regs[14]
87     Записывает в sc->arm_pc значение uc->regs[15]
89     Обновляет sc->arm_cpsr операцией &= с 0xf9ff03ffUL
93     Операция — __asm__ __volatile__ ( "mov sp, %0\n" "bx %1\n" : : "r" (c->sigcontext_sp), "r" (c->sigcontext_pc) )
99   Вызывает unreachable()
100   Ветка препроцессора — #else
101     Вызывает printf ("%s: implement me\n", __FUNCTION__)
103 Возвращает -UNW_EINVAL
```

<a id="sym-1607966"></a>

## establish_machine_state

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gresume.c, строка 109 · function

```
void establish_machine_state(struct cursor * c)
```

AST · строки 109–133

```
111 Объявляет — unw_addr_space_t as = c->dwarf.as;
112 Объявляет — void *arg = c->dwarf.as_arg;
113 Объявляет — unw_fpreg_t fpval;
114 Объявляет — unw_word_t val;
115 Объявляет — int reg;
117 Вызывает Debug (8, "copying out cursor state\n")
119 Цикл — for (reg = 0; reg <= UNW_REG_LAST; ++reg)
121   Вызывает Debug (16, "copying %s %d\n", unw_regname (reg), reg)
122   Если (unw_is_fpreg (reg))
124     Если (tdep_access_fpreg (c, reg, &fpval, 0) >= 0)
125       Вызывает as->acc.access_fpreg (as, reg, &fpval, 1, arg)
127   Иначе
129     Если (tdep_access_reg (c, reg, &val, 0) >= 0)
130       Вызывает as->acc.access_reg (as, reg, &val, 1, arg)
```

<a id="sym-1607967"></a>

## unw_resume

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gresume.c, строка 136 · function

```
int unw_resume(unw_cursor_t * cursor)
```

AST · строки 136–154

```
138 Объявляет — struct cursor *c = (struct cursor *) cursor;
140 Вызывает Debug (1, "(cursor=%p)\n", c)
142 Если (!c->dwarf.ip)
146   Вызывает Debug (1, "refusing to resume execution at address 0\n")
147   Возвращает -UNW_EINVAL
150 Вызывает establish_machine_state (c)
152 Возвращает (*c->dwarf.as->acc.resume) (c->dwarf.as, (unw_cursor_t *) c, c->dwarf.as_arg)
```

<a id="sym-1607968"></a>

## tdep_stash_frame

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gstash_frame.c, строка 30 · function

```
HIDDEN void tdep_stash_frame(struct dwarf_cursor * d,struct dwarf_reg_state * rs)
```

AST · строки 30–89

```
32 Объявляет — struct cursor *c = (struct cursor *) dwarf_to_cursor (d);
33 Объявляет — unw_tdep_frame_t *f = &c->frame_info;
35 Вызывает Debug (4, "ip=0x%x cfa=0x%x type %d cfa [where=%d val=%d] cfaoff=%d" " ra=0x%x r7 [where=%d val=%d @0x%x] lr [where=%d val=%d @0x%x] " "sp [where=%d val=%d @0x%x]\n", d->ip, d->cfa, f->frame_type, rs->reg.where[DWARF_CFA_REG_COLUMN], rs->reg.val[DWARF_CFA_REG_COLUMN], rs->reg.val[DWARF_CFA_OFF_COLUMN], DWARF_GET_LOC(d->loc[rs->ret_addr_column]), rs->reg.where[R7], rs->reg.val[R7], DWARF_GET_LOC(d->loc[R7]), rs->reg.where[LR], rs->reg.val[LR], DWARF_GET_LOC(d->loc[LR]), rs->reg.where[SP], rs->reg.val[SP], DWARF_GET_LOC(d->loc[SP]))
53 Если (f->frame_type == UNW_ARM_FRAME_OTHER && (rs->reg.where[DWARF_CFA_REG_COLUMN] == DWARF_WHERE_REG) && (rs->reg.val[DWARF_CFA_REG_COLUMN] == R7 || rs->reg.val[DWARF_CFA_REG_COLUMN] == SP) && labs(rs->reg.val[DWARF_CFA_OFF_COLUMN]) < (1 << 29) && rs->ret_addr_column == LR && (rs->reg.where[R7] == DWARF_WHERE_UNDEF || rs->reg.where[R7] == DWARF_WHERE_SAME || (rs->reg.where[R7] == DWARF_WHERE_CFAREL && labs(rs->reg.val[R7]) < (1 << 29) && rs->reg.val[R7]+1 != 0)) && (rs->reg.where[LR] == DWARF_WHERE_UNDEF || rs->reg.where[LR] == DWARF_WHERE_SAME || (rs->reg.where[LR] == DWARF_WHERE_CFAREL && labs(rs->reg.val[LR]) < (1 << 29) && rs->reg.val[LR]+1 != 0)) && (rs->reg.where[SP] == DWARF_WHERE_UNDEF || rs->reg.where[SP] == DWARF_WHERE_SAME || (rs->reg.where[SP] == DWARF_WHERE_CFAREL && labs(rs->reg.val[SP]) < (1 << 29) && rs->reg.val[SP]+1 != 0)))
76   Записывает в f->frame_type значение UNW_ARM_FRAME_STANDARD
77   Записывает в f->cfa_reg_sp значение (rs->reg.val[DWARF_CFA_REG_COLUMN] == SP)
78   Записывает в f->cfa_reg_offset значение rs->reg.val[DWARF_CFA_OFF_COLUMN]
79   Если (rs->reg.where[R7] == DWARF_WHERE_CFAREL)
80     Записывает в f->r7_cfa_offset значение rs->reg.val[R7]
81   Если (rs->reg.where[LR] == DWARF_WHERE_CFAREL)
82     Записывает в f->lr_cfa_offset значение rs->reg.val[LR]
83   Если (rs->reg.where[SP] == DWARF_WHERE_CFAREL)
84     Записывает в f->sp_cfa_offset значение rs->reg.val[SP]
85   Вызывает Debug (4, " standard frame\n")
87 Иначе
88   Вызывает Debug (4, " unusual frame\n")
```

<a id="sym-1607969"></a>

## arm_exidx_step

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gstep.c, строка 36 · function

```
int arm_exidx_step(struct cursor * c)
```

AST · строки 36–89

```
38 Объявляет — unw_word_t old_ip, old_cfa;
39 Объявляет — uint8_t buf[32];
40 Объявляет — int ret;
42 Записывает в old_ip значение c->dwarf.ip
43 Записывает в old_cfa значение c->dwarf.cfa
46 Записывает в c->dwarf.loc[UNW_ARM_R15] значение DWARF_NULL_LOC
47 Объявляет — unw_word_t ip = c->dwarf.ip;
48 Если (c->dwarf.use_prev_instr)
50   Записывает в ip значение (ip & ~(unw_word_t)0x1) - 1
53 Записывает в ret значение unwi_find_dynamic_proc_info (c->dwarf.as, ip, &c->dwarf.pi, 1, c->dwarf.as_arg)
55 Если (ret == -UNW_ENOINFO)
57   Ветка препроцессора — #ifdef UNW_LOCAL_ONLY
58     Если ((ret = arm_find_proc_info2 (c->dwarf.as, ip, &c->dwarf.pi, 1, c->dwarf.as_arg, UNW_ARM_METHOD_EXIDX)) < 0)
61       Возвращает ret
62     Ветка препроцессора — #else
63       Если ((ret = tdep_find_proc_info (&c->dwarf, ip, 1)) < 0)
64         Возвращает ret
68 Если (c->dwarf.pi.format != UNW_INFO_FORMAT_ARM_EXIDX)
69   Возвращает -UNW_ENOINFO
71 Записывает в ret значение arm_exidx_extract (&c->dwarf, buf)
72 Если (ret < 0)
73   Возвращает ret
75 Записывает в ret значение arm_exidx_decode (buf, ret, &c->dwarf)
76 Если (ret < 0)
77   Возвращает ret
79 Если (c->dwarf.ip == old_ip && c->dwarf.cfa == old_cfa)
81   Вызывает Dprintf ("%s: ip and cfa unchanged; stopping here (ip=0x%lx)\n", __FUNCTION__, (long) c->dwarf.ip)
83   Возвращает -UNW_EBADFRAME
86 Записывает в c->dwarf.pi_valid значение 0
88 Возвращает (c->dwarf.ip == 0) ? 0 : 1
```

<a id="sym-1607970"></a>

## unw_step

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gstep.c, строка 92 · function

```
int unw_step(unw_cursor_t * cursor)
```

AST с фрагментами · строки 92–212

```
94 Объявляет — struct cursor *c = (struct cursor *) cursor;
95 Объявляет — int ret = -UNW_EUNSPEC;
96 Объявляет — int has_stopunwind = 0;
98 Вызывает Debug (1, "(cursor=%p)\n", c)
101 Если (unw_is_signal_frame (cursor) > 0)
102   Возвращает arm_handle_signal_frame (cursor)
105 Если (UNW_TRY_METHOD (UNW_ARM_METHOD_EXIDX))
107   Записывает в ret значение arm_exidx_step (c)
108   Вызывает Debug(1, "arm_exidx_step()=%d\n", ret)
109   Если (ret > 0)
110     Возвращает 1
111   Если (ret == 0)
112     Возвращает ret
113   Если (ret == -UNW_ESTOPUNWIND)
114     Записывает в has_stopunwind значение 1
117 Ветка препроцессора — #ifdef CONFIG_DEBUG_FRAME
119   Если (UNW_TRY_METHOD(UNW_ARM_METHOD_DWARF))
121     Вызывает Debug (13, "%s(ret=%d), trying extbl\n", UNW_TRY_METHOD(UNW_ARM_METHOD_EXIDX) ? "arm_exidx_step() failed " : "", ret)
124     Записывает в ret значение dwarf_step (&c->dwarf)
125     Вызывает Debug(1, "dwarf_step()=%d\n", ret)
127     Если (likely (ret > 0))
128       Возвращает 1
130     Если (ret < 0 && ret != -UNW_ENOINFO)
132       Вызывает Debug (2, "returning %d\n", ret)
133       Возвращает ret
139 Если (has_stopunwind)
140   Возвращает -UNW_ESTOPUNWIND
144 Ветка препроцессора — #ifdef __FreeBSD__
145   Если (0)
147     Если (unlikely (ret < 0))
150       Если (UNW_TRY_METHOD(UNW_ARM_METHOD_FRAME))
152         Вызывает Debug (13, "%s%s%s%s(ret=%d), trying frame-chain\n", UNW_TRY_METHOD(UNW_ARM_METHOD_EXIDX) ? "arm_exidx_step() " : "", (UNW_TRY_METHOD(UNW_ARM_METHOD_EXIDX) && UNW_TRY_METHOD(UNW_ARM_METHOD_DWARF)) ? "and " : "", UNW_TRY_METHOD(UNW_ARM_METHOD_DWARF) ? "dwarf_step() " : "", (UNW_TRY_METHOD(UNW_ARM_METHOD_EXIDX) || UNW_TRY_METHOD(UNW_ARM_METHOD_DWARF)) ? "failed " : "", ret)
158         Записывает в ret значение UNW_ESUCCESS
160         Объявляет — unw_word_t instr, i;
161         Объявляет — dwarf_loc_t ip_loc, fp_loc;
162         Объявляет — unw_word_t frame;
166         Если (dwarf_get(&c->dwarf, c->dwarf.loc[UNW_ARM_R11], &frame) < 0)
168           Возвращает 0
170         Цикл — for (i = 0; i < DWARF_NUM_PRESERVED_REGS; ++i)
171           Записывает в c->dwarf.loc[i] значение DWARF_NULL_LOC
173         Если (frame)
175           Если (dwarf_get(&c->dwarf, DWARF_LOC(frame, 0), &instr) < 0)
177             Возвращает 0
179           Обновляет instr операцией -= с 8
180           Если (dwarf_get(&c->dwarf, DWARF_LOC(instr, 0), &instr) < 0)
182             Возвращает 0
184           Если ((instr & 0xFFFFD800) == 0xE92DD800)
187             Записывает в ip_loc значение DWARF_LOC(frame - 4, 0)
188             Записывает в fp_loc значение DWARF_LOC(frame - 12, 0)
190           Иначе
193             Записывает в ip_loc значение DWARF_LOC(frame, 0)
194             Записывает в fp_loc значение DWARF_LOC(frame - 4, 0)
196           Если (dwarf_get(&c->dwarf, ip_loc, &c->dwarf.ip) < 0)
198             Возвращает 0
200           Записывает в c->dwarf.loc[UNW_ARM_R12] значение ip_loc
201           Записывает в c->dwarf.loc[UNW_ARM_R11] значение fp_loc
202           Записывает в c->dwarf.pi_valid значение 0
203           Вызывает Debug(15, "ip=%x\n", c->dwarf.ip)
205         Иначе
207           Записывает в ret значение -UNW_ENOINFO
211   Возвращает ret == -UNW_ENOINFO ? 0 : ret
```

<a id="sym-1607971"></a>

## define_lock

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gtrace.c, строка 50 · prototype

```
define_lock(trace_init_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1607972"></a>

## trace_cache_free

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gtrace.c, строка 60 · function

```
void trace_cache_free(void * arg)
```

AST · строки 60–76

```
62 Объявляет — unw_trace_cache_t *cache = arg;
63 Если (++cache->dtor_count < PTHREAD_DESTRUCTOR_ITERATIONS)
66   Вызывает pthread_setspecific(trace_cache_key, cache)
67   Вызывает Debug(5, "delayed freeing cache %p (%zx to go)\n", cache, PTHREAD_DESTRUCTOR_ITERATIONS - cache->dtor_count)
69   Завершает вызов без значения
71 Записывает в tls_cache_destroyed значение 1
72 Записывает в tls_cache значение NULL
73 Вызывает munmap (cache->frames, (1u << cache->log_size) * sizeof(unw_tdep_frame_t))
74 Вызывает mempool_free (&trace_cache_pool, cache)
75 Вызывает Debug(5, "freed cache %p\n", cache)
```

<a id="sym-1607973"></a>

## trace_cache_init_once

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gtrace.c, строка 80 · function

```
void trace_cache_init_once(void)
```

AST · строки 80–85

```
82 Вызывает pthread_key_create (&trace_cache_key, &trace_cache_free)
83 Вызывает mempool_init (&trace_cache_pool, sizeof (unw_trace_cache_t), 0)
84 Записывает в trace_cache_once_happen значение 1
```

<a id="sym-1607974"></a>

## trace_cache_buckets

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gtrace.c, строка 88 · function

```
unw_tdep_frame_t * trace_cache_buckets(size_t n)
```

AST · строки 88–99

```
90 Объявляет — unw_tdep_frame_t *frames;
91 Объявляет — size_t i;
93 Вызывает GET_MEMORY(frames, n * sizeof (unw_tdep_frame_t))
94 Если (likely(frames != NULL))
95   Цикл — for (i = 0; i < n; ++i)
96     Записывает в frames[i] значение empty_frame
98 Возвращает frames
```

<a id="sym-1607975"></a>

## trace_cache_create

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gtrace.c, строка 105 · function

```
unw_trace_cache_t * trace_cache_create(void)
```

AST · строки 105–137

```
107 Объявляет — unw_trace_cache_t *cache;
109 Если (tls_cache_destroyed)
113   Вызывает Debug(5, "refusing to reallocate cache: " "thread-locals are being deallocated\n")
115   Возвращает NULL
118 Если (! (cache = mempool_alloc(&trace_cache_pool)))
120   Вызывает Debug(5, "failed to allocate cache\n")
121   Возвращает NULL
124 Если (! (cache->frames = trace_cache_buckets(1u << HASH_MIN_BITS)))
126   Вызывает Debug(5, "failed to allocate buckets\n")
127   Вызывает mempool_free(&trace_cache_pool, cache)
128   Возвращает NULL
131 Записывает в cache->log_size значение HASH_MIN_BITS
132 Записывает в cache->used значение 0
133 Записывает в cache->dtor_count значение 0
134 Записывает в tls_cache_destroyed значение 0
135 Вызывает Debug(5, "allocated cache %p\n", cache)
136 Возвращает cache
```

<a id="sym-1607976"></a>

## trace_cache_expand

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gtrace.c, строка 142 · function

```
int trace_cache_expand(unw_trace_cache_t * cache)
```

AST · строки 142–161

```
144 Объявляет — size_t old_size = (1u << cache->log_size);
145 Объявляет — size_t new_log_size = cache->log_size + 2;
146 Объявляет — unw_tdep_frame_t *new_frames = trace_cache_buckets (1u << new_log_size);
148 Если (unlikely(! new_frames))
150   Вызывает Debug(5, "failed to expand cache to 2^%u buckets\n", new_log_size)
151   Возвращает -UNW_ENOMEM
154 Вызывает Debug(5, "expanded cache from 2^%u to 2^%u buckets\n", cache->log_size, new_log_size)
156 Вызывает munmap(cache->frames, old_size * sizeof(unw_tdep_frame_t))
157 Записывает в cache->frames значение new_frames
158 Записывает в cache->log_size значение new_log_size
159 Записывает в cache->used значение 0
160 Возвращает 0
```

<a id="sym-1607977"></a>

## trace_cache_get_unthreaded

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gtrace.c, строка 164 · function

```
unw_trace_cache_t * trace_cache_get_unthreaded(void)
```

AST · строки 164–179

```
166 Объявляет — unw_trace_cache_t *cache;
167 Объявляет — intrmask_t saved_mask;
168 Объявляет — static unw_trace_cache_t *global_cache = NULL;
169 Вызывает lock_acquire (&trace_init_lock, saved_mask)
170 Если (! global_cache)
172   Вызывает mempool_init (&trace_cache_pool, sizeof (unw_trace_cache_t), 0)
173   Записывает в global_cache значение trace_cache_create ()
175 Записывает в cache значение global_cache
176 Вызывает lock_release (&trace_init_lock, saved_mask)
177 Вызывает Debug(5, "using cache %p\n", cache)
178 Возвращает cache
```

<a id="sym-1607978"></a>

## trace_cache_get

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gtrace.c, строка 183 · function

```
unw_trace_cache_t * trace_cache_get(void)
```

AST · строки 183–206

```
185 Объявляет — unw_trace_cache_t *cache;
186 Если (likely (pthread_once != NULL))
188   Вызывает pthread_once(&trace_cache_once, &trace_cache_init_once)
189   Если (!trace_cache_once_happen)
191     Возвращает trace_cache_get_unthreaded()
193   Если (! (cache = tls_cache))
195     Записывает в cache значение trace_cache_create()
196     Вызывает pthread_setspecific(trace_cache_key, cache)
197     Записывает в tls_cache значение cache
199   Вызывает Debug(5, "using cache %p\n", cache)
200   Возвращает cache
202 Иначе
204   Возвращает trace_cache_get_unthreaded()
```

<a id="sym-1607979"></a>

## trace_init_addr

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gtrace.c, строка 217 · function

```
unw_tdep_frame_t * trace_init_addr(unw_tdep_frame_t * f,unw_cursor_t * cursor,unw_word_t cfa,unw_word_t pc,unw_word_t r7,unw_word_t sp)
```

AST · строки 217–270

```
224 Объявляет — struct cursor *c = (struct cursor *) cursor;
225 Объявляет — struct dwarf_cursor *d = &c->dwarf;
226 Объявляет — int ret = -UNW_EINVAL;
229 Записывает в f->virtual_address значение pc
230 Записывает в f->frame_type значение UNW_ARM_FRAME_OTHER
231 Записывает в f->last_frame значение 0
232 Записывает в f->cfa_reg_sp значение -1
233 Записывает в f->cfa_reg_offset значение 0
234 Записывает в f->r7_cfa_offset значение -1
235 Записывает в f->lr_cfa_offset значение -1
236 Записывает в f->sp_cfa_offset значение -1
242 Записывает в d->ip значение pc + d->use_prev_instr
243 Записывает в d->cfa значение cfa
244 Записывает в d->loc[UNW_ARM_R7] значение DWARF_REG_LOC (d, UNW_ARM_R7)
245 Записывает в d->loc[UNW_ARM_R13] значение DWARF_REG_LOC (d, UNW_ARM_R13)
246 Записывает в d->loc[UNW_ARM_R15] значение DWARF_REG_LOC (d, UNW_ARM_R15)
247 Записывает в c->frame_info значение *f
249 Если (likely(dwarf_put (d, d->loc[UNW_ARM_R7], r7) >= 0) && likely(dwarf_put (d, d->loc[UNW_ARM_R13], sp) >= 0) && likely(dwarf_put (d, d->loc[UNW_ARM_R15], pc) >= 0) && likely((ret = unw_step (cursor)) >= 0))
253   Записывает в *f значение c->frame_info
261 Если (ret == 0)
262   Записывает в f->last_frame значение -1
264 Вызывает Debug (3, "frame va %x type %d last %d cfa %s+%d r7 @ cfa%+d lr @ cfa%+d sp @ cfa%+d\n", f->virtual_address, f->frame_type, f->last_frame, f->cfa_reg_sp ? "sp" : "r7", f->cfa_reg_offset, f->r7_cfa_offset, f->lr_cfa_offset, f->sp_cfa_offset)
269 Возвращает f
```

<a id="sym-1607980"></a>

## trace_lookup

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gtrace.c, строка 277 · function

```
unw_tdep_frame_t * trace_lookup(unw_cursor_t * cursor,unw_trace_cache_t * cache,unw_word_t cfa,unw_word_t pc,unw_word_t r7,unw_word_t sp)
```

AST · строки 277–335

```
289 Объявляет — uint32_t i, addr;
290 Объявляет — uint32_t cache_size = 1u << cache->log_size;
291 Объявляет — uint32_t slot = ((pc * 0x9e3779b9) >> 11) & (cache_size-1);
292 Объявляет — unw_tdep_frame_t *frame;
294 Цикл — for (i = 0; i < 16; ++i)
296   Записывает в frame значение &cache->frames[slot]
297   Записывает в addr значение frame->virtual_address
300   Если (likely(addr == pc))
302     Вызывает Debug (4, "found address after %d steps\n", i)
303     Возвращает frame
307   Если (likely(! addr))
308     Выходит из ближайшего цикла или switch — break;
311   Если (++slot >= cache_size)
312     Обновляет slot операцией -= с cache_size
319 Вызывает Debug (4, "updating slot %u after %d steps, replacing 0x%x\n", slot, i, addr)
320 Если (unlikely(addr || cache->used >= cache_size / 2))
322   Если (unlikely(trace_cache_expand (cache) < 0))
323     Возвращает NULL
325   Записывает в cache_size значение 1u << cache->log_size
326   Записывает в slot значение ((pc * 0x9e3779b9) >> 11) & (cache_size-1)
327   Записывает в frame значение &cache->frames[slot]
328   Записывает в addr значение frame->virtual_address
331 Если (! addr)
332   Операция — ++cache->used
334 Возвращает trace_init_addr (frame, cursor, cfa, pc, r7, sp)
```

<a id="sym-1607981"></a>

## tdep_trace

Source/ThirdParty/Android/libunwind/libunwind/src/arm/Gtrace.c, строка 401 · function

```
HIDDEN int tdep_trace(unw_cursor_t * cursor,void ** buffer,int * size)
```

AST · строки 401–556

```
403 Объявляет — struct cursor *c = (struct cursor *) cursor;
404 Объявляет — struct dwarf_cursor *d = &c->dwarf;
405 Объявляет — unw_trace_cache_t *cache;
406 Объявляет — unw_word_t sp, pc, cfa, r7, lr;
407 Объявляет — int maxdepth = 0;
408 Объявляет — int depth = 0;
409 Объявляет — int ret;
412 Если (unlikely(! cursor || ! buffer || ! size || (maxdepth = *size) <= 0))
413   Возвращает -UNW_EINVAL
415 Вызывает Debug (1, "begin ip 0x%x cfa 0x%x\n", d->ip, d->cfa)
418 Записывает в d->stash_frames значение 1
422 Записывает в pc значение d->ip
423 Записывает в sp значение cfa = d->cfa
424 Вызывает ACCESS_MEM_FAST(ret, 0, d, DWARF_GET_LOC(d->loc[UNW_ARM_R7]), r7)
425 Вызывает assert(ret == 0)
426 Записывает в lr значение 0
429 Если (unlikely(! (cache = trace_cache_get())))
431   Вызывает Debug (1, "returning %d, cannot get trace cache\n", -UNW_ENOMEM)
432   Записывает в *size значение 0
433   Записывает в d->stash_frames значение 0
434   Возвращает -UNW_ENOMEM
441 Цикл с условием — while (depth < maxdepth)
443   Обновляет pc операцией -= с d->use_prev_instr
444   Вызывает Debug (2, "depth %d cfa 0x%x pc 0x%x sp 0x%x r7 0x%x\n", depth, cfa, pc, sp, r7)
452   Объявляет — unw_tdep_frame_t *f = trace_lookup (cursor, cache, cfa, pc, r7, sp);
455   Если (unlikely(! f))
457     Записывает в ret значение -UNW_ENOINFO
458     Выходит из ближайшего цикла или switch — break;
461   Вызывает Debug (3, "frame va %x type %d last %d cfa %s+%d r7 @ cfa%+d lr @ cfa%+d sp @ cfa%+d\n", f->virtual_address, f->frame_type, f->last_frame, f->cfa_reg_sp ? "sp" : "r7", f->cfa_reg_offset, f->r7_cfa_offset, f->lr_cfa_offset, f->sp_cfa_offset)
466   Вызывает assert (f->virtual_address == pc)
473   Если (f->last_frame)
474     Выходит из ближайшего цикла или switch — break;
477   Выбор ветви — switch (f->frame_type)
479     Ветка UNW_ARM_FRAME_GUESSED
481       Записывает в c->validate значение 1
483     Ветка UNW_ARM_FRAME_STANDARD
485       Записывает в cfa значение (f->cfa_reg_sp ? sp : r7) + f->cfa_reg_offset
486       Если (likely(f->lr_cfa_offset != -1))
487         Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + f->lr_cfa_offset, pc)
488       Иначе
488         Если (lr != 0)
491           Записывает в pc значение lr
492           Записывает в lr значение 0
494       Если (likely(ret >= 0) && likely(f->r7_cfa_offset != -1))
495         Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + f->r7_cfa_offset, r7)
498       Записывает в sp значение cfa
501       Записывает в d->use_prev_instr значение 1
502       Выходит из ближайшего цикла или switch — break;
504     Ветка UNW_ARM_FRAME_SIGRETURN
505       Записывает в cfa значение cfa + f->cfa_reg_offset
506     Ветка препроцессора — #if defined(__linux__)
507       Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + LINUX_SC_PC_OFF, pc)
508       Если (likely(ret >= 0))
509         Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + LINUX_SC_R7_OFF, r7)
510       Если (likely(ret >= 0))
511         Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + LINUX_SC_SP_OFF, sp)
514       Если (likely(ret >= 0))
515         Вызывает ACCESS_MEM_FAST(ret, c->validate, d, cfa + LINUX_SC_LR_OFF, lr)
516       Ветка препроцессора — #elif defined(__FreeBSD__)
517         Вызывает printf("XXX\n")
522     Записывает в cfa значение sp
525     Записывает в d->use_prev_instr значение 0
526     Выходит из ближайшего цикла или switch — break;
528     Ветка UNW_ARM_FRAME_SYSCALL
529       Вызывает printf("XXX1\n")
530       Выходит из ближайшего цикла или switch — break;
532     Ветка default
536       Записывает в ret значение -UNW_ESTOPUNWIND
537       Выходит из ближайшего цикла или switch — break;
540   Вызывает Debug (4, "new cfa 0x%x pc 0x%x sp 0x%x r7 0x%x\n", cfa, pc, sp, r7)
544   Если (unlikely(ret < 0 || pc < 0x4000))
545     Выходит из ближайшего цикла или switch — break;
548   Записывает в buffer[depth++] значение (void *) (pc - d->use_prev_instr)
551 Ветка препроцессора — #if UNW_DEBUG
552   Вызывает Debug (1, "returning %d, depth %d\n", ret, depth)
554 Записывает в *size значение depth
555 Возвращает ret
```

<a id="sym-1607982"></a>

## main

Source/ThirdParty/Android/libunwind/libunwind/src/arm/gen-offsets.c, строка 13 · function

```
int main(void)
```

AST · строки 13–54

```
15 Вызывает printf ( "/* Linux-specific definitions: */\n\n" "/* Define various structure offsets to simplify cross-compilation.  */\n\n" "/* Offsets for ARM Linux \"ucontext_t\":  */\n\n")
22 Вызывает UC ("FLAGS", uc_flags)
23 Вызывает UC ("LINK", uc_link)
24 Вызывает UC ("STACK", uc_stack)
25 Вызывает UC ("MCONTEXT", uc_mcontext)
26 Вызывает UC ("SIGMASK", uc_sigmask)
27 Вызывает UC ("REGSPACE", uc_regspace)
29 Вызывает printf ("\n/* Offsets for ARM Linux \"struct sigcontext\":  */\n\n")
31 Вызывает SC ("TRAPNO", trap_no)
32 Вызывает SC ("ERRORCODE", error_code)
33 Вызывает SC ("OLDMASK", oldmask)
34 Вызывает SC ("R0", arm_r0)
35 Вызывает SC ("R1", arm_r1)
36 Вызывает SC ("R2", arm_r2)
37 Вызывает SC ("R3", arm_r3)
38 Вызывает SC ("R4", arm_r4)
39 Вызывает SC ("R5", arm_r5)
40 Вызывает SC ("R6", arm_r6)
41 Вызывает SC ("R7", arm_r7)
42 Вызывает SC ("R8", arm_r8)
43 Вызывает SC ("R9", arm_r9)
44 Вызывает SC ("R10", arm_r10)
45 Вызывает SC ("FP", arm_fp)
46 Вызывает SC ("IP", arm_ip)
47 Вызывает SC ("SP", arm_sp)
48 Вызывает SC ("LR", arm_lr)
49 Вызывает SC ("PC", arm_pc)
50 Вызывает SC ("CPSR", arm_cpsr)
51 Вызывает SC ("FAULTADDR", fault_address)
53 Возвращает 0
```

<a id="sym-1607983"></a>

## unw_is_fpreg

Source/ThirdParty/Android/libunwind/libunwind/src/arm/is_fpreg.c, строка 31 · function

```
int unw_is_fpreg(int regnum)
```

AST · строки 31–39

```
33 Возвращает ((regnum >= UNW_ARM_S0 && regnum <= UNW_ARM_S31) || (regnum >= UNW_ARM_F0 && regnum <= UNW_ARM_F7) || (regnum >= UNW_ARM_wCGR0 && regnum <= UNW_ARM_wCGR7) || (regnum >= UNW_ARM_wR0 && regnum <= UNW_ARM_wR15) || (regnum >= UNW_ARM_wC0 && regnum <= UNW_ARM_wC7) || (regnum >= UNW_ARM_D0 && regnum <= UNW_ARM_D31))
```

<a id="sym-1607984"></a>

## unw_regname

Source/ThirdParty/Android/libunwind/libunwind/src/arm/regname.c, строка 84 · function

```
const char * unw_regname(unw_regnum_t reg)
```

AST · строки 84–90

```
86 Если (reg < (unw_regnum_t) ARRAY_SIZE (regname))
87   Возвращает regname[reg]
88 Иначе
89   Возвращает "???"
```

<a id="sym-1607985"></a>

## _UCD_access_mem

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_access_mem.c, строка 28 · function

```
int _UCD_access_mem(unw_addr_space_t as,unw_word_t addr,unw_word_t * val,int write,void * arg)
```

AST с фрагментами · строки 28–98

```
31 Если (write)
33   Вызывает Debug(0, "write is not supported\n")
34   Возвращает -UNW_EINVAL
37 Объявляет — struct UCD_info *ui = arg;
39 Объявляет — unw_word_t addr_last = addr + sizeof(*val)-1;
40 Объявляет — coredump_phdr_t *phdr;
41 Объявляет — unsigned i;
42 Цикл — for (i = 0; i < ui->phdrs_count; i++)
44   Записывает в phdr значение &ui->phdrs[i]
45   Если (phdr->p_vaddr <= addr && addr_last < phdr->p_vaddr + phdr->p_memsz)
47     Переходит к метке — goto found;
50 Вызывает Debug(1, "addr 0x%llx is unmapped\n", (unsigned long long)addr)
51 Возвращает -UNW_EINVAL
53 Операция — found: ;
55 Объявляет — const char *filename UNUSED;
56 Объявляет — off_t fileofs;
57 Объявляет — int fd;
58 Если (addr_last >= phdr->p_vaddr + phdr->p_filesz)
62   Если (phdr->backing_fd < 0)
64     Вызывает Debug(1, "access to not-present data in phdr[%d]: addr:0x%llx\n", i, (unsigned long long)addr )
67     Возвращает -UNW_EINVAL
69   Записывает в filename значение phdr->backing_filename
70   Записывает в fileofs значение addr - phdr->p_vaddr
71   Записывает в fd значение phdr->backing_fd
72   Переходит к метке — goto read;
75 Записывает в filename значение ui->coredump_filename
76 Записывает в fileofs значение phdr->p_offset + (addr - phdr->p_vaddr)
77 Записывает в fd значение ui->coredump_fd
78 Операция — read: if (lseek(fd, fileofs, SEEK_SET) != fileofs) goto read_error;
81 Если (read(fd, val, sizeof(*val)) != sizeof(*val))
82   Переходит к метке — goto read_error;
84 Вызывает Debug(1, "0x%llx <- [addr:0x%llx fileofs:0x%llx]\n", (unsigned long long)(*val), (unsigned long long)addr, (unsigned long long)fileofs )
89 Возвращает 0
91 Операция — read_error: Debug(1, "access out of file: addr:0x%llx fileofs:%llx file:'%s'\n", (unsigned long long)addr, (unsigned long long)fileofs, filename );
97 Возвращает -UNW_EINVAL
```

<a id="sym-1607986"></a>

## _UCD_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_access_reg_freebsd.c, строка 29 · function

```
int _UCD_access_reg(unw_addr_space_t as,unw_regnum_t regnum,unw_word_t * valp,int write,void * arg)
```

AST · строки 29–157

```
33 Если (write)
35   Вызывает Debug(0, "write is not supported\n")
36   Возвращает -UNW_EINVAL
39 Объявляет — struct UCD_info *ui = arg;
41 Ветка препроцессора — #if defined(UNW_TARGET_X86)
42   Выбор ветви — switch (regnum)
43     Ветка UNW_X86_EAX
44       Записывает в *valp значение ui->prstatus->pr_reg.r_eax
45       Выходит из ближайшего цикла или switch — break;
46     Ветка UNW_X86_EDX
47       Записывает в *valp значение ui->prstatus->pr_reg.r_edx
48       Выходит из ближайшего цикла или switch — break;
49     Ветка UNW_X86_ECX
50       Записывает в *valp значение ui->prstatus->pr_reg.r_ecx
51       Выходит из ближайшего цикла или switch — break;
52     Ветка UNW_X86_EBX
53       Записывает в *valp значение ui->prstatus->pr_reg.r_ebx
54       Выходит из ближайшего цикла или switch — break;
55     Ветка UNW_X86_ESI
56       Записывает в *valp значение ui->prstatus->pr_reg.r_esi
57       Выходит из ближайшего цикла или switch — break;
58     Ветка UNW_X86_EDI
59       Записывает в *valp значение ui->prstatus->pr_reg.r_edi
60       Выходит из ближайшего цикла или switch — break;
61     Ветка UNW_X86_EBP
62       Записывает в *valp значение ui->prstatus->pr_reg.r_ebp
63       Выходит из ближайшего цикла или switch — break;
64     Ветка UNW_X86_ESP
65       Записывает в *valp значение ui->prstatus->pr_reg.r_esp
66       Выходит из ближайшего цикла или switch — break;
67     Ветка UNW_X86_EIP
68       Записывает в *valp значение ui->prstatus->pr_reg.r_eip
69       Выходит из ближайшего цикла или switch — break;
70     Ветка UNW_X86_EFLAGS
71       Записывает в *valp значение ui->prstatus->pr_reg.r_eflags
72       Выходит из ближайшего цикла или switch — break;
73     Ветка UNW_X86_TRAPNO
74       Записывает в *valp значение ui->prstatus->pr_reg.r_trapno
75       Выходит из ближайшего цикла или switch — break;
76     Ветка default
77       Вызывает Debug(0, "bad regnum:%d\n", regnum)
78       Возвращает -UNW_EINVAL
80   Ветка препроцессора — #elif defined(UNW_TARGET_X86_64)
81     Выбор ветви — switch (regnum)
82       Ветка UNW_X86_64_RAX
83         Записывает в *valp значение ui->prstatus->pr_reg.r_rax
84         Выходит из ближайшего цикла или switch — break;
85       Ветка UNW_X86_64_RDX
86         Записывает в *valp значение ui->prstatus->pr_reg.r_rdx
87         Выходит из ближайшего цикла или switch — break;
88       Ветка UNW_X86_64_RCX
89         Записывает в *valp значение ui->prstatus->pr_reg.r_rcx
90         Выходит из ближайшего цикла или switch — break;
91       Ветка UNW_X86_64_RBX
92         Записывает в *valp значение ui->prstatus->pr_reg.r_rbx
93         Выходит из ближайшего цикла или switch — break;
94       Ветка UNW_X86_64_RSI
95         Записывает в *valp значение ui->prstatus->pr_reg.r_rsi
96         Выходит из ближайшего цикла или switch — break;
97       Ветка UNW_X86_64_RDI
98         Записывает в *valp значение ui->prstatus->pr_reg.r_rdi
99         Выходит из ближайшего цикла или switch — break;
100       Ветка UNW_X86_64_RBP
101         Записывает в *valp значение ui->prstatus->pr_reg.r_rbp
102         Выходит из ближайшего цикла или switch — break;
103       Ветка UNW_X86_64_RSP
104         Записывает в *valp значение ui->prstatus->pr_reg.r_rsp
105         Выходит из ближайшего цикла или switch — break;
106       Ветка UNW_X86_64_RIP
107         Записывает в *valp значение ui->prstatus->pr_reg.r_rip
108         Выходит из ближайшего цикла или switch — break;
109       Ветка default
110         Вызывает Debug(0, "bad regnum:%d\n", regnum)
111         Возвращает -UNW_EINVAL
113     Ветка препроцессора — #elif defined(UNW_TARGET_ARM)
114       Если (regnum >= UNW_ARM_R0 && regnum <= UNW_ARM_R12)
115         Записывает в *valp значение ui->prstatus->pr_reg.r[regnum]
116       Иначе
117         Выбор ветви — switch (regnum)
118           Ветка UNW_ARM_R13
119             Записывает в *valp значение ui->prstatus->pr_reg.r_sp
120             Выходит из ближайшего цикла или switch — break;
121           Ветка UNW_ARM_R14
122             Записывает в *valp значение ui->prstatus->pr_reg.r_lr
123             Выходит из ближайшего цикла или switch — break;
124           Ветка UNW_ARM_R15
125             Записывает в *valp значение ui->prstatus->pr_reg.r_pc
126             Выходит из ближайшего цикла или switch — break;
127           Ветка default
128             Вызывает Debug(0, "bad regnum:%d\n", regnum)
129             Возвращает -UNW_EINVAL
132       Ветка препроцессора — #elif defined(UNW_TARGET_AARCH64)
133         Если (regnum >= UNW_AARCH64_X0 && regnum < UNW_AARCH64_X30)
134           Записывает в *valp значение ui->prstatus->pr_reg.x[regnum]
135         Иначе
136           Выбор ветви — switch (regnum)
137             Ветка UNW_AARCH64_SP
138               Записывает в *valp значение ui->prstatus->pr_reg.sp
139               Выходит из ближайшего цикла или switch — break;
140             Ветка UNW_AARCH64_X30
141               Записывает в *valp значение ui->prstatus->pr_reg.lr
142               Выходит из ближайшего цикла или switch — break;
143             Ветка UNW_AARCH64_PC
144               Записывает в *valp значение ui->prstatus->pr_reg.elr
145               Выходит из ближайшего цикла или switch — break;
146             Ветка default
147               Вызывает Debug(0, "bad regnum:%d\n", regnum)
148               Возвращает -UNW_EINVAL
152         Ветка препроцессора — #else
153           Операция — #error Port me
156 Возвращает 0
```

<a id="sym-1607987"></a>

## _UCD_access_reg

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_access_reg_linux.c, строка 30 · function

```
int _UCD_access_reg(unw_addr_space_t as,unw_regnum_t regnum,unw_word_t * valp,int write,void * arg)
```

AST · строки 30–194

```
34 Объявляет — struct UCD_info *ui = arg;
36 Если (write)
38   Вызывает Debug(0, "write is not supported\n")
39   Возвращает -UNW_EINVAL
42 Если (regnum < 0)
43   Переходит к метке — goto badreg;
45 Ветка препроцессора — #if defined(UNW_TARGET_AARCH64)
46   Если (regnum >= UNW_AARCH64_FPCR)
47     Переходит к метке — goto badreg;
48   Ветка препроцессора — #elif defined(UNW_TARGET_ARM)
49     Если (regnum >= 16)
50       Переходит к метке — goto badreg;
51     Ветка препроцессора — #elif defined(UNW_TARGET_SH)
52       Если (regnum > UNW_SH_PR)
53         Переходит к метке — goto badreg;
54       Ветка препроцессора — #elif defined(UNW_TARGET_TILEGX)
55         Если (regnum > UNW_TILEGX_CFA)
56           Переходит к метке — goto badreg;
57         Ветка препроцессора — #elif defined(UNW_TARGET_S390X)
58           Если (regnum > UNW_S390X_R15)
59             Переходит к метке — goto badreg;
60           Ветка препроцессора — #elif defined(UNW_TARGET_IA64) || defined(UNW_TARGET_HPPA) || defined(UNW_TARGET_PPC32) || defined(UNW_TARGET_PPC64)
61             Если (regnum >= ARRAY_SIZE(ui->prstatus->pr_reg))
62               Переходит к метке — goto badreg;
63             Ветка препроцессора — #elif defined(UNW_TARGET_RISCV)
64               Если (regnum == UNW_RISCV_PC)
65                 Записывает в regnum значение 0
66               Иначе
66                 Если (regnum > UNW_RISCV_X31)
67                   Переходит к метке — goto badreg;
68               Ветка препроцессора — #elif defined(UNW_TARGET_LOONGARCH64)
69                 Операция — # include <asm/reg.h>
71                 Объявляет — static const uint8_t remap_regs[] = { [UNW_LOONGARCH64_R0] = LOONGARCH64_EF_R0, [UNW_LOONGARCH64_R1] = LOONGARCH64_EF_R1, [UNW_LOONGARCH64_R2] = LOONGARCH64_EF_R2, [UNW_LOONGARCH64_R3] = LOONGARCH64_EF_R3, [UNW_LOONGARCH64_R4] = LOONGARCH64_EF_R4, [UNW_LOONGARCH64_R5] = LOONGARCH64_EF_R5, [UNW_LOONGARCH64_R6] = LOONGARCH64_EF_R6, [UNW_LOONGARCH64_R7] = LOONGARCH64_EF_R7, [UNW_LOONGARCH64_R8] = LOONGARCH64_EF_R8, [UNW_LOONGARCH64_R9] = LOONGARCH64_EF_R9, [UNW_LOONGARCH64_R10] = LOONGARCH64_EF_R10, [UNW_LOONGARCH64_R11] = LOONGARCH64_EF_R11, [UNW_LOONGARCH64_R12] = LOONGARCH64_EF_R12, [UNW_LOONGARCH64_R13] = LOONGARCH64_EF_R13, [UNW_LOONGARCH64_R14] = LOONGARCH64_EF_R14, [UNW_LOONGARCH64_R15] = LOONGARCH64_EF_R15, [UNW_LOONGARCH64_R16] = LOONGARCH64_EF_R16, [UNW_LOONGARCH64_R17] = LOONGARCH64_EF_R17, [UNW_LOONGARCH64_R18] = LOONGARCH64_EF_R18, [UNW_LOONGARCH64_R19] = LOONGARCH64_EF_R19, [UNW_LOONGARCH64_R20] = LOONGARCH64_EF_R20, [UNW_LOONGARCH64_R21] = LOONGARCH64_EF_R21, [UNW_LOONGARCH64_R22] = LOONGARCH64_EF_R22, [UNW_LOONGARCH64_R23] = LOONGARCH64_EF_R23, [UNW_LOONGARCH64_R24] = LOONGARCH64_EF_R24, [UNW_LOONGARCH64_R25] = LOONGARCH64_EF_R25, [UNW_LOONGARCH64_R28] = LOONGARCH64_EF_R28, [UNW_LOONGARCH64_R29] = LOONGARCH64_EF_R29, [UNW_LOONGARCH64_R30] = LOONGARCH64_EF_R30, [UNW_LOONGARCH64_R31] = LOONGARCH64_EF_R31, [UNW_LOONGARCH64_PC] = LOONGARCH64_EF_CSR_EPC, };
105                 Ветка препроцессора — #else
106                   Ветка препроцессора — #if defined(UNW_TARGET_MIPS)
107                     Объявляет — static const uint8_t remap_regs[] = { [UNW_MIPS_R0] = EF_REG0, [UNW_MIPS_R1] = EF_REG1, [UNW_MIPS_R2] = EF_REG2, [UNW_MIPS_R3] = EF_REG3, [UNW_MIPS_R4] = EF_REG4, [UNW_MIPS_R5] = EF_REG5, [UNW_MIPS_R6] = EF_REG6, [UNW_MIPS_R7] = EF_REG7, [UNW_MIPS_R8] = EF_REG8, [UNW_MIPS_R9] = EF_REG9, [UNW_MIPS_R10] = EF_REG10, [UNW_MIPS_R11] = EF_REG11, [UNW_MIPS_R12] = EF_REG12, [UNW_MIPS_R13] = EF_REG13, [UNW_MIPS_R14] = EF_REG14, [UNW_MIPS_R15] = EF_REG15, [UNW_MIPS_R16] = EF_REG16, [UNW_MIPS_R17] = EF_REG17, [UNW_MIPS_R18] = EF_REG18, [UNW_MIPS_R19] = EF_REG19, [UNW_MIPS_R20] = EF_REG20, [UNW_MIPS_R21] = EF_REG21, [UNW_MIPS_R22] = EF_REG22, [UNW_MIPS_R23] = EF_REG23, [UNW_MIPS_R24] = EF_REG24, [UNW_MIPS_R25] = EF_REG25, [UNW_MIPS_R28] = EF_REG28, [UNW_MIPS_R29] = EF_REG29, [UNW_MIPS_R30] = EF_REG30, [UNW_MIPS_R31] = EF_REG31, [UNW_MIPS_PC] = EF_CP0_EPC, };
141                     Ветка препроцессора — #elif defined(UNW_TARGET_X86)
142                       Объявляет — static const uint8_t remap_regs[] = { /* names from libunwind-x86.h */ [UNW_X86_EAX] = offsetof(struct user_regs_struct, eax) / sizeof(long), [UNW_X86_EDX] = offsetof(struct user_regs_struct, edx) / sizeof(long), [UNW_X86_ECX] = offsetof(struct user_regs_struct, ecx) / sizeof(long), [UNW_X86_EBX] = offsetof(struct user_regs_struct, ebx) / sizeof(long), [UNW_X86_ESI] = offsetof(struct user_regs_struct, esi) / sizeof(long), [UNW_X86_EDI] = offsetof(struct user_regs_struct, edi) / sizeof(long), [UNW_X86_EBP] = offsetof(struct user_regs_struct, ebp) / sizeof(long), [UNW_X86_ESP] = offsetof(struct user_regs_struct, esp) / sizeof(long), [UNW_X86_EIP] = offsetof(struct user_regs_struct, eip) / sizeof(long), [UNW_X86_EFLAGS] = offsetof(struct user_regs_struct, eflags) / sizeof(long), [UNW_X86_TRAPNO] = offsetof(struct user_regs_struct, orig_eax) / sizeof(long), };
157                       Ветка препроцессора — #elif defined(UNW_TARGET_X86_64)
158                         Объявляет — static const int8_t remap_regs[] = { [UNW_X86_64_RAX] = offsetof(struct user_regs_struct, rax) / sizeof(long), [UNW_X86_64_RDX] = offsetof(struct user_regs_struct, rdx) / sizeof(long), [UNW_X86_64_RCX] = offsetof(struct user_regs_struct, rcx) / sizeof(long), [UNW_X86_64_RBX] = offsetof(struct user_regs_struct, rbx) / sizeof(long), [UNW_X86_64_RSI] = offsetof(struct user_regs_struct, rsi) / sizeof(long), [UNW_X86_64_RDI] = offsetof(struct user_regs_struct, rdi) / sizeof(long), [UNW_X86_64_RBP] = offsetof(struct user_regs_struct, rbp) / sizeof(long), [UNW_X86_64_RSP] = offsetof(struct user_regs_struct, rsp) / sizeof(long), [UNW_X86_64_RIP] = offsetof(struct user_regs_struct, rip) / sizeof(long), };
170                         Ветка препроцессора — #else
171                           Операция — #error Port me
174                   Если (regnum >= (unw_regnum_t)ARRAY_SIZE(remap_regs))
175                     Переходит к метке — goto badreg;
177                   Записывает в regnum значение remap_regs[regnum]
183 Вызывает Debug(1, "pr_reg[%d]:%ld (0x%lx)\n", regnum, (long)ui->prstatus->pr_reg[regnum], (long)ui->prstatus->pr_reg[regnum] )
187 Записывает в *valp значение ui->prstatus->pr_reg[regnum]
189 Возвращает 0
191 Операция — badreg: Debug(0, "bad regnum:%d\n", regnum);
193 Возвращает -UNW_EINVAL
```

<a id="sym-1607988"></a>

## _UCD_elf_read_segment

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_corefile_elf.c, строка 48 · function

```
HIDDEN int _UCD_elf_read_segment(struct UCD_info * ui,coredump_phdr_t * phdr,uint8_t ** segment,size_t * segment_size)
```

AST · строки 48–75

```
50 Объявляет — int ret = -UNW_EUNSPEC;
51 Если (lseek(ui->coredump_fd, phdr->p_offset, SEEK_SET) != (off_t)phdr->p_offset)
53   Вызывает Debug(0, "errno %d setting offset to %lu in '%s': %s\n", errno, phdr->p_offset, ui->coredump_filename, strerror(errno))
55   Возвращает ret
58 Записывает в *segment_size значение phdr->p_filesz
59 Записывает в *segment значение malloc(*segment_size)
60 Если (*segment == NULL)
62   Вызывает Debug(0, "error %zu bytes of memory for segment\n", *segment_size)
63   Возвращает ret
66 Если (read(ui->coredump_fd, *segment, *segment_size) != (ssize_t)*segment_size)
68   Вызывает Debug(0, "errno %d reading %zu bytes from '%s': %s\n", errno, *segment_size, ui->coredump_filename, strerror(errno))
70   Возвращает ret
73 Записывает в ret значение UNW_ESUCCESS
74 Возвращает ret
```

<a id="sym-1607989"></a>

## _UCD_elf_visit_notes

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_corefile_elf.c, строка 97 · function

```
HIDDEN int _UCD_elf_visit_notes(uint8_t * segment,size_t segment_size,note_visitor_t visit,void * arg)
```

AST · строки 97–125

```
99 Объявляет — int ret = UNW_ESUCCESS;
100 Объявляет — size_t parsed_size = 0;
101 Цикл с условием — while (parsed_size < segment_size)
108   Объявляет — Elf64_Nhdr *note = (Elf64_Nhdr *)(segment + parsed_size);
109   Объявляет — unsigned header_size = sizeof(Elf64_Nhdr);
110   Объявляет — unsigned name_size = UNW_ALIGN(note->n_namesz, 4);
111   Объявляет — unsigned desc_size = UNW_ALIGN(note->n_descsz, 4);
112   Объявляет — unsigned note_size = header_size + name_size + desc_size;
113   Объявляет — char *name = (char *)(note) + header_size;
114   Объявляет — uint8_t *desc = (uint8_t *)(note) + header_size + name_size;
116   Записывает в ret значение visit(note->n_namesz, note->n_descsz, note->n_type, name, desc, arg)
117   Если (ret != UNW_ESUCCESS)
119     Выходит из ближайшего цикла или switch — break;
122   Обновляет parsed_size операцией += с note_size
124 Возвращает ret
```

<a id="sym-1607990"></a>

## _UCD_create

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_create.c, строка 46 · function

```
struct:UCD_info * _UCD_create(const char * filename)
```

AST · строки 46–228

```
48 Объявляет — union { Elf32_Ehdr h32; Elf64_Ehdr h64; } elf_header;
53 Операция — #define elf_header32 elf_header.h32
54 Операция — #define elf_header64 elf_header.h64
55 Объявляет — bool _64bits;
57 Объявляет — struct UCD_info *ui = memset(malloc(sizeof(*ui)), 0, sizeof(*ui));
58 Записывает в ui->edi.di_cache.format значение -1
59 Записывает в ui->edi.di_debug.format значение -1
60 Ветка препроцессора — #if UNW_TARGET_IA64
61   Записывает в ui->edi.ktab.format значение -1
64 Объявляет — int fd = ui->coredump_fd = open(filename, O_RDONLY);
65 Если (fd < 0)
66   Переходит к метке — goto err;
67 Записывает в ui->coredump_filename значение strdup(filename)
72 Если (read(fd, &elf_header64, sizeof(elf_header64)) != sizeof(elf_header64))
74   Вызывает Debug(0, "'%s' is not an ELF file\n", filename)
75   Переходит к метке — goto err;
78 Если (memcmp(&elf_header32, ELFMAG, SELFMAG) != 0)
80   Вызывает Debug(0, "'%s' is not an ELF file\n", filename)
81   Переходит к метке — goto err;
84 Если (elf_header32.e_ident[EI_CLASS] != ELFCLASS32 && elf_header32.e_ident[EI_CLASS] != ELFCLASS64)
87   Вызывает Debug(0, "'%s' is not a 32/64 bit ELF file\n", filename)
88   Переходит к метке — goto err;
91 Если (target_is_big_endian() && (elf_header32.e_ident[EI_DATA] == ELFDATA2LSB))
93   Вызывает Debug(0, "'%s' is endian-incompatible\n", filename)
94   Переходит к метке — goto err;
97 Записывает в _64bits значение (elf_header32.e_ident[EI_CLASS] == ELFCLASS64)
98 Если (_64bits && sizeof(elf_header64.e_entry) > sizeof(off_t))
100   Вызывает Debug(0, "Can't process '%s': 64-bit file " "while only %ld bits are supported", filename, 8L * sizeof(off_t))
103   Переходит к метке — goto err;
107 Если (_64bits ? 0 /* todo: (elf_header64.e_ehsize != NN || elf_header64.e_phentsize != NN) */ : (elf_header32.e_ehsize != 52 || elf_header32.e_phentsize != 32) )
112   Вызывает Debug(0, "'%s' has wrong e_ehsize or e_phentsize\n", filename)
113   Переходит к метке — goto err;
116 Объявляет — off_t ofs = (_64bits ? elf_header64.e_phoff : elf_header32.e_phoff);
117 Если (lseek(fd, ofs, SEEK_SET) != ofs)
119   Вызывает Debug(0, "Can't read phdrs from '%s'\n", filename)
120   Переходит к метке — goto err;
122 Объявляет — unsigned size = ui->phdrs_count = (_64bits ? elf_header64.e_phnum : elf_header32.e_phnum);
123 Объявляет — coredump_phdr_t *phdrs = ui->phdrs = memset(malloc(size * sizeof(phdrs[0])), 0, size * sizeof(phdrs[0]));
124 Если (_64bits)
126   Объявляет — coredump_phdr_t *cur = phdrs;
127   Объявляет — unsigned i = 0;
128   Цикл с условием — while (i < size)
130     Объявляет — Elf64_Phdr hdr64;
131     Если (read(fd, &hdr64, sizeof(hdr64)) != sizeof(hdr64))
133       Вызывает Debug(0, "Can't read phdrs from '%s'\n", filename)
134       Переходит к метке — goto err;
136     Записывает в cur->p_type значение hdr64.p_type
137     Записывает в cur->p_flags значение hdr64.p_flags
138     Записывает в cur->p_offset значение hdr64.p_offset
139     Записывает в cur->p_vaddr значение hdr64.p_vaddr
142     Записывает в cur->p_filesz значение hdr64.p_filesz
143     Записывает в cur->p_memsz значение hdr64.p_memsz
144     Записывает в cur->p_align значение hdr64.p_align
146     Записывает в cur->backing_fd значение -1
147     Записывает в cur->backing_filesize значение hdr64.p_filesz
148     Операция — i++
149     Операция — cur++
151 Иначе
152   Объявляет — coredump_phdr_t *cur = phdrs;
153   Объявляет — unsigned i = 0;
154   Цикл с условием — while (i < size)
156     Объявляет — Elf32_Phdr hdr32;
157     Если (read(fd, &hdr32, sizeof(hdr32)) != sizeof(hdr32))
159       Вызывает Debug(0, "Can't read phdrs from '%s'\n", filename)
160       Переходит к метке — goto err;
162     Записывает в cur->p_type значение hdr32.p_type
163     Записывает в cur->p_flags значение hdr32.p_flags
164     Записывает в cur->p_offset значение hdr32.p_offset
165     Записывает в cur->p_vaddr значение hdr32.p_vaddr
167     Записывает в cur->p_filesz значение hdr32.p_filesz
168     Записывает в cur->p_memsz значение hdr32.p_memsz
169     Записывает в cur->p_align значение hdr32.p_align
171     Записывает в cur->backing_fd значение -1
172     Записывает в cur->backing_filesize значение hdr32.p_memsz
173     Операция — i++
174     Операция — cur++
178 Объявляет — int ret = _UCD_get_threadinfo(ui, phdrs, size);
179 Если (ret != UNW_ESUCCESS)
180   Вызывает Debug(0, "failure retrieving thread info from core file\n")
181   Переходит к метке — goto err;
184 Записывает в ret значение _UCD_get_mapinfo(ui, phdrs, size)
185 Если (ret != UNW_ESUCCESS)
186   Вызывает Debug(0, "failure retrieving file mapping from core file\n")
187   Переходит к метке — goto err;
190 Объявляет — coredump_phdr_t *cur = phdrs;
191 Цикл — for (unsigned i = 0; i < size; ++i)
193   Если (cur->p_type == PT_LOAD)
195     Вызывает Debug(2, " ofs:%08llx va:%08llx filesize:%08llx memsize:%08llx flg:%x", (unsigned long long) cur->p_offset, (unsigned long long) cur->p_vaddr, (unsigned long long) cur->p_filesz, (unsigned long long) cur->p_memsz, cur->p_flags )
202     Если (cur->p_filesz < cur->p_memsz)
204       Вызывает Debug(2, " partial")
206     Если (cur->p_flags & PF_X)
208       Вызывает Debug(2, " executable")
211   Вызывает Debug(2, "\n")
212   Операция — cur++
215 Если (ui->n_threads == 0)
217   Вызывает Debug(0, "No NT_PRSTATUS note found in '%s'\n", filename)
218   Переходит к метке — goto err;
221 Записывает в ui->prstatus значение &ui->threads[0]
223 Возвращает ui
225 Операция — err: _UCD_destroy(ui);
227 Возвращает NULL
```

<a id="sym-1607991"></a>

## _UCD_get_num_threads

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_create.c, строка 230 · function

```
int _UCD_get_num_threads(struct UCD_info * ui)
```

AST · строки 230–233

```
232 Возвращает ui->n_threads
```

<a id="sym-1607992"></a>

## _UCD_select_thread

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_create.c, строка 235 · function

```
void _UCD_select_thread(struct UCD_info * ui,int n)
```

AST · строки 235–239

```
237 Если (n >= 0 && n < ui->n_threads)
238   Записывает в ui->prstatus значение &ui->threads[n]
```

<a id="sym-1607993"></a>

## _UCD_get_pid

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_create.c, строка 241 · function

```
pid_t _UCD_get_pid(struct UCD_info * ui)
```

AST · строки 241–244

```
243 Возвращает ui->prstatus->pr_pid
```

<a id="sym-1607994"></a>

## _UCD_get_cursig

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_create.c, строка 246 · function

```
int _UCD_get_cursig(struct UCD_info * ui)
```

AST · строки 246–249

```
248 Возвращает ui->prstatus->pr_cursig
```

<a id="sym-1607995"></a>

## _UCD_add_backing_file_at_segment

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_create.c, строка 251 · function

```
int _UCD_add_backing_file_at_segment(struct UCD_info * ui,int phdr_no,const char * filename)
```

AST · строки 251–313

```
253 Если ((unsigned)phdr_no >= ui->phdrs_count)
255   Вызывает Debug(0, "There is no segment %d in this coredump\n", phdr_no)
256   Возвращает -1
259 Объявляет — struct coredump_phdr *phdr = &ui->phdrs[phdr_no];
260 Если (phdr->backing_filename)
262   Вызывает Debug(0, "Backing file already added to segment %d\n", phdr_no)
263   Возвращает -1
266 Объявляет — int fd = open(filename, O_RDONLY);
267 Если (fd < 0)
269   Вызывает Debug(0, "Can't open '%s'\n", filename)
270   Возвращает -1
273 Записывает в phdr->backing_fd значение fd
274 Записывает в phdr->backing_filename значение strdup(filename)
276 Объявляет — struct stat statbuf;
277 Если (fstat(fd, &statbuf) != 0)
279   Вызывает Debug(0, "Can't stat '%s'\n", filename)
280   Переходит к метке — goto err;
282 Записывает в phdr->backing_filesize значение (uoff_t)statbuf.st_size
284 Если (phdr->p_flags != (PF_X | PF_R))
286   Вызывает Debug(1, "Note: phdr[%u] is not r-x: flags are 0x%x\n", phdr_no, phdr->p_flags)
290 Если (phdr->backing_filesize > phdr->p_memsz)
293   Вызывает Debug(2, "Note: phdr[%u] is %lld bytes, file is larger: %lld bytes\n", phdr_no, (unsigned long long)phdr->p_memsz, (unsigned long long)phdr->backing_filesize )
302 Возвращает 0
304 Операция — err: if (phdr->backing_fd >= 0) { close(phdr->backing_fd); phdr->backing_fd = -1; }
310 Вызывает free(phdr->backing_filename)
311 Записывает в phdr->backing_filename значение NULL
312 Возвращает -1
```

<a id="sym-1607996"></a>

## _UCD_add_backing_file_at_vaddr

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_create.c, строка 315 · function

```
int _UCD_add_backing_file_at_vaddr(struct UCD_info * ui,unsigned long vaddr,const char * filename)
```

AST · строки 315–329

```
319 Объявляет — unsigned i;
320 Цикл — for (i = 0; i < ui->phdrs_count; i++)
322   Объявляет — struct coredump_phdr *phdr = &ui->phdrs[i];
323   Если (phdr->p_vaddr != vaddr)
324     Переходит к следующей итерации — continue;
326   Возвращает _UCD_add_backing_file_at_segment(ui, i, filename)
328 Возвращает -1
```

<a id="sym-1607997"></a>

## _UCD_destroy

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_destroy.c, строка 27 · function

```
void _UCD_destroy(struct UCD_info * ui)
```

AST · строки 27–52

```
29 Если (!ui)
30   Завершает вызов без значения
32 Если (ui->coredump_fd >= 0)
33   Вызывает close(ui->coredump_fd)
34 Вызывает free(ui->coredump_filename)
36 Вызывает invalidate_edi (&ui->edi)
38 Объявляет — unsigned i;
39 Цикл — for (i = 0; i < ui->phdrs_count; i++)
41   Объявляет — struct coredump_phdr *phdr = &ui->phdrs[i];
42   Вызывает free(phdr->backing_filename)
43   Если (phdr->backing_fd >= 0)
44     Вызывает close(phdr->backing_fd)
47 Вызывает free(ui->phdrs)
48 Вызывает free(ui->note_phdr)
49 Вызывает free(ui->threads)
51 Вызывает free(ui)
```

<a id="sym-1607998"></a>

## CD_elf_map_image

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_elf_map_image.c, строка 34 · function

```
coredump_phdr_t * CD_elf_map_image(struct UCD_info * ui,coredump_phdr_t * phdr)
```

AST · строки 34–86

```
36 Объявляет — struct elf_image *ei = &ui->edi.ei;
38 Если (phdr->backing_fd < 0)
45   Записывает в ei->image значение mmap(NULL, phdr->p_memsz, PROT_READ, MAP_PRIVATE, ui->coredump_fd, phdr->p_offset)
46   Если (ei->image == MAP_FAILED)
48     Записывает в ei->image значение NULL
49     Возвращает NULL
51   Записывает в ei->size значение phdr->p_filesz
52   Объявляет — size_t remainder_len = phdr->p_memsz - phdr->p_filesz;
53   Если (remainder_len > 0)
55     Объявляет — void *remainder_base = (char*) ei->image + phdr->p_filesz;
56     Вызывает munmap(remainder_base, remainder_len)
58 Иначе
67   Записывает в ei->image значение mmap(NULL, phdr->backing_filesize, PROT_READ, MAP_PRIVATE, phdr->backing_fd, 0)
68   Если (ei->image == MAP_FAILED)
70     Записывает в ei->image значение NULL
71     Возвращает NULL
73   Записывает в ei->size значение phdr->backing_filesize
77 Если (!elf_w(valid_object)(ei))
79   Вызывает munmap(ei->image, ei->size)
80   Записывает в ei->image значение NULL
81   Записывает в ei->size значение 0
82   Возвращает NULL
85 Возвращает phdr
```

<a id="sym-1607999"></a>

## _UCD_get_elf_image

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_elf_map_image.c, строка 89 · function

```
HIDDEN coredump_phdr_t * _UCD_get_elf_image(struct UCD_info * ui,unw_word_t ip)
```

AST · строки 89–102

```
91 Объявляет — unsigned i;
92 Цикл — for (i = 0; i < ui->phdrs_count; i++)
94   Объявляет — coredump_phdr_t *phdr = &ui->phdrs[i];
95   Если (phdr->p_vaddr <= ip && ip < phdr->p_vaddr + phdr->p_memsz)
97     Записывает в phdr значение CD_elf_map_image(ui, phdr)
98     Возвращает phdr
101 Возвращает NULL
```

<a id="sym-1608000"></a>

## get_unwind_info

Source/ThirdParty/Android/libunwind/libunwind/src/coredump/_UCD_find_proc_info.c, строка 34 · function

```
int get_unwind_info(struct UCD_info * ui,unw_addr_space_t as,unw_word_t ip)
```

AST с фрагментами · строки 34–105

```
36 Объявляет — unsigned long segbase, mapoff;
38 Ветка препроцессора — #if UNW_TARGET_IA64 && defined(__linux__)
39   Если (!ui->edi.ktab.start_ip && _Uia64_get_kernel_table (&ui->edi.ktab) < 0)
40     Возвращает -UNW_ENOINFO
42   Если (ui->edi.ktab.format != -1 && ip >= ui->edi.ktab.start_ip && ip < ui->edi.ktab.end_ip)
43     Возвращает 0
46 Если ((ui->edi.di_cache.format != -1 && ip >= ui->edi.di_cache.start_ip && ip < ui->edi.di_cache.end_ip) #if UNW_TARGET_ARM || (ui->edi.di_debug.format != -1 && ip >= ui->edi.di_arm.start_ip && ip < ui->edi.di_arm.end_ip) #endif || (ui->edi.di_debug.format != -1 && ip >= ui->edi.di_debug.start_ip && ip < ui->edi.di_debug.end_ip))
54   Возвращает 0
56 Вызывает invalidate_edi (&ui->edi)
59 Объявляет — coredump_phdr_t *phdr = _UCD_get_elf_image(ui, ip);
60 Если (!phdr)
62   Вызывает Debug(1, "returns error: _UCD_get_elf_image failed\n")
63   Возвращает -UNW_ENOINFO
67 Записывает в segbase значение phdr->p_vaddr
69 Записывает в mapoff значение 0
75 Если (tdep_find_unwind_table(&ui->edi, as, phdr->backing_filename, segbase, mapoff, ip) < 0)
77   Вызывает Debug(1, "returns error: tdep_find_unwind_table failed\n")
78   Возвращает -UNW_ENOINFO
85 Если (ui->edi.di_cache.format != -1 && (ip < ui->edi.di_cache.start_ip || ip >= ui->edi.di_cache.end_ip))
87   Записывает в ui->edi.di_cache.format значение -1
89 Если (ui->edi.di_debug.format != -1 && (ip < ui->edi.di_debug.start_ip || ip >= ui->edi.di_debug.end_ip))
91   Записывает в ui->edi.di_debug.format значение -1
93 Если (ui->edi.di_cache.format == -1 #if UNW_TARGET_ARM && ui->edi.di_arm.format == -1 #endif && ui->edi.di_debug.format == -1)
99   Вызывает Debug(1, "returns error: all formats are -1\n")
100   Возвращает -UNW_ENOINFO
103 Вызывает Debug(1, "returns success\n")
104 Возвращает 0
```

