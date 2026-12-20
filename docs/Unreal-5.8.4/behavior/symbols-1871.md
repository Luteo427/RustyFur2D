# Записи 1870001–1871000

[По модулям](README.md) · [Предыдущий том](symbols-1870.md) · [Следующий том](symbols-1872.md)

<a id="sym-1870001"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 207 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isRegistered(const NamePair & type,const ScopedRegistryLock * lock=nullptr)
```

Комментарий исходника

```
Return @c true if the given attribute type name is registered.
```

<a id="sym-1870002"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::clearRegistry

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 209 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::clearRegistry(const ScopedRegistryLock * lock=nullptr)
```

Комментарий исходника

```
Clear the attribute type registry.
```

<a id="sym-1870003"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 212 · prototype

```
const NamePair & openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::type() const
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870004"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 215 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isType() const
```

AST · строки 215–215

```
215 Возвращает this->type() == AttributeArrayType::attributeType()
```

<a id="sym-1870005"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::hasValueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 219 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::hasValueType() const
```

AST · строки 219–219

```
219 Возвращает this->type().first == typeNameAsString<ValueType>()
```

<a id="sym-1870006"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::copyValuesUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 245 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::copyValuesUnsafe(const AttributeArray & sourceArray,const IterT & iter)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870176)

Комментарий исходника

```
@brief Copy values into this array from a source array to a target array
as referenced by an iterator.
@details Iterators must adhere to the ForwardIterator interface described
in the example below:
@code
struct MyIterator
{
// returns true if the iterator is referencing valid copying indices
operator bool() const;
// increments the iterator
MyIterator& operator++();
// returns the source index that the iterator is referencing for copying
Index sourceIndex() const;
// returns the target index that the iterator is referencing for copying
Index targetIndex() const;
};
@endcode
@note It is assumed that the strided storage sizes match, the arrays are both in-core,
and both value types are floating-point or both integer.
@note It is possible to use this method to write to a uniform target array
if the iterator does not have non-zero target indices.
@note This method is not thread-safe, it must be guaranteed that this array is not
concurrently modified by another thread and that the source array is also not modified.
```

<a id="sym-1870007"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::copyValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 250 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::copyValues(const AttributeArray & sourceArray,const IterT & iter,bool compact=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870177)

Комментарий исходника

```
@brief Like copyValuesUnsafe(), but if @a compact is true, attempt to collapse this array.
@note This method is not thread-safe, it must be guaranteed that this array is not
concurrently modified by another thread and that the source array is also not modified.
```

<a id="sym-1870008"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isUniform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 253 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isUniform() const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870009"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 256 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::expand(bool fill=true)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870010"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 258 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::collapse()
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870011"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::compact

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 260 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::compact()
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870012"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::setHidden

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 266 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::setHidden(bool state)
```

Комментарий исходника

```
@brief   Specify whether this attribute should be hidden (e.g., from UI or iterators).
@details This is useful if the attribute is used for blind data or as scratch space
for a calculation.
@note    Attributes are not hidden by default.
```

<a id="sym-1870013"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isHidden

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 268 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isHidden() const
```

Возвращает результат bool с аргументами mFlags & HIDDEN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает bool(mFlags & HIDDEN)
```

<a id="sym-1870014"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::setTransient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 273 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::setTransient(bool state)
```

Комментарий исходника

```
@brief Specify whether this attribute should only exist in memory
and not be serialized during stream output.
@note  Attributes are not transient by default.
```

<a id="sym-1870015"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isTransient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 275 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isTransient() const
```

Возвращает результат bool с аргументами mFlags & TRANSIENT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–275

```
275 Возвращает bool(mFlags & TRANSIENT)
```

<a id="sym-1870016"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::setStreaming

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 281 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::setStreaming(bool state)
```

Комментарий исходника

```
@brief Specify whether this attribute is to be streamed off disk, in which
case, the attributes are collapsed after being first loaded leaving them
in a destroyed state.
@note This operation is not thread-safe.
```

<a id="sym-1870017"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isStreaming

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 283 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isStreaming() const
```

Возвращает результат bool с аргументами mFlags & STREAMING. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает bool(mFlags & STREAMING)
```

<a id="sym-1870018"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::hasConstantStride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 286 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::hasConstantStride() const
```

Возвращает результат bool с аргументами mFlags & CONSTANTSTRIDE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает bool(mFlags & CONSTANTSTRIDE)
```

<a id="sym-1870019"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::flags

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 289 · function

```
uint8_t openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::flags() const
```

AST · строки 289–289

```
289 Возвращает mFlags
```

<a id="sym-1870020"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 292 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::read(std::istream &)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870021"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 295 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::write(std::ostream &,bool outputTransient) const
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870022"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 297 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::write(std::ostream &) const
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870023"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::readMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 300 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::readMetadata(std::istream &)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870024"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::writeMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 304 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::writeMetadata(std::ostream &,bool outputTransient,bool paged) const
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870025"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 307 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::readBuffers(std::istream &)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870026"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 310 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::writeBuffers(std::ostream &,bool outputTransient) const
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870027"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::readPagedBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 313 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::readPagedBuffers(compression::PagedInputStream &)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870028"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::writePagedBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 316 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::writePagedBuffers(compression::PagedOutputStream &,bool outputTransient) const
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870029"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::loadData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 319 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::loadData() const
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870030"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isDataLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 322 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isDataLoaded() const
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870031"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 327 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::operator ==(const AttributeArray & other) const
```

Комментарий исходника

```
Check the compressed bytes and flags. If they are equal, perform a deeper
comparison check necessary on the inherited types (TypedAttributeArray)
Requires non operator implementation due to inheritance
```

<a id="sym-1870032"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 328 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::operator !=(const AttributeArray & other) const
```

AST с фрагментами · строки 328–328

```
328 Возвращает !this->operator==(other)
```

<a id="sym-1870033"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::constDataAsByteArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 331 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::constDataAsByteArray() const
```

Возвращает результат this->dataAsByteArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает this->dataAsByteArray()
```

<a id="sym-1870034"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 338 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::isEqual(const AttributeArray & other) const
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870035"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::dataAsByteArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 341 · prototype

```
char * openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::dataAsByteArray()
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870036"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::dataAsByteArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 342 · prototype

```
const char * openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::dataAsByteArray() const
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870037"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::doCopyValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 346 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::doCopyValues(const AttributeArray & sourceArray,const IterT & iter,bool rangeChecking=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870175)

Комментарий исходника

```
Private implementation for copyValues/copyValuesUnsafe
```

<a id="sym-1870038"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::AttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 350 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::AttributeArray(const AttributeArray & rhs,const tbb::spin_mutex::scoped_lock &)
```

Вхождение вызова · строки 350–350

```
350 В теле другой функции вызывается AttributeArray(const AttributeArray& rhs, const tbb::spin_mutex::scoped_lock&). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1870039"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::setConstantStride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 353 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::setConstantStride(bool state)
```

Комментарий исходника

```
@brief Specify whether this attribute has a constant stride or not.
```

<a id="sym-1870040"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::getAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 356 · prototype

```
AccessorBasePtr openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::getAccessor() const
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870041"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::registerType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 359 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::registerType(const NamePair & type,FactoryMethod,const ScopedRegistryLock * lock=nullptr)
```

Комментарий исходника

```
Register a attribute type along with a factory function.
```

<a id="sym-1870042"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::unregisterType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 362 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::unregisterType(const NamePair & type,const ScopedRegistryLock * lock=nullptr)
```

Комментарий исходника

```
Remove a attribute type from the registry.
```

<a id="sym-1870043"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::AccessorBase::~AccessorBase

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 382 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::AccessorBase::~AccessorBase()
```

Явное объявление · строки 382–382

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1870044"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::Accessor::Accessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 393 · function

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::Accessor::Accessor(GetterPtr getter,SetterPtr setter,ValuePtr collapser,ValuePtr filler)
```

AST · строки 393–394

```
393 Инициализирует — : mGetter(getter), mSetter(setter), mCollapser(collapser), mFiller(filler)
394 Пустое тело функции.
```

<a id="sym-1870045"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 441 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::NullCodec::decode(const ValueType &,ValueType &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870167)

<a id="sym-1870046"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 442 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::NullCodec::encode(const ValueType &,ValueType &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870168)

<a id="sym-1870047"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullCodec::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 443 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::points::NullCodec::name()
```

AST · строки 443–443

```
443 Возвращает "null"
```

<a id="sym-1870048"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TruncateCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 452 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TruncateCodec::decode(const StorageType &,ValueType &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870169)

<a id="sym-1870049"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TruncateCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 453 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TruncateCodec::encode(const ValueType &,StorageType &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870170)

<a id="sym-1870050"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TruncateCodec::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 454 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::points::TruncateCodec::name()
```

AST · строки 454–454

```
454 Возвращает "trnc"
```

<a id="sym-1870051"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PositionRange::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 461 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::points::PositionRange::name()
```

AST · строки 461–461

```
461 Возвращает "fxpt"
```

<a id="sym-1870052"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PositionRange::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 462 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::PositionRange::encode(const ValueType & value)
```

AST · строки 462–462

```
462 Возвращает value + ValueType(0.5)
```

<a id="sym-1870053"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PositionRange::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 463 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::PositionRange::decode(const ValueType & value)
```

AST · строки 463–463

```
463 Возвращает value - ValueType(0.5)
```

<a id="sym-1870054"></a>

## openvdb::OPENVDB_VERSION_NAME::points::UnitRange::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 470 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::points::UnitRange::name()
```

AST · строки 470–470

```
470 Возвращает "ufxpt"
```

<a id="sym-1870055"></a>

## openvdb::OPENVDB_VERSION_NAME::points::UnitRange::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 471 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::UnitRange::encode(const ValueType & value)
```

AST · строки 471–471

```
471 Возвращает value
```

<a id="sym-1870056"></a>

## openvdb::OPENVDB_VERSION_NAME::points::UnitRange::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 472 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::UnitRange::decode(const ValueType & value)
```

AST · строки 472–472

```
472 Возвращает value
```

<a id="sym-1870057"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FixedPointCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 482 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::FixedPointCodec::decode(const StorageType &,ValueType &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870171)

<a id="sym-1870058"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FixedPointCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 483 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::FixedPointCodec::encode(const ValueType &,StorageType &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870172)

<a id="sym-1870059"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FixedPointCodec::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 485 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::points::FixedPointCodec::name()
```

AST · строки 485–488

```
486 Объявляет — static const std::string Name = std::string(Range::name()) + (OneByte ? "8" : "16");
487 Возвращает Name.c_str()
```

<a id="sym-1870060"></a>

## openvdb::OPENVDB_VERSION_NAME::points::UnitVecCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 499 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::UnitVecCodec::decode(const StorageType &,math::Vec3<T> &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870173)

<a id="sym-1870061"></a>

## openvdb::OPENVDB_VERSION_NAME::points::UnitVecCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 500 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::UnitVecCodec::encode(const math::Vec3<T> &,StorageType &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870174)

<a id="sym-1870062"></a>

## openvdb::OPENVDB_VERSION_NAME::points::UnitVecCodec::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 501 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::points::UnitVecCodec::name()
```

AST · строки 501–501

```
501 Возвращает "uvec"
```

<a id="sym-1870063"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 524 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray(Index n=1,Index strideOrTotalSize=1,bool constantStride=true,const ValueType & uniformValue=zeroVal<ValueType> ())
```

[Разбор связанной реализации](symbols-1871.md#sym-1870178)

Комментарий исходника

```
Default constructor, always constructs a uniform attribute.
```

<a id="sym-1870064"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 533 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray(const TypedAttributeArray &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870179)

Комментарий исходника

```
Deep copy constructor.
@note This method is thread-safe (as of ABI=7) for concurrently reading from the
source attribute array while being deep-copied. Specifically, this means that the
attribute array being deep-copied can be out-of-core and safely loaded in one thread
while being copied using this copy-constructor in another thread.
It is not thread-safe for write.
```

<a id="sym-1870065"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 537 · prototype

```
TypedAttributeArray & openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::operator =(const TypedAttributeArray &)
```

Комментарий исходника

```
Deep copy assignment operator.
@note this operator is thread-safe.
```

<a id="sym-1870066"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 539 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray(TypedAttributeArray &&)
```

Явное объявление · строки 539–539

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1870067"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 541 · prototype

```
TypedAttributeArray & openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::operator =(TypedAttributeArray &&)
```

Явное объявление · строки 541–541

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1870068"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::~TypedAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 543 · function

```
openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::~TypedAttributeArray()
```

Передаёт управление this->deallocate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 543–543

```
543 Вызывает this->deallocate()
```

<a id="sym-1870069"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 547 · prototype

```
AttributeArray::Ptr openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::copy() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870190)

Комментарий исходника

```
Return a copy of this attribute.
@note This method is thread-safe.
```

<a id="sym-1870070"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 550 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::create(Index n,Index strideOrTotalSize=1,bool constantStride=true,const Metadata * metadata=nullptr)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870187)

Комментарий исходника

```
Return a new attribute array of the given length @a n and @a stride with uniform value zero.
```

<a id="sym-1870071"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::cast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 554 · prototype

```
TypedAttributeArray & openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::cast(AttributeArray & attributeArray)
```

Комментарий исходника

```
Cast an AttributeArray to TypedAttributeArray<T>
```

<a id="sym-1870072"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::cast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 557 · prototype

```
const TypedAttributeArray & openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::cast(const AttributeArray & attributeArray)
```

Комментарий исходника

```
Cast an AttributeArray to TypedAttributeArray<T>
```

<a id="sym-1870073"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::attributeType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 560 · prototype

```
const NamePair & openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::attributeType()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870182)

Комментарий исходника

```
Return the name of this attribute's type (includes codec)
```

<a id="sym-1870074"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 562 · function

```
const NamePair & openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::type() const
```

Возвращает результат attributeType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 562–562

```
562 Возвращает attributeType()
```

<a id="sym-1870075"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 565 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isRegistered()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870184)

Комментарий исходника

```
Return @c true if this attribute type is registered.
```

<a id="sym-1870076"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::registerType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 567 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::registerType()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870185)

Комментарий исходника

```
Register this attribute type along with a factory function.
```

<a id="sym-1870077"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::unregisterType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 569 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::unregisterType()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870186)

Комментарий исходника

```
Remove this attribute type from the registry.
```

<a id="sym-1870078"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 572 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::size() const
```

AST · строки 572–572

```
572 Возвращает mSize
```

<a id="sym-1870079"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::stride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 576 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::stride() const
```

AST · строки 576–576

```
576 Возвращает hasConstantStride() ? mStrideOrTotalSize : 0
```

<a id="sym-1870080"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::dataSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 579 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::dataSize() const
```

AST · строки 579–581

```
580 Возвращает hasConstantStride() ? mSize * mStrideOrTotalSize : mStrideOrTotalSize
```

<a id="sym-1870081"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 584 · function

```
Name openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueType() const
```

AST · строки 584–584

```
584 Возвращает typeNameAsString<ValueType>()
```

<a id="sym-1870082"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::codecType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 587 · function

```
Name openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::codecType() const
```

Возвращает результат Codec::name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–587

```
587 Возвращает Codec::name()
```

<a id="sym-1870083"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 590 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeSize() const
```

Возвращает результат sizeof с аргументами ValueType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–590

```
590 Возвращает sizeof(ValueType)
```

<a id="sym-1870084"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::storageTypeSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 594 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::storageTypeSize() const
```

Возвращает результат sizeof с аргументами StorageType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–594

```
594 Возвращает sizeof(StorageType)
```

<a id="sym-1870085"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsFloatingPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 597 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsFloatingPoint() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870194)

Комментарий исходника

```
Return @c true if the value type is floating point
```

<a id="sym-1870086"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 600 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsClass() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870195)

Комментарий исходника

```
Return @c true if the value type is a class (ie vector, matrix or quaternion return true)
```

<a id="sym-1870087"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsVector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 603 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsVector() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870196)

Комментарий исходника

```
Return @c true if the value type is a vector
```

<a id="sym-1870088"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsQuaternion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 606 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsQuaternion() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870197)

Комментарий исходника

```
Return @c true if the value type is a quaternion
```

<a id="sym-1870089"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsMatrix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 609 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsMatrix() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870198)

Комментарий исходника

```
Return @c true if the value type is a matrix
```

<a id="sym-1870090"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 612 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::memUsage() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870199)

Комментарий исходника

```
Return the number of bytes of memory used by this attribute.
```

<a id="sym-1870091"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 618 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::memUsageIfLoaded() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870200)

Комментарий исходника

```
Return the number of bytes of memory used by this attribute array once it
has been deserialized (this may be different to memUsage() if delay-loading
is in use). Note that this method does NOT consider the fact that a
uniform attribute could be expanded and only deals with delay-loading.
```

<a id="sym-1870092"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 621 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe(Index n) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870201)

Комментарий исходника

```
Return the value at index @a n (assumes in-core)
```

<a id="sym-1870093"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 623 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::get(Index n) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870202)

Комментарий исходника

```
Return the value at index @a n
```

<a id="sym-1870094"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 625 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe(Index n,T & value) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870203)

Комментарий исходника

```
Return the @a value at index @a n (assumes in-core)
```

<a id="sym-1870095"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 627 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::get(Index n,T & value) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870204)

Комментарий исходника

```
Return the @a value at index @a n
```

<a id="sym-1870096"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 631 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe(const AttributeArray * array,const Index n)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870205)

Комментарий исходника

```
Non-member equivalent to getUnsafe() that static_casts array to this TypedAttributeArray
(assumes in-core)
```

<a id="sym-1870097"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 634 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe(Index n,const ValueType & value)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870206)

Комментарий исходника

```
Set @a value at the given index @a n (assumes in-core)
```

<a id="sym-1870098"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 636 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::set(Index n,const ValueType & value)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870207)

Комментарий исходника

```
Set @a value at the given index @a n
```

<a id="sym-1870099"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 638 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe(Index n,const T & value)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870208)

Комментарий исходника

```
Set @a value at the given index @a n (assumes in-core)
```

<a id="sym-1870100"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 640 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::set(Index n,const T & value)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870209)

Комментарий исходника

```
Set @a value at the given index @a n
```

<a id="sym-1870101"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 644 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe(AttributeArray * array,const Index n,const ValueType & value)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870210)

Комментарий исходника

```
Non-member equivalent to setUnsafe() that static_casts array to this TypedAttributeArray
(assumes in-core)
```

<a id="sym-1870102"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isUniform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 647 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isUniform() const
```

AST · строки 647–647

```
647 Возвращает mIsUniform
```

<a id="sym-1870103"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 651 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::expand(bool fill=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870211)

Комментарий исходника

```
@brief  Replace the single value storage with an array of length size().
@note   Non-uniform attributes are unchanged.
@param  fill toggle to initialize the array elements with the pre-expanded value.
```

<a id="sym-1870104"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 653 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870213)

Комментарий исходника

```
Replace the existing array with a uniform zero value.
```

<a id="sym-1870105"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::compact

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 655 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::compact()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870212)

Комментарий исходника

```
Compact the existing array to become uniform if all values are identical
```

<a id="sym-1870106"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 658 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse(const ValueType & uniformValue)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870214)

Комментарий исходника

```
Replace the existing array with the given uniform value.
```

<a id="sym-1870107"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 661 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::fill(const ValueType & value)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870216)

Комментарий исходника

```
@brief Fill the existing array with the given value.
@note Identical to collapse() except a non-uniform array will not become uniform.
```

<a id="sym-1870108"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 664 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse(AttributeArray * array,const ValueType & value)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870215)

Комментарий исходника

```
Non-member equivalent to collapse() that static_casts array to this TypedAttributeArray
```

<a id="sym-1870109"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 666 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::fill(AttributeArray * array,const ValueType & value)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870217)

Комментарий исходника

```
Non-member equivalent to fill() that static_casts array to this TypedAttributeArray
```

<a id="sym-1870110"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 669 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::read(std::istream &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870223)

Комментарий исходника

```
Read attribute data from a stream.
```

<a id="sym-1870111"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 673 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::write(std::ostream & os,bool outputTransient) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870228)

Комментарий исходника

```
Write attribute data to a stream.
@param os              the output stream
@param outputTransient if true, write out transient attributes
```

<a id="sym-1870112"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 675 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::write(std::ostream &) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870227)

Комментарий исходника

```
Write attribute data to a stream, don't write transient attributes.
```

<a id="sym-1870113"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 678 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readMetadata(std::istream &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870224)

Комментарий исходника

```
Read attribute metadata from a stream.
```

<a id="sym-1870114"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writeMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 683 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writeMetadata(std::ostream & os,bool outputTransient,bool paged) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870229)

Комментарий исходника

```
Write attribute metadata to a stream.
@param os              the output stream
@param outputTransient if true, write out transient attributes
@param paged           if true, data is written out in pages
```

<a id="sym-1870115"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 686 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readBuffers(std::istream &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870225)

Комментарий исходника

```
Read attribute buffers from a stream.
```

<a id="sym-1870116"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 690 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writeBuffers(std::ostream & os,bool outputTransient) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870230)

Комментарий исходника

```
Write attribute buffers to a stream.
@param os              the output stream
@param outputTransient if true, write out transient attributes
```

<a id="sym-1870117"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readPagedBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 693 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readPagedBuffers(compression::PagedInputStream &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870226)

Комментарий исходника

```
Read attribute buffers from a paged stream.
```

<a id="sym-1870118"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writePagedBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 697 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writePagedBuffers(compression::PagedOutputStream & os,bool outputTransient) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870231)

Комментарий исходника

```
Write attribute buffers to a paged stream.
@param os              the output stream
@param outputTransient if true, write out transient attributes
```

<a id="sym-1870119"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isOutOfCore

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 700 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isOutOfCore() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870218)

Комментарий исходника

```
Return @c true if this buffer's values have not yet been read from disk.
```

<a id="sym-1870120"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::loadData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 703 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::loadData() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870221)

Комментарий исходника

```
Ensures all data is in-core
```

<a id="sym-1870121"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isDataLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 706 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isDataLoaded() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870222)

Комментарий исходника

```
Return @c true if all data has been loaded
```

<a id="sym-1870122"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::constData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 709 · function

```
const StorageType * openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::constData() const
```

Возвращает результат this->data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–709

```
709 Возвращает this->data()
```

<a id="sym-1870123"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 712 · prototype

```
AccessorBasePtr openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getAccessor() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870233)

<a id="sym-1870124"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 715 · function

```
StorageType * openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::data()
```

AST · строки 715–715

```
715 Вызывает OPENVDB_ASSERT(validData())
715 Возвращает mData.get()
```

<a id="sym-1870125"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 716 · function

```
const StorageType * openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::data() const
```

AST · строки 716–716

```
716 Вызывает OPENVDB_ASSERT(validData())
716 Возвращает mData.get()
```

<a id="sym-1870126"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::validData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 719 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::validData() const
```

AST · строки 719–719

```
719 Возвращает !(isOutOfCore() || (flags() & PARTIALREAD))
```

<a id="sym-1870127"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 724 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray(const TypedAttributeArray &,const tbb::spin_mutex::scoped_lock &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870180)

<a id="sym-1870128"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::doLoad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 727 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::doLoad() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870220)

Комментарий исходника

```
Load data from memory-mapped file.
```

<a id="sym-1870129"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::doLoadUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 729 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::doLoadUnsafe() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870232)

Комментарий исходника

```
Load data from memory-mapped file (unsafe as this function is not protected by a mutex).
```

<a id="sym-1870130"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setOutOfCore

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 732 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setOutOfCore(const bool)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870219)

Комментарий исходника

```
Toggle out-of-core state
```

<a id="sym-1870131"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 735 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isEqual(const AttributeArray & other) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870234)

Комментарий исходника

```
Compare the this data to another attribute array. Used by the base class comparison operator
```

<a id="sym-1870132"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::dataAsByteArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 738 · prototype

```
char * openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::dataAsByteArray()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870235)

Комментарий исходника

```
Virtual function to retrieve the data buffer from the derived class cast to a char byte array
```

<a id="sym-1870133"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::dataAsByteArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 739 · prototype

```
const char * openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::dataAsByteArray() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870236)

<a id="sym-1870134"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::arrayMemUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 741 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::arrayMemUsage() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870191)

<a id="sym-1870135"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::allocate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 742 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::allocate()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870192)

<a id="sym-1870136"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::deallocate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 743 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::deallocate()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870193)

<a id="sym-1870137"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::factory

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 746 · function

```
AttributeArray::Ptr openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::factory(Index n,Index strideOrTotalSize,bool constantStride,const Metadata * metadata)
```

Возвращает результат TypedAttributeArray::create с аргументами n, strideOrTotalSize, constantStride, metadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–749

```
748 Возвращает TypedAttributeArray::create(n, strideOrTotalSize, constantStride, metadata)
```

<a id="sym-1870138"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 776 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::create(const AttributeArray & array,const bool collapseOnDestruction=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870241)

<a id="sym-1870139"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::AttributeHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 778 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::AttributeHandle(const AttributeArray & array,const bool collapseOnDestruction=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870242)

<a id="sym-1870140"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::AttributeHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 780 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::AttributeHandle(const AttributeHandle &)
```

Явное объявление · строки 780–780

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1870141"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 781 · prototype

```
AttributeHandle & openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::operator =(const AttributeHandle &)
```

Явное объявление · строки 781–781

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1870142"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::~AttributeHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 783 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::~AttributeHandle()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870243)

<a id="sym-1870143"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::stride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 785 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::stride() const
```

AST · строки 785–785

```
785 Возвращает mStrideOrTotalSize
```

<a id="sym-1870144"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 786 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::size() const
```

AST · строки 786–786

```
786 Возвращает mSize
```

<a id="sym-1870145"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::isUniform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 788 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::isUniform() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870251)

<a id="sym-1870146"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::hasConstantStride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 789 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::hasConstantStride() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870252)

<a id="sym-1870147"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 791 · prototype

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get(Index n,Index m=0) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870248)

<a id="sym-1870148"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::array

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 793 · prototype

```
const AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::array() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870246)

<a id="sym-1870149"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::index

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 796 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::index(Index n,Index m) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870247)

<a id="sym-1870150"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::compatibleType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 809 · prototype

```
std::enable_if<IsUnknownCodec,bool>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::compatibleType() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870244)

<a id="sym-1870151"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::compatibleType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 812 · prototype

```
std::enable_if<!IsUnknownCodec,bool>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::compatibleType() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870245)

<a id="sym-1870152"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 815 · prototype

```
std::enable_if<IsUnknownCodec,ValueType>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get(Index index) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870249)

<a id="sym-1870153"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 818 · prototype

```
std::enable_if<!IsUnknownCodec,ValueType>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get(Index index) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870250)

<a id="sym-1870154"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 838 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::create(AttributeArray & array,const bool expand=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870253)

<a id="sym-1870155"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::AttributeWriteHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 840 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::AttributeWriteHandle(AttributeArray & array,const bool expand=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870254)

<a id="sym-1870156"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::~AttributeWriteHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 842 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::~AttributeWriteHandle()
```

Явное объявление · строки 842–842

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1870157"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 846 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::expand(bool fill=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870257)

Комментарий исходника

```
@brief  If this array is uniform, replace it with an array of length size().
@param  fill if true, assign the uniform value to each element of the array.
```

<a id="sym-1870158"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 849 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::collapse()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870258)

Комментарий исходника

```
Replace the existing array with a uniform value (zero if none provided).
```

<a id="sym-1870159"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 850 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::collapse(const ValueType & uniformValue)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870260)

<a id="sym-1870160"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::compact

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 853 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::compact()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870259)

Комментарий исходника

```
Compact the existing array to become uniform if all values are identical
```

<a id="sym-1870161"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 857 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::fill(const ValueType & value)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870261)

Комментарий исходника

```
@brief Fill the existing array with the given value.
@note Identical to collapse() except a non-uniform array will not become uniform.
```

<a id="sym-1870162"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 859 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set(Index n,const ValueType & value)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870255)

<a id="sym-1870163"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 860 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set(Index n,Index m,const ValueType & value)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870256)

<a id="sym-1870164"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::array

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 862 · prototype

```
AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::array()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870264)

<a id="sym-1870165"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 868 · prototype

```
std::enable_if<IsUnknownCodec,void>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set(Index index,const ValueType & value) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870262)

<a id="sym-1870166"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 871 · prototype

```
std::enable_if<!IsUnknownCodec,void>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set(Index index,const ValueType & value) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870263)

<a id="sym-1870167"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 883 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::NullCodec::decode(const ValueType & data,ValueType & val)
```

Выполняет присваивание val из data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 883–886

```
885 Записывает в val значение data
```

<a id="sym-1870168"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 891 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::NullCodec::encode(const ValueType & val,ValueType & data)
```

Выполняет присваивание data из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 891–894

```
893 Записывает в data значение val
```

<a id="sym-1870169"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TruncateCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 899 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TruncateCodec::decode(const StorageType & data,ValueType & val)
```

AST · строки 899–902

```
901 Записывает в val значение static_cast<ValueType>(data)
```

<a id="sym-1870170"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TruncateCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 907 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TruncateCodec::encode(const ValueType & val,StorageType & data)
```

AST · строки 907–910

```
909 Записывает в data значение static_cast<StorageType>(val)
```

<a id="sym-1870171"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FixedPointCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 916 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::FixedPointCodec::decode(const StorageType & data,ValueType & val)
```

AST · строки 916–923

```
918 Записывает в val значение fixedPointToFloatingPoint<ValueType>(data)
922 Записывает в val значение Range::template decode<ValueType>(val)
```

<a id="sym-1870172"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FixedPointCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 929 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::FixedPointCodec::encode(const ValueType & val,StorageType & data)
```

AST · строки 929–936

```
933 Объявляет — const ValueType newVal = Range::template encode<ValueType>(val);
935 Записывает в data значение floatingPointToFixedPoint<StorageType>(newVal)
```

<a id="sym-1870173"></a>

## openvdb::OPENVDB_VERSION_NAME::points::UnitVecCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 941 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::UnitVecCodec::decode(const StorageType & data,math::Vec3<T> & val)
```

AST · строки 941–944

```
943 Записывает в val значение math::QuantizedUnitVec::unpack(data)
```

<a id="sym-1870174"></a>

## openvdb::OPENVDB_VERSION_NAME::points::UnitVecCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 949 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::UnitVecCodec::encode(const math::Vec3<T> & val,StorageType & data)
```

AST · строки 949–952

```
951 Записывает в data значение math::QuantizedUnitVec::pack(val)
```

<a id="sym-1870175"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::doCopyValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 960 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::doCopyValues(const AttributeArray & sourceArray,const IterT & iter,bool rangeChecking)
```

AST · строки 960–1010

```
964 Вызывает OPENVDB_ASSERT(sourceArray.valueTypeIsFloatingPoint() == this->valueTypeIsFloatingPoint())
966 Вызывает OPENVDB_ASSERT(sourceArray.isDataLoaded() && this->isDataLoaded())
968 Вызывает OPENVDB_ASSERT(this->storageTypeSize()*this->stride() == sourceArray.storageTypeSize()*sourceArray.stride())
971 Объявляет — const size_t bytes(sourceArray.storageTypeSize()*sourceArray.stride());
972 Объявляет — const char* const sourceBuffer = sourceArray.dataAsByteArray();
973 Объявляет — char* const targetBuffer = this->dataAsByteArray();
974 Вызывает OPENVDB_ASSERT(sourceBuffer && targetBuffer)
976 Если (rangeChecking && this->isUniform())
977   Вызывает OPENVDB_THROW(IndexError, "Cannot copy array data as target array is uniform.")
980 Объявляет — const bool sourceIsUniform = sourceArray.isUniform();
982 Объявляет — const Index sourceDataSize = rangeChecking ? sourceArray.dataSize() : 0;
983 Объявляет — const Index targetDataSize = rangeChecking ? this->dataSize() : 0;
985 Цикл — for (IterT it(iter); it; ++it)
986   Объявляет — const Index sourceIndex = sourceIsUniform ? 0 : it.sourceIndex();
987   Объявляет — const Index targetIndex = it.targetIndex();
989   Если (rangeChecking)
990     Если (sourceIndex >= sourceDataSize)
991       Вызывает OPENVDB_THROW(IndexError, "Cannot copy array data as source index exceeds size of source array.")
994     Если (targetIndex >= targetDataSize)
995       Вызывает OPENVDB_THROW(IndexError, "Cannot copy array data as target index exceeds size of target array.")
998   Иначе
1000     Вызывает OPENVDB_ASSERT(sourceIndex < sourceArray.dataSize())
1001     Вызывает OPENVDB_ASSERT(targetIndex < this->dataSize())
1002     Если (this->isUniform())
1002       Вызывает OPENVDB_ASSERT(targetIndex == Index(0))
1005   Объявляет — const size_t targetOffset(targetIndex * bytes);
1006   Объявляет — const size_t sourceOffset(sourceIndex * bytes);
1008   Вызывает std::memcpy(targetBuffer + targetOffset, sourceBuffer + sourceOffset, bytes)
```

<a id="sym-1870176"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::copyValuesUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1013 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::copyValuesUnsafe(const AttributeArray & sourceArray,const IterT & iter)
```

Передаёт управление this->doCopyValues с аргументами sourceArray, iter, /*range-checking=*/false. Сам вызов записан как отдельная инструкция.

AST · строки 1013–1016

```
1015 Вызывает this->doCopyValues(sourceArray, iter, /*range-checking=*/false)
```

<a id="sym-1870177"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::copyValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1019 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::copyValues(const AttributeArray & sourceArray,const IterT & iter,bool compact)
```

AST · строки 1019–1046

```
1022 Объявляет — const Index bytes = sourceArray.storageTypeSize();
1023 Если (bytes != this->storageTypeSize())
1024   Вызывает OPENVDB_THROW(TypeError, "Cannot copy array data due to mis-match in storage type sizes.")
1028 Вызывает sourceArray.loadData()
1029 Вызывает this->loadData()
1032 Вызывает this->expand()
1040 Вызывает this->doCopyValues(sourceArray, iter, true)
1043 Если (compact)
1044   Вызывает this->compact()
```

<a id="sym-1870178"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1055 · function

```
openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray(Index n,Index strideOrTotalSize,bool constantStride,const ValueType & uniformValue)
```

AST с фрагментами · строки 1055–1079

```
1057 Инициализирует — : AttributeArray() , mData(new StorageType[1]) , mSize(n) , mStrideOrTotalSize(strideOrTotalSize)
1062 Если (constantStride)
1063   Вызывает this->setConstantStride(true)
1064   Если (strideOrTotalSize == 0)
1065     Вызывает OPENVDB_THROW(ValueError, "Creating a TypedAttributeArray with a constant stride requires that " \ "stride to be at least one.")
1069 Иначе
1070   Вызывает this->setConstantStride(false)
1071   Если (mStrideOrTotalSize < n)
1072     Вызывает OPENVDB_THROW(ValueError, "Creating a TypedAttributeArray with a non-constant stride must have " \ "a total size of at least the number of elements in the array.")
1076 Записывает в mSize значение std::max(Index(1), mSize)
1077 Записывает в mStrideOrTotalSize значение std::max(Index(1), mStrideOrTotalSize)
1078 Вызывает Codec::encode(uniformValue, this->data()[0])
```

<a id="sym-1870179"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1083 · function

```
openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray(const TypedAttributeArray & rhs)
```

AST · строки 1083–1086

```
1084 Инициализирует — : TypedAttributeArray(rhs, tbb::spin_mutex::scoped_lock(rhs.mMutex))
1085 Пустое тело функции.
```

<a id="sym-1870180"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1090 · function

```
openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::TypedAttributeArray(const TypedAttributeArray & rhs,const tbb::spin_mutex::scoped_lock & lock)
```

AST · строки 1090–1100

```
1092 Инициализирует — : AttributeArray(rhs, lock) , mSize(rhs.mSize) , mStrideOrTotalSize(rhs.mStrideOrTotalSize)
1096 Если (this->validData())
1097   Вызывает this->allocate()
1098   Вызывает std::memcpy(static_cast<void*>(this->data()), rhs.data(), this->arrayMemUsage())
```

<a id="sym-1870181"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1105 · function

```
TypedAttributeArray<ValueType_,Codec_> & openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::operator =(const TypedAttributeArray & rhs)
```

AST · строки 1105–1127

```
1107 Если (&rhs != this)
1109   Объявляет — tbb::spin_mutex::scoped_lock lock(mMutex);
1110   Объявляет — tbb::spin_mutex::scoped_lock rhsLock(rhs.mMutex);
1112   Вызывает this->deallocate()
1114   Записывает в mFlags значение rhs.mFlags
1115   Записывает в mUsePagedRead значение rhs.mUsePagedRead
1116   Записывает в mSize значение rhs.mSize
1117   Записывает в mStrideOrTotalSize значение rhs.mStrideOrTotalSize
1118   Записывает в mIsUniform значение rhs.mIsUniform
1120   Если (this->validData())
1121     Вызывает this->allocate()
1122     Вызывает std::memcpy(static_cast<void*>(this->data()), rhs.data(), this->arrayMemUsage())
1126 Возвращает *this
```

<a id="sym-1870182"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::attributeType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1132 · function

```
const NamePair & openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::attributeType()
```

AST · строки 1132–1138

```
1134 Объявляет — static NamePair sTypeName = []() { return NamePair(typeNameAsString<ValueType>(), Codec::name()); }();
1137 Возвращает sTypeName
```

<a id="sym-1870183"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::attributeType::__anonbc80d6070202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1134 · function

```
openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::attributeType::__anonbc80d6070202()
```

Лямбда AST · строки 1134–1136

```
1134 Захват лямбды — []
1135 Возвращает NamePair(typeNameAsString<ValueType>(), Codec::name())
```

<a id="sym-1870184"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isRegistered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1143 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isRegistered()
```

AST · строки 1143–1146

```
1145 Возвращает AttributeArray::isRegistered(TypedAttributeArray::attributeType())
```

<a id="sym-1870185"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::registerType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1151 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::registerType()
```

AST · строки 1151–1154

```
1153 Вызывает AttributeArray::registerType(TypedAttributeArray::attributeType(), TypedAttributeArray::factory)
```

<a id="sym-1870186"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::unregisterType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1159 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::unregisterType()
```

AST · строки 1159–1162

```
1161 Вызывает AttributeArray::unregisterType(TypedAttributeArray::attributeType())
```

<a id="sym-1870187"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1167 · function

```
TypedAttributeArray<ValueType_,Codec_>::Ptr openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::create(Index n,Index stride,bool constantStride,const Metadata * metadata)
```

AST · строки 1167–1175

```
1170 Объявляет — const TypedMetadata<ValueType>* typedMetadata = metadata ? dynamic_cast<const TypedMetadata<ValueType>*>(metadata) : nullptr;
1173 Возвращает Ptr(new TypedAttributeArray(n, stride, constantStride, typedMetadata ? typedMetadata->value() : zeroVal<ValueType>()))
```

<a id="sym-1870188"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::cast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1179 · function

```
TypedAttributeArray<ValueType_,Codec_> & openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::cast(AttributeArray & attributeArray)
```

AST · строки 1179–1185

```
1181 Если (!attributeArray.isType<TypedAttributeArray>())
1182   Вызывает OPENVDB_THROW(TypeError, "Invalid Attribute Type")
1184 Возвращает static_cast<TypedAttributeArray&>(attributeArray)
```

<a id="sym-1870189"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::cast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1189 · function

```
const TypedAttributeArray<ValueType_,Codec_> & openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::cast(const AttributeArray & attributeArray)
```

AST · строки 1189–1195

```
1191 Если (!attributeArray.isType<TypedAttributeArray>())
1192   Вызывает OPENVDB_THROW(TypeError, "Invalid Attribute Type")
1194 Возвращает static_cast<const TypedAttributeArray&>(attributeArray)
```

<a id="sym-1870190"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1199 · function

```
AttributeArray::Ptr openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::copy() const
```

AST · строки 1199–1202

```
1201 Возвращает AttributeArray::Ptr(new TypedAttributeArray<ValueType, Codec>(*this))
```

<a id="sym-1870191"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::arrayMemUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1207 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::arrayMemUsage() const
```

AST · строки 1207–1212

```
1209 Если (this->isOutOfCore())
1209   Возвращает 0
1211 Возвращает (mIsUniform ? 1 : this->dataSize()) * sizeof(StorageType)
```

<a id="sym-1870192"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::allocate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1217 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::allocate()
```

AST · строки 1217–1228

```
1219 Вызывает OPENVDB_ASSERT(!mData)
1220 Если (mIsUniform)
1221   Вызывает mData.reset(new StorageType[1])
1223 Иначе
1224   Объявляет — const size_t size(this->dataSize());
1225   Вызывает OPENVDB_ASSERT(size > 0)
1226   Вызывает mData.reset(new StorageType[size])
```

<a id="sym-1870193"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::deallocate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1233 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::deallocate()
```

AST · строки 1233–1241

```
1236 Если (this->isOutOfCore())
1237   Вызывает this->setOutOfCore(false)
1238   Вызывает this->mPageHandle.reset()
1240 Если (mData)
1240   Вызывает mData.reset()
```

<a id="sym-1870194"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsFloatingPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1246 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsFloatingPoint() const
```

AST · строки 1246–1261

```
1250 Если (std::is_same<ValueType, Quats>::value || std::is_same<ValueType, Quatd>::value || std::is_same<ValueType, Mat3s>::value || std::is_same<ValueType, Mat3d>::value || std::is_same<ValueType, Mat4s>::value || std::is_same<ValueType, Mat4d>::value)
1255   Возвращает true
1257 Операция — using ElementT = typename VecTraits<ValueType>::ElementType;
1260 Возвращает std::is_floating_point<ElementT>::value || std::is_same<math::half, ElementT>::value
```

<a id="sym-1870195"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1266 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsClass() const
```

AST · строки 1266–1270

```
1269 Возвращает std::is_class<ValueType>::value && !std::is_same<math::half, ValueType>::value
```

<a id="sym-1870196"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsVector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1275 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsVector() const
```

AST · строки 1275–1278

```
1277 Возвращает VecTraits<ValueType>::IsVec
```

<a id="sym-1870197"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsQuaternion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1283 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsQuaternion() const
```

AST · строки 1283–1287

```
1286 Возвращает !this->valueType().compare(0, 4, "quat")
```

<a id="sym-1870198"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsMatrix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1292 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::valueTypeIsMatrix() const
```

AST · строки 1292–1296

```
1295 Возвращает !this->valueType().compare(0, 3, "mat")
```

<a id="sym-1870199"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1301 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::memUsage() const
```

AST · строки 1301–1304

```
1303 Возвращает sizeof(*this) + (bool(mData) ? this->arrayMemUsage() : 0)
```

<a id="sym-1870200"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1309 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::memUsageIfLoaded() const
```

AST · строки 1309–1312

```
1311 Возвращает sizeof(*this) + (mIsUniform ? 1 : this->dataSize()) * sizeof(StorageType)
```

<a id="sym-1870201"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1317 · function

```
TypedAttributeArray<ValueType_,Codec_>::ValueType openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe(Index n) const
```

AST · строки 1317–1324

```
1319 Вызывает OPENVDB_ASSERT(n < this->dataSize())
1321 Объявляет — ValueType val;
1322 Вызывает Codec::decode(/*in=*/this->data()[mIsUniform ? 0 : n], /*out=*/val)
1323 Возвращает val
```

<a id="sym-1870202"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1329 · function

```
TypedAttributeArray<ValueType_,Codec_>::ValueType openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::get(Index n) const
```

AST · строки 1329–1335

```
1331 Если (n >= this->dataSize())
1331   Вызывает OPENVDB_THROW(IndexError, "Out-of-range access.")
1332 Если (this->isOutOfCore())
1332   Вызывает this->doLoad()
1334 Возвращает this->getUnsafe(n)
```

<a id="sym-1870203"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1341 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe(Index n,T & val) const
```

AST · строки 1341–1344

```
1343 Записывает в val значение static_cast<T>(this->getUnsafe(n))
```

<a id="sym-1870204"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1350 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::get(Index n,T & val) const
```

AST · строки 1350–1353

```
1352 Записывает в val значение static_cast<T>(this->get(n))
```

<a id="sym-1870205"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1358 · function

```
TypedAttributeArray<ValueType_,Codec_>::ValueType openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getUnsafe(const AttributeArray * array,const Index n)
```

AST · строки 1358–1361

```
1360 Возвращает static_cast<const TypedAttributeArray<ValueType, Codec>*>(array)->getUnsafe(n)
```

<a id="sym-1870206"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1366 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe(Index n,const ValueType & val)
```

AST · строки 1366–1376

```
1368 Вызывает OPENVDB_ASSERT(n < this->dataSize())
1369 Вызывает OPENVDB_ASSERT(!this->isOutOfCore())
1370 Вызывает OPENVDB_ASSERT(!this->isUniform())
1375 Вызывает Codec::encode(/*in=*/val, /*out=*/this->data()[mIsUniform ? 0 : n])
```

<a id="sym-1870207"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1381 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::set(Index n,const ValueType & val)
```

AST · строки 1381–1388

```
1383 Если (n >= this->dataSize())
1383   Вызывает OPENVDB_THROW(IndexError, "Out-of-range access.")
1384 Если (this->isOutOfCore())
1384   Вызывает this->doLoad()
1385 Если (this->isUniform())
1385   Вызывает this->expand()
1387 Вызывает this->setUnsafe(n, val)
```

<a id="sym-1870208"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1394 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe(Index n,const T & val)
```

AST · строки 1394–1397

```
1396 Вызывает this->setUnsafe(n, static_cast<ValueType>(val))
```

<a id="sym-1870209"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1403 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::set(Index n,const T & val)
```

AST · строки 1403–1406

```
1405 Вызывает this->set(n, static_cast<ValueType>(val))
```

<a id="sym-1870210"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1411 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setUnsafe(AttributeArray * array,const Index n,const ValueType & value)
```

AST · строки 1411–1414

```
1413 Вызывает static_cast<TypedAttributeArray<ValueType, Codec>*>(array)->setUnsafe(n, value)
```

<a id="sym-1870211"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1419 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::expand(bool fill)
```

AST · строки 1419–1435

```
1421 Если (!mIsUniform)
1421   Завершает вызов без значения
1423 Объявляет — const StorageType val = this->data()[0];
1426 Объявляет — tbb::spin_mutex::scoped_lock lock(mMutex);
1427 Вызывает this->deallocate()
1428 Записывает в mIsUniform значение false
1429 Вызывает this->allocate()
1432 Если (fill)
1433   Цикл — for (Index i = 0; i < this->dataSize(); ++i)
1433     Записывает в this->data()[i] значение val
```

<a id="sym-1870212"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::compact

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1440 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::compact()
```

AST · строки 1440–1452

```
1442 Если (mIsUniform)
1442   Возвращает true
1445 Объявляет — const ValueType_ val = this->get(0);
1446 Цикл — for (Index i = 1; i < this->dataSize(); i++)
1447   Если (!math::isExactlyEqual(this->get(i), val))
1447     Возвращает false
1450 Вызывает this->collapse(this->get(0))
1451 Возвращает true
```

<a id="sym-1870213"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1457 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse()
```

AST · строки 1457–1460

```
1459 Вызывает this->collapse(zeroVal<ValueType>())
```

<a id="sym-1870214"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1465 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse(const ValueType & uniformValue)
```

AST · строки 1465–1474

```
1467 Если (!mIsUniform)
1468   Объявляет — tbb::spin_mutex::scoped_lock lock(mMutex);
1469   Вызывает this->deallocate()
1470   Записывает в mIsUniform значение true
1471   Вызывает this->allocate()
1473 Вызывает Codec::encode(uniformValue, this->data()[0])
```

<a id="sym-1870215"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1479 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::collapse(AttributeArray * array,const ValueType & value)
```

AST · строки 1479–1482

```
1481 Вызывает static_cast<TypedAttributeArray<ValueType, Codec>*>(array)->collapse(value)
```

<a id="sym-1870216"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1487 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::fill(const ValueType & value)
```

AST · строки 1487–1499

```
1489 Если (this->isOutOfCore())
1490   Объявляет — tbb::spin_mutex::scoped_lock lock(mMutex);
1491   Вызывает this->deallocate()
1492   Вызывает this->allocate()
1495 Объявляет — const Index size = mIsUniform ? 1 : this->dataSize();
1496 Цикл — for (Index i = 0; i < size; ++i)
1497   Вызывает Codec::encode(value, this->data()[i])
```

<a id="sym-1870217"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1504 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::fill(AttributeArray * array,const ValueType & value)
```

AST · строки 1504–1507

```
1506 Вызывает static_cast<TypedAttributeArray<ValueType, Codec>*>(array)->fill(value)
```

<a id="sym-1870218"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isOutOfCore

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1512 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isOutOfCore() const
```

AST · строки 1512–1515

```
1514 Возвращает mOutOfCore
```

<a id="sym-1870219"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setOutOfCore

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1520 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::setOutOfCore(const bool b)
```

Выполняет присваивание mOutOfCore из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1520–1523

```
1522 Записывает в mOutOfCore значение b
```

<a id="sym-1870220"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::doLoad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1528 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::doLoad() const
```

AST · строки 1528–1539

```
1530 Если (!(this->isOutOfCore()))
1530   Завершает вызов без значения
1532 Объявляет — TypedAttributeArray<ValueType_, Codec_>* self = const_cast<TypedAttributeArray<ValueType_, Codec_>*>(this);
1537 Объявляет — tbb::spin_mutex::scoped_lock lock(self->mMutex);
1538 Вызывает this->doLoadUnsafe()
```

<a id="sym-1870221"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::loadData

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1544 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::loadData() const
```

Передаёт управление this->doLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1544–1547

```
1546 Вызывает this->doLoad()
```

<a id="sym-1870222"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isDataLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1552 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isDataLoaded() const
```

AST · строки 1552–1555

```
1554 Возвращает !this->isOutOfCore()
```

<a id="sym-1870223"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1560 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::read(std::istream & is)
```

AST · строки 1560–1564

```
1562 Вызывает this->readMetadata(is)
1563 Вызывает this->readBuffers(is)
```

<a id="sym-1870224"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1569 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readMetadata(std::istream & is)
```

AST · строки 1569–1615

```
1573 Объявляет — Index64 bytes = Index64(0);
1574 Вызывает is.read(reinterpret_cast<char*>(&bytes), sizeof(Index64))
1575 Записывает в bytes значение bytes - /*flags*/sizeof(Int16) - /*size*/sizeof(Index)
1577 Объявляет — uint8_t flags = uint8_t(0);
1578 Вызывает is.read(reinterpret_cast<char*>(&flags), sizeof(uint8_t))
1579 Записывает в mFlags значение flags
1581 Объявляет — uint8_t serializationFlags = uint8_t(0);
1582 Вызывает is.read(reinterpret_cast<char*>(&serializationFlags), sizeof(uint8_t))
1584 Объявляет — Index size = Index(0);
1585 Вызывает is.read(reinterpret_cast<char*>(&size), sizeof(Index))
1586 Записывает в mSize значение size
1589 Если (mFlags >= 0x20)
1590   Вызывает OPENVDB_LOG_WARN("Unknown attribute flags for VDB file format.")
1594 Если (serializationFlags >= 0x10)
1595   Вызывает OPENVDB_THROW(IoError, "Unknown attribute serialization flags for VDB file format.")
1600 Записывает в mIsUniform значение serializationFlags & WRITEUNIFORM
1601 Записывает в mUsePagedRead значение serializationFlags & WRITEPAGED
1602 Записывает в mCompressedBytes значение bytes
1603 Обновляет mFlags операцией |= с PARTIALREAD
1607 Если (serializationFlags & WRITESTRIDED)
1608   Объявляет — Index stride = Index(0);
1609   Вызывает is.read(reinterpret_cast<char*>(&stride), sizeof(Index))
1610   Записывает в mStrideOrTotalSize значение stride
1612 Иначе
1613   Записывает в mStrideOrTotalSize значение 1
```

<a id="sym-1870225"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1620 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readBuffers(std::istream & is)
```

AST · строки 1620–1654

```
1622 Если (mUsePagedRead)
1624   Вызывает OPENVDB_THROW(IoError, "Cannot read paged AttributeArray buffers.")
1627 Объявляет — tbb::spin_mutex::scoped_lock lock(mMutex);
1629 Вызывает this->deallocate()
1631 Объявляет — uint8_t bloscCompressed(0);
1632 Если (!mIsUniform)
1632   Вызывает is.read(reinterpret_cast<char*>(&bloscCompressed), sizeof(uint8_t))
1634 Вызывает OPENVDB_ASSERT(mFlags & PARTIALREAD)
1635 Объявляет — std::unique_ptr<char[]> buffer(new char[mCompressedBytes]);
1636 Вызывает is.read(buffer.get(), mCompressedBytes)
1637 Записывает в mCompressedBytes значение 0
1638 Записывает в mFlags значение static_cast<uint8_t>(mFlags & ~PARTIALREAD)
1642 Если (bloscCompressed == uint8_t(1))
1646   Объявляет — const size_t inBytes = this->dataSize() * sizeof(StorageType);
1647   Объявляет — std::unique_ptr<char[]> newBuffer = compression::bloscDecompress(buffer.get(), inBytes);
1648   Если (newBuffer)
1648     Вызывает buffer.reset(newBuffer.release())
1653 Вызывает mData.reset(reinterpret_cast<StorageType*>(buffer.release()))
```

<a id="sym-1870226"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readPagedBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1659 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::readPagedBuffers(compression::PagedInputStream & is)
```

AST с фрагментами · строки 1659–1709

```
1661 Если (!mUsePagedRead)
1662   Если (!is.sizeOnly())
1662     Вызывает this->readBuffers(is.getInputStream())
1663   Завершает вызов без значения
1666 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
1669   Объявляет — io::MappedFile::Ptr mappedFile = io::getMappedFilePtr(is.getInputStream());
1670   Объявляет — const bool delayLoad = (mappedFile.get() != nullptr);
1673 Если (is.sizeOnly())
1675   Объявляет — size_t compressedBytes(mCompressedBytes);
1676   Записывает в mCompressedBytes значение 0
1677   Записывает в mFlags значение static_cast<uint8_t>(mFlags & ~PARTIALREAD)
1678   Вызывает OPENVDB_ASSERT(!mPageHandle)
1679   Записывает в mPageHandle значение is.createHandle(compressedBytes)
1680   Завершает вызов без значения
1683 Вызывает OPENVDB_ASSERT(mPageHandle)
1685 Объявляет — tbb::spin_mutex::scoped_lock lock(mMutex);
1687 Вызывает this->deallocate()
1689 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
1690   Вызывает this->setOutOfCore(delayLoad)
1691   Вызывает is.read(mPageHandle, std::streamsize(mPageHandle->size()), delayLoad)
1692   Ветка препроцессора — #else
1693     Вызывает is.read(mPageHandle, std::streamsize(mPageHandle->size()), false)
1696 Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
1697   Если (!delayLoad)
1698     Операция — #endif
1699     Объявляет — std::unique_ptr<char[]> buffer = mPageHandle->read();
1700     Вызывает mData.reset(reinterpret_cast<StorageType*>(buffer.release()))
1701     Вызывает mPageHandle.reset()
1702     Ветка препроцессора — #ifdef OPENVDB_USE_DELAYED_LOADING
1708 Записывает в mUsePagedRead значение 0
```

<a id="sym-1870227"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1714 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::write(std::ostream & os) const
```

Передаёт управление this->write с аргументами os, /*outputTransient=*/false. Сам вызов записан как отдельная инструкция.

AST · строки 1714–1717

```
1716 Вызывает this->write(os, /*outputTransient=*/false)
```

<a id="sym-1870228"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1722 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::write(std::ostream & os,bool outputTransient) const
```

AST · строки 1722–1726

```
1724 Вызывает this->writeMetadata(os, outputTransient, /*paged=*/false)
1725 Вызывает this->writeBuffers(os, outputTransient)
```

<a id="sym-1870229"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writeMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1731 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writeMetadata(std::ostream & os,bool outputTransient,bool paged) const
```

AST · строки 1731–1785

```
1733 Если (!outputTransient && this->isTransient())
1733   Завершает вызов без значения
1735 Если (mFlags & PARTIALREAD)
1736   Вызывает OPENVDB_THROW(IoError, "Cannot write out a partially-read AttributeArray.")
1739 Объявляет — uint8_t flags(mFlags);
1740 Объявляет — uint8_t serializationFlags(0);
1741 Объявляет — Index size(mSize);
1742 Объявляет — Index strideOrTotalSize(mStrideOrTotalSize);
1743 Объявляет — bool strideOfOne(this->stride() == 1);
1745 Объявляет — bool bloscCompression = io::getDataCompression(os) & io::COMPRESS_BLOSC;
1748 Если (bloscCompression)
1748   Вызывает this->doLoad()
1750 Объявляет — size_t compressedBytes = 0;
1752 Если (!strideOfOne)
1754   Обновляет serializationFlags операцией |= с WRITESTRIDED
1757 Если (mIsUniform)
1759   Обновляет serializationFlags операцией |= с WRITEUNIFORM
1760   Если (bloscCompression && paged)
1760     Обновляет serializationFlags операцией |= с WRITEPAGED
1762 Иначе
1762   Если (bloscCompression)
1764     Если (paged)
1764       Обновляет serializationFlags операцией |= с WRITEPAGED
1765     Иначе
1766       Объявляет — const char* charBuffer = reinterpret_cast<const char*>(this->data());
1767       Объявляет — const size_t inBytes = this->arrayMemUsage();
1768       Записывает в compressedBytes значение compression::bloscCompressedSize(charBuffer, inBytes)
1772 Объявляет — Index64 bytes = /*flags*/ sizeof(Int16) + /*size*/ sizeof(Index);
1774 Обновляет bytes операцией += с (compressedBytes > 0) ? compressedBytes : this->arrayMemUsage()
1778 Вызывает os.write(reinterpret_cast<const char*>(&bytes), sizeof(Index64))
1779 Вызывает os.write(reinterpret_cast<const char*>(&flags), sizeof(uint8_t))
1780 Вызывает os.write(reinterpret_cast<const char*>(&serializationFlags), sizeof(uint8_t))
1781 Вызывает os.write(reinterpret_cast<const char*>(&size), sizeof(Index))
1784 Если (!strideOfOne)
1784   Вызывает os.write(reinterpret_cast<const char*>(&strideOrTotalSize), sizeof(Index))
```

<a id="sym-1870230"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1790 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writeBuffers(std::ostream & os,bool outputTransient) const
```

AST · строки 1790–1827

```
1792 Если (!outputTransient && this->isTransient())
1792   Завершает вызов без значения
1794 Если (mFlags & PARTIALREAD)
1795   Вызывает OPENVDB_THROW(IoError, "Cannot write out a partially-read AttributeArray.")
1798 Вызывает this->doLoad()
1800 Если (this->isUniform())
1801   Вызывает os.write(reinterpret_cast<const char*>(this->data()), sizeof(StorageType))
1803 Иначе
1803   Если (io::getDataCompression(os) & io::COMPRESS_BLOSC)
1805     Объявляет — std::unique_ptr<char[]> compressedBuffer;
1806     Объявляет — size_t compressedBytes = 0;
1807     Объявляет — const char* charBuffer = reinterpret_cast<const char*>(this->data());
1808     Объявляет — const size_t inBytes = this->arrayMemUsage();
1809     Записывает в compressedBuffer значение compression::bloscCompress(charBuffer, inBytes, compressedBytes)
1810     Если (compressedBuffer)
1811       Объявляет — uint8_t bloscCompressed(1);
1812       Вызывает os.write(reinterpret_cast<const char*>(&bloscCompressed), sizeof(uint8_t))
1813       Вызывает os.write(reinterpret_cast<const char*>(compressedBuffer.get()), compressedBytes)
1815     Иначе
1816       Объявляет — uint8_t bloscCompressed(0);
1817       Вызывает os.write(reinterpret_cast<const char*>(&bloscCompressed), sizeof(uint8_t))
1818       Вызывает os.write(reinterpret_cast<const char*>(this->data()), inBytes)
1821   Иначе
1823     Объявляет — uint8_t bloscCompressed(0);
1824     Вызывает os.write(reinterpret_cast<const char*>(&bloscCompressed), sizeof(uint8_t))
1825     Вызывает os.write(reinterpret_cast<const char*>(this->data()), this->arrayMemUsage())
```

<a id="sym-1870231"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writePagedBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1832 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::writePagedBuffers(compression::PagedOutputStream & os,bool outputTransient) const
```

AST · строки 1832–1850

```
1834 Если (!outputTransient && this->isTransient())
1834   Завершает вызов без значения
1837 Объявляет — bool bloscCompression = io::getDataCompression(os.getOutputStream()) & io::COMPRESS_BLOSC;
1838 Если (!bloscCompression)
1839   Если (!os.sizeOnly())
1839     Вызывает this->writeBuffers(os.getOutputStream(), outputTransient)
1840   Завершает вызов без значения
1843 Если (mFlags & PARTIALREAD)
1844   Вызывает OPENVDB_THROW(IoError, "Cannot write out a partially-read AttributeArray.")
1847 Вызывает this->doLoad()
1849 Вызывает os.write(reinterpret_cast<const char*>(this->data()), this->arrayMemUsage())
```

<a id="sym-1870232"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::doLoadUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1855 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::doLoadUnsafe() const
```

AST · строки 1855–1875

```
1857 Если (!(this->isOutOfCore()))
1857   Завершает вызов без значения
1861 Объявляет — auto* self = const_cast<TypedAttributeArray<ValueType_, Codec_>*>(this);
1863 Вызывает OPENVDB_ASSERT(self->mPageHandle)
1864 Вызывает OPENVDB_ASSERT(!(self->mFlags & PARTIALREAD))
1866 Объявляет — std::unique_ptr<char[]> buffer = self->mPageHandle->read();
1868 Вызывает self->mData.reset(reinterpret_cast<StorageType*>(buffer.release()))
1870 Вызывает self->mPageHandle.reset()
1874 Записывает в self->mOutOfCore значение false
```

<a id="sym-1870233"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getAccessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1880 · function

```
AttributeArray::AccessorBasePtr openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::getAccessor() const
```

AST · строки 1880–1890

```
1885 Возвращает AccessorBasePtr(new AttributeArray::Accessor<ValueType_>( &TypedAttributeArray<ValueType_, Codec_>::getUnsafe, &TypedAttributeArray<ValueType_, Codec_>::setUnsafe, &TypedAttributeArray<ValueType_, Codec_>::collapse, &TypedAttributeArray<ValueType_, Codec_>::fill))
```

<a id="sym-1870234"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1895 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::isEqual(const AttributeArray & other) const
```

AST · строки 1895–1913

```
1897 Объявляет — const TypedAttributeArray<ValueType_, Codec_>* const otherT = dynamic_cast<const TypedAttributeArray<ValueType_, Codec_>* >(&other);
1898 Если (!otherT)
1898   Возвращает false
1899 Если (this->mSize != otherT->mSize || this->mStrideOrTotalSize != otherT->mStrideOrTotalSize || this->mIsUniform != otherT->mIsUniform || this->attributeType() != this->attributeType())
1902   Возвращает false
1904 Вызывает this->doLoad()
1905 Вызывает otherT->doLoad()
1907 Объявляет — const StorageType *target = this->data(), *source = otherT->data();
1908 Если (!target && !source)
1908   Возвращает true
1909 Если (!target || !source)
1909   Возвращает false
1910 Объявляет — Index n = this->mIsUniform ? 1 : mSize;
1911 Цикл с условием — while (n && math::isExactlyEqual(*target++, *source++))
1911   Операция — --n
1912 Возвращает n == 0
```

<a id="sym-1870235"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::dataAsByteArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1918 · function

```
char * openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::dataAsByteArray()
```

AST · строки 1918–1921

```
1920 Возвращает reinterpret_cast<char*>(this->data())
```

<a id="sym-1870236"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::dataAsByteArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1926 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::points::TypedAttributeArray::dataAsByteArray() const
```

AST · строки 1926–1929

```
1928 Возвращает reinterpret_cast<const char*>(this->data())
```

<a id="sym-1870237"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AccessorEval::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1944 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::AccessorEval::get(GetterPtr,const AttributeArray * array,const Index n)
```

AST · строки 1944–1946

```
1945 Возвращает TypedAttributeArray<ValueType, CodecType>::getUnsafe(array, n)
```

<a id="sym-1870238"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AccessorEval::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1950 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AccessorEval::set(SetterPtr,AttributeArray * array,const Index n,const ValueType & value)
```

AST · строки 1950–1952

```
1951 Вызывает TypedAttributeArray<ValueType, CodecType>::setUnsafe(array, n, value)
```

<a id="sym-1870239"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AccessorEval::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1964 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::AccessorEval::get(GetterPtr functor,const AttributeArray * array,const Index n)
```

AST · строки 1964–1966

```
1965 Возвращает (*functor)(array, n)
```

<a id="sym-1870240"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AccessorEval::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1969 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AccessorEval::set(SetterPtr functor,AttributeArray * array,const Index n,const ValueType & value)
```

AST · строки 1969–1971

```
1970 Вызывает (*functor)(array, n, value)
```

<a id="sym-1870241"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1981 · function

```
AttributeHandle<ValueType,CodecType>::Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::create(const AttributeArray & array,const bool collapseOnDestruction)
```

AST с фрагментами · строки 1981–1985

```
1983 Возвращает typename AttributeHandle<ValueType, CodecType>::Ptr( new AttributeHandle<ValueType, CodecType>(array, collapseOnDestruction))
```

<a id="sym-1870242"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::AttributeHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 1988 · function

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::AttributeHandle(const AttributeArray & array,const bool collapseOnDestruction)
```

AST · строки 1988–2013

```
1989 Инициализирует — : mArray(&array) , mStrideOrTotalSize(array.hasConstantStride() ? array.stride() : 1) , mSize(array.hasConstantStride() ? array.size() : array.dataSize()) , mCollapseOnDestruction(collapseOnDestruction && array.isStreaming())
1994 Если (!this->compatibleType<std::is_same<CodecType, UnknownCodec>::value>())
1995   Вызывает OPENVDB_THROW(TypeError, "Cannot bind handle due to incompatible type of AttributeArray.")
2000 Вызывает mArray->loadData()
2004 Объявляет — AttributeArray::AccessorBasePtr accessor = mArray->getAccessor();
2005 Вызывает OPENVDB_ASSERT(accessor)
2007 Объявляет — AttributeArray::Accessor<ValueType>* typedAccessor = static_cast<AttributeArray::Accessor<ValueType>*>(accessor.get());
2009 Записывает в mGetter значение typedAccessor->mGetter
2010 Записывает в mSetter значение typedAccessor->mSetter
2011 Записывает в mCollapser значение typedAccessor->mCollapser
2012 Записывает в mFiller значение typedAccessor->mFiller
```

<a id="sym-1870243"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::~AttributeHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2016 · function

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::~AttributeHandle()
```

AST · строки 2016–2020

```
2019 Если (mCollapseOnDestruction)
2019   Вызывает const_cast<AttributeArray*>(this->mArray)->collapse()
```

<a id="sym-1870244"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::compatibleType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2025 · function

```
std::enable_if<IsUnknownCodec,bool>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::compatibleType() const
```

AST · строки 2025–2030

```
2029 Возвращает mArray->hasValueType<ValueType>()
```

<a id="sym-1870245"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::compatibleType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2035 · function

```
std::enable_if<!IsUnknownCodec,bool>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::compatibleType() const
```

AST · строки 2035–2040

```
2039 Возвращает mArray->isType<TypedAttributeArray<ValueType, CodecType>>()
```

<a id="sym-1870246"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::array

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2043 · function

```
const AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::array() const
```

Границы Ctags · строки 2043–2047

```
2045 Вызывает OPENVDB_ASSERT(mArray)
2046 Возвращает *mArray
```

<a id="sym-1870247"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::index

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2050 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::index(Index n,Index m) const
```

AST · строки 2050–2055

```
2052 Объявляет — Index index = n * mStrideOrTotalSize + m;
2053 Вызывает OPENVDB_ASSERT(index < (mSize * mStrideOrTotalSize))
2054 Возвращает index
```

<a id="sym-1870248"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2058 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get(Index n,Index m) const
```

AST · строки 2058–2061

```
2060 Возвращает this->get<std::is_same<CodecType, UnknownCodec>::value>(this->index(n, m))
```

<a id="sym-1870249"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2066 · function

```
std::enable_if<IsUnknownCodec,ValueType>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get(Index index) const
```

AST · строки 2066–2071

```
2070 Возвращает (*mGetter)(mArray, index)
```

<a id="sym-1870250"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2076 · function

```
std::enable_if<!IsUnknownCodec,ValueType>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::get(Index index) const
```

AST · строки 2076–2081

```
2080 Возвращает TypedAttributeArray<ValueType, CodecType>::getUnsafe(mArray, index)
```

<a id="sym-1870251"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::isUniform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2084 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::isUniform() const
```

Возвращает результат mArray->isUniform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2084–2087

```
2086 Возвращает mArray->isUniform()
```

<a id="sym-1870252"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::hasConstantStride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2090 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeHandle::hasConstantStride() const
```

Возвращает результат mArray->hasConstantStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2090–2093

```
2092 Возвращает mArray->hasConstantStride()
```

<a id="sym-1870253"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2101 · function

```
AttributeWriteHandle<ValueType,CodecType>::Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::create(AttributeArray & array,const bool expand)
```

AST с фрагментами · строки 2101–2105

```
2103 Возвращает typename AttributeWriteHandle<ValueType, CodecType>::Ptr( new AttributeWriteHandle<ValueType, CodecType>(array, expand))
```

<a id="sym-1870254"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::AttributeWriteHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2108 · function

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::AttributeWriteHandle(AttributeArray & array,const bool expand)
```

AST · строки 2108–2112

```
2109 Инициализирует — : AttributeHandle<ValueType, CodecType>(array, /*collapseOnDestruction=*/false)
2111 Если (expand)
2111   Вызывает array.expand()
```

<a id="sym-1870255"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2115 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set(Index n,const ValueType & value)
```

AST · строки 2115–2118

```
2117 Вызывает this->set<std::is_same<CodecType, UnknownCodec>::value>(this->index(n, 0), value)
```

<a id="sym-1870256"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2121 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set(Index n,Index m,const ValueType & value)
```

AST · строки 2121–2124

```
2123 Вызывает this->set<std::is_same<CodecType, UnknownCodec>::value>(this->index(n, m), value)
```

<a id="sym-1870257"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2127 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::expand(const bool fill)
```

AST · строки 2127–2130

```
2129 Вызывает const_cast<AttributeArray*>(this->mArray)->expand(fill)
```

<a id="sym-1870258"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2133 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::collapse()
```

AST · строки 2133–2136

```
2135 Вызывает const_cast<AttributeArray*>(this->mArray)->collapse()
```

<a id="sym-1870259"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::compact

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2139 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::compact()
```

AST · строки 2139–2142

```
2141 Возвращает const_cast<AttributeArray*>(this->mArray)->compact()
```

<a id="sym-1870260"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2145 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::collapse(const ValueType & uniformValue)
```

AST · строки 2145–2148

```
2147 Вызывает this->mCollapser(const_cast<AttributeArray*>(this->mArray), uniformValue)
```

<a id="sym-1870261"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2151 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::fill(const ValueType & value)
```

AST · строки 2151–2154

```
2153 Вызывает this->mFiller(const_cast<AttributeArray*>(this->mArray), value)
```

<a id="sym-1870262"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2159 · function

```
std::enable_if<IsUnknownCodec,void>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set(Index index,const ValueType & value) const
```

AST · строки 2159–2164

```
2163 Вызывает (*this->mSetter)(const_cast<AttributeArray*>(this->mArray), index, value)
```

<a id="sym-1870263"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2169 · function

```
std::enable_if<!IsUnknownCodec,void>::type openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::set(Index index,const ValueType & value) const
```

AST · строки 2169–2174

```
2173 Вызывает TypedAttributeArray<ValueType, CodecType>::setUnsafe(const_cast<AttributeArray*>(this->mArray), index, value)
```

<a id="sym-1870264"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::array

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 2177 · function

```
AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::AttributeWriteHandle::array()
```

Границы Ctags · строки 2177–2181

```
2179 Вызывает OPENVDB_ASSERT(this->mArray)
2180 Возвращает *const_cast<AttributeArray*>(this->mArray)
```

<a id="sym-1870265"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 43 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringCodec::decode(const StorageType &,ValueType &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870280)

<a id="sym-1870266"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 44 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringCodec::encode(const ValueType &,StorageType &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870281)

<a id="sym-1870267"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringCodec::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 45 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::points::StringCodec::name()
```

AST · строки 45–45

```
45 Возвращает Truncate ? "str_trnc" : "str"
```

<a id="sym-1870268"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::StringMetaCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 62 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::StringMetaCache()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1870269"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::StringMetaCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 63 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::StringMetaCache(const MetaMap & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870270"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::empty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 66 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::empty() const
```

Возвращает результат mCache.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает mCache.empty()
```

<a id="sym-1870271"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 68 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::size() const
```

Возвращает результат mCache.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает mCache.size()
```

<a id="sym-1870272"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 71 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::reset(const MetaMap & metadata)
```

Комментарий исходника

```
Clears and re-populates the cache
```

<a id="sym-1870273"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::insert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 74 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::insert(const Name & key,Index index)
```

Комментарий исходника

```
Insert a new element in the cache
```

<a id="sym-1870274"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::map

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 77 · function

```
const ValueMap & openvdb::OPENVDB_VERSION_NAME::points::StringMetaCache::map() const
```

Границы Ctags · строки 77–77

```
77 Возвращает mCache
```

<a id="sym-1870275"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaInserter::StringMetaInserter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 93 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::StringMetaInserter::StringMetaInserter(MetaMap & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870276"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaInserter::hasKey

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 96 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::StringMetaInserter::hasKey(const Name & key) const
```

Комментарий исходника

```
Returns @c true if key exists
```

<a id="sym-1870277"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaInserter::hasIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 98 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::StringMetaInserter::hasIndex(Index index) const
```

Комментарий исходника

```
Returns @c true if index exists
```

<a id="sym-1870278"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaInserter::insert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 106 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::points::StringMetaInserter::insert(const Name & name,Index hint=Index (0))
```

Комментарий исходника

```
@brief Insert the string into the metadata using the hint if non-zero
@param name the string to insert
@param hint requested index to use if non-zero and not already in use
@note the hint can be used to insert non-sequentially so as to avoid an
expensive re-indexing of string keys
@return the chosen index which will match hint if the hint was used
```

<a id="sym-1870279"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringMetaInserter::resetCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 109 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringMetaInserter::resetCache()
```

Комментарий исходника

```
Reset the cache from the metadata
```

<a id="sym-1870280"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 126 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::StringCodec::decode(const StorageType & data,ValueType & val)
```

AST · строки 126–129

```
128 Записывает в val значение static_cast<ValueType>(data)
```

<a id="sym-1870281"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 135 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::StringCodec::encode(const ValueType & val,StorageType & data)
```

AST · строки 135–138

```
137 Записывает в data значение static_cast<ValueType>(val)
```

<a id="sym-1870282"></a>

## openvdb::OPENVDB_VERSION_NAME::points::isString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 144 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::isString(const AttributeArray & array)
```

AST · строки 144–147

```
146 Возвращает array.isType<StringAttributeArray>()
```

<a id="sym-1870283"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 159 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::create(const AttributeArray & array,const MetaMap & metadata,const bool preserveCompression=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870284"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::StringAttributeHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 161 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::StringAttributeHandle(const AttributeArray & array,const MetaMap & metadata,const bool preserveCompression=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870285"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::stride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 165 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::stride() const
```

Возвращает результат mHandle.stride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает mHandle.stride()
```

<a id="sym-1870286"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 166 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::size() const
```

Возвращает результат mHandle.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает mHandle.size()
```

<a id="sym-1870287"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::isUniform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 168 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::isUniform() const
```

Возвращает результат mHandle.isUniform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает mHandle.isUniform()
```

<a id="sym-1870288"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::hasConstantStride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 169 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::hasConstantStride() const
```

Возвращает результат mHandle.hasConstantStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает mHandle.hasConstantStride()
```

<a id="sym-1870289"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 171 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::get(Index n,Index m=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1870290"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 172 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::get(Name & name,Index n,Index m=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1870291"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::array

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 175 · prototype

```
const AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::StringAttributeHandle::array() const
```

Комментарий исходника

```
@brief Returns a reference to the array held in the Handle.
```

<a id="sym-1870292"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 192 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::create(AttributeArray & array,const MetaMap & metadata,const bool expand=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870293"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::StringAttributeWriteHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 194 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::StringAttributeWriteHandle(AttributeArray & array,const MetaMap & metadata,const bool expand=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870294"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::expand

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 200 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::expand(bool fill=true)
```

Комментарий исходника

```
@brief  If this array is uniform, replace it with an array of length size().
@param  fill if true, assign the uniform value to each element of the array.
```

<a id="sym-1870295"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 203 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::collapse()
```

Комментарий исходника

```
@brief Set membership for the whole array and attempt to collapse
```

<a id="sym-1870296"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 206 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::collapse(const Name & name)
```

Комментарий исходника

```
@brief Set membership for the whole array and attempt to collapse
@param name Name of the String
```

<a id="sym-1870297"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::compact

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 209 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::compact()
```

Комментарий исходника

```
Compact the existing array to become uniform if all values are identical
```

<a id="sym-1870298"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 213 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::fill(const Name & name)
```

Комментарий исходника

```
@brief Fill the existing array with the given value.
@note Identical to collapse() except a non-uniform array will not become uniform.
```

<a id="sym-1870299"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 216 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::set(Index n,const Name & name)
```

Комментарий исходника

```
Set the value of the index to @a name
```

<a id="sym-1870300"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 217 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::set(Index n,Index m,const Name & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870301"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::resetCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 220 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::resetCache()
```

Комментарий исходника

```
Reset the value cache from the metadata
```

<a id="sym-1870302"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::array

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 223 · prototype

```
AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::array()
```

Комментарий исходника

```
@brief Returns a reference to the array held in the Write Handle.
```

<a id="sym-1870303"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::contains

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 227 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::contains(const Name & name) const
```

Комментарий исходника

```
@brief  Returns whether or not the metadata cache contains a given value.
@param  name Name of the String.
```

<a id="sym-1870304"></a>

## openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::getIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArrayString.h, строка 232 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::points::StringAttributeWriteHandle::getIndex(const Name & name) const
```

Комментарий исходника

```
Retrieve the index of this string value from the cache
@note throws if name does not exist in cache
```

<a id="sym-1870305"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 35 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::GroupCodec::decode(const StorageType &,ValueType &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870308)

<a id="sym-1870306"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 36 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::GroupCodec::encode(const ValueType &,StorageType &)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870309)

<a id="sym-1870307"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupCodec::name

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 37 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::points::GroupCodec::name()
```

AST · строки 37–37

```
37 Возвращает "grp"
```

<a id="sym-1870308"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupCodec::decode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 48 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::GroupCodec::decode(const StorageType & data,ValueType & val)
```

Выполняет присваивание val из data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в val значение data
```

<a id="sym-1870309"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupCodec::encode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 55 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::GroupCodec::encode(const ValueType & val,StorageType & data)
```

Выполняет присваивание data из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в data значение val
```

<a id="sym-1870310"></a>

## openvdb::OPENVDB_VERSION_NAME::points::isGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 64 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::isGroup(const AttributeArray & array)
```

AST · строки 64–67

```
66 Возвращает array.isType<GroupAttributeArray>()
```

<a id="sym-1870311"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::GroupHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 84 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::GroupHandle(const GroupAttributeArray & array,const GroupType & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870312"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::GroupHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 85 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::GroupHandle(const GroupAttributeArray & array,const GroupType & bitMask,BitMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870313"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 87 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::size() const
```

Возвращает результат mArray.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает mArray.size()
```

<a id="sym-1870314"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::isUniform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 88 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::isUniform() const
```

Возвращает результат mArray.isUniform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает mArray.isUniform()
```

<a id="sym-1870315"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 90 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::get(Index n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1870316"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::getUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 91 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::GroupHandle::getUnsafe(Index n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1870317"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupWriteHandle::GroupWriteHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 108 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::GroupWriteHandle::GroupWriteHandle(GroupAttributeArray & array,const GroupType & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870318"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupWriteHandle::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 111 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::GroupWriteHandle::set(Index n,bool on)
```

Комментарий исходника

```
Set @a on at the given index @a n
```

<a id="sym-1870319"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupWriteHandle::setUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 113 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::GroupWriteHandle::setUnsafe(Index n,bool on)
```

Комментарий исходника

```
Set @a on at the given index @a n (assumes in-core and non-uniform)
```

<a id="sym-1870320"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupWriteHandle::collapse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 123 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::GroupWriteHandle::collapse(bool on)
```

Комментарий исходника

```
@brief Set membership for the whole array and attempt to collapse

@param on True or false for inclusion in group

@note This method guarantees that all attributes will have group membership
changed according to the input bool, however compaction will not be performed
if other groups that share the same underlying array are non-uniform.
The return value indicates if the group array ends up being uniform.
```

<a id="sym-1870321"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupWriteHandle::compact

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 126 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::GroupWriteHandle::compact()
```

Комментарий исходника

```
Compact the existing array to become uniform if all values are identical
```

<a id="sym-1870322"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::GroupFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 138 · function

```
openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::GroupFilter(const Name & name,const AttributeSet & attributeSet)
```

AST · строки 138–139

```
139 Инициализирует — : mIndex(attributeSet.groupIndex(name))
139 Пустое тело функции.
```

<a id="sym-1870323"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::GroupFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 141 · function

```
openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::GroupFilter(const AttributeSet::Descriptor::GroupIndex & index)
```

AST · строки 141–142

```
142 Инициализирует — : mIndex(index)
142 Пустое тело функции.
```

<a id="sym-1870324"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::initialized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 144 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::initialized() const
```

Возвращает результат bool с аргументами mHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает bool(mHandle)
```

<a id="sym-1870325"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 146 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::state()
```

AST · строки 146–146

```
146 Возвращает index::PARTIAL
```

<a id="sym-1870326"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 148 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::state(const LeafT &)
```

AST · строки 148–148

```
148 Возвращает index::PARTIAL
```

<a id="sym-1870327"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 151 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::reset(const LeafT & leaf)
```

AST · строки 151–153

```
152 Вызывает mHandle.reset(new GroupHandle(leaf.groupHandle(mIndex)))
```

<a id="sym-1870328"></a>

## openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeGroup.h, строка 156 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::GroupFilter::valid(const IterT & iter) const
```

AST · строки 156–159

```
157 Вызывает OPENVDB_ASSERT(mHandle)
158 Возвращает mHandle->getUnsafe(*iter)
```

<a id="sym-1870329"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Util::NameAndType::NameAndType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 59 · function

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Util::NameAndType::NameAndType(const std::string & n,const NamePair & t,const Index s=1)
```

AST · строки 59–60

```
60 Инициализирует — : name(n), type(t), stride(s)
60 Пустое тело функции.
```

<a id="sym-1870330"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::AttributeSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 73 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::AttributeSet()
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается AttributeSet(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1870331"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::AttributeSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 81 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::AttributeSet(const AttributeSet & attributeSet,Index arrayLength,const AttributeArray::ScopedRegistryLock * lock=nullptr)
```

Комментарий исходника

```
Construct a new AttributeSet from the given AttributeSet.
@param attributeSet the old attribute set
@param arrayLength the desired length of the arrays in the new AttributeSet
@param lock an optional scoped registry lock to avoid contention
@note This constructor is typically used to resize an existing AttributeSet as
it transfers attribute metadata such as hidden and transient flags
```

<a id="sym-1870332"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::AttributeSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 91 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::AttributeSet(const DescriptorPtr & descriptor,Index arrayLength=1,const AttributeArray::ScopedRegistryLock * lock=nullptr)
```

Комментарий исходника

```
Construct a new AttributeSet from the given Descriptor.
@param descriptor stored in the new AttributeSet and used in construction
@param arrayLength the desired length of the arrays in the new AttributeSet
@param lock an optional scoped registry lock to avoid contention
@note Descriptors do not store attribute metadata such as hidden and transient flags
which live on the AttributeArrays, so for constructing from an existing AttributeSet
use the AttributeSet(const AttributeSet&, Index) constructor instead
```

<a id="sym-1870333"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::AttributeSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 95 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::AttributeSet(const AttributeSet &)
```

Комментарий исходника

```
Shallow copy constructor, the descriptor and attribute arrays will be shared.
```

<a id="sym-1870334"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 98 · prototype

```
AttributeSet & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::operator =(const AttributeSet &)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1870335"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::descriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 103 · function

```
Descriptor & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::descriptor()
```

Границы Ctags · строки 103–103

```
103 Возвращает *mDescr
```

<a id="sym-1870336"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::descriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 104 · function

```
const Descriptor & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::descriptor() const
```

Границы Ctags · строки 104–104

```
104 Возвращает *mDescr
```

<a id="sym-1870337"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::descriptorPtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 109 · function

```
DescriptorPtr openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::descriptorPtr() const
```

AST · строки 109–109

```
109 Возвращает mDescr
```

<a id="sym-1870338"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 112 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::size() const
```

Возвращает результат mAttrs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает mAttrs.size()
```

<a id="sym-1870339"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 115 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::memUsage() const
```

Комментарий исходника

```
Return the number of bytes of memory used by this attribute set.
```

<a id="sym-1870340"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 120 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::memUsageIfLoaded() const
```

Комментарий исходника

```
Return the number of bytes of memory used by this attribute set once it
has been deserialized (this may be different to memUsage() if delay-loading
is in use).
```

<a id="sym-1870341"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::find

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 124 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::find(const std::string & name) const
```

Комментарий исходника

```
@brief  Return the position of the attribute array whose name is @a name,
or @c INVALID_POS if no match is found.
```

<a id="sym-1870342"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::replace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 130 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::replace(const std::string & name,const AttributeArray::Ptr &)
```

Комментарий исходника

```
@brief  Replace the attribute array whose name is @a name.
@return The position of the updated attribute array or @c INVALID_POS
if the given name does not exist or if the replacement failed because
the new array type does not comply with the descriptor.
```

<a id="sym-1870343"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::replace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 136 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::replace(size_t pos,const AttributeArray::Ptr &)
```

Комментарий исходника

```
@brief  Replace the attribute array stored at position @a pos in this container.
@return The position of the updated attribute array or @c INVALID_POS
if replacement failed because the new array type does not comply with
the descriptor.
```

<a id="sym-1870344"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::getConst

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 141 · prototype

```
const AttributeArray * openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::getConst(const std::string & name) const
```

Комментарий исходника

```
@{
@brief  Return a pointer to the attribute array whose name is @a name or
a null pointer if no match is found.
```

<a id="sym-1870345"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 142 · prototype

```
const AttributeArray * openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::get(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1870346"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 143 · prototype

```
AttributeArray * openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::get(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870347"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::getConst

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 149 · prototype

```
const AttributeArray * openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::getConst(size_t pos) const
```

Комментарий исходника

```
@{
@brief  Return a pointer to the attribute array stored at position @a pos
in this set.
```

<a id="sym-1870348"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 150 · prototype

```
const AttributeArray * openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::get(size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1870349"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 151 · prototype

```
AttributeArray * openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::get(size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870350"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::groupOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 161 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::groupOffset(const Name & groupName) const
```

Комментарий исходника

```
@{
@brief Return the group offset from the name or index of the group
A group attribute array is a single byte (8-bit), each bit of which
can denote a group. The group offset is the position of the bit that
denotes the requested group if all group attribute arrays in the set
(and only attribute arrays marked as group) were to be laid out linearly
according to their order in the set.
```

<a id="sym-1870351"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::groupOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 162 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::groupOffset(const Util::GroupIndex & index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1870352"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::groupIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 166 · prototype

```
Util::GroupIndex openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::groupIndex(const Name & groupName) const
```

Комментарий исходника

```
Return the group index from the name of the group
```

<a id="sym-1870353"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::groupIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 169 · prototype

```
Util::GroupIndex openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::groupIndex(const size_t offset) const
```

Комментарий исходника

```
Return the group index from the offset of the group
@note see offset description for groupOffset()
```

<a id="sym-1870354"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::groupAttributeIndices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 172 · prototype

```
std::vector<size_t> openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::groupAttributeIndices() const
```

Комментарий исходника

```
Return the indices of the attribute arrays which are group attribute arrays
```

<a id="sym-1870355"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::isShared

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 175 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::isShared(size_t pos) const
```

Комментарий исходника

```
Return true if the attribute array stored at position @a pos is shared.
```

<a id="sym-1870356"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::makeUnique

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 179 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::makeUnique(size_t pos)
```

Комментарий исходника

```
@brief  If the attribute array stored at position @a pos is shared,
replace the array with a deep copy of itself that is not
shared with anyone else.
```

<a id="sym-1870357"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::appendAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 182 · prototype

```
AttributeArray::Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::appendAttribute(const Name & name,const NamePair & type,const Index strideOrTotalSize=1,const bool constantStride=true,const Metadata * defaultValue=nullptr)
```

Комментарий исходника

```
Append attribute @a attribute (simple method)
```

<a id="sym-1870358"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::appendAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 192 · prototype

```
AttributeArray::Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::appendAttribute(const Descriptor & expected,DescriptorPtr & replacement,const size_t pos,const Index strideOrTotalSize=1,const bool constantStride=true,const Metadata * defaultValue=nullptr,const AttributeArray::ScopedRegistryLock * lock=nullptr)
```

Комментарий исходника

```
Append attribute @a attribute (descriptor-sharing)
Requires current descriptor to match @a expected
On append, current descriptor is replaced with @a replacement
Provide a @a lock object to avoid contention from appending in parallel
```

<a id="sym-1870359"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::removeAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 205 · prototype

```
AttributeArray::Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::removeAttribute(const Name & name)
```

Комментарий исходника

```
@brief Remove and return an attribute array by name
@param name the name of the attribute array to release
@details Detaches the attribute array from this attribute set and returns it, if
@a name is invalid, returns an empty shared pointer. This also updates the descriptor
to remove the reference to the attribute array.
@note AttributeArrays are stored as shared pointers, so they are not guaranteed
to be unique. Check the reference count before blindly re-using in a new AttributeSet.
```

<a id="sym-1870360"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::removeAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 214 · prototype

```
AttributeArray::Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::removeAttribute(const size_t pos)
```

Комментарий исходника

```
@brief Remove and return an attribute array by index
@param pos the position index of the attribute to release
@details Detaches the attribute array from this attribute set and returns it, if
@a pos is invalid, returns an empty shared pointer. This also updates the descriptor
to remove the reference to the attribute array.
@note AttributeArrays are stored as shared pointers, so they are not guaranteed
to be unique. Check the reference count before blindly re-using in a new AttributeSet.
```

<a id="sym-1870361"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::removeAttributeUnsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 228 · prototype

```
AttributeArray::Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::removeAttributeUnsafe(const size_t pos)
```

Комментарий исходника

```
@brief Remove and return an attribute array by index (unsafe method)
@param pos the position index of the attribute to release
@details Detaches the attribute array from this attribute set and returns it, if
@a pos is invalid, returns an empty shared pointer.
In cases where the AttributeSet is due to be destroyed, a small performance
advantage can be gained by leaving the attribute array as a nullptr and not
updating the descriptor. However, this leaves the AttributeSet in an invalid
state making it unsafe to call any methods that implicitly derefence the attribute array.
@note AttributeArrays are stored as shared pointers, so they are not guaranteed
to be unique. Check the reference count before blindly re-using in a new AttributeSet.
@warning Only use this method if you're an expert and know the risks of not
updating the array of attributes or the descriptor.
```

<a id="sym-1870362"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::dropAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 232 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::dropAttributes(const std::vector<size_t> & pos)
```

Комментарий исходника

```
Drop attributes with @a pos indices (simple method)
Creates a new descriptor for this attribute set
```

<a id="sym-1870363"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::dropAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 237 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::dropAttributes(const std::vector<size_t> & pos,const Descriptor & expected,DescriptorPtr & replacement)
```

Комментарий исходника

```
Drop attributes with @a pos indices (descriptor-sharing method)
Requires current descriptor to match @a expected
On drop, current descriptor is replaced with @a replacement
```

<a id="sym-1870364"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::renameAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 242 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::renameAttributes(const Descriptor & expected,const DescriptorPtr & replacement)
```

Комментарий исходника

```
Re-name attributes in set to match a provided descriptor
Replaces own descriptor with @a replacement
```

<a id="sym-1870365"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::reorderAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 246 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::reorderAttributes(const DescriptorPtr & replacement)
```

Комментарий исходника

```
Re order attribute set to match a provided descriptor
Replaces own descriptor with @a replacement
```

<a id="sym-1870366"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::resetDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 251 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::resetDescriptor(const DescriptorPtr & replacement,const bool allowMismatchingDescriptors=false)
```

Комментарий исходника

```
Replace the current descriptor with a @a replacement
Note the provided Descriptor must be identical to the replacement
unless @a allowMismatchingDescriptors is true (default is false)
```

<a id="sym-1870367"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 254 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::read(std::istream &)
```

Комментарий исходника

```
Read the entire set from a stream.
```

<a id="sym-1870368"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 257 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::write(std::ostream &,bool outputTransient=false) const
```

Комментарий исходника

```
Write the entire set to a stream.
@param outputTransient if true, write out transient attributes
```

<a id="sym-1870369"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::readDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 260 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::readDescriptor(std::istream &)
```

Комментарий исходника

```
This will read the attribute descriptor from a stream.
```

<a id="sym-1870370"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::writeDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 263 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::writeDescriptor(std::ostream &,bool outputTransient=false) const
```

Комментарий исходника

```
This will write the attribute descriptor to a stream.
@param outputTransient if true, write out transient attributes
```

<a id="sym-1870371"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::readMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 266 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::readMetadata(std::istream &)
```

Комментарий исходника

```
This will read the attribute metadata from a stream.
```

<a id="sym-1870372"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::writeMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 270 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::writeMetadata(std::ostream &,bool outputTransient=false,bool paged=false) const
```

Комментарий исходника

```
This will write the attribute metadata to a stream.
@param outputTransient if true, write out transient attributes
@param paged           if true, data is written out in pages
```

<a id="sym-1870373"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::readAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 273 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::readAttributes(std::istream &)
```

Комментарий исходника

```
This will read the attribute data from a stream.
```

<a id="sym-1870374"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::writeAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 276 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::writeAttributes(std::ostream &,bool outputTransient=false) const
```

Комментарий исходника

```
This will write the attribute data to a stream.
@param outputTransient if true, write out transient attributes
```

<a id="sym-1870375"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 280 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::operator ==(const AttributeSet & other) const
```

Комментарий исходника

```
Compare the descriptors and attribute arrays on the attribute sets
Exit early if the descriptors do not match
```

<a id="sym-1870376"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 281 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::operator !=(const AttributeSet & other) const
```

AST с фрагментами · строки 281–281

```
281 Возвращает !this->operator==(other)
```

<a id="sym-1870377"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::Inserter::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 324 · function

```
Inserter & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::Inserter::add(const NameAndType & nameAndType)
```

Границы Ctags · строки 324–326

```
325 Вызывает vec.push_back(nameAndType)
325 Возвращает *this
```

<a id="sym-1870378"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::Inserter::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 327 · function

```
Inserter & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::Inserter::add(const Name & name,const NamePair & type)
```

Границы Ctags · строки 327–329

```
328 Вызывает vec.emplace_back(name, type)
328 Возвращает *this
```

<a id="sym-1870379"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::Inserter::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 330 · function

```
Inserter & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::Inserter::add(const NameAndTypeVec & other)
```

Границы Ctags · строки 330–335

```
331 Цикл — for (NameAndTypeVec::const_iterator it = other.begin(), itEnd = other.end(); it != itEnd; ++it)
332   Вызывает vec.emplace_back(it->name, it->type)
334 Возвращает *this
```

<a id="sym-1870380"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::Descriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 340 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::Descriptor()
```

Вхождение вызова · строки 340–340

```
340 В теле другой функции вызывается Descriptor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1870381"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::Descriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 343 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::Descriptor(const Descriptor &)
```

Комментарий исходника

```
Copy constructor
```

<a id="sym-1870382"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 346 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::create(const NamePair &)
```

Комментарий исходника

```
Create a new descriptor from a position attribute type and assumes "P" (for convenience).
```

<a id="sym-1870383"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::duplicateAppend

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 349 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::duplicateAppend(const Name & name,const NamePair & type) const
```

Комментарий исходника

```
Create a new descriptor as a duplicate with a new attribute appended
```

<a id="sym-1870384"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::duplicateDrop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 352 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::duplicateDrop(const std::vector<size_t> & pos) const
```

Комментарий исходника

```
Create a new descriptor as a duplicate with existing attributes dropped
```

<a id="sym-1870385"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 355 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::size() const
```

Возвращает результат mTypes.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–355

```
355 Возвращает mTypes.size()
```

<a id="sym-1870386"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::count

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 358 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::count(const NamePair & type) const
```

Комментарий исходника

```
Return the number of attributes with this attribute type
```

<a id="sym-1870387"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 361 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::memUsage() const
```

Комментарий исходника

```
Return the number of bytes of memory used by this attribute set.
```

<a id="sym-1870388"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::find

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 365 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::find(const std::string & name) const
```

Комментарий исходника

```
@brief  Return the position of the attribute array whose name is @a name,
or @c INVALID_POS if no match is found.
```

<a id="sym-1870389"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::rename

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 368 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::rename(const std::string & fromName,const std::string & toName)
```

Комментарий исходника

```
Rename an attribute array
```

<a id="sym-1870390"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::valueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 371 · prototype

```
const Name & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::valueType(size_t pos) const
```

Комментарий исходника

```
Return the name of the attribute array's type.
```

<a id="sym-1870391"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 373 · prototype

```
const NamePair & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::type(size_t pos) const
```

Комментарий исходника

```
Return the name of the attribute array's type.
```

<a id="sym-1870392"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::getMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 376 · prototype

```
MetaMap & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::getMetadata()
```

Комментарий исходника

```
Retrieve metadata map
```

<a id="sym-1870393"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::getMetadata

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 377 · prototype

```
const MetaMap & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::getMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1870394"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::hasDefaultValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 380 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::hasDefaultValue(const Name & name) const
```

Комментарий исходника

```
Return true if the attribute has a default value
```

<a id="sym-1870395"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::getDefaultValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 383 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::getDefaultValue(const Name & name) const
```

AST с фрагментами · строки 383–398

```
385 Объявляет — const size_t pos = find(name);
386 Если (pos == INVALID_POS)
387   Вызывает OPENVDB_THROW(LookupError, "Cannot find attribute name to set default value.")
390 Объявляет — std::stringstream ss;
391 Операция — ss << "default:" << name
393 Объявляет — auto metadata = mMetadata.getMetadata<TypedMetadata<ValueType>>(ss.str());
395 Если (metadata)
395   Возвращает metadata->value()
397 Возвращает zeroVal<ValueType>()
```

<a id="sym-1870396"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::setDefaultValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 400 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::setDefaultValue(const Name & name,const Metadata & defaultValue)
```

Комментарий исходника

```
Set a default value for an existing attribute
```

<a id="sym-1870397"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::removeDefaultValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 402 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::removeDefaultValue(const Name & name)
```

Комментарий исходника

```
Remove the default value if it exists
```

<a id="sym-1870398"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::pruneUnusedDefaultValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 404 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::pruneUnusedDefaultValues()
```

Комментарий исходника

```
Prune any default values for which the key is no longer present
```

<a id="sym-1870399"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 407 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::operator ==(const Descriptor &) const
```

Комментарий исходника

```
Return true if this descriptor is equal to the given one.
```

<a id="sym-1870400"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 409 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::operator !=(const Descriptor & rhs) const
```

AST с фрагментами · строки 409–409

```
409 Возвращает !this->operator==(rhs)
```

<a id="sym-1870401"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::hasSameAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 412 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::hasSameAttributes(const Descriptor & rhs) const
```

Комментарий исходника

```
Return true if this descriptor contains the same attributes
as the given descriptor, ignoring attribute order
```

<a id="sym-1870402"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::map

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 415 · function

```
const NameToPosMap & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::map() const
```

Границы Ctags · строки 415–415

```
415 Возвращает mNameMap
```

<a id="sym-1870403"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 417 · function

```
const NameToPosMap & openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupMap() const
```

Границы Ctags · строки 417–417

```
417 Возвращает mGroupMap
```

<a id="sym-1870404"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::hasGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 420 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::hasGroup(const Name & group) const
```

Комментарий исходника

```
Return @c true if group exists
```

<a id="sym-1870405"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::setGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 425 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::setGroup(const Name & group,const size_t offset,const bool checkValidOffset=false)
```

Комментарий исходника

```
@brief Define a group name to offset mapping
@param group group name
@param offset group offset
@param checkValidOffset throws if offset out-of-range or in-use
```

<a id="sym-1870406"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::dropGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 428 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::dropGroup(const Name & group)
```

Комментарий исходника

```
Drop any mapping keyed by group name
```

<a id="sym-1870407"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::clearGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 430 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::clearGroups()
```

Комментарий исходника

```
Clear all groups
```

<a id="sym-1870408"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::renameGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 432 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::renameGroup(const std::string & fromName,const std::string & toName)
```

Комментарий исходника

```
Rename a group
```

<a id="sym-1870409"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::uniqueGroupName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 434 · prototype

```
const Name openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::uniqueGroupName(const Name & name) const
```

Комментарий исходника

```
Return a unique name for a group based on given name
```

<a id="sym-1870410"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 443 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupOffset(const Name & groupName) const
```

Комментарий исходника

```
@{
@brief Return the group offset from the name or index of the group
A group attribute array is a single byte (8-bit), each bit of which
can denote a group. The group offset is the position of the bit that
denotes the requested group if all group attribute arrays in the set
(and only attribute arrays marked as group) were to be laid out linearly
according to their order in the set.
```

<a id="sym-1870411"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 444 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupOffset(const GroupIndex & index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1870412"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 448 · prototype

```
GroupIndex openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupIndex(const Name & groupName) const
```

Комментарий исходника

```
Return the group index from the name of the group
```

<a id="sym-1870413"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 451 · prototype

```
GroupIndex openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupIndex(const size_t offset) const
```

Комментарий исходника

```
Return the group index from the offset of the group
@note see offset description for groupOffset()
```

<a id="sym-1870414"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 454 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupBits()
```

AST · строки 454–454

```
454 Возвращает sizeof(GroupType) * CHAR_BIT
```

<a id="sym-1870415"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::availableGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 458 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::availableGroups() const
```

Комментарий исходника

```
Return the total number of available groups
(group bits * number of group attributes)
```

<a id="sym-1870416"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::unusedGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 462 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::unusedGroups() const
```

Комментарий исходника

```
Return the number of empty group slots which correlates to the number of groups
that can be stored without increasing the number of group attribute arrays
```

<a id="sym-1870417"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::canCompactGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 465 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::canCompactGroups() const
```

Комментарий исходника

```
Return @c true if there are sufficient empty slots to allow compacting
```

<a id="sym-1870418"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::unusedGroupOffset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 470 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::unusedGroupOffset(size_t hint=std::numeric_limits<size_t>::max ()) const
```

Комментарий исходника

```
@brief Return a group offset that is not in use
@param hint if provided, request a specific offset as a hint
@return index of an offset or size_t max if no available group offsets
```

<a id="sym-1870419"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::requiresGroupMove

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 478 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::requiresGroupMove(Name & sourceName,size_t & sourceOffset,size_t & targetOffset) const
```

Комментарий исходника

```
@brief Determine if a move is required to efficiently compact the data and store the
source name, offset and the target offset in the input parameters
@param sourceName source name
@param sourceOffset source offset
@param targetOffset target offset
@return @c true if move is required to compact the data
```

<a id="sym-1870420"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupIndexCollision

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 484 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::groupIndexCollision(const Descriptor & rhs) const
```

Комментарий исходника

```
@brief Test if there are any group names shared by both descriptors which
have a different index
@param rhs the descriptor to compare with
@return @c true if an index collision exists
```

<a id="sym-1870421"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::uniqueName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 487 · prototype

```
const Name openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::uniqueName(const Name & name) const
```

Комментарий исходника

```
Return a unique name for an attribute array based on given name
```

<a id="sym-1870422"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::validName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 490 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::validName(const Name & name)
```

Комментарий исходника

```
Return true if the name is valid
```

<a id="sym-1870423"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::parseNames

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 498 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::parseNames(std::vector<std::string> & includeNames,std::vector<std::string> & excludeNames,bool & includeAll,const std::string & nameStr)
```

Комментарий исходника

```
@brief Extract each name from @a nameStr into @a includeNames, or into @a excludeNames
if the name is prefixed with a caret.
@param nameStr       the input string of names
@param includeNames  on exit, the list of names that are not prefixed with a caret
@param excludeNames  on exit, the list of names that are prefixed with a caret
@param includeAll    on exit, @c true if a "*" wildcard is present in the @a includeNames
```

<a id="sym-1870424"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::parseNames

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 505 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::parseNames(std::vector<std::string> & includeNames,std::vector<std::string> & excludeNames,const std::string & nameStr)
```

Комментарий исходника

```
@brief Extract each name from @a nameStr into @a includeNames, or into @a excludeNames
if the name is prefixed with a caret.
```

<a id="sym-1870425"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 510 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::write(std::ostream &) const
```

Комментарий исходника

```
Serialize this descriptor to the given stream.
```

<a id="sym-1870426"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 512 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::read(std::istream &)
```

Комментарий исходника

```
Unserialize this transform from the given stream.
```

<a id="sym-1870427"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::appendTo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 516 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::appendTo(NameAndTypeVec & attrs) const
```

Комментарий исходника

```
Append to a vector of names and types from this Descriptor in position order
```

<a id="sym-1870428"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 520 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::create(const NameAndTypeVec &,const NameToPosMap &,const MetaMap &)
```

Комментарий исходника

```
Create a new descriptor from the given attribute and type name pairs
and copy the group maps and metamap.
```

<a id="sym-1870429"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::insert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeSet.h, строка 522 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeSet::Descriptor::insert(const std::string & name,const NamePair & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870430"></a>

## openvdb::OPENVDB_VERSION_NAME::points::index_filter_internal::generateRandomSubset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 75 · function

```
std::vector<IntType> openvdb::OPENVDB_VERSION_NAME::points::index_filter_internal::generateRandomSubset(const unsigned int seed,const IntType n,const IntType m)
```

AST · строки 75–96

```
77 Если (n <= 0)
77   Возвращает std::vector<IntType>()
80 Объявляет — std::vector<IntType> values(m);
81 Вызывает std::iota(values.begin(), values.end(), 0)
82 Если (n >= m)
82   Возвращает values
86 Объявляет — RandGenT randGen(seed);
87 Вызывает std::shuffle(values.begin(), values.end(), randGen)
90 Вызывает values.resize(n)
93 Вызывает std::sort(values.begin(), values.end())
95 Возвращает values
```

<a id="sym-1870431"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueMaskFilter::initialized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 109 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::ValueMaskFilter::initialized()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-1870432"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueMaskFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 110 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::ValueMaskFilter::state()
```

AST · строки 110–110

```
110 Возвращает index::PARTIAL
```

<a id="sym-1870433"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueMaskFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 112 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::ValueMaskFilter::state(const LeafT & leaf)
```

AST · строки 112–117

```
114 Если (leaf.isDense())
114   Возвращает On ? index::ALL : index::NONE
115 Иначе
115   Если (leaf.isEmpty())
115     Возвращает On ? index::NONE : index::ALL
116 Возвращает index::PARTIAL
```

<a id="sym-1870434"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueMaskFilter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 120 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::ValueMaskFilter::reset(const LeafT &)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1870435"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueMaskFilter::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 123 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::ValueMaskFilter::valid(const IterT & iter) const
```

AST · строки 123–127

```
125 Объявляет — const bool valueOn = iter.isValueOn();
126 Возвращает On ? valueOn : !valueOn
```

<a id="sym-1870436"></a>

## openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::namesToIndices

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 146 · function

```
IndexVector openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::namesToIndices(const AttributeSet & attributeSet,const NameVector & names)
```

AST · строки 146–156

```
147 Объявляет — IndexVector indices;
148 Перебор — for (const auto& name : names)
149   Защищённый блок — try
150     Вызывает indices.emplace_back(attributeSet.groupIndex(name))
151     Обработчик исключения — catch (LookupError&)
155 Возвращает indices
```

<a id="sym-1870437"></a>

## openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::MultiGroupFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 159 · function

```
openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::MultiGroupFilter(const NameVector & include,const NameVector & exclude,const AttributeSet & attributeSet)
```

AST · строки 159–163

```
162 Инициализирует — : mInclude(MultiGroupFilter::namesToIndices(attributeSet, include)) , mExclude(MultiGroupFilter::namesToIndices(attributeSet, exclude))
163 Пустое тело функции.
```

<a id="sym-1870438"></a>

## openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::MultiGroupFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 165 · function

```
openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::MultiGroupFilter(const IndexVector & include,const IndexVector & exclude)
```

AST · строки 165–168

```
167 Инициализирует — : mInclude(include) , mExclude(exclude)
168 Пустое тело функции.
```

<a id="sym-1870439"></a>

## openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::MultiGroupFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 170 · function

```
openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::MultiGroupFilter(const MultiGroupFilter & filter)
```

AST · строки 170–175

```
171 Инициализирует — : mInclude(filter.mInclude) , mExclude(filter.mExclude) , mIncludeHandles(filter.mIncludeHandles) , mExcludeHandles(filter.mExcludeHandles) , mInitialized(filter.mInitialized)
175 Пустое тело функции.
```

<a id="sym-1870440"></a>

## openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::initialized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 177 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::initialized() const
```

AST · строки 177–177

```
177 Возвращает mInitialized
```

<a id="sym-1870441"></a>

## openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 179 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::state() const
```

AST · строки 179–182

```
181 Возвращает (mInclude.empty() && mExclude.empty()) ? index::ALL : index::PARTIAL
```

<a id="sym-1870442"></a>

## openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 185 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::state(const LeafT &)
```

AST · строки 185–185

```
185 Возвращает index::PARTIAL
```

<a id="sym-1870443"></a>

## openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 188 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::reset(const LeafT & leaf)
```

AST · строки 188–198

```
189 Вызывает mIncludeHandles.clear()
190 Вызывает mExcludeHandles.clear()
191 Перебор — for (const auto& i : mInclude)
192   Вызывает mIncludeHandles.emplace_back(leaf.groupHandle(i))
194 Перебор — for (const auto& i : mExclude)
195   Вызывает mExcludeHandles.emplace_back(leaf.groupHandle(i))
197 Записывает в mInitialized значение true
```

<a id="sym-1870444"></a>

## openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 201 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::MultiGroupFilter::valid(const IterT & iter) const
```

AST · строки 201–216

```
202 Вызывает OPENVDB_ASSERT(mInitialized)
204 Объявляет — bool includeValid = mIncludeHandles.empty();
205 Перебор — for (const GroupHandle& handle : mIncludeHandles)
206   Если (handle.getUnsafe(*iter))
207     Записывает в includeValid значение true
208     Выходит из ближайшего цикла или switch — break;
211 Если (!includeValid)
211   Возвращает false
212 Перебор — for (const GroupHandle& handle : mExcludeHandles)
213   Если (handle.getUnsafe(*iter))
213     Возвращает false
215 Возвращает true
```

<a id="sym-1870445"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::RandomLeafFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 235 · function

```
openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::RandomLeafFilter(const PointDataTreeT & tree,const Index64 targetPoints,const unsigned int seed=0)
```

AST · строки 235–267

```
238 Объявляет — Index64 currentPoints = 0;
239 Цикл — for (auto iter = tree.cbeginLeaf(); iter; ++iter)
240   Обновляет currentPoints операцией += с iter->pointCount()
243 Объявляет — const float factor = targetPoints > currentPoints ? 1.0f : float(targetPoints) / float(currentPoints);
245 Объявляет — std::mt19937 generator(seed);
246 Объявляет — std::uniform_int_distribution<unsigned int> dist(0, std::numeric_limits<unsigned int>::max() - 1);
248 Объявляет — Index64 leafCounter = 0;
249 Объявляет — float totalPointsFloat = 0.0f;
250 Объявляет — int totalPoints = 0;
251 Цикл — for (auto iter = tree.cbeginLeaf(); iter; ++iter)
253   Если (leafCounter + 1 == tree.leafCount())
254     Объявляет — const int leafPoints = static_cast<int>(targetPoints) - totalPoints;
255     Записывает в mLeafMap[iter->origin()] значение SeedCountPair(dist(generator), leafPoints)
256     Выходит из ближайшего цикла или switch — break;
258   Обновляет totalPointsFloat операцией += с factor * static_cast<float>(iter->pointCount())
259   Объявляет — const auto leafPoints = static_cast<int>(math::Floor(totalPointsFloat));
260   Обновляет totalPointsFloat операцией -= с static_cast<float>(leafPoints)
261   Обновляет totalPoints операцией += с leafPoints
263   Записывает в mLeafMap[iter->origin()] значение SeedCountPair(dist(generator), leafPoints)
265   Операция — leafCounter++
```

<a id="sym-1870446"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::initialized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 269 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::initialized() const
```

Результат определяет оператор == для левого операнда mNextIndex и правого операнда -1.

AST · строки 269–269

```
269 Возвращает mNextIndex == -1
```

<a id="sym-1870447"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 271 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::state()
```

AST · строки 271–271

```
271 Возвращает index::PARTIAL
```

<a id="sym-1870448"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 273 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::state(const LeafT &)
```

AST · строки 273–273

```
273 Возвращает index::PARTIAL
```

<a id="sym-1870449"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 276 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::reset(const LeafT & leaf)
```

AST · строки 276–294

```
277 Объявляет — using index_filter_internal::generateRandomSubset;
279 Объявляет — auto it = mLeafMap.find(leaf.origin());
280 Если (it == mLeafMap.end())
281   Вызывает OPENVDB_THROW(openvdb::KeyError, "Cannot find leaf origin in map for random filter - " << leaf.origin())
285 Объявляет — const SeedCountPair& value = it->second;
286 Объявляет — const unsigned int seed = static_cast<unsigned int>(value.first);
287 Объявляет — const auto total = static_cast<Index>(leaf.pointCount());
288 Записывает в mCount значение std::min(value.second, total)
290 Записывает в mIndices значение generateRandomSubset<RandGenT, int>(seed, mCount, total)
292 Записывает в mSubsetOffset значение -1
293 Записывает в mNextIndex значение -1
```

<a id="sym-1870450"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 296 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::next() const
```

AST · строки 296–301

```
297 Операция — mSubsetOffset++
298 Записывает в mNextIndex значение mSubsetOffset >= mCount ? std::numeric_limits<int>::max() : mIndices[mSubsetOffset]
```

<a id="sym-1870451"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 304 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::RandomLeafFilter::valid(const IterT & iter) const
```

AST · строки 304–308

```
305 Объявляет — const int index = *iter;
306 Цикл с условием — while (mNextIndex < index)
306   Вызывает this->next()
307 Возвращает mNextIndex == index
```

<a id="sym-1870452"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::AttributeHashFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 329 · function

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::AttributeHashFilter(const size_t index,const double percentage,const unsigned int seed=0)
```

AST · строки 329–334

```
332 Инициализирует — : mIndex(index) , mFactor(percentage / 100.0) , mSeed(seed)
334 Пустое тело функции.
```

<a id="sym-1870453"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::AttributeHashFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 336 · function

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::AttributeHashFilter(const AttributeHashFilter & filter)
```

AST · строки 336–342

```
337 Инициализирует — : mIndex(filter.mIndex) , mFactor(filter.mFactor) , mSeed(filter.mSeed)
341 Если (filter.mIdHandle)
341   Вызывает mIdHandle.reset(new Handle(*filter.mIdHandle))
```

<a id="sym-1870454"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::initialized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 344 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::initialized() const
```

Возвращает результат bool с аргументами mIdHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает bool(mIdHandle)
```

<a id="sym-1870455"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 346 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::state()
```

AST · строки 346–346

```
346 Возвращает index::PARTIAL
```

<a id="sym-1870456"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 348 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::state(const LeafT &)
```

AST · строки 348–348

```
348 Возвращает index::PARTIAL
```

<a id="sym-1870457"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 351 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::reset(const LeafT & leaf)
```

AST · строки 351–354

```
352 Вызывает OPENVDB_ASSERT(leaf.hasAttribute(mIndex))
353 Вызывает mIdHandle.reset(new Handle(leaf.constAttributeArray(mIndex)))
```

<a id="sym-1870458"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 357 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeHashFilter::valid(const IterT & iter) const
```

AST · строки 357–364

```
358 Вызывает OPENVDB_ASSERT(mIdHandle)
359 Объявляет — const IntType id = mIdHandle->get(*iter);
360 Объявляет — const unsigned int seed = mSeed + static_cast<unsigned int>(id);
361 Объявляет — RandGenT generator(seed);
362 Объявляет — std::uniform_real_distribution<double> dist(0.0, 1.0);
363 Возвращает dist(generator) < mFactor
```

<a id="sym-1870459"></a>

## openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::LevelSetFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 381 · function

```
openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::LevelSetFilter(const LevelSetGridT & grid,const math::Transform & transform,const ValueT min,const ValueT max)
```

AST · строки 381–389

```
385 Инициализирует — : mAccessor(grid.getConstAccessor()) , mLevelSetTransform(grid.transform()) , mTransform(transform) , mMin(min) , mMax(max)
389 Пустое тело функции.
```

<a id="sym-1870460"></a>

## openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::LevelSetFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 391 · function

```
openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::LevelSetFilter(const LevelSetFilter & filter)
```

AST · строки 391–399

```
392 Инициализирует — : mAccessor(filter.mAccessor) , mLevelSetTransform(filter.mLevelSetTransform) , mTransform(filter.mTransform) , mMin(filter.mMin) , mMax(filter.mMax)
398 Если (filter.mPositionHandle)
398   Вызывает mPositionHandle.reset(new Handle(*filter.mPositionHandle))
```

<a id="sym-1870461"></a>

## openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::initialized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 401 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::initialized() const
```

Возвращает результат bool с аргументами mPositionHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–401

```
401 Возвращает bool(mPositionHandle)
```

<a id="sym-1870462"></a>

## openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 403 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::state()
```

AST · строки 403–403

```
403 Возвращает index::PARTIAL
```

<a id="sym-1870463"></a>

## openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 405 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::state(const LeafT &)
```

AST · строки 405–405

```
405 Возвращает index::PARTIAL
```

<a id="sym-1870464"></a>

## openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 408 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::reset(const LeafT & leaf)
```

AST · строки 408–410

```
409 Вызывает mPositionHandle.reset(new Handle(leaf.constAttributeArray("P")))
```

<a id="sym-1870465"></a>

## openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 413 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::LevelSetFilter::valid(const IterT & iter) const
```

AST · строки 413–434

```
414 Вызывает OPENVDB_ASSERT(mPositionHandle)
415 Вызывает OPENVDB_ASSERT(iter)
417 Объявляет — const openvdb::Coord ijk = iter.getCoord();
418 Объявляет — const openvdb::Vec3f voxelIndexSpace = ijk.asVec3d();
421 Объявляет — const openvdb::Vec3f& pointVoxelSpace = mPositionHandle->get(*iter);
424 Объявляет — const openvdb::Vec3f pointWorldSpace = mTransform.indexToWorld(pointVoxelSpace + voxelIndexSpace);
425 Объявляет — const openvdb::Vec3f pointIndexSpace = mLevelSetTransform.worldToIndex(pointWorldSpace);
428 Объявляет — const typename LevelSetGridT::ValueType value = tools::BoxSampler::sample(mAccessor, pointIndexSpace);
431 Объявляет — const bool invert = mMin > mMax;
433 Возвращает invert ? (value < mMax || value > mMin) : (value < mMax && value > mMin)
```

<a id="sym-1870466"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::BBoxFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 453 · function

```
openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::BBoxFilter(const openvdb::math::Transform & transform,const openvdb::BBoxd & bboxWS)
```

AST · строки 453–456

```
455 Инициализирует — : mTransform(transform) , mBbox(transform.worldToIndex(bboxWS))
456 Пустое тело функции.
```

<a id="sym-1870467"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::BBoxFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 458 · function

```
openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::BBoxFilter(const BBoxFilter & filter)
```

AST · строки 458–463

```
459 Инициализирует — : mTransform(filter.mTransform) , mBbox(filter.mBbox)
462 Если (filter.mPositionHandle)
462   Вызывает mPositionHandle.reset(new Handle(*filter.mPositionHandle))
```

<a id="sym-1870468"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::initialized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 465 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::initialized() const
```

Возвращает результат bool с аргументами mPositionHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–465

```
465 Возвращает bool(mPositionHandle)
```

<a id="sym-1870469"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 467 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::state() const
```

AST · строки 467–470

```
469 Возвращает mBbox.empty() ? index::NONE : index::PARTIAL
```

<a id="sym-1870470"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 472 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::state(const LeafT &)
```

AST · строки 472–472

```
472 Возвращает index::PARTIAL
```

<a id="sym-1870471"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 475 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::reset(const LeafT & leaf)
```

AST · строки 475–477

```
476 Вызывает mPositionHandle.reset(new Handle(leaf.constAttributeArray("P")))
```

<a id="sym-1870472"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 480 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::BBoxFilter::valid(const IterT & iter) const
```

AST · строки 480–493

```
481 Вызывает OPENVDB_ASSERT(mPositionHandle)
483 Объявляет — const openvdb::Coord ijk = iter.getCoord();
484 Объявляет — const openvdb::Vec3f voxelIndexSpace = ijk.asVec3d();
487 Объявляет — const openvdb::Vec3f& pointVoxelSpace = mPositionHandle->get(*iter);
490 Объявляет — const openvdb::Vec3f pointIndexSpace = pointVoxelSpace + voxelIndexSpace;
492 Возвращает mBbox.isInside(pointIndexSpace)
```

<a id="sym-1870473"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::BinaryFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 507 · function

```
openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::BinaryFilter(const T1 & filter1,const T2 & filter2)
```

AST · строки 507–510

```
509 Инициализирует — : mFilter1(filter1) , mFilter2(filter2)
510 Пустое тело функции.
```

<a id="sym-1870474"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::initialized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 512 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::initialized() const
```

AST · строки 512–512

```
512 Возвращает mFilter1.initialized() && mFilter2.initialized()
```

<a id="sym-1870475"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 514 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::state() const
```

AST · строки 514–517

```
516 Возвращает this->computeState(mFilter1.state(), mFilter2.state())
```

<a id="sym-1870476"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 519 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::state(const LeafT & leaf) const
```

AST · строки 519–522

```
521 Возвращает this->computeState(mFilter1.state(leaf), mFilter2.state(leaf))
```

<a id="sym-1870477"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 525 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::reset(const LeafT & leaf)
```

AST · строки 525–528

```
526 Вызывает mFilter1.reset(leaf)
527 Вызывает mFilter2.reset(leaf)
```

<a id="sym-1870478"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 531 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::valid(const IterT & iter) const
```

AST · строки 531–534

```
532 Если (And)
532   Возвращает mFilter1.valid(iter) && mFilter2.valid(iter)
533 Возвращает mFilter1.valid(iter) || mFilter2.valid(iter)
```

<a id="sym-1870479"></a>

## openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::computeState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexFilter.h, строка 537 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::BinaryFilter::computeState(index::State state1,index::State state2) const
```

AST · строки 537–548

```
540 Если (And)
541   Если (state1 == index::NONE || state2 == index::NONE)
541     Возвращает index::NONE
542   Иначе
542     Если (state1 == index::ALL && state2 == index::ALL)
542       Возвращает index::ALL
543 Иначе
544   Если (state1 == index::NONE && state2 == index::NONE)
544     Возвращает index::NONE
545   Иначе
545     Если (state1 == index::ALL && state2 == index::ALL)
545       Возвращает index::ALL
547 Возвращает index::PARTIAL
```

<a id="sym-1870480"></a>

## openvdb::OPENVDB_VERSION_NAME::points::iterCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 29 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::iterCount(const IterT & iter)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870544)

Комментарий исходника

```
@brief Count up the number of times the iterator can iterate

@param iter the iterator.

@note counting by iteration only performed where a dynamic filter is in use,
```

<a id="sym-1870481"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullFilter::initialized

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 54 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::NullFilter::initialized()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1870482"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 55 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::NullFilter::state()
```

AST · строки 55–55

```
55 Возвращает index::ALL
```

<a id="sym-1870483"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullFilter::state

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 57 · function

```
index::State openvdb::OPENVDB_VERSION_NAME::points::NullFilter::state(const LeafT &)
```

AST · строки 57–57

```
57 Возвращает index::ALL
```

<a id="sym-1870484"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullFilter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 59 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::NullFilter::reset(const LeafT &)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1870485"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullFilter::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 60 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::NullFilter::valid(const IterT &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-1870486"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::Parent::Parent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 70 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::Parent::Parent()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1870487"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::Parent::Parent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 71 · function

```
openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::Parent::Parent(Index32 offset)
```

AST · строки 71–71

```
71 Инициализирует — : mOffset(offset)
71 Пустое тело функции.
```

<a id="sym-1870488"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::Parent::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 72 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::Parent::getValue(unsigned) const
```

AST · строки 72–72

```
72 Возвращает mOffset
```

<a id="sym-1870489"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::ValueVoxelCIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 79 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::ValueVoxelCIter()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1870490"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::ValueVoxelCIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 80 · function

```
openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::ValueVoxelCIter(Index32 prevOffset,Index32 offset)
```

AST · строки 80–81

```
81 Инициализирует — : mOffset(offset), mParent(prevOffset)
81 Пустое тело функции.
```

<a id="sym-1870491"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::ValueVoxelCIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 82 · function

```
openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::ValueVoxelCIter(const ValueVoxelCIter & other)
```

AST · строки 82–83

```
83 Инициализирует — : mOffset(other.mOffset), mParent(other.mParent), mValid(other.mValid)
83 Пустое тело функции.
```

<a id="sym-1870492"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 86 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator *()
```

AST · строки 86–86

```
86 Возвращает mOffset
```

<a id="sym-1870493"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 87 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator *() const
```

AST · строки 87–87

```
87 Возвращает mOffset
```

<a id="sym-1870494"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 90 · function

```
ValueVoxelCIter & openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator ++()
```

Границы Ctags · строки 90–90

```
90 Записывает в mValid значение false
90 Возвращает *this
```

<a id="sym-1870495"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 92 · function

```
openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator bool() const
```

Границы Ctags · строки 92–92

```
92 Возвращает mValid
```

<a id="sym-1870496"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 93 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::test() const
```

AST · строки 93–93

```
93 Возвращает mValid
```

<a id="sym-1870497"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 94 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::end() const
```

AST · строки 94–94

```
94 Возвращает mOffset+1
```

<a id="sym-1870498"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 96 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::reset(Index32,Index32)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1870499"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::parent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 98 · function

```
Parent & openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::parent()
```

Границы Ctags · строки 98–98

```
98 Возвращает mParent
```

<a id="sym-1870500"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::offset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 99 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::offset()
```

AST · строки 99–99

```
99 Возвращает mOffset
```

<a id="sym-1870501"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 100 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::next()
```

AST с фрагментами · строки 100–100

```
100 Вызывает this->operator++()
100 Возвращает this->test()
```

<a id="sym-1870502"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 104 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::getCoord() const
```

Передаёт управление OPENVDB_THROW с аргументами RuntimeError, "ValueVoxelCIter does not provide a valid Coord.". Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 104–106

```
105 Вызывает OPENVDB_THROW(RuntimeError, "ValueVoxelCIter does not provide a valid Coord.")
```

<a id="sym-1870503"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 107 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::getCoord(Coord &) const
```

Передаёт управление OPENVDB_THROW с аргументами RuntimeError, "ValueVoxelCIter does not provide a valid Coord.". Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 107–109

```
108 Вызывает OPENVDB_THROW(RuntimeError, "ValueVoxelCIter does not provide a valid Coord.")
```

<a id="sym-1870504"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 110 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::isValueOn() const
```

Передаёт управление OPENVDB_THROW с аргументами RuntimeError, "ValueVoxelCIter does not test if voxel is active.". Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 110–112

```
111 Вызывает OPENVDB_THROW(RuntimeError, "ValueVoxelCIter does not test if voxel is active.")
```

<a id="sym-1870505"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 116 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator ==(const ValueVoxelCIter & other) const
```

Результат определяет оператор == для левого операнда mOffset и правого операнда other.mOffset.

AST · строки 116–116

```
116 Возвращает mOffset == other.mOffset
```

<a id="sym-1870506"></a>

## openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 117 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::ValueVoxelCIter::operator !=(const ValueVoxelCIter & other) const
```

AST с фрагментами · строки 117–117

```
117 Возвращает !this->operator==(other)
```

<a id="sym-1870507"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::ValueIndexIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 147 · function

```
openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::ValueIndexIter(const IteratorT & iter)
```

AST с фрагментами · строки 147–157

```
148 Инициализирует — : mIter(iter), mParent(&mIter.parent())
150 Если (mIter)
151   Вызывает OPENVDB_ASSERT(mParent)
152   Объявляет — Index32 start = (mIter.offset() > 0 ? Index32(mParent->getValue(mIter.offset() - 1)) : Index32(0));
154   Вызывает this->reset(start, *mIter)
155   Если (mItem >= mEnd)
155     Вызывает this->operator++()
```

<a id="sym-1870508"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::ValueIndexIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 158 · function

```
openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::ValueIndexIter(const ValueIndexIter & other)
```

AST · строки 158–162

```
159 Инициализирует — : mEnd(other.mEnd), mItem(other.mItem), mIter(other.mIter), mParent(other.mParent)
161 Вызывает OPENVDB_ASSERT(mParent)
```

<a id="sym-1870509"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 163 · prototype

```
ValueIndexIter & openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator =(const ValueIndexIter &)
```

Явное объявление · строки 163–163

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1870510"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 165 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::end() const
```

AST · строки 165–165

```
165 Возвращает mEnd
```

<a id="sym-1870511"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 167 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::reset(Index32 item,Index32 end)
```

AST · строки 167–170

```
168 Записывает в mItem значение item
169 Записывает в mEnd значение end
```

<a id="sym-1870512"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 173 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator *()
```

AST · строки 173–173

```
173 Вызывает OPENVDB_ASSERT(mIter)
173 Возвращает mItem
```

<a id="sym-1870513"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 174 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator *() const
```

AST · строки 174–174

```
174 Вызывает OPENVDB_ASSERT(mIter)
174 Возвращает mItem
```

<a id="sym-1870514"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 177 · function

```
openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator bool() const
```

Границы Ctags · строки 177–177

```
177 Возвращает mIter
```

<a id="sym-1870515"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 178 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::test() const
```

AST · строки 178–178

```
178 Возвращает mIter
```

<a id="sym-1870516"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 181 · function

```
ValueIndexIter & openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator ++()
```

Границы Ctags · строки 181–188

```
182 Операция — ++mItem
183 Цикл с условием — while (mItem >= mEnd && mIter.next())
184   Вызывает OPENVDB_ASSERT(mParent)
185   Вызывает this->reset(mParent->getValue(mIter.offset() - 1), *mIter)
187 Возвращает *this
```

<a id="sym-1870517"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 191 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::next()
```

AST с фрагментами · строки 191–191

```
191 Вызывает this->operator++()
191 Возвращает this->test()
```

<a id="sym-1870518"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 192 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::increment()
```

AST · строки 192–192

```
192 Вызывает this->next()
192 Возвращает this->test()
```

<a id="sym-1870519"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 195 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::getCoord() const
```

AST · строки 195–195

```
195 Вызывает OPENVDB_ASSERT(mIter)
195 Возвращает mIter.getCoord()
```

<a id="sym-1870520"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 197 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::getCoord(Coord & xyz) const
```

AST · строки 197–197

```
197 Вызывает OPENVDB_ASSERT(mIter)
197 Записывает в xyz значение mIter.getCoord()
```

<a id="sym-1870521"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 200 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::isValueOn() const
```

AST · строки 200–200

```
200 Вызывает OPENVDB_ASSERT(mIter)
200 Возвращает mIter.isValueOn()
```

<a id="sym-1870522"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::valueIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 203 · function

```
const IteratorT & openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::valueIter() const
```

Границы Ctags · строки 203–203

```
203 Возвращает mIter
```

<a id="sym-1870523"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 206 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator ==(const ValueIndexIter & other) const
```

Результат определяет оператор == для левого операнда mItem и правого операнда other.mItem.

AST · строки 206–206

```
206 Возвращает mItem == other.mItem
```

<a id="sym-1870524"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 207 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::ValueIndexIter::operator !=(const ValueIndexIter & other) const
```

AST с фрагментами · строки 207–207

```
207 Возвращает !this->operator==(other)
```

<a id="sym-1870525"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::IndexIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 216 · function

```
openvdb::OPENVDB_VERSION_NAME::points::IndexIter::IndexIter(const IteratorT & iterator,const FilterT & filter)
```

AST · строки 216–227

```
217 Инициализирует — : mIterator(iterator) , mFilter(filter)
220 Если (!mFilter.initialized())
221   Вызывает OPENVDB_THROW(RuntimeError, "Filter needs to be initialized before constructing the iterator.")
224 Если (mIterator)
225   Вызывает this->reset(*mIterator, mIterator.end())
```

<a id="sym-1870526"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::IndexIter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 228 · function

```
openvdb::OPENVDB_VERSION_NAME::points::IndexIter::IndexIter(const IndexIter & other)
```

AST · строки 228–236

```
229 Инициализирует — : mIterator(other.mIterator) , mFilter(other.mFilter)
232 Если (!mFilter.initialized())
233   Вызывает OPENVDB_THROW(RuntimeError, "Filter needs to be initialized before constructing the iterator.")
```

<a id="sym-1870527"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 237 · function

```
IndexIter & openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator =(const IndexIter & other)
```

Границы Ctags · строки 237–248

```
239 Если (&other != this)
240   Записывает в mIterator значение other.mIterator
241   Записывает в mFilter значение other.mFilter
242   Если (!mFilter.initialized())
243     Вызывает OPENVDB_THROW(RuntimeError, "Filter needs to be initialized before constructing the iterator.")
247 Возвращает *this
```

<a id="sym-1870528"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 250 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::points::IndexIter::end() const
```

Возвращает результат mIterator.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает mIterator.end()
```

<a id="sym-1870529"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 253 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::IndexIter::reset(Index32 begin,Index32 end)
```

AST · строки 253–258

```
254 Вызывает mIterator.reset(begin, end)
255 Цикл с условием — while (mIterator.test() && !mFilter.template valid<ValueIndexIter>(mIterator))
256   Операция — ++mIterator
```

<a id="sym-1870530"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 261 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator *()
```

AST · строки 261–261

```
261 Вызывает OPENVDB_ASSERT(mIterator)
261 Возвращает *mIterator
```

<a id="sym-1870531"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 262 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator *() const
```

AST · строки 262–262

```
262 Вызывает OPENVDB_ASSERT(mIterator)
262 Возвращает *mIterator
```

<a id="sym-1870532"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 265 · function

```
openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator bool() const
```

Возвращает результат mIterator.test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 265–265

```
265 Возвращает mIterator.test()
```

<a id="sym-1870533"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 266 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::test() const
```

Возвращает результат mIterator.test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает mIterator.test()
```

<a id="sym-1870534"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 269 · function

```
IndexIter & openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator ++()
```

Границы Ctags · строки 269–277

```
270 Цикл с условием — while (true)
271   Операция — ++mIterator
272   Если (!mIterator.test() || mFilter.template valid<ValueIndexIter>(mIterator))
273     Выходит из ближайшего цикла или switch — break;
276 Возвращает *this
```

<a id="sym-1870535"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 280 · function

```
IndexIter openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator ++(int)
```

AST с фрагментами · строки 280–284

```
281 Объявляет — IndexIter newIterator(*this);
282 Вызывает this->operator++()
283 Возвращает newIterator
```

<a id="sym-1870536"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 287 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::next()
```

AST с фрагментами · строки 287–287

```
287 Вызывает this->operator++()
287 Возвращает this->test()
```

<a id="sym-1870537"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 288 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::increment()
```

AST · строки 288–288

```
288 Вызывает this->next()
288 Возвращает this->test()
```

<a id="sym-1870538"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::filter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 291 · function

```
const FilterT & openvdb::OPENVDB_VERSION_NAME::points::IndexIter::filter() const
```

Границы Ctags · строки 291–291

```
291 Возвращает mFilter
```

<a id="sym-1870539"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 294 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::points::IndexIter::getCoord() const
```

AST · строки 294–294

```
294 Вызывает OPENVDB_ASSERT(mIterator)
294 Возвращает mIterator.getCoord()
```

<a id="sym-1870540"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::getCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 296 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::IndexIter::getCoord(Coord & xyz) const
```

AST · строки 296–296

```
296 Вызывает OPENVDB_ASSERT(mIterator)
296 Записывает в xyz значение mIterator.getCoord()
```

<a id="sym-1870541"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::isValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 299 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::isValueOn() const
```

AST · строки 299–299

```
299 Вызывает OPENVDB_ASSERT(mIterator)
299 Возвращает mIterator.valueIter().isValueOn()
```

<a id="sym-1870542"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 302 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator ==(const IndexIter & other) const
```

Результат определяет оператор == для левого операнда mIterator и правого операнда other.mIterator.

AST · строки 302–302

```
302 Возвращает mIterator == other.mIterator
```

<a id="sym-1870543"></a>

## openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 303 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::IndexIter::operator !=(const IndexIter & other) const
```

AST с фрагментами · строки 303–303

```
303 Возвращает !this->operator==(other)
```

<a id="sym-1870544"></a>

## openvdb::OPENVDB_VERSION_NAME::points::iterCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/IndexIterator.h, строка 315 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::iterCount(const IterT & iter)
```

AST · строки 315–320

```
317 Объявляет — Index64 size = 0;
318 Цикл — for (IterT newIter(iter); newIter; ++newIter, ++size)
319 Возвращает size
```

<a id="sym-1870545"></a>

## openvdb::OPENVDB_VERSION_NAME::points::advectPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAdvect.h, строка 43 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::advectPoints(PointDataGridT & points,const VelGridT & velocity,const Index integrationOrder,const double dt,const Index timeSteps,const AdvectFilterT & advectFilter=NullFilter (),const FilterT & filter=NullFilter (),const bool cached=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870555)

<a id="sym-1870546"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionDeformer::AdvectionDeformer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAdvect.h, строка 69 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionDeformer::AdvectionDeformer(const VelGridT & velocityGrid,const double timeStep,const int steps,const FilterT & filter)
```

AST · строки 69–74

```
71 Инициализирует — : mIntegrator(velocityGrid) , mTimeStep(timeStep) , mSteps(steps) , mFilter(filter)
74 Пустое тело функции.
```

<a id="sym-1870547"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionDeformer::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAdvect.h, строка 77 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionDeformer::reset(const LeafT & leaf,size_t)
```

Передаёт управление mFilter.reset с аргументами leaf. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает mFilter.reset(leaf)
```

<a id="sym-1870548"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionDeformer::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAdvect.h, строка 83 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionDeformer::apply(Vec3d & position,const IndexIterT & iter) const
```

AST · строки 83–91

```
85 Если (mFilter.valid(iter))
86   Цикл — for (int n = 0; n < mSteps; ++n)
87     Вызывает mIntegrator.template rungeKutta<IntegrationOrder, openvdb::Vec3d>( static_cast<typename IntegratorT::ElementType>(mTimeStep), position)
```

<a id="sym-1870549"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::AdvectionOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAdvect.h, строка 106 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::AdvectionOp(PointDataGridT & points,const VelGridT & velocity,const Index integrationOrder,const double timeStep,const Index steps,const AdvectFilterT & advectFilter,const FilterT & filter)
```

AST · строки 106–116

```
110 Инициализирует — : mPoints(points) , mVelocity(velocity) , mIntegrationOrder(integrationOrder) , mTimeStep(timeStep) , mSteps(steps) , mAdvectFilter(advectFilter) , mFilter(filter)
116 Пустое тело функции.
```

<a id="sym-1870550"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::cache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAdvect.h, строка 118 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::cache()
```

AST · строки 118–122

```
120 Вызывает mCachedDeformer.reset(new CachedDeformerT(mCache))
121 Вызывает (*this)(true)
```

<a id="sym-1870551"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::advect

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAdvect.h, строка 124 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::advect()
```

AST · строки 124–127

```
126 Вызывает (*this)(false)
```

<a id="sym-1870552"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::resolveIntegrationOrder

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAdvect.h, строка 131 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::resolveIntegrationOrder(bool buildCache)
```

AST · строки 131–171

```
133 Объявляет — const auto leaf = mPoints.constTree().cbeginLeaf();
134 Если (!leaf)
134   Завершает вызов без значения
137 Если (!buildCache && mCachedDeformer)
138   Вызывает movePoints(mPoints, *mCachedDeformer, mFilter)
139   Завершает вызов без значения
142 Объявляет — NullFilter nullFilter;
144 Если (buildCache)
148   Объявляет — AdvectionDeformer<VelGridT, IntegrationOrder, Staggered, NullFilter> deformer( mVelocity, mTimeStep, mSteps, nullFilter);
150   Если (mFilter.state() == index::ALL && mAdvectFilter.state() == index::ALL)
151     Вызывает mCachedDeformer->evaluate(mPoints, deformer, nullFilter)
152   Иначе
153     Объявляет — BinaryFilter<AdvectFilterT, FilterT, /*And=*/true> binaryFilter( mAdvectFilter, mFilter);
155     Вызывает mCachedDeformer->evaluate(mPoints, deformer, binaryFilter)
158 Иначе
160   Если (mAdvectFilter.state() == index::ALL)
161     Объявляет — AdvectionDeformer<VelGridT, IntegrationOrder, Staggered, NullFilter> deformer( mVelocity, mTimeStep, mSteps, nullFilter);
163     Вызывает movePoints(mPoints, deformer, mFilter)
165   Иначе
166     Объявляет — AdvectionDeformer<VelGridT, IntegrationOrder, Staggered, AdvectFilterT> deformer( mVelocity, mTimeStep, mSteps, mAdvectFilter);
168     Вызывает movePoints(mPoints, deformer, mFilter)
```

<a id="sym-1870553"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::resolveStaggered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAdvect.h, строка 174 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::resolveStaggered(bool buildCache)
```

AST · строки 174–185

```
176 Если (mIntegrationOrder == INTEGRATION_ORDER_FWD_EULER)
177   Вызывает resolveIntegrationOrder<1, Staggered>(buildCache)
178 Иначе
178   Если (mIntegrationOrder == INTEGRATION_ORDER_RK_2ND)
179     Вызывает resolveIntegrationOrder<2, Staggered>(buildCache)
180   Иначе
180     Если (mIntegrationOrder == INTEGRATION_ORDER_RK_3RD)
181       Вызывает resolveIntegrationOrder<3, Staggered>(buildCache)
182     Иначе
182       Если (mIntegrationOrder == INTEGRATION_ORDER_RK_4TH)
183         Вызывает resolveIntegrationOrder<4, Staggered>(buildCache)
```

<a id="sym-1870554"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAdvect.h, строка 187 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_advect_internal::AdvectionOp::operator ()(bool buildCache)
```

AST · строки 187–197

```
190 Если (mPoints.constTree().leafCount() == 0)
190   Завершает вызов без значения
192 Если (mVelocity.getGridClass() == openvdb::GRID_STAGGERED)
193   Вызывает resolveStaggered<true>(buildCache)
194 Иначе
195   Вызывает resolveStaggered<false>(buildCache)
```

<a id="sym-1870555"></a>

## openvdb::OPENVDB_VERSION_NAME::points::advectPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAdvect.h, строка 218 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::advectPoints(PointDataGridT & points,const VelGridT & velocity,const Index integrationOrder,const double timeStep,const Index steps,const AdvectFilterT & advectFilter,const FilterT & filter,const bool cached)
```

AST · строки 218–243

```
224 Объявляет — using namespace point_advect_internal;
226 Если (steps == 0)
226   Завершает вызов без значения
228 Если (integrationOrder > 4)
229   Выбрасывает исключение — throw ValueError{"Unknown integration order for advecting points."};
232 Объявляет — AdvectionOp<PointDataGridT, VelGridT, AdvectFilterT, FilterT> op( points, velocity, integrationOrder, timeStep, steps, advectFilter, filter);
239 Если (cached)
239   Вызывает op.cache()
242 Вызывает op.advect()
```

<a id="sym-1870556"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::Default::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAttribute.h, строка 32 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::Default::value()
```

AST · строки 32–32

```
32 Возвращает zeroVal<ValueType>()
```

<a id="sym-1870557"></a>

## openvdb::OPENVDB_VERSION_NAME::points::appendAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAttribute.h, строка 50 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::appendAttribute(PointDataTreeT & tree,const Name & name,const NamePair & type,const Index strideOrTotalSize=1,const bool constantStride=true,const Metadata * defaultValue=nullptr,const bool hidden=false,const bool transient=false)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870972)

Комментарий исходника

```
@brief Appends a new attribute to the VDB tree
(this method does not require a templated AttributeType)

@param tree               the PointDataTree to be appended to.
@param name               name for the new attribute.
@param type               the type of the attibute.
@param strideOrTotalSize  the stride of the attribute
@param constantStride     if @c false, stride is interpreted as total size of the array
@param defaultValue       metadata default attribute value
@param hidden             mark attribute as hidden
@param transient          mark attribute as transient
```

<a id="sym-1870558"></a>

## openvdb::OPENVDB_VERSION_NAME::points::appendAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAttribute.h, строка 72 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::appendAttribute(PointDataTreeT & tree,const std::string & name,const ValueType & uniformValue=point_attribute_internal::Default<ValueType>::value (),const Index strideOrTotalSize=1,const bool constantStride=true,const TypedMetadata<ValueType> * defaultValue=nullptr,const bool hidden=false,const bool transient=false)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870974)

<a id="sym-1870559"></a>

## openvdb::OPENVDB_VERSION_NAME::points::collapseAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAttribute.h, строка 88 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::collapseAttribute(PointDataTreeT & tree,const Name & name,const ValueType & uniformValue=point_attribute_internal::Default<ValueType>::value ())
```

[Разбор связанной реализации](symbols-1871.md#sym-1870975)

Комментарий исходника

```
@brief Collapse the attribute into a uniform value

@param tree         the PointDataTree in which to collapse the attribute.
@param name         name for the attribute.
@param uniformValue value of the attribute
```

<a id="sym-1870560"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAttribute.h, строка 98 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::dropAttributes(PointDataTreeT & tree,const std::vector<size_t> & indices)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870977)

Комментарий исходника

```
@brief Drops attributes from the VDB tree.

@param tree          the PointDataTree to be dropped from.
@param indices       indices of the attributes to drop.
```

<a id="sym-1870561"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAttribute.h, строка 106 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::dropAttributes(PointDataTreeT & tree,const std::vector<Name> & names)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870979)

Комментарий исходника

```
@brief Drops attributes from the VDB tree.

@param tree          the PointDataTree to be dropped from.
@param names         names of the attributes to drop.
```

<a id="sym-1870562"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAttribute.h, строка 114 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::dropAttribute(PointDataTreeT & tree,const size_t & index)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870980)

Комментарий исходника

```
@brief Drop one attribute from the VDB tree (convenience method).

@param tree          the PointDataTree to be dropped from.
@param index         index of the attribute to drop.
```

<a id="sym-1870563"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAttribute.h, строка 122 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::dropAttribute(PointDataTreeT & tree,const Name & name)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870981)

Комментарий исходника

```
@brief Drop one attribute from the VDB tree (convenience method).

@param tree          the PointDataTree to be dropped from.
@param name          name of the attribute to drop.
```

<a id="sym-1870564"></a>

## openvdb::OPENVDB_VERSION_NAME::points::renameAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAttribute.h, строка 135 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::renameAttributes(PointDataTreeT & tree,const std::vector<Name> & oldNames,const std::vector<Name> & newNames)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870982)

Комментарий исходника

```
@brief Rename attributes in a VDB tree.

@param tree          the PointDataTree.
@param oldNames      a list of old attribute names to rename from.
@param newNames      a list of new attribute names to rename to.

@note Number of oldNames must match the number of newNames.

@note Duplicate names and renaming group attributes are not allowed.
```

<a id="sym-1870565"></a>

## openvdb::OPENVDB_VERSION_NAME::points::renameAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAttribute.h, строка 147 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::renameAttribute(PointDataTreeT & tree,const Name & oldName,const Name & newName)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870983)

Комментарий исходника

```
@brief Rename an attribute in a VDB tree.

@param tree          the PointDataTree.
@param oldName       the old attribute name to rename from.
@param newName       the new attribute name to rename to.

@note newName must not already exist and must not be a group attribute.
```

<a id="sym-1870566"></a>

## openvdb::OPENVDB_VERSION_NAME::points::compactAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointAttribute.h, строка 155 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::compactAttributes(PointDataTreeT & tree)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870984)

Комментарий исходника

```
@brief Compact attributes in a VDB tree (if possible).

@param tree          the PointDataTree.
```

<a id="sym-1870567"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointAttributeVector::PointAttributeVector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 46 · function

```
openvdb::OPENVDB_VERSION_NAME::points::PointAttributeVector::PointAttributeVector(const std::vector<value_type> & data,const Index stride=1)
```

AST · строки 46–49

```
48 Инициализирует — : mData(data) , mStride(stride)
49 Пустое тело функции.
```

<a id="sym-1870568"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointAttributeVector::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 51 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::points::PointAttributeVector::size() const
```

Возвращает результат mData.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает mData.size()
```

<a id="sym-1870569"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointAttributeVector::getPos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 52 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointAttributeVector::getPos(size_t n,ValueType & xyz) const
```

AST · строки 52–52

```
52 Записывает в xyz значение mData[n]
```

<a id="sym-1870570"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointAttributeVector::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 53 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointAttributeVector::get(ValueType & value,size_t n) const
```

AST · строки 53–53

```
53 Записывает в value значение mData[n]
```

<a id="sym-1870571"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointAttributeVector::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 54 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointAttributeVector::get(ValueType & value,size_t n,openvdb::Index m) const
```

AST · строки 54–54

```
54 Записывает в value значение mData[n * mStride + m]
```

<a id="sym-1870572"></a>

## openvdb::OPENVDB_VERSION_NAME::points::createPointDataGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 87 · prototype

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::createPointDataGrid(const PointIndexGridT & pointIndexGrid,const PositionArrayT & positions,const math::Transform & xform,const Metadata * positionDefaultValue=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871008)

<a id="sym-1870573"></a>

## openvdb::OPENVDB_VERSION_NAME::points::createPointDataGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 105 · prototype

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::createPointDataGrid(const std::vector<ValueT> & positions,const math::Transform & xform,const Metadata * positionDefaultValue=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871010)

<a id="sym-1870574"></a>

## openvdb::OPENVDB_VERSION_NAME::points::populateAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 123 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::populateAttribute(PointDataTreeT & tree,const PointIndexTreeT & pointIndexTree,const openvdb::Name & attributeName,const PointArrayT & data,const Index stride=1,const bool insertMetadata=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871011)

<a id="sym-1870575"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridPosition

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 142 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridPosition(PositionAttribute & positionAttribute,const PointDataGridT & grid,const std::vector<Index64> & pointOffsets,const Index64 startOffset,const FilterT & filter=NullFilter (),const bool inCoreOnly=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871012)

<a id="sym-1870576"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 162 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridAttribute(TypedAttribute & attribute,const PointDataTreeT & tree,const std::vector<Index64> & pointOffsets,const Index64 startOffset,const unsigned arrayIndex,const Index stride=1,const FilterT & filter=NullFilter (),const bool inCoreOnly=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871013)

<a id="sym-1870577"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 185 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::convertPointDataGridGroup(Group & group,const PointDataTreeT & tree,const std::vector<Index64> & pointOffsets,const Index64 startOffset,const AttributeSet::Descriptor::GroupIndex index,const FilterT & filter=NullFilter (),const bool inCoreOnly=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871014)

<a id="sym-1870578"></a>

## openvdb::OPENVDB_VERSION_NAME::points::computeVoxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointConversion.h, строка 221 · prototype

```
float openvdb::OPENVDB_VERSION_NAME::points::computeVoxelSize(const PositionWrapper & positions,const uint32_t pointsPerVoxel,const math::Mat4d transform=math::Mat4d::identity (),const Index decimalPlaces=5,InterrupterT * const interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871015)

<a id="sym-1870579"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointCount.h, строка 34 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::pointCount(const PointDataTreeT & tree,const FilterT & filter=NullFilter (),const bool inCoreOnly=false,const bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871018)

Комментарий исходника

```
@brief Count the total number of points in a PointDataTree
@param tree         the PointDataTree in which to count the points
@param filter       an optional index filter
@param inCoreOnly   if true, points in out-of-core leaf nodes are not counted
@param threaded     enable or disable threading  (threading is enabled by default)
```

<a id="sym-1870580"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointOffsets

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointCount.h, строка 47 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::pointOffsets(std::vector<Index64> & pointOffsets,const PointDataTreeT & tree,const FilterT & filter=NullFilter (),const bool inCoreOnly=false,const bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871021)

Комментарий исходника

```
@brief Populate an array of cumulative point offsets per leaf node.
@param pointOffsets     array of offsets to be populated
@param tree             the PointDataTree from which to populate the offsets
@param filter           an optional index filter
@param inCoreOnly       if true, points in out-of-core leaf nodes are ignored
@param threaded         enable or disable threading  (threading is enabled by default)
@return The final cumulative point offset.
```

<a id="sym-1870581"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointCountGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointCount.h, строка 61 · prototype

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::pointCountGrid(const PointDataGridT & grid,const FilterT & filter=NullFilter ())
```

[Разбор связанной реализации](symbols-1872.md#sym-1871023)

<a id="sym-1870582"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointCountGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointCount.h, строка 74 · prototype

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::pointCountGrid(const PointDataGridT & grid,const openvdb::math::Transform & transform,const FilterT & filter=NullFilter ())
```

[Разбор связанной реализации](symbols-1872.md#sym-1871024)

<a id="sym-1870583"></a>

## openvdb::OPENVDB_VERSION_NAME::io::readCompressedValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 47 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::readCompressedValues(std::istream & is,PointDataIndex32 * destBuf,Index destCount,const util::NodeMask<3> &,bool)
```

AST с фрагментами · строки 47–101

```
50 Объявляет — using compression::bloscDecompress;
52 Объявляет — const bool seek = destBuf == nullptr;
54 Объявляет — const size_t destBytes = destCount*sizeof(PointDataIndex32);
55 Объявляет — const size_t maximumBytes = std::numeric_limits<uint16_t>::max();
56 Если (destBytes >= maximumBytes)
57   Вызывает OPENVDB_THROW(openvdb::IoError, "Cannot read more than " << maximumBytes << " bytes in voxel values.")
61 Объявляет — uint16_t bytes16;
63 Объявляет — const io::StreamMetadata::Ptr meta = io::getStreamMetadataPtr(is);
65 Если (seek && meta)
68   Записывает в bytes16 значение static_cast<uint16_t>(meta->pass())
70   Вызывает is.seekg(sizeof(uint16_t), std::ios_base::cur)
72 Иначе
74   Вызывает is.read(reinterpret_cast<char*>(&bytes16), sizeof(uint16_t))
77 Если (bytes16 == std::numeric_limits<uint16_t>::max())
79   Если (seek)
80     Вызывает is.seekg(destBytes, std::ios_base::cur)
82   Иначе
83     Вызывает is.read(reinterpret_cast<char*>(destBuf), destBytes)
86 Иначе
88   Если (seek)
89     Вызывает is.seekg(int(bytes16), std::ios_base::cur)
91   Иначе
93     Объявляет — std::unique_ptr<char[]> bloscBuffer(new char[int(bytes16)]);
94     Вызывает is.read(bloscBuffer.get(), bytes16)
95     Объявляет — std::unique_ptr<char[]> buffer = bloscDecompress( bloscBuffer.get(), destBytes, /*resize=*/false);
98     Вызывает std::memcpy(destBuf, buffer.get(), destBytes)
```

<a id="sym-1870584"></a>

## openvdb::OPENVDB_VERSION_NAME::io::writeCompressedValues

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 107 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::writeCompressedValues(std::ostream & os,const PointDataIndex32 * srcBuf,Index srcCount,const util::NodeMask<3> &,const util::NodeMask<3> &,bool)
```

AST с фрагментами · строки 107–136

```
111 Объявляет — using compression::bloscCompress;
113 Объявляет — const size_t srcBytes = srcCount*sizeof(PointDataIndex32);
114 Объявляет — const size_t maximumBytes = std::numeric_limits<uint16_t>::max();
115 Если (srcBytes >= maximumBytes)
116   Вызывает OPENVDB_THROW(openvdb::IoError, "Cannot write more than " << maximumBytes << " bytes in voxel values.")
120 Объявляет — const char* charBuffer = reinterpret_cast<const char*>(srcBuf);
122 Объявляет — size_t compressedBytes;
123 Объявляет — std::unique_ptr<char[]> buffer = bloscCompress( charBuffer, srcBytes, compressedBytes, /*resize=*/false);
126 Если (compressedBytes > 0)
127   Объявляет — auto bytes16 = static_cast<uint16_t>(compressedBytes);
128   Вызывает os.write(reinterpret_cast<const char*>(&bytes16), sizeof(uint16_t))
129   Вызывает os.write(reinterpret_cast<const char*>(buffer.get()), compressedBytes)
131 Иначе
132   Объявляет — auto bytes16 = static_cast<uint16_t>(maximumBytes);
133   Вызывает os.write(reinterpret_cast<const char*>(&bytes16), sizeof(uint16_t))
134   Вызывает os.write(reinterpret_cast<const char*>(srcBuf), srcBytes)
```

<a id="sym-1870585"></a>

## openvdb::OPENVDB_VERSION_NAME::io::writeCompressedValuesSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 140 · function

```
void openvdb::OPENVDB_VERSION_NAME::io::writeCompressedValuesSize(std::ostream & os,const T * srcBuf,Index srcCount)
```

AST с фрагментами · строки 140–164

```
142 Объявляет — using compression::bloscCompressedSize;
144 Объявляет — const size_t srcBytes = srcCount*sizeof(T);
145 Объявляет — const size_t maximumBytes = std::numeric_limits<uint16_t>::max();
146 Если (srcBytes >= maximumBytes)
147   Вызывает OPENVDB_THROW(openvdb::IoError, "Cannot write more than " << maximumBytes << " bytes in voxel values.")
151 Объявляет — const char* charBuffer = reinterpret_cast<const char*>(srcBuf);
154 Объявляет — size_t compressedBytes = bloscCompressedSize(charBuffer, srcBytes);
156 Если (compressedBytes > 0)
157   Объявляет — auto bytes16 = static_cast<uint16_t>(compressedBytes);
158   Вызывает os.write(reinterpret_cast<const char*>(&bytes16), sizeof(uint16_t))
160 Иначе
161   Объявляет — auto bytes16 = static_cast<uint16_t>(maximumBytes);
162   Вызывает os.write(reinterpret_cast<const char*>(&bytes16), sizeof(uint16_t))
```

<a id="sym-1870586"></a>

## openvdb::OPENVDB_VERSION_NAME::points::makeDescriptorUnique

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 208 · prototype

```
AttributeSet::Descriptor::Ptr openvdb::OPENVDB_VERSION_NAME::points::makeDescriptorUnique(PointDataTreeT & tree)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870792)

<a id="sym-1870587"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setStreamingMode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 222 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::setStreamingMode(PointDataTreeT & tree,bool on=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870793)

<a id="sym-1870588"></a>

## openvdb::OPENVDB_VERSION_NAME::points::prefetch

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 233 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::prefetch(PointDataTreeT & tree,bool position=true,bool otherAttributes=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870794)

<a id="sym-1870589"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 269 · function

```
openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode()
```

AST · строки 269–270

```
270 Инициализирует — : mAttributeSet(new AttributeSet)
270 Пустое тело функции.
```

<a id="sym-1870590"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::~PointDataLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 272 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::~PointDataLeafNode()
```

Явное объявление · строки 272–272

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1870591"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 275 · function

```
openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode(const PointDataLeafNode & other)
```

AST · строки 275–277

```
276 Инициализирует — : BaseLeaf(other) , mAttributeSet(new AttributeSet(*other.mAttributeSet))
277 Пустое тело функции.
```

<a id="sym-1870592"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 281 · function

```
openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode(const Coord & coords,const T & value=zeroVal<T> (),bool active=false)
```

AST · строки 281–283

```
282 Инициализирует — : BaseLeaf(coords, zeroVal<T>(), active) , mAttributeSet(new AttributeSet)
283 Вызывает assertNonModifiableUnlessZero(value)
```

<a id="sym-1870593"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 287 · function

```
openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode(const PointDataLeafNode & other,const Coord & coords,const T & value=zeroVal<T> (),bool active=false)
```

AST · строки 287–293

```
289 Инициализирует — : BaseLeaf(coords, zeroVal<T>(), active) , mAttributeSet(new AttributeSet(*other.mAttributeSet))
292 Вызывает assertNonModifiableUnlessZero(value)
```

<a id="sym-1870594"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 297 · function

```
openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode(const tools::PointIndexLeafNode<OtherValueType,Log2Dim> & other)
```

AST · строки 297–299

```
298 Инициализирует — : BaseLeaf(other) , mAttributeSet(new AttributeSet)
299 Пустое тело функции.
```

<a id="sym-1870595"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 304 · function

```
openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode(const tree::LeafNode<ValueType,Log2Dim> & other,const T & value,TopologyCopy)
```

AST · строки 304–306

```
305 Инициализирует — : BaseLeaf(other, zeroVal<T>(), TopologyCopy()) , mAttributeSet(new AttributeSet)
306 Вызывает assertNonModifiableUnlessZero(value)
```

<a id="sym-1870596"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 311 · function

```
openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode(const tree::LeafNode<ValueType,Log2Dim> & other,const T &,const T &,TopologyCopy)
```

AST · строки 311–313

```
312 Инициализирует — : BaseLeaf(other, zeroVal<T>(), zeroVal<T>(), TopologyCopy()) , mAttributeSet(new AttributeSet)
313 Пустое тело функции.
```

<a id="sym-1870597"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 315 · function

```
openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::PointDataLeafNode(PartialCreate,const Coord & coords,const T & value=zeroVal<T> (),bool active=false)
```

AST · строки 315–318

```
317 Инициализирует — : BaseLeaf(PartialCreate(), coords, value, active) , mAttributeSet(new AttributeSet)
318 Вызывает assertNonModifiableUnlessZero(value)
```

<a id="sym-1870598"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 323 · function

```
const AttributeSet & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeSet() const
```

Границы Ctags · строки 323–323

```
323 Возвращает *mAttributeSet
```

<a id="sym-1870599"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::stealAttributeSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 326 · prototype

```
AttributeSet::UniquePtr openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::stealAttributeSet()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870733)

Комментарий исходника

```
@brief Steal the attribute set, a new, empty attribute set is inserted in it's place.
```

<a id="sym-1870600"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::initializeAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 329 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::initializeAttributes(const Descriptor::Ptr & descriptor,const Index arrayLength,const AttributeArray::ScopedRegistryLock * lock=nullptr)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870734)

Комментарий исходника

```
@brief Create a new attribute set. Existing attributes will be removed.
```

<a id="sym-1870601"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::clearAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 332 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::clearAttributes(const bool updateValueMask=true,const AttributeArray::ScopedRegistryLock * lock=nullptr)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870735)

Комментарий исходника

```
@brief Clear the attribute set.
```

<a id="sym-1870602"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::hasAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 337 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::hasAttribute(const size_t pos) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870736)

Комментарий исходника

```
@brief Returns @c true if an attribute with this index exists.
@param pos Index of the attribute
```

<a id="sym-1870603"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::hasAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 340 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::hasAttribute(const Name & attributeName) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870737)

Комментарий исходника

```
@brief Returns @c true if an attribute with this name exists.
@param attributeName    Name of the attribute
```

<a id="sym-1870604"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::appendAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 350 · prototype

```
AttributeArray::Ptr openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::appendAttribute(const Descriptor & expected,Descriptor::Ptr & replacement,const size_t pos,const Index strideOrTotalSize=1,const bool constantStride=true,const Metadata * metadata=nullptr,const AttributeArray::ScopedRegistryLock * lock=nullptr)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870738)

Комментарий исходника

```
@brief Append an attribute to the leaf.
@param expected Existing descriptor is expected to match this parameter.
@param replacement New descriptor to replace the existing one.
@param pos Index of the new attribute in the descriptor replacement.
@param strideOrTotalSize Stride of the attribute array (if constantStride), total size otherwise
@param constantStride if @c false, stride is interpreted as total size of the array
@param metadata optional default value metadata
@param lock an optional scoped registry lock to avoid contention
```

<a id="sym-1870605"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::dropAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 360 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::dropAttributes(const std::vector<size_t> & pos,const Descriptor & expected,Descriptor::Ptr & replacement)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870739)

Комментарий исходника

```
@brief Drop list of attributes.
@param pos vector of attribute indices to drop
@param expected Existing descriptor is expected to match this parameter.
@param replacement New descriptor to replace the existing one.
```

<a id="sym-1870606"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::reorderAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 364 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::reorderAttributes(const Descriptor::Ptr & replacement)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870740)

Комментарий исходника

```
@brief Reorder attribute set.
@param replacement New descriptor to replace the existing one.
```

<a id="sym-1870607"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::renameAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 368 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::renameAttributes(const Descriptor & expected,Descriptor::Ptr & replacement)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870741)

Комментарий исходника

```
@brief Rename attributes in attribute set (order must remain the same).
@param expected Existing descriptor is expected to match this parameter.
@param replacement New descriptor to replace the existing one.
```

<a id="sym-1870608"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::compactAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 370 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::compactAttributes()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870742)

Комментарий исходника

```
@brief Compact all attributes in attribute set.
```

<a id="sym-1870609"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::replaceAttributeSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 377 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::replaceAttributeSet(AttributeSet * attributeSet,bool allowMismatchingDescriptors=false)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870743)

Комментарий исходника

```
@brief Replace the underlying attribute set with the given @a attributeSet.
@details This leaf will assume ownership of the given attribute set. The descriptors must
match and the voxel offsets values will need updating if the point order is different.
@throws ValueError if @a allowMismatchingDescriptors is @c false and the descriptors
do not match
```

<a id="sym-1870610"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::resetDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 381 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::resetDescriptor(const Descriptor::Ptr & replacement)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870744)

Комментарий исходника

```
@brief Replace the descriptor with a new one
The new Descriptor must exactly match the old one
```

<a id="sym-1870611"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsets

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 386 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsets(const std::vector<ValueType> & offsets,const bool updateValueMask=true)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870745)

Комментарий исходника

```
@brief Sets all of the voxel offset values on this leaf, from the given vector
of @a offsets. If @a updateValueMask is true, then the active value mask will
be updated so voxels with points are active and empty voxels are inactive.
```

<a id="sym-1870612"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::validateOffsets

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 390 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::validateOffsets() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870746)

Комментарий исходника

```
@brief Throws an error if the voxel values on this leaf are not monotonically
increasing or within the bounds of the attribute arrays
```

<a id="sym-1870613"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 397 · prototype

```
AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray(const size_t pos)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870747)

Комментарий исходника

```
@brief Read-write attribute array reference from index
@details Attribute arrays can be shared across leaf nodes, so non-const
access will deep-copy the array to make it unique. Always prefer
accessing const arrays where possible to eliminate this copying.
{
```

<a id="sym-1870614"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 398 · prototype

```
const AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray(const size_t pos) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870748)

<a id="sym-1870615"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::constAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 399 · prototype

```
const AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::constAttributeArray(const size_t pos) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870749)

<a id="sym-1870616"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 406 · prototype

```
AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray(const Name & attributeName)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870750)

Комментарий исходника

```
}
@brief Read-write attribute array reference from name
@details Attribute arrays can be shared across leaf nodes, so non-const
access will deep-copy the array to make it unique. Always prefer
accessing const arrays where possible to eliminate this copying.
{
```

<a id="sym-1870617"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 407 · prototype

```
const AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray(const Name & attributeName) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870751)

<a id="sym-1870618"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::constAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 408 · prototype

```
const AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::constAttributeArray(const Name & attributeName) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870752)

<a id="sym-1870619"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 412 · prototype

```
GroupHandle openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupHandle(const AttributeSet::Descriptor::GroupIndex & index) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870753)

Комментарий исходника

```
@brief Read-only group handle from group index
```

<a id="sym-1870620"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 414 · prototype

```
GroupHandle openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupHandle(const Name & group) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870754)

Комментарий исходника

```
@brief Read-only group handle from group name
```

<a id="sym-1870621"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupWriteHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 416 · prototype

```
GroupWriteHandle openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupWriteHandle(const AttributeSet::Descriptor::GroupIndex & index)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870755)

Комментарий исходника

```
@brief Read-write group handle from group index
```

<a id="sym-1870622"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupWriteHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 418 · prototype

```
GroupWriteHandle openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupWriteHandle(const Name & name)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870756)

Комментарий исходника

```
@brief Read-write group handle from group name
```

<a id="sym-1870623"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::pointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 421 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::pointCount() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870761)

Комментарий исходника

```
@brief Compute the total point count for the leaf
```

<a id="sym-1870624"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::onPointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 423 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::onPointCount() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870762)

Комментарий исходника

```
@brief Compute the total active (on) point count for the leaf
```

<a id="sym-1870625"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::offPointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 425 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::offPointCount() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870763)

Комментарий исходника

```
@brief Compute the total inactive (off) point count for the leaf
```

<a id="sym-1870626"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupPointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 427 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupPointCount(const Name & groupName) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870764)

Комментарий исходника

```
@brief Compute the point count in a specific group for the leaf
```

<a id="sym-1870627"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::updateValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 430 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::updateValueMask()
```

[Разбор связанной реализации](symbols-1871.md#sym-1870765)

Комментарий исходника

```
@brief Activate voxels with non-zero points, deactivate voxels with zero points.
```

<a id="sym-1870628"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsetOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 434 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsetOn(Index offset,const ValueType & val)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870766)

<a id="sym-1870629"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsetOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 435 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsetOnly(Index offset,const ValueType & val)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870767)

<a id="sym-1870630"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::hasSameTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 440 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::hasSameTopology(const PointDataLeafNode<OtherType,OtherLog2Dim> * other) const
```

Возвращает результат BaseLeaf::hasSameTopology с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–442

```
441 Возвращает BaseLeaf::hasSameTopology(other)
```

<a id="sym-1870631"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 446 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::operator ==(const PointDataLeafNode & other) const
```

AST · строки 446–449

```
447 Если (BaseLeaf::operator==(other) != true)
447   Возвращает false
448 Возвращает (*this->mAttributeSet == *other.mAttributeSet)
```

<a id="sym-1870632"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 451 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::operator !=(const PointDataLeafNode & other) const
```

AST · строки 451–451

```
451 Возвращает !(other == *this)
```

<a id="sym-1870633"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::addLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 453 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::addLeaf(PointDataLeafNode *)
```

AST · строки 453–453

```
453 Пустое тело функции.
```

<a id="sym-1870634"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::addLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 455 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::addLeafAndCache(PointDataLeafNode *,AccessorT &)
```

AST · строки 455–455

```
455 Пустое тело функции.
```

<a id="sym-1870635"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::touchLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 459 · function

```
PointDataLeafNode * openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::touchLeaf(const Coord &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 459–459

```
459 Возвращает this
```

<a id="sym-1870636"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::touchLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 461 · function

```
PointDataLeafNode * openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::touchLeafAndCache(const Coord &,AccessorT &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 461–461

```
461 Возвращает this
```

<a id="sym-1870637"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 464 · function

```
NodeT * openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeNodeAndCache(const Coord &,AccessorT &)
```

AST с фрагментами · строки 464–470

```
466 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (!(std::is_same<NodeT,PointDataLeafNode>::value))
467 Возвращает nullptr
468 Возвращает reinterpret_cast<NodeT*>(this)
469 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1870638"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 471 · function

```
PointDataLeafNode * openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeLeaf(const Coord &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 471–471

```
471 Возвращает this
```

<a id="sym-1870639"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 473 · function

```
PointDataLeafNode * openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeLeafAndCache(const Coord &,AccessorT &)
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 473–473

```
473 Возвращает this
```

<a id="sym-1870640"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeConstLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 478 · function

```
const PointDataLeafNode * openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeConstLeaf(const Coord &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 478–478

```
478 Возвращает this
```

<a id="sym-1870641"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeConstLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 480 · function

```
const PointDataLeafNode * openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeConstLeafAndCache(const Coord &,AccessorT &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 480–480

```
480 Возвращает this
```

<a id="sym-1870642"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeLeafAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 482 · function

```
const PointDataLeafNode * openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeLeafAndCache(const Coord &,AccessorT &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 482–482

```
482 Возвращает this
```

<a id="sym-1870643"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 483 · function

```
const PointDataLeafNode * openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeLeaf(const Coord &) const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 483–483

```
483 Возвращает this
```

<a id="sym-1870644"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeConstNodeAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 485 · function

```
const NodeT * openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::probeConstNodeAndCache(const Coord &,AccessorT &) const
```

AST с фрагментами · строки 485–491

```
487 Объявляет — OPENVDB_NO_UNREACHABLE_CODE_WARNING_BEGIN if (!(std::is_same<NodeT,PointDataLeafNode>::value))
488 Возвращает nullptr
489 Возвращает reinterpret_cast<const NodeT*>(this)
490 Операция — OPENVDB_NO_UNREACHABLE_CODE_WARNING_END
```

<a id="sym-1870645"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 496 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readTopology(std::istream & is,bool fromHalf=false)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870768)

<a id="sym-1870646"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 497 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeTopology(std::ostream & os,bool toHalf=false) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870769)

<a id="sym-1870647"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::buffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 499 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::buffers() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870770)

<a id="sym-1870648"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 501 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers(std::istream & is,bool fromHalf=false)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870771)

<a id="sym-1870649"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 502 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers(std::istream & is,const CoordBBox &,bool fromHalf=false)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870772)

<a id="sym-1870650"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 503 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers(std::ostream & os,bool toHalf=false) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870779)

<a id="sym-1870651"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 506 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::memUsage() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870786)

<a id="sym-1870652"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 507 · prototype

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::memUsageIfLoaded() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870787)

<a id="sym-1870653"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 509 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels=true) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870788)

<a id="sym-1870654"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::getNodeBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 513 · prototype

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::getNodeBoundingBox() const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870789)

Комментарий исходника

```
@brief Return the bounding box of this node, i.e., the full index space
spanned by this leaf node.
```

<a id="sym-1870655"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::assertNonmodifiable

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 520 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::assertNonmodifiable()
```

Передаёт управление OPENVDB_ASSERT с аргументами false && "Cannot modify voxel values in a PointDataTree.". Сам вызов записан как отдельная инструкция.

AST · строки 520–522

```
521 Вызывает OPENVDB_ASSERT(false && "Cannot modify voxel values in a PointDataTree.")
```

<a id="sym-1870656"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::assertNonModifiableUnlessZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 527 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::assertNonModifiableUnlessZero(const ValueType & value)
```

AST · строки 527–529

```
528 Если (value != zeroVal<T>())
528   Вызывает this->assertNonmodifiable()
```

<a id="sym-1870657"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 531 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setActiveState(const Coord & xyz,bool on)
```

Передаёт управление BaseLeaf::setActiveState с аргументами xyz, on. Сам вызов записан как отдельная инструкция.

AST · строки 531–531

```
531 Вызывает BaseLeaf::setActiveState(xyz, on)
```

<a id="sym-1870658"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 532 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setActiveState(Index offset,bool on)
```

Передаёт управление BaseLeaf::setActiveState с аргументами offset, on. Сам вызов записан как отдельная инструкция.

AST · строки 532–532

```
532 Вызывает BaseLeaf::setActiveState(offset, on)
```

<a id="sym-1870659"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 534 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOnly(const Coord &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 534–534

```
534 Вызывает assertNonmodifiable()
```

<a id="sym-1870660"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 535 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOnly(Index,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 535–535

```
535 Вызывает assertNonmodifiable()
```

<a id="sym-1870661"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 537 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOff(const Coord & xyz)
```

Передаёт управление BaseLeaf::setValueOff с аргументами xyz. Сам вызов записан как отдельная инструкция.

AST · строки 537–537

```
537 Вызывает BaseLeaf::setValueOff(xyz)
```

<a id="sym-1870662"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 538 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOff(Index offset)
```

Передаёт управление BaseLeaf::setValueOff с аргументами offset. Сам вызов записан как отдельная инструкция.

AST · строки 538–538

```
538 Вызывает BaseLeaf::setValueOff(offset)
```

<a id="sym-1870663"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 540 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOff(const Coord &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 540–540

```
540 Вызывает assertNonmodifiable()
```

<a id="sym-1870664"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 541 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOff(Index,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 541–541

```
541 Вызывает assertNonmodifiable()
```

<a id="sym-1870665"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 543 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOn(const Coord & xyz)
```

Передаёт управление BaseLeaf::setValueOn с аргументами xyz. Сам вызов записан как отдельная инструкция.

AST · строки 543–543

```
543 Вызывает BaseLeaf::setValueOn(xyz)
```

<a id="sym-1870666"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 544 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOn(Index offset)
```

Передаёт управление BaseLeaf::setValueOn с аргументами offset. Сам вызов записан как отдельная инструкция.

AST · строки 544–544

```
544 Вызывает BaseLeaf::setValueOn(offset)
```

<a id="sym-1870667"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 546 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOn(const Coord &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 546–546

```
546 Вызывает assertNonmodifiable()
```

<a id="sym-1870668"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 547 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOn(Index,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 547–547

```
547 Вызывает assertNonmodifiable()
```

<a id="sym-1870669"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 549 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValue(const Coord &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 549–549

```
549 Вызывает assertNonmodifiable()
```

<a id="sym-1870670"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValuesOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 551 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValuesOn()
```

Передаёт управление BaseLeaf::setValuesOn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 551–551

```
551 Вызывает BaseLeaf::setValuesOn()
```

<a id="sym-1870671"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValuesOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 552 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValuesOff()
```

Передаёт управление BaseLeaf::setValuesOff без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 552–552

```
552 Вызывает BaseLeaf::setValuesOff()
```

<a id="sym-1870672"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 555 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::modifyValue(Index,const ModifyOp &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 555–555

```
555 Вызывает assertNonmodifiable()
```

<a id="sym-1870673"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::modifyValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 558 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::modifyValue(const Coord &,const ModifyOp &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 558–558

```
558 Вызывает assertNonmodifiable()
```

<a id="sym-1870674"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::modifyValueAndActiveState

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 561 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::modifyValueAndActiveState(const Coord &,const ModifyOp &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 561–561

```
561 Вызывает assertNonmodifiable()
```

<a id="sym-1870675"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 564 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::clip(const CoordBBox &,const ValueType & value)
```

Передаёт управление assertNonModifiableUnlessZero с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 564–564

```
564 Вызывает assertNonModifiableUnlessZero(value)
```

<a id="sym-1870676"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 566 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::fill(const CoordBBox &,const ValueType &,bool)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870790)

<a id="sym-1870677"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 567 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::fill(const ValueType & value)
```

Передаёт управление assertNonModifiableUnlessZero с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 567–567

```
567 Вызывает assertNonModifiableUnlessZero(value)
```

<a id="sym-1870678"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 568 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::fill(const ValueType &,bool)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870791)

<a id="sym-1870679"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOnlyAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 571 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOnlyAndCache(const Coord &,const ValueType &,AccessorT &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 571–571

```
571 Вызывает assertNonmodifiable()
```

<a id="sym-1870680"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::modifyValueAndActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 574 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::modifyValueAndActiveStateAndCache(const Coord &,const ModifyOp &,AccessorT &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 574–576

```
575 Вызывает assertNonmodifiable()
```

<a id="sym-1870681"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOffAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 579 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setValueOffAndCache(const Coord &,const ValueType &,AccessorT &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 579–579

```
579 Вызывает assertNonmodifiable()
```

<a id="sym-1870682"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setActiveStateAndCache

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 582 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setActiveStateAndCache(const Coord & xyz,bool on,AccessorT & parent)
```

Передаёт управление BaseLeaf::setActiveStateAndCache с аргументами xyz, on, parent. Сам вызов записан как отдельная инструкция.

AST · строки 582–584

```
583 Вызывает BaseLeaf::setActiveStateAndCache(xyz, on, parent)
```

<a id="sym-1870683"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::resetBackground

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 586 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::resetBackground(const ValueType &,const ValueType & newBackground)
```

Передаёт управление assertNonModifiableUnlessZero с аргументами newBackground. Сам вызов записан как отдельная инструкция.

AST · строки 586–588

```
587 Вызывает assertNonModifiableUnlessZero(newBackground)
```

<a id="sym-1870684"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::signedFloodFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 590 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::signedFloodFill(const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 590–590

```
590 Вызывает assertNonmodifiable()
```

<a id="sym-1870685"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::signedFloodFill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 591 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::signedFloodFill(const ValueType &,const ValueType &)
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 591–591

```
591 Вызывает assertNonmodifiable()
```

<a id="sym-1870686"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::negate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 593 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::negate()
```

Передаёт управление assertNonmodifiable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 593–593

```
593 Вызывает assertNonmodifiable()
```

<a id="sym-1870687"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 624 · prototype

```
ValueVoxelCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueVoxel(const Coord & ijk) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870758)

Комментарий исходника

```
@brief Leaf value voxel iterator
```

<a id="sym-1870688"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 659 · function

```
IndexAllIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexAll() const
```

AST · строки 659–663

```
661 Объявляет — NullFilter filter;
662 Возвращает this->beginIndex<ValueAllCIter, NullFilter>(filter)
```

<a id="sym-1870689"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 664 · function

```
IndexOnIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexOn() const
```

AST · строки 664–668

```
666 Объявляет — NullFilter filter;
667 Возвращает this->beginIndex<ValueOnCIter, NullFilter>(filter)
```

<a id="sym-1870690"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 669 · function

```
IndexOffIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexOff() const
```

AST · строки 669–673

```
671 Объявляет — NullFilter filter;
672 Возвращает this->beginIndex<ValueOffCIter, NullFilter>(filter)
```

<a id="sym-1870691"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 676 · prototype

```
IndexIter<IterT,FilterT> openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndex(const FilterT & filter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1870692"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 680 · function

```
IndexIter<ValueAllCIter,FilterT> openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexAll(const FilterT & filter) const
```

AST · строки 680–683

```
682 Возвращает this->beginIndex<ValueAllCIter, FilterT>(filter)
```

<a id="sym-1870693"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 685 · function

```
IndexIter<ValueOnCIter,FilterT> openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexOn(const FilterT & filter) const
```

AST · строки 685–688

```
687 Возвращает this->beginIndex<ValueOnCIter, FilterT>(filter)
```

<a id="sym-1870694"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 690 · function

```
IndexIter<ValueOffCIter,FilterT> openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexOff(const FilterT & filter) const
```

AST · строки 690–693

```
692 Возвращает this->beginIndex<ValueOffCIter, FilterT>(filter)
```

<a id="sym-1870695"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 696 · prototype

```
IndexVoxelIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexVoxel(const Coord & ijk) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870759)

Комментарий исходника

```
@brief Leaf index iterator from voxel
```

<a id="sym-1870696"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 700 · prototype

```
IndexIter<ValueVoxelCIter,FilterT> openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexVoxel(const Coord & ijk,const FilterT & filter) const
```

[Разбор связанной реализации](symbols-1871.md#sym-1870760)

Комментарий исходника

```
@brief Filtered leaf index iterator from voxel
```

<a id="sym-1870697"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 703 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginValueOn() const
```

AST · строки 703–703

```
703 Возвращает ValueOnCIter(VMASK_.beginOn(), this)
```

<a id="sym-1870698"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 704 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueOn() const
```

AST · строки 704–704

```
704 Возвращает ValueOnCIter(VMASK_.beginOn(), this)
```

<a id="sym-1870699"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 705 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueOn()
```

AST · строки 705–705

```
705 Возвращает ValueOnIter(VMASK_.beginOn(), this)
```

<a id="sym-1870700"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 706 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginValueOff() const
```

AST · строки 706–706

```
706 Возвращает ValueOffCIter(VMASK_.beginOff(), this)
```

<a id="sym-1870701"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 707 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueOff() const
```

AST · строки 707–707

```
707 Возвращает ValueOffCIter(VMASK_.beginOff(), this)
```

<a id="sym-1870702"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 708 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueOff()
```

AST · строки 708–708

```
708 Возвращает ValueOffIter(VMASK_.beginOff(), this)
```

<a id="sym-1870703"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 709 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginValueAll() const
```

AST · строки 709–709

```
709 Возвращает ValueAllCIter(VMASK_.beginDense(), this)
```

<a id="sym-1870704"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 710 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueAll() const
```

AST · строки 710–710

```
710 Возвращает ValueAllCIter(VMASK_.beginDense(), this)
```

<a id="sym-1870705"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 711 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueAll()
```

AST · строки 711–711

```
711 Возвращает ValueAllIter(VMASK_.beginDense(), this)
```

<a id="sym-1870706"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 713 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendValueOn() const
```

AST · строки 713–713

```
713 Возвращает ValueOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1870707"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 714 · function

```
ValueOnCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueOn() const
```

AST · строки 714–714

```
714 Возвращает ValueOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1870708"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 715 · function

```
ValueOnIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueOn()
```

AST · строки 715–715

```
715 Возвращает ValueOnIter(VMASK_.endOn(), this)
```

<a id="sym-1870709"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 716 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendValueOff() const
```

AST · строки 716–716

```
716 Возвращает ValueOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1870710"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 717 · function

```
ValueOffCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueOff() const
```

AST · строки 717–717

```
717 Возвращает ValueOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1870711"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 718 · function

```
ValueOffIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueOff()
```

AST · строки 718–718

```
718 Возвращает ValueOffIter(VMASK_.endOff(), this)
```

<a id="sym-1870712"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 719 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendValueAll() const
```

AST · строки 719–719

```
719 Возвращает ValueAllCIter(VMASK_.endDense(), this)
```

<a id="sym-1870713"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 720 · function

```
ValueAllCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueAll() const
```

AST · строки 720–720

```
720 Возвращает ValueAllCIter(VMASK_.endDense(), this)
```

<a id="sym-1870714"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 721 · function

```
ValueAllIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endValueAll()
```

AST · строки 721–721

```
721 Возвращает ValueAllIter(VMASK_.endDense(), this)
```

<a id="sym-1870715"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 723 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginChildOn() const
```

AST · строки 723–723

```
723 Возвращает ChildOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1870716"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 724 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildOn() const
```

AST · строки 724–724

```
724 Возвращает ChildOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1870717"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 725 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildOn()
```

AST · строки 725–725

```
725 Возвращает ChildOnIter(VMASK_.endOn(), this)
```

<a id="sym-1870718"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 726 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginChildOff() const
```

AST · строки 726–726

```
726 Возвращает ChildOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1870719"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 727 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildOff() const
```

AST · строки 727–727

```
727 Возвращает ChildOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1870720"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 728 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildOff()
```

AST · строки 728–728

```
728 Возвращает ChildOffIter(VMASK_.endOff(), this)
```

<a id="sym-1870721"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 729 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cbeginChildAll() const
```

AST · строки 729–729

```
729 Возвращает ChildAllCIter(VMASK_.beginDense(), this)
```

<a id="sym-1870722"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 730 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildAll() const
```

AST · строки 730–730

```
730 Возвращает ChildAllCIter(VMASK_.beginDense(), this)
```

<a id="sym-1870723"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 731 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginChildAll()
```

AST · строки 731–731

```
731 Возвращает ChildAllIter(VMASK_.beginDense(), this)
```

<a id="sym-1870724"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 733 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendChildOn() const
```

AST · строки 733–733

```
733 Возвращает ChildOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1870725"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 734 · function

```
ChildOnCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildOn() const
```

AST · строки 734–734

```
734 Возвращает ChildOnCIter(VMASK_.endOn(), this)
```

<a id="sym-1870726"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 735 · function

```
ChildOnIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildOn()
```

AST · строки 735–735

```
735 Возвращает ChildOnIter(VMASK_.endOn(), this)
```

<a id="sym-1870727"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 736 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendChildOff() const
```

AST · строки 736–736

```
736 Возвращает ChildOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1870728"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 737 · function

```
ChildOffCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildOff() const
```

AST · строки 737–737

```
737 Возвращает ChildOffCIter(VMASK_.endOff(), this)
```

<a id="sym-1870729"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 738 · function

```
ChildOffIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildOff()
```

AST · строки 738–738

```
738 Возвращает ChildOffIter(VMASK_.endOff(), this)
```

<a id="sym-1870730"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 739 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::cendChildAll() const
```

AST · строки 739–739

```
739 Возвращает ChildAllCIter(VMASK_.endDense(), this)
```

<a id="sym-1870731"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 740 · function

```
ChildAllCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildAll() const
```

AST · строки 740–740

```
740 Возвращает ChildAllCIter(VMASK_.endDense(), this)
```

<a id="sym-1870732"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 741 · function

```
ChildAllIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::endChildAll()
```

AST · строки 741–741

```
741 Возвращает ChildAllIter(VMASK_.endDense(), this)
```

<a id="sym-1870733"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::stealAttributeSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 751 · function

```
AttributeSet::UniquePtr openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::stealAttributeSet()
```

AST · строки 751–756

```
753 Объявляет — AttributeSet::UniquePtr ptr = std::make_unique<AttributeSet>();
754 Вызывает std::swap(ptr, mAttributeSet)
755 Возвращает ptr
```

<a id="sym-1870734"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::initializeAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 760 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::initializeAttributes(const Descriptor::Ptr & descriptor,const Index arrayLength,const AttributeArray::ScopedRegistryLock * lock)
```

AST · строки 760–771

```
763 Если (descriptor->size() != 1 || descriptor->find("P") == AttributeSet::INVALID_POS || descriptor->valueType(0) != typeNameAsString<Vec3f>())
767   Вызывает OPENVDB_THROW(IndexError, "Initializing attributes only allowed with one Vec3f position attribute.")
770 Вызывает mAttributeSet.reset(new AttributeSet(descriptor, arrayLength, lock))
```

<a id="sym-1870735"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::clearAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 775 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::clearAttributes(const bool updateValueMask,const AttributeArray::ScopedRegistryLock * lock)
```

AST · строки 775–787

```
778 Вызывает mAttributeSet.reset(new AttributeSet(*mAttributeSet, 0, lock))
782 Вызывает this->buffer().fill(ValueType(0))
786 Если (updateValueMask)
786   Вызывает this->setValuesOff()
```

<a id="sym-1870736"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::hasAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 791 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::hasAttribute(const size_t pos) const
```

AST · строки 791–794

```
793 Возвращает pos < mAttributeSet->size()
```

<a id="sym-1870737"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::hasAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 798 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::hasAttribute(const Name & attributeName) const
```

AST · строки 798–802

```
800 Объявляет — const size_t pos = mAttributeSet->find(attributeName);
801 Возвращает pos != AttributeSet::INVALID_POS
```

<a id="sym-1870738"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::appendAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 806 · function

```
AttributeArray::Ptr openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::appendAttribute(const Descriptor & expected,Descriptor::Ptr & replacement,const size_t pos,const Index strideOrTotalSize,const bool constantStride,const Metadata * metadata,const AttributeArray::ScopedRegistryLock * lock)
```

Возвращает результат mAttributeSet->appendAttribute с аргументами  expected, replacement, pos, strideOrTotalSize, constantStride, metadata, lock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–814

```
812 Возвращает mAttributeSet->appendAttribute( expected, replacement, pos, strideOrTotalSize, constantStride, metadata, lock)
```

<a id="sym-1870739"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::dropAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 818 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::dropAttributes(const std::vector<size_t> & pos,const Descriptor & expected,Descriptor::Ptr & replacement)
```

Передаёт управление mAttributeSet->dropAttributes с аргументами pos, expected, replacement. Сам вызов записан как отдельная инструкция.

AST · строки 818–822

```
821 Вызывает mAttributeSet->dropAttributes(pos, expected, replacement)
```

<a id="sym-1870740"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::reorderAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 826 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::reorderAttributes(const Descriptor::Ptr & replacement)
```

Передаёт управление mAttributeSet->reorderAttributes с аргументами replacement. Сам вызов записан как отдельная инструкция.

AST · строки 826–829

```
828 Вызывает mAttributeSet->reorderAttributes(replacement)
```

<a id="sym-1870741"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::renameAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 833 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::renameAttributes(const Descriptor & expected,Descriptor::Ptr & replacement)
```

Передаёт управление mAttributeSet->renameAttributes с аргументами expected, replacement. Сам вызов записан как отдельная инструкция.

AST · строки 833–836

```
835 Вызывает mAttributeSet->renameAttributes(expected, replacement)
```

<a id="sym-1870742"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::compactAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 840 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::compactAttributes()
```

AST · строки 840–846

```
842 Цикл — for (size_t i = 0; i < mAttributeSet->size(); i++)
843   Объявляет — AttributeArray* array = mAttributeSet->get(i);
844   Вызывает array->compact()
```

<a id="sym-1870743"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::replaceAttributeSet

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 850 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::replaceAttributeSet(AttributeSet * attributeSet,bool allowMismatchingDescriptors)
```

AST · строки 850–861

```
852 Если (!attributeSet)
853   Вызывает OPENVDB_THROW(ValueError, "Cannot replace with a null attribute set")
856 Если (!allowMismatchingDescriptors && mAttributeSet->descriptor() != attributeSet->descriptor())
857   Вызывает OPENVDB_THROW(ValueError, "Attribute set descriptors are not equal.")
860 Вызывает mAttributeSet.reset(attributeSet)
```

<a id="sym-1870744"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::resetDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 865 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::resetDescriptor(const Descriptor::Ptr & replacement)
```

Передаёт управление mAttributeSet->resetDescriptor с аргументами replacement. Сам вызов записан как отдельная инструкция.

AST · строки 865–868

```
867 Вызывает mAttributeSet->resetDescriptor(replacement)
```

<a id="sym-1870745"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsets

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 872 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsets(const std::vector<ValueType> & offsets,const bool updateValueMask)
```

AST с фрагментами · строки 872–883

```
874 Если (offsets.size() != LeafNodeType::NUM_VALUES)
875   Вызывает OPENVDB_THROW(ValueError, "Offset vector size doesn't match number of voxels.")
878 Цикл — for (Index index = 0; index < offsets.size(); ++index)
879   Вызывает setOffsetOnly(index, offsets[index])
882 Если (updateValueMask)
882   Вызывает this->updateValueMask()
```

<a id="sym-1870746"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::validateOffsets

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 887 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::validateOffsets() const
```

AST · строки 887–907

```
890 Цикл — for (Index index = 1; index < BaseLeaf::SIZE; ++index)
891   Если (this->getValue(index-1) > this->getValue(index))
892     Вызывает OPENVDB_THROW(ValueError, "Voxel offset values are not monotonically increasing")
897 Цикл — for (size_t attributeIndex = 1; attributeIndex < mAttributeSet->size(); ++attributeIndex )
898   Если (mAttributeSet->getConst(attributeIndex-1)->size() != mAttributeSet->getConst(attributeIndex)->size())
899     Вызывает OPENVDB_THROW(ValueError, "Attribute arrays have inconsistent length")
904 Если (mAttributeSet->size() > 0 && this->getValue(BaseLeaf::SIZE-1) != mAttributeSet->getConst(0)->size())
905   Вызывает OPENVDB_THROW(ValueError, "Last voxel offset value does not match attribute array length")
```

<a id="sym-1870747"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 911 · function

```
AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray(const size_t pos)
```

AST · строки 911–915

```
913 Если (pos >= mAttributeSet->size())
913   Вызывает OPENVDB_THROW(LookupError, "Attribute Out Of Range - " << pos)
914 Возвращает *mAttributeSet->get(pos)
```

<a id="sym-1870748"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 919 · function

```
const AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray(const size_t pos) const
```

AST · строки 919–923

```
921 Если (pos >= mAttributeSet->size())
921   Вызывает OPENVDB_THROW(LookupError, "Attribute Out Of Range - " << pos)
922 Возвращает *mAttributeSet->getConst(pos)
```

<a id="sym-1870749"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::constAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 927 · function

```
const AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::constAttributeArray(const size_t pos) const
```

Возвращает результат this->attributeArray с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–930

```
929 Возвращает this->attributeArray(pos)
```

<a id="sym-1870750"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 934 · function

```
AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray(const Name & attributeName)
```

AST · строки 934–939

```
936 Объявляет — const size_t pos = mAttributeSet->find(attributeName);
937 Если (pos == AttributeSet::INVALID_POS)
937   Вызывает OPENVDB_THROW(LookupError, "Attribute Not Found - " << attributeName)
938 Возвращает *mAttributeSet->get(pos)
```

<a id="sym-1870751"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 943 · function

```
const AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::attributeArray(const Name & attributeName) const
```

AST · строки 943–948

```
945 Объявляет — const size_t pos = mAttributeSet->find(attributeName);
946 Если (pos == AttributeSet::INVALID_POS)
946   Вызывает OPENVDB_THROW(LookupError, "Attribute Not Found - " << attributeName)
947 Возвращает *mAttributeSet->getConst(pos)
```

<a id="sym-1870752"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::constAttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 952 · function

```
const AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::constAttributeArray(const Name & attributeName) const
```

Возвращает результат this->attributeArray с аргументами attributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–955

```
954 Возвращает this->attributeArray(attributeName)
```

<a id="sym-1870753"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 959 · function

```
GroupHandle openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupHandle(const AttributeSet::Descriptor::GroupIndex & index) const
```

AST · строки 959–967

```
961 Объявляет — const AttributeArray& array = this->attributeArray(index.first);
962 Вызывает OPENVDB_ASSERT(isGroup(array))
964 Объявляет — const GroupAttributeArray& groupArray = GroupAttributeArray::cast(array);
966 Возвращает GroupHandle(groupArray, index.second)
```

<a id="sym-1870754"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 971 · function

```
GroupHandle openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupHandle(const Name & name) const
```

AST · строки 971–975

```
973 Объявляет — const AttributeSet::Descriptor::GroupIndex index = this->attributeSet().groupIndex(name);
974 Возвращает this->groupHandle(index)
```

<a id="sym-1870755"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupWriteHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 979 · function

```
GroupWriteHandle openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupWriteHandle(const AttributeSet::Descriptor::GroupIndex & index)
```

AST · строки 979–987

```
981 Объявляет — AttributeArray& array = this->attributeArray(index.first);
982 Вызывает OPENVDB_ASSERT(isGroup(array))
984 Объявляет — GroupAttributeArray& groupArray = GroupAttributeArray::cast(array);
986 Возвращает GroupWriteHandle(groupArray, index.second)
```

<a id="sym-1870756"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupWriteHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 991 · function

```
GroupWriteHandle openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupWriteHandle(const Name & name)
```

AST · строки 991–995

```
993 Объявляет — const AttributeSet::Descriptor::GroupIndex index = this->attributeSet().groupIndex(name);
994 Возвращает this->groupWriteHandle(index)
```

<a id="sym-1870757"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1000 · function

```
IndexIter<ValueIterT,FilterT> openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndex(const FilterT & filter) const
```

AST · строки 1000–1020

```
1004 Если (filter.state() == index::NONE)
1005   Возвращает IndexIter<ValueIterT, FilterT>(ValueIterT(), filter)
1010 Объявляет — FilterT newFilter(filter);
1011 Вызывает newFilter.reset(*this)
1013 Операция — using IterTraitsT = tree::IterTraits<LeafNodeType, ValueIterT>;
1017 Объявляет — ValueIterT valueIter = IterTraitsT::begin(*this);
1019 Возвращает IndexIter<ValueIterT, FilterT>(valueIter, newFilter)
```

<a id="sym-1870758"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1024 · function

```
ValueVoxelCIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginValueVoxel(const Coord & ijk) const
```

AST · строки 1024–1031

```
1026 Объявляет — const Index index = LeafNodeType::coordToOffset(ijk);
1027 Вызывает OPENVDB_ASSERT(index < BaseLeaf::SIZE)
1028 Объявляет — const ValueType end = this->getValue(index);
1029 Объявляет — const ValueType start = (index == 0) ? ValueType(0) : this->getValue(index - 1);
1030 Возвращает ValueVoxelCIter(start, end)
```

<a id="sym-1870759"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1035 · function

```
PointDataLeafNode<T,Log2Dim>::IndexVoxelIter openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexVoxel(const Coord & ijk) const
```

AST · строки 1035–1039

```
1037 Объявляет — ValueVoxelCIter iter = this->beginValueVoxel(ijk);
1038 Возвращает IndexVoxelIter(iter, NullFilter())
```

<a id="sym-1870760"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexVoxel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1044 · function

```
IndexIter<ValueVoxelCIter,FilterT> openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::beginIndexVoxel(const Coord & ijk,const FilterT & filter) const
```

AST · строки 1044–1050

```
1046 Объявляет — ValueVoxelCIter iter = this->beginValueVoxel(ijk);
1047 Объявляет — FilterT newFilter(filter);
1048 Вызывает newFilter.reset(*this)
1049 Возвращает IndexIter<ValueVoxelCIter, FilterT>(iter, newFilter)
```

<a id="sym-1870761"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::pointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1054 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::pointCount() const
```

Возвращает результат this->getLastValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1057

```
1056 Возвращает this->getLastValue()
```

<a id="sym-1870762"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::onPointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1061 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::onPointCount() const
```

AST · строки 1061–1066

```
1063 Если (this->isEmpty())
1063   Возвращает 0
1064 Иначе
1064   Если (this->isDense())
1064     Возвращает this->pointCount()
1065 Возвращает iterCount(this->beginIndexOn())
```

<a id="sym-1870763"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::offPointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1070 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::offPointCount() const
```

AST · строки 1070–1075

```
1072 Если (this->isEmpty())
1072   Возвращает this->pointCount()
1073 Иначе
1073   Если (this->isDense())
1073     Возвращает 0
1074 Возвращает iterCount(this->beginIndexOff())
```

<a id="sym-1870764"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupPointCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1079 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::groupPointCount(const Name & groupName) const
```

AST · строки 1079–1090

```
1081 Если (!this->attributeSet().descriptor().hasGroup(groupName))
1082   Возвращает Index64(0)
1084 Объявляет — GroupFilter filter(groupName, this->attributeSet());
1085 Если (filter.state() == index::ALL)
1086   Возвращает this->pointCount()
1087 Иначе
1088   Возвращает iterCount(this->beginIndexAll(filter))
```

<a id="sym-1870765"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::updateValueMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1094 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::updateValueMask()
```

AST · строки 1094–1102

```
1096 Объявляет — ValueType start = 0, end = 0;
1097 Цикл — for (Index n = 0; n < LeafNodeType::NUM_VALUES; n++)
1098   Записывает в end значение this->getValue(n)
1099   Вызывает this->setValueMask(n, (end - start) > 0)
1100   Записывает в start значение end
```

<a id="sym-1870766"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsetOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1106 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsetOn(Index offset,const ValueType & val)
```

AST · строки 1106–1110

```
1108 Вызывает this->buffer().setValue(offset, val)
1109 Вызывает this->setValueMaskOn(offset)
```

<a id="sym-1870767"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsetOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1114 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::setOffsetOnly(Index offset,const ValueType & val)
```

AST · строки 1114–1117

```
1116 Вызывает this->buffer().setValue(offset, val)
```

<a id="sym-1870768"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1121 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readTopology(std::istream & is,bool fromHalf)
```

Передаёт управление BaseLeaf::readTopology с аргументами is, fromHalf. Сам вызов записан как отдельная инструкция.

AST · строки 1121–1124

```
1123 Вызывает BaseLeaf::readTopology(is, fromHalf)
```

<a id="sym-1870769"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeTopology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1128 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeTopology(std::ostream & os,bool toHalf) const
```

Передаёт управление BaseLeaf::writeTopology с аргументами os, toHalf. Сам вызов записан как отдельная инструкция.

AST · строки 1128–1131

```
1130 Вызывает BaseLeaf::writeTopology(os, toHalf)
```

<a id="sym-1870770"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::buffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1135 · function

```
Index openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::buffers() const
```

AST · строки 1135–1143

```
1137 Возвращает Index( /*voxel buffer sizes*/ 1 + /*voxel buffers*/ 1 + /*attribute metadata*/ 1 + /*attribute uniform values*/ mAttributeSet->size() + /*attribute buffers*/ mAttributeSet->size() + /*cleanup*/ 1)
```

<a id="sym-1870771"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1147 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers(std::istream & is,bool fromHalf)
```

AST · строки 1147–1150

```
1149 Вызывает this->readBuffers(is, CoordBBox::inf(), fromHalf)
```

<a id="sym-1870772"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1154 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers(std::istream & is,const CoordBBox &,bool fromHalf)
```

AST · строки 1154–1326

```
1156 Операция — struct Local { static void destroyPagedStream(const io::StreamMetadata::AuxDataMap& auxData, const Index index) { // if paged stream exists, delete it std::string key("paged:" + std::to_string(index)); auto it = auxData.find(key); if (it != auxData.end()) { (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(it); } } static compression::PagedInputStream& getOrInsertPagedStream( const io::StreamMetadata::AuxDataMap& auxData, const Index index) { std::string key("paged:" + std::to_string(index)); auto it = auxData.find(key); if (it != auxData.end()) { return *(std::any_cast<compression::PagedInputStream::Ptr>(it->second)); } else { compression::PagedInputStream::Ptr pagedStream = std::make_shared<compression::PagedInputStream>(); (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[key] = pagedStream; return *pagedStream; } } static bool hasMatchingDescriptor(const io::StreamMetadata::AuxDataMap& auxData) { std::string matchingKey("hasMatchingDescriptor"); auto itMatching = auxData.find(matchingKey); return itMatching != auxData.end(); } static void clearMatchingDescriptor(const io::StreamMetadata::AuxDataMap& auxData) { std::string matchingKey("hasMatchingDescriptor"); std::string descriptorKey("descriptorPtr"); auto itMatching = auxData.find(matchingKey); auto itDescriptor = auxData.find(descriptorKey); if (itMatching != auxData.end()) (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(itMatching); if (itDescriptor != auxData.end()) (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(itDescriptor); } static void insertDescriptor( const io::StreamMetadata::AuxDataMap& auxData, const Descriptor::Ptr descriptor) { std::string descriptorKey("descriptorPtr"); std::string matchingKey("hasMatchingDescriptor"); auto itMatching = auxData.find(matchingKey); if (itMatching == auxData.end()) { // if matching bool is not found, insert "true" and the descriptor (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[matchingKey] = true; (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[descriptorKey] = descriptor; } } static AttributeSet::Descriptor::Ptr retrieveMatchingDescriptor(const io::StreamMetadata::AuxDataMap& auxData) { std::string descriptorKey("descriptorPtr"); auto itDescriptor = auxData.find(descriptorKey); OPENVDB_ASSERT(itDescriptor != auxData.end()); const Descriptor::Ptr descriptor = std::any_cast<AttributeSet::Descriptor::Ptr>(itDescriptor->second); return descriptor; } }
1223 Объявляет — const io::StreamMetadata::Ptr meta = io::getStreamMetadataPtr(is);
1225 Если (!meta)
1226   Вызывает OPENVDB_THROW(IoError, "Cannot read in a PointDataLeaf without StreamMetadata.")
1229 Объявляет — const Index pass(static_cast<uint16_t>(meta->pass()));
1230 Объявляет — const Index maximumPass(static_cast<uint16_t>(meta->pass() >> 16));
1232 Объявляет — const Index attributes = (maximumPass - 4) / 2;
1234 Если (pass == 0)
1236   Вызывает is.read(reinterpret_cast<char*>(&mVoxelBufferSize), sizeof(uint16_t))
1237   Вызывает Local::clearMatchingDescriptor(meta->auxData())
1239 Иначе
1239   Если (pass == 1)
1241     Если (Local::hasMatchingDescriptor(meta->auxData()))
1242       Объявляет — AttributeSet::Descriptor::Ptr descriptor = Local::retrieveMatchingDescriptor(meta->auxData());
1243       Вызывает mAttributeSet->resetDescriptor(descriptor, /*allowMismatchingDescriptors=*/true)
1245     Иначе
1246       Объявляет — uint8_t header;
1247       Вызывает is.read(reinterpret_cast<char*>(&header), sizeof(uint8_t))
1248       Вызывает mAttributeSet->readDescriptor(is)
1249       Если (header & uint8_t(1))
1250         Объявляет — AttributeSet::DescriptorPtr descriptor = mAttributeSet->descriptorPtr();
1251         Вызывает Local::insertDescriptor(meta->auxData(), descriptor)
1255       Если (header & uint8_t(2))
1256         Объявляет — uint64_t bytesToSkip;
1257         Вызывает is.read(reinterpret_cast<char*>(&bytesToSkip), sizeof(uint64_t))
1258         Если (bytesToSkip > uint64_t(0))
1259           Объявляет — auto metadata = io::getStreamMetadataPtr(is);
1260           Если (metadata && metadata->seekable())
1261             Вызывает is.seekg(bytesToSkip, std::ios_base::cur)
1263           Иначе
1264             Объявляет — std::vector<uint8_t> tempData(bytesToSkip);
1265             Вызывает is.read(reinterpret_cast<char*>(&tempData[0]), bytesToSkip)
1270       Если (header > uint8_t(3))
1271         Вызывает OPENVDB_THROW(IoError, "Unrecognised header flags in PointDataLeafNode")
1274     Вызывает mAttributeSet->readMetadata(is)
1276   Иначе
1276     Если (pass < (attributes + 2))
1278       Объявляет — const size_t attributeIndex = pass - 2;
1279       Объявляет — AttributeArray* array = attributeIndex < mAttributeSet->size() ? mAttributeSet->get(attributeIndex) : nullptr;
1281       Если (array)
1282         Объявляет — compression::PagedInputStream& pagedStream = Local::getOrInsertPagedStream(meta->auxData(), static_cast<Index>(attributeIndex));
1284         Вызывает pagedStream.setInputStream(is)
1285         Вызывает pagedStream.setSizeOnly(true)
1286         Вызывает array->readPagedBuffers(pagedStream)
1289     Иначе
1289       Если (pass == attributes + 2)
1292         Объявляет — const Index passValue(meta->pass());
1295         Объявляет — io::StreamMetadata& nonConstMeta = const_cast<io::StreamMetadata&>(*meta);
1296         Вызывает nonConstMeta.setPass(mVoxelBufferSize)
1299         Вызывает BaseLeaf::readBuffers(is, fromHalf)
1302         Вызывает nonConstMeta.setPass(passValue)
1304       Иначе
1304         Если (pass < (attributes*2 + 3))
1306           Объявляет — const Index attributeIndex = pass - attributes - 3;
1307           Объявляет — AttributeArray* array = attributeIndex < mAttributeSet->size() ? mAttributeSet->get(attributeIndex) : nullptr;
1309           Если (array)
1310             Объявляет — compression::PagedInputStream& pagedStream = Local::getOrInsertPagedStream(meta->auxData(), attributeIndex);
1312             Вызывает pagedStream.setInputStream(is)
1313             Вызывает pagedStream.setSizeOnly(false)
1314             Вызывает array->readPagedBuffers(pagedStream)
1317           Если (pass > attributes + 3)
1318             Вызывает Local::destroyPagedStream(meta->auxData(), attributeIndex-1)
1321         Иначе
1321           Если (pass < buffers())
1323             Объявляет — const Index attributeIndex = pass - attributes - 4;
1324             Вызывает Local::destroyPagedStream(meta->auxData(), attributeIndex)
```

<a id="sym-1870773"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::destroyPagedStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1158 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::destroyPagedStream(const io::StreamMetadata::AuxDataMap & auxData,const Index index)
```

AST · строки 1158–1166

```
1161 Объявляет — std::string key("paged:" + std::to_string(index));
1162 Объявляет — auto it = auxData.find(key);
1163 Если (it != auxData.end())
1164   Вызывает (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(it)
```

<a id="sym-1870774"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::getOrInsertPagedStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1168 · function

```
compression::PagedInputStream & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::getOrInsertPagedStream(const io::StreamMetadata::AuxDataMap & auxData,const Index index)
```

Границы Ctags · строки 1168–1181

```
1171 Объявляет — std::string key("paged:" + std::to_string(index));
1172 Объявляет — auto it = auxData.find(key);
1173 Если (it != auxData.end())
1174   Возвращает *(std::any_cast<compression::PagedInputStream::Ptr>(it->second))
1176 Иначе
1177   Объявляет — compression::PagedInputStream::Ptr pagedStream = std::make_shared<compression::PagedInputStream>();
1178   Записывает в (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[key] значение pagedStream
1179   Возвращает *pagedStream
```

<a id="sym-1870775"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::hasMatchingDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1183 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::hasMatchingDescriptor(const io::StreamMetadata::AuxDataMap & auxData)
```

AST · строки 1183–1188

```
1185 Объявляет — std::string matchingKey("hasMatchingDescriptor");
1186 Объявляет — auto itMatching = auxData.find(matchingKey);
1187 Возвращает itMatching != auxData.end()
```

<a id="sym-1870776"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::clearMatchingDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1190 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::clearMatchingDescriptor(const io::StreamMetadata::AuxDataMap & auxData)
```

AST · строки 1190–1198

```
1192 Объявляет — std::string matchingKey("hasMatchingDescriptor");
1193 Объявляет — std::string descriptorKey("descriptorPtr");
1194 Объявляет — auto itMatching = auxData.find(matchingKey);
1195 Объявляет — auto itDescriptor = auxData.find(descriptorKey);
1196 Если (itMatching != auxData.end())
1196   Вызывает (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(itMatching)
1197 Если (itDescriptor != auxData.end())
1197   Вызывает (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(itDescriptor)
```

<a id="sym-1870777"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::insertDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1200 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::insertDescriptor(const io::StreamMetadata::AuxDataMap & auxData,const Descriptor::Ptr descriptor)
```

AST · строки 1200–1211

```
1203 Объявляет — std::string descriptorKey("descriptorPtr");
1204 Объявляет — std::string matchingKey("hasMatchingDescriptor");
1205 Объявляет — auto itMatching = auxData.find(matchingKey);
1206 Если (itMatching == auxData.end())
1208   Записывает в (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[matchingKey] значение true
1209   Записывает в (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[descriptorKey] значение descriptor
```

<a id="sym-1870778"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::retrieveMatchingDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1213 · function

```
AttributeSet::Descriptor::Ptr openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::readBuffers::Local::retrieveMatchingDescriptor(const io::StreamMetadata::AuxDataMap & auxData)
```

AST · строки 1213–1220

```
1215 Объявляет — std::string descriptorKey("descriptorPtr");
1216 Объявляет — auto itDescriptor = auxData.find(descriptorKey);
1217 Вызывает OPENVDB_ASSERT(itDescriptor != auxData.end())
1218 Объявляет — const Descriptor::Ptr descriptor = std::any_cast<AttributeSet::Descriptor::Ptr>(itDescriptor->second);
1219 Возвращает descriptor
```

<a id="sym-1870779"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1330 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers(std::ostream & os,bool toHalf) const
```

AST · строки 1330–1516

```
1332 Операция — struct Local { static void destroyPagedStream(const io::StreamMetadata::AuxDataMap& auxData, const Index index) { // if paged stream exists, flush and delete it std::string key("paged:" + std::to_string(index)); auto it = auxData.find(key); if (it != auxData.end()) { compression::PagedOutputStream& stream = *(std::any_cast<compression::PagedOutputStream::Ptr>(it->second)); stream.flush(); (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(it); } } static compression::PagedOutputStream& getOrInsertPagedStream( const io::StreamMetadata::AuxDataMap& auxData, const Index index) { std::string key("paged:" + std::to_string(index)); auto it = auxData.find(key); if (it != auxData.end()) { return *(std::any_cast<compression::PagedOutputStream::Ptr>(it->second)); } else { compression::PagedOutputStream::Ptr pagedStream = std::make_shared<compression::PagedOutputStream>(); (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[key] = pagedStream; return *pagedStream; } } static void insertDescriptor( const io::StreamMetadata::AuxDataMap& auxData, const Descriptor::Ptr descriptor) { std::string descriptorKey("descriptorPtr"); std::string matchingKey("hasMatchingDescriptor"); auto itMatching = auxData.find(matchingKey); auto itDescriptor = auxData.find(descriptorKey); if (itMatching == auxData.end()) { // if matching bool is not found, insert "true" and the descriptor (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[matchingKey] = true; OPENVDB_ASSERT(itDescriptor == auxData.end()); (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[descriptorKey] = descriptor; } else { // if matching bool is found and is false, early exit (a previous descriptor did not match) bool matching = std::any_cast<bool>(itMatching->second); if (!matching) return; OPENVDB_ASSERT(itDescriptor != auxData.end()); // if matching bool is true, check whether the existing descriptor matches the current one and set // matching bool to false if not const Descriptor::Ptr existingDescriptor = std::any_cast<AttributeSet::Descriptor::Ptr>(itDescriptor->second); if (*existingDescriptor != *descriptor) { (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[matchingKey] = false; } } } static bool hasMatchingDescriptor(const io::StreamMetadata::AuxDataMap& auxData) { std::string matchingKey("hasMatchingDescriptor"); auto itMatching = auxData.find(matchingKey); // if matching key is not found, no matching descriptor if (itMatching == auxData.end()) return false; // if matching key is found and is false, no matching descriptor if (!std::any_cast<bool>(itMatching->second)) return false; return true; } static AttributeSet::Descriptor::Ptr retrieveMatchingDescriptor(const io::StreamMetadata::AuxDataMap& auxData) { std::string descriptorKey("descriptorPtr"); auto itDescriptor = auxData.find(descriptorKey); // if matching key is true, however descriptor is not found, it has already been retrieved if (itDescriptor == auxData.end()) return nullptr; // otherwise remove it and return it const Descriptor::Ptr descriptor = std::any_cast<AttributeSet::Descriptor::Ptr>(itDescriptor->second); (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(itDescriptor); return descriptor; } static void clearMatchingDescriptor(const io::StreamMetadata::AuxDataMap& auxData) { std::string matchingKey("hasMatchingDescriptor"); std::string descriptorKey("descriptorPtr"); auto itMatching = auxData.find(matchingKey); auto itDescriptor = auxData.find(descriptorKey); if (itMatching != auxData.end()) (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(itMatching); if (itDescriptor != auxData.end()) (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(itDescriptor); } }
1422 Объявляет — const io::StreamMetadata::Ptr meta = io::getStreamMetadataPtr(os);
1424 Если (!meta)
1425   Вызывает OPENVDB_THROW(IoError, "Cannot write out a PointDataLeaf without StreamMetadata.")
1428 Объявляет — const Index pass(static_cast<uint16_t>(meta->pass()));
1433 Если (meta->countingPasses())
1434   Объявляет — const Index requiredPasses = this->buffers();
1435   Если (requiredPasses > pass)
1436     Вызывает meta->setPass(requiredPasses)
1438   Завершает вызов без значения
1441 Объявляет — const Index maximumPass(static_cast<uint16_t>(meta->pass() >> 16));
1442 Объявляет — const Index attributes = (maximumPass - 4) / 2;
1444 Если (pass == 0)
1446   Вызывает io::writeCompressedValuesSize(os, this->buffer().data(), SIZE)
1448   Вызывает Local::insertDescriptor(meta->auxData(), mAttributeSet->descriptorPtr())
1450 Иначе
1450   Если (pass == 1)
1452     Объявляет — bool matchingDescriptor = Local::hasMatchingDescriptor(meta->auxData());
1453     Если (matchingDescriptor)
1454       Объявляет — AttributeSet::Descriptor::Ptr descriptor = Local::retrieveMatchingDescriptor(meta->auxData());
1455       Если (descriptor)
1457         Объявляет — uint8_t header(1);
1458         Вызывает os.write(reinterpret_cast<const char*>(&header), sizeof(uint8_t))
1459         Вызывает mAttributeSet->writeDescriptor(os, /*transient=*/false)
1462     Иначе
1464       Объявляет — uint8_t header(0);
1465       Вызывает os.write(reinterpret_cast<const char*>(&header), sizeof(uint8_t))
1466       Вызывает mAttributeSet->writeDescriptor(os, /*transient=*/false)
1468     Вызывает mAttributeSet->writeMetadata(os, /*transient=*/false, /*paged=*/true)
1470   Иначе
1470     Если (pass < attributes + 2)
1472       Объявляет — const Index attributeIndex = pass - 2;
1474       Если (pass > 2)
1475         Вызывает Local::destroyPagedStream(meta->auxData(), attributeIndex-1)
1477       Объявляет — const AttributeArray* array = attributeIndex < mAttributeSet->size() ? mAttributeSet->getConst(attributeIndex) : nullptr;
1479       Если (array)
1480         Объявляет — compression::PagedOutputStream& pagedStream = Local::getOrInsertPagedStream(meta->auxData(), attributeIndex);
1482         Вызывает pagedStream.setOutputStream(os)
1483         Вызывает pagedStream.setSizeOnly(true)
1484         Вызывает array->writePagedBuffers(pagedStream, /*outputTransient*/false)
1487     Иначе
1487       Если (pass == attributes + 2)
1488         Объявляет — const Index attributeIndex = pass - 3;
1489         Вызывает Local::destroyPagedStream(meta->auxData(), attributeIndex)
1491         Вызывает BaseLeaf::writeBuffers(os, toHalf)
1493       Иначе
1493         Если (pass < (attributes*2 + 3))
1495           Объявляет — const Index attributeIndex = pass - attributes - 3;
1497           Если (pass > attributes + 2)
1498             Вызывает Local::destroyPagedStream(meta->auxData(), attributeIndex-1)
1500           Объявляет — const AttributeArray* array = attributeIndex < mAttributeSet->size() ? mAttributeSet->getConst(attributeIndex) : nullptr;
1502           Если (array)
1503             Объявляет — compression::PagedOutputStream& pagedStream = Local::getOrInsertPagedStream(meta->auxData(), attributeIndex);
1505             Вызывает pagedStream.setOutputStream(os)
1506             Вызывает pagedStream.setSizeOnly(false)
1507             Вызывает array->writePagedBuffers(pagedStream, /*outputTransient*/false)
1510         Иначе
1510           Если (pass < buffers())
1511             Вызывает Local::clearMatchingDescriptor(meta->auxData())
1513             Объявляет — const Index attributeIndex = pass - attributes - 4;
1514             Вызывает Local::destroyPagedStream(meta->auxData(), attributeIndex)
```

<a id="sym-1870780"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::destroyPagedStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1334 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::destroyPagedStream(const io::StreamMetadata::AuxDataMap & auxData,const Index index)
```

AST · строки 1334–1344

```
1337 Объявляет — std::string key("paged:" + std::to_string(index));
1338 Объявляет — auto it = auxData.find(key);
1339 Если (it != auxData.end())
1340   Объявляет — compression::PagedOutputStream& stream = *(std::any_cast<compression::PagedOutputStream::Ptr>(it->second));
1341   Вызывает stream.flush()
1342   Вызывает (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(it)
```

<a id="sym-1870781"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::getOrInsertPagedStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1346 · function

```
compression::PagedOutputStream & openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::getOrInsertPagedStream(const io::StreamMetadata::AuxDataMap & auxData,const Index index)
```

Границы Ctags · строки 1346–1359

```
1349 Объявляет — std::string key("paged:" + std::to_string(index));
1350 Объявляет — auto it = auxData.find(key);
1351 Если (it != auxData.end())
1352   Возвращает *(std::any_cast<compression::PagedOutputStream::Ptr>(it->second))
1354 Иначе
1355   Объявляет — compression::PagedOutputStream::Ptr pagedStream = std::make_shared<compression::PagedOutputStream>();
1356   Записывает в (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[key] значение pagedStream
1357   Возвращает *pagedStream
```

<a id="sym-1870782"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::insertDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1361 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::insertDescriptor(const io::StreamMetadata::AuxDataMap & auxData,const Descriptor::Ptr descriptor)
```

AST · строки 1361–1386

```
1364 Объявляет — std::string descriptorKey("descriptorPtr");
1365 Объявляет — std::string matchingKey("hasMatchingDescriptor");
1366 Объявляет — auto itMatching = auxData.find(matchingKey);
1367 Объявляет — auto itDescriptor = auxData.find(descriptorKey);
1368 Если (itMatching == auxData.end())
1370   Записывает в (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[matchingKey] значение true
1371   Вызывает OPENVDB_ASSERT(itDescriptor == auxData.end())
1372   Записывает в (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[descriptorKey] значение descriptor
1374 Иначе
1376   Объявляет — bool matching = std::any_cast<bool>(itMatching->second);
1377   Если (!matching)
1377     Завершает вызов без значения
1378   Вызывает OPENVDB_ASSERT(itDescriptor != auxData.end())
1381   Объявляет — const Descriptor::Ptr existingDescriptor = std::any_cast<AttributeSet::Descriptor::Ptr>(itDescriptor->second);
1382   Если (*existingDescriptor != *descriptor)
1383     Записывает в (const_cast<io::StreamMetadata::AuxDataMap&>(auxData))[matchingKey] значение false
```

<a id="sym-1870783"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::hasMatchingDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1388 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::hasMatchingDescriptor(const io::StreamMetadata::AuxDataMap & auxData)
```

AST · строки 1388–1397

```
1390 Объявляет — std::string matchingKey("hasMatchingDescriptor");
1391 Объявляет — auto itMatching = auxData.find(matchingKey);
1393 Если (itMatching == auxData.end())
1393   Возвращает false
1395 Если (!std::any_cast<bool>(itMatching->second))
1395   Возвращает false
1396 Возвращает true
```

<a id="sym-1870784"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::retrieveMatchingDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1399 · function

```
AttributeSet::Descriptor::Ptr openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::retrieveMatchingDescriptor(const io::StreamMetadata::AuxDataMap & auxData)
```

AST · строки 1399–1409

```
1401 Объявляет — std::string descriptorKey("descriptorPtr");
1402 Объявляет — auto itDescriptor = auxData.find(descriptorKey);
1404 Если (itDescriptor == auxData.end())
1404   Возвращает nullptr
1406 Объявляет — const Descriptor::Ptr descriptor = std::any_cast<AttributeSet::Descriptor::Ptr>(itDescriptor->second);
1407 Вызывает (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(itDescriptor)
1408 Возвращает descriptor
```

<a id="sym-1870785"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::clearMatchingDescriptor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1411 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::writeBuffers::Local::clearMatchingDescriptor(const io::StreamMetadata::AuxDataMap & auxData)
```

AST · строки 1411–1419

```
1413 Объявляет — std::string matchingKey("hasMatchingDescriptor");
1414 Объявляет — std::string descriptorKey("descriptorPtr");
1415 Объявляет — auto itMatching = auxData.find(matchingKey);
1416 Объявляет — auto itDescriptor = auxData.find(descriptorKey);
1417 Если (itMatching != auxData.end())
1417   Вызывает (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(itMatching)
1418 Если (itDescriptor != auxData.end())
1418   Вызывает (const_cast<io::StreamMetadata::AuxDataMap&>(auxData)).erase(itDescriptor)
```

<a id="sym-1870786"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1520 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::memUsage() const
```

AST · строки 1520–1523

```
1522 Возвращает BaseLeaf::memUsage() + mAttributeSet->memUsage()
```

<a id="sym-1870787"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1527 · function

```
Index64 openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::memUsageIfLoaded() const
```

AST · строки 1527–1530

```
1529 Возвращает BaseLeaf::memUsageIfLoaded() + mAttributeSet->memUsageIfLoaded()
```

<a id="sym-1870788"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::evalActiveBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1534 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::evalActiveBoundingBox(CoordBBox & bbox,bool visitVoxels) const
```

Передаёт управление BaseLeaf::evalActiveBoundingBox с аргументами bbox, visitVoxels. Сам вызов записан как отдельная инструкция.

AST · строки 1534–1537

```
1536 Вызывает BaseLeaf::evalActiveBoundingBox(bbox, visitVoxels)
```

<a id="sym-1870789"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::getNodeBoundingBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1541 · function

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::getNodeBoundingBox() const
```

Возвращает результат BaseLeaf::getNodeBoundingBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1541–1544

```
1543 Возвращает BaseLeaf::getNodeBoundingBox()
```

<a id="sym-1870790"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1548 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::fill(const CoordBBox & bbox,const ValueType & value,bool active)
```

AST · строки 1548–1566

```
1550 Если (!this->allocate())
1550   Завершает вызов без значения
1552 Вызывает this->assertNonModifiableUnlessZero(value)
1556 Цикл — for (Int32 x = bbox.min().x(); x <= bbox.max().x(); ++x)
1557   Объявляет — const Index offsetX = (x & (DIM-1u)) << 2*Log2Dim;
1558   Цикл — for (Int32 y = bbox.min().y(); y <= bbox.max().y(); ++y)
1559     Объявляет — const Index offsetXY = offsetX + ((y & (DIM-1u)) << Log2Dim);
1560     Цикл — for (Int32 z = bbox.min().z(); z <= bbox.max().z(); ++z)
1561       Объявляет — const Index offset = offsetXY + (z & (DIM-1u));
1562       Вызывает this->setValueMask(offset, active)
```

<a id="sym-1870791"></a>

## openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1570 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::PointDataLeafNode::fill(const ValueType & value,bool active)
```

AST · строки 1570–1578

```
1572 Вызывает this->assertNonModifiableUnlessZero(value)
1576 Если (active)
1576   Вызывает this->setValuesOn()
1577 Иначе
1577   Вызывает this->setValuesOff()
```

<a id="sym-1870792"></a>

## openvdb::OPENVDB_VERSION_NAME::points::makeDescriptorUnique

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1586 · function

```
AttributeSet::Descriptor::Ptr openvdb::OPENVDB_VERSION_NAME::points::makeDescriptorUnique(PointDataTreeT & tree)
```

AST · строки 1586–1598

```
1588 Объявляет — auto leafIter = tree.beginLeaf();
1589 Если (!leafIter)
1589   Возвращает nullptr
1591 Объявляет — const AttributeSet::Descriptor& descriptor = leafIter->attributeSet().descriptor();
1592 Объявляет — auto newDescriptor = std::make_shared<AttributeSet::Descriptor>(descriptor);
1593 Цикл — for (; leafIter; ++leafIter)
1594   Вызывает leafIter->resetDescriptor(newDescriptor)
1597 Возвращает newDescriptor
```

<a id="sym-1870793"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setStreamingMode

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1603 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::setStreamingMode(PointDataTreeT & tree,bool on)
```

AST · строки 1603–1611

```
1605 Объявляет — auto leafIter = tree.beginLeaf();
1606 Цикл — for (; leafIter; ++leafIter)
1607   Цикл — for (size_t i = 0; i < leafIter->attributeSet().size(); i++)
1608     Вызывает leafIter->attributeArray(i).setStreaming(on)
```

<a id="sym-1870794"></a>

## openvdb::OPENVDB_VERSION_NAME::points::prefetch

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1616 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::prefetch(PointDataTreeT & tree,bool position,bool otherAttributes)
```

AST · строки 1616–1655

```
1621 Объявляет — auto leaf = tree.cbeginLeaf();
1622 Если (!leaf)
1622   Завершает вызов без значения
1624 Объявляет — const auto& attributeSet = leaf->attributeSet();
1628 Цикл — for ( ; leaf; ++leaf)
1629   Вызывает leaf->buffer().data()
1634 Объявляет — size_t positionIndex = attributeSet.find("P");
1636 Если (position && positionIndex != AttributeSet::INVALID_POS)
1637   Цикл — for (leaf = tree.cbeginLeaf(); leaf; ++leaf)
1638     Вызывает OPENVDB_ASSERT(leaf->hasAttribute(positionIndex))
1639     Вызывает leaf->constAttributeArray(positionIndex).loadData()
1645 Если (otherAttributes)
1646   Объявляет — const size_t attributes = attributeSet.size();
1647   Цикл — for (size_t attributeIndex = 0; attributeIndex < attributes; attributeIndex++)
1648     Если (attributeIndex == positionIndex)
1648       Переходит к следующей итерации — continue;
1649     Цикл — for (leaf = tree.cbeginLeaf(); leaf; ++leaf)
1650       Вызывает OPENVDB_ASSERT(leaf->hasAttribute(attributeIndex))
1651       Вызывает leaf->constAttributeArray(attributeIndex).loadData()
```

<a id="sym-1870795"></a>

## openvdb::OPENVDB_VERSION_NAME::points::internal::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1663 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::internal::initialize()
```

Комментарий исходника

```
@brief Global registration of point data-related types
@note This is called from @c openvdb::initialize, so there is
no need to call it directly.
```

<a id="sym-1870796"></a>

## openvdb::OPENVDB_VERSION_NAME::points::internal::uninitialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDataGrid.h, строка 1668 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::internal::uninitialize()
```

Комментарий исходника

```
@brief Global deregistration of point data-related types
@note This is called from @c openvdb::uninitialize, so there is
no need to call it directly.
```

<a id="sym-1870797"></a>

## openvdb::OPENVDB_VERSION_NAME::points::deleteFromGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDelete.h, строка 46 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::deleteFromGroups(PointDataTreeT & pointTree,const std::vector<std::string> & groups,bool invert=false,bool drop=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871032)

<a id="sym-1870798"></a>

## openvdb::OPENVDB_VERSION_NAME::points::deleteFromGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointDelete.h, строка 66 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::deleteFromGroup(PointDataTreeT & pointTree,const std::string & group,bool invert=false,bool drop=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871033)

<a id="sym-1870799"></a>

## openvdb::OPENVDB_VERSION_NAME::points::deleteMissingPointGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointGroup.h, строка 38 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::deleteMissingPointGroups(std::vector<std::string> & groups,const AttributeSet::Descriptor & descriptor)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871042)

Комментарий исходника

```
@brief Delete any group that is not present in the Descriptor.

@param groups        the vector of group names.
@param descriptor    the descriptor that holds the group map.
```

<a id="sym-1870800"></a>

## openvdb::OPENVDB_VERSION_NAME::points::appendGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointGroup.h, строка 46 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::appendGroup(PointDataTreeT & tree,const Name & group)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871043)

Комментарий исходника

```
@brief Appends a new empty group to the VDB tree.

@param tree          the PointDataTree to be appended to.
@param group         name of the new group.
```

<a id="sym-1870801"></a>

## openvdb::OPENVDB_VERSION_NAME::points::appendGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointGroup.h, строка 54 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::appendGroups(PointDataTreeT & tree,const std::vector<Name> & groups)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871045)

Комментарий исходника

```
@brief Appends new empty groups to the VDB tree.

@param tree          the PointDataTree to be appended to.
@param groups        names of the new groups.
```

<a id="sym-1870802"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointGroup.h, строка 64 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::dropGroup(PointDataTreeT & tree,const Name & group,const bool compact=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871046)

Комментарий исходника

```
@brief Drops an existing group from the VDB tree.

@param tree          the PointDataTree to be dropped from.
@param group         name of the group.
@param compact       compact attributes if possible to reduce memory - if dropping
more than one group, compacting once at the end will be faster
```

<a id="sym-1870803"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointGroup.h, строка 73 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::dropGroups(PointDataTreeT & tree,const std::vector<Name> & groups)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871047)

Комментарий исходника

```
@brief Drops existing groups from the VDB tree, the tree is compacted after dropping.

@param tree          the PointDataTree to be dropped from.
@param groups        names of the groups.
```

<a id="sym-1870804"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointGroup.h, строка 80 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::dropGroups(PointDataTreeT & tree)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871048)

Комментарий исходника

```
@brief Drops all existing groups from the VDB tree, the tree is compacted after dropping.

@param tree          the PointDataTree to be dropped from.
```

<a id="sym-1870805"></a>

## openvdb::OPENVDB_VERSION_NAME::points::compactGroups

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointGroup.h, строка 86 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::compactGroups(PointDataTreeT & tree)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871049)

Комментарий исходника

```
@brief Compacts existing groups of a VDB Tree to use less memory if possible.

@param tree          the PointDataTree to be compacted.
```

<a id="sym-1870806"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointGroup.h, строка 98 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::setGroup(PointDataTreeT & tree,const PointIndexTreeT & indexTree,const std::vector<short> & membership,const Name & group,const bool remove=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871050)

Комментарий исходника

```
@brief Sets group membership from a PointIndexTree-ordered vector.

@param tree          the PointDataTree.
@param indexTree     the PointIndexTree.
@param membership    @c 1 if the point is in the group, 0 otherwise.
@param group         the name of the group.
@param remove        if @c true also perform removal of points from the group.

@note vector<bool> is not thread-safe on concurrent write, so use vector<short> instead
```

<a id="sym-1870807"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setGroup

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointGroup.h, строка 110 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::setGroup(PointDataTreeT & tree,const Name & group,const bool member=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871053)

Комментарий исходника

```
@brief Sets membership for the specified group for all points (on/off).

@param tree         the PointDataTree.
@param group        the name of the group.
@param member       true / false for membership of the group.
```

<a id="sym-1870808"></a>

## openvdb::OPENVDB_VERSION_NAME::points::setGroupByFilter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointGroup.h, строка 120 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::setGroupByFilter(PointDataTreeT & tree,const Name & group,const FilterT & filter)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871054)

Комментарий исходника

```
@brief Sets group membership based on a provided filter.

@param tree     the PointDataTree.
@param group    the name of the group.
@param filter   filter data that is used to create a per-leaf filter
```

<a id="sym-1870809"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointMask.h, строка 39 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask(const PointDataTreeT & tree,const FilterT & filter=NullFilter (),bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871067)

<a id="sym-1870810"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointMask.h, строка 53 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask(const PointDataGridT & grid,const FilterT & filter=NullFilter (),bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871068)

<a id="sym-1870811"></a>

## openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointMask.h, строка 68 · prototype

```
std::enable_if<std::is_same<typename MaskT::ValueType,bool>::value,typename MaskT::Ptr>::type openvdb::OPENVDB_VERSION_NAME::points::convertPointsToMask(const PointDataGridT & grid,const openvdb::math::Transform & transform,const FilterT & filter=NullFilter (),bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871069)

<a id="sym-1870812"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullDeformer::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointMask.h, строка 77 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::NullDeformer::reset(LeafT &,size_t=0)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1870813"></a>

## openvdb::OPENVDB_VERSION_NAME::points::NullDeformer::apply

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointMask.h, строка 80 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::NullDeformer::apply(Vec3d &,IterT &) const
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1870814"></a>

## openvdb::OPENVDB_VERSION_NAME::points::movePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointMove.h, строка 66 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::movePoints(PointDataGridT & points,DeformerT & deformer,const FilterT & filter=NullFilter (),future::Advect * objectNotInUse=nullptr,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871101)

Комментарий исходника

```
@brief Move points in a PointDataGrid using a custom deformer
@param points           the PointDataGrid containing the points to be moved.
@param deformer         a custom deformer that defines how to move the points.
@param filter           an optional index filter
@param objectNotInUse   for future use, this object is currently ignored
@param threaded         enable or disable threading  (threading is enabled by default)
```

<a id="sym-1870815"></a>

## openvdb::OPENVDB_VERSION_NAME::points::movePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointMove.h, строка 81 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::movePoints(PointDataGridT & points,const math::Transform & transform,DeformerT & deformer,const FilterT & filter=NullFilter (),future::Advect * objectNotInUse=nullptr,bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871096)

Комментарий исходника

```
@brief Move points in a PointDataGrid using a custom deformer and a new transform
@param points           the PointDataGrid containing the points to be moved.
@param transform        target transform to use for the resulting points.
@param deformer         a custom deformer that defines how to move the points.
@param filter           an optional index filter
@param objectNotInUse   for future use, this object is currently ignored
@param threaded         enable or disable threading  (threading is enabled by default)
```

<a id="sym-1870816"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::RasterCamera

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 42 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::RasterCamera(const math::Transform & transform)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871147)

<a id="sym-1870817"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::isStatic

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 44 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::isStatic() const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871148)

<a id="sym-1870818"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 46 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::clear()
```

[Разбор связанной реализации](symbols-1872.md#sym-1871149)

<a id="sym-1870819"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::appendTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 47 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::appendTransform(const math::Transform &,float weight=1.0f)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871150)

<a id="sym-1870820"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 49 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::size() const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871151)

<a id="sym-1870821"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::simplify

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 51 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::simplify()
```

[Разбор связанной реализации](symbols-1872.md#sym-1871152)

<a id="sym-1870822"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::hasWeight

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 53 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::hasWeight(Index i) const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871153)

<a id="sym-1870823"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::weight

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 54 · prototype

```
float openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::weight(Index i) const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871154)

<a id="sym-1870824"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 56 · prototype

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::transform(Index i) const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871155)

<a id="sym-1870825"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::firstTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 57 · prototype

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::firstTransform() const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871156)

<a id="sym-1870826"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::lastTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 58 · prototype

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::lastTransform() const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871157)

<a id="sym-1870827"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::setShutter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 60 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::setShutter(float start,float end)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871158)

<a id="sym-1870828"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::shutterStart

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 61 · prototype

```
float openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::shutterStart() const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871159)

<a id="sym-1870829"></a>

## openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::shutterEnd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 62 · prototype

```
float openvdb::OPENVDB_VERSION_NAME::points::RasterCamera::shutterEnd() const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871160)

<a id="sym-1870830"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerSettings::FrustumRasterizerSettings

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 89 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerSettings::FrustumRasterizerSettings()
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1870831"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerSettings::FrustumRasterizerSettings

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 91 · function

```
openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerSettings::FrustumRasterizerSettings(const math::Transform & _transform)
```

AST · строки 91–93

```
92 Инициализирует — : transform(new math::Transform(_transform)) , camera(_transform)
93 Пустое тело функции.
```

<a id="sym-1870832"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::FrustumRasterizerMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 116 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::FrustumRasterizerMask()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1870833"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::FrustumRasterizerMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 118 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::FrustumRasterizerMask(const math::Transform & transform,const MaskGrid * mask=nullptr,const BBoxd & bbox=BBoxd (),const bool clipToFrustum=true,const bool invert=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871161)

<a id="sym-1870834"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 125 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::operator bool() const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871162)

<a id="sym-1870835"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::getTreePtr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 127 · prototype

```
MaskTree::ConstPtr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::getTreePtr() const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871163)

<a id="sym-1870836"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 129 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::valid(const Coord & ijk,AccessorT * acc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1870837"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::clipBBox

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 131 · prototype

```
const CoordBBox & openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizerMask::clipBBox() const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871164)

<a id="sym-1870838"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::FrustumRasterizer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 175 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::FrustumRasterizer(const FrustumRasterizerSettings & settings,const FrustumRasterizerMask & mask=FrustumRasterizerMask (),util::NullInterrupter * interrupt=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871166)

Комментарий исходника

```
@brief main constructor
@param settings             the shared settings for rasterizing, see class for more details
@param mask                 a spatial mask to use to define the areas of rasterization
@param interrupt            a pointer adhering to the util::NullInterrupter interface
```

<a id="sym-1870839"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::addPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 182 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::addPoints(GridConstPtr & points)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871167)

Комментарий исходника

```
@brief Append a PointDataGrid to the rasterizer (but don't rasterize yet).
@param points   the PointDataGrid
```

<a id="sym-1870840"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::addPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 188 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::addPoints(GridPtr & points,bool stream=false)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871168)

Комментарий исходника

```
@brief Append a PointDataGrid to the rasterizer (but don't rasterize yet).
@param points   the non-const PointDataGrid
@param stream   if true, will destructively collapse attributes while
accessing so as to minimize the memory footprint.
```

<a id="sym-1870841"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 191 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::clear()
```

[Разбор связанной реализации](symbols-1872.md#sym-1871169)

Комментарий исходника

```
@brief Clear all PointDataGrids in the rasterizer.
```

<a id="sym-1870842"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 194 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::size() const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871170)

Комментарий исходника

```
@brief Return number of PointDataGrids in the rasterizer.
```

<a id="sym-1870843"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 197 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::memUsage() const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871171)

Комментарий исходника

```
@brief Return memory usage of the rasterizer.
```

<a id="sym-1870844"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeUniformDensity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 201 · prototype

```
FloatGrid::Ptr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeUniformDensity(RasterMode mode=RasterMode::MAXIMUM,bool reduceMemory=false,float scale=1.0f,const FilterT & filter=FilterT ())
```

[Разбор связанной реализации](symbols-1872.md#sym-1871172)

<a id="sym-1870845"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeDensity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 206 · prototype

```
FloatGrid::Ptr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeDensity(const openvdb::Name & attribute,RasterMode mode=RasterMode::MAXIMUM,bool reduceMemory=false,float scale=1.0f,const FilterT & filter=FilterT ())
```

[Разбор связанной реализации](symbols-1872.md#sym-1871173)

<a id="sym-1870846"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 211 · prototype

```
GridBase::Ptr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeAttribute(const Name & attribute,RasterMode mode=RasterMode::ACCUMULATE,bool reduceMemory=false,float scale=1.0f,const FilterT & filter=FilterT ())
```

[Разбор связанной реализации](symbols-1872.md#sym-1871174)

<a id="sym-1870847"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 216 · prototype

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeAttribute(const Name & attribute,RasterMode mode=RasterMode::ACCUMULATE,bool reduceMemory=false,float scale=1.0f,const FilterT & filter=FilterT ())
```

[Разбор связанной реализации](symbols-1872.md#sym-1871175)

<a id="sym-1870848"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 221 · prototype

```
GridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::rasterizeMask(bool reduceMemory=false,const FilterT & filter=FilterT ())
```

[Разбор связанной реализации](symbols-1872.md#sym-1871176)

<a id="sym-1870849"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::performRasterization

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeFrustum.h, строка 226 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::FrustumRasterizer::performRasterization(GridT & grid,RasterMode mode,const openvdb::Name & attribute,bool reduceMemory,float scale,const FilterT & filter)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871177)

<a id="sym-1870850"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeSdf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeSDF.h, строка 142 · prototype

```
GridPtrVec openvdb::OPENVDB_VERSION_NAME::points::rasterizeSdf(const PointDataGridT & points,const SettingsT & settings)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871269)

<a id="sym-1870851"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterizeTrilinear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointRasterizeTrilinear.h, строка 76 · prototype

```
auto openvdb::OPENVDB_VERSION_NAME::points::rasterizeTrilinear(const PointDataTreeT & points,const std::string & attribute,const FilterT & filter=NullFilter ())
```

[Разбор связанной реализации](symbols-1872.md#sym-1871293)

<a id="sym-1870852"></a>

## openvdb::OPENVDB_VERSION_NAME::points::pointSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointSample.h, строка 40 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::pointSample(PointDataGridT & points,const SourceGridT & sourceGrid,const Name & targetAttribute="",const FilterT & filter=NullFilter (),InterrupterT * const interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871326)

<a id="sym-1870853"></a>

## openvdb::OPENVDB_VERSION_NAME::points::boxSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointSample.h, строка 57 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::boxSample(PointDataGridT & points,const SourceGridT & sourceGrid,const Name & targetAttribute="",const FilterT & filter=NullFilter (),InterrupterT * const interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871327)

<a id="sym-1870854"></a>

## openvdb::OPENVDB_VERSION_NAME::points::quadraticSample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointSample.h, строка 74 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::quadraticSample(PointDataGridT & points,const SourceGridT & sourceGrid,const Name & targetAttribute="",const FilterT & filter=NullFilter (),InterrupterT * const interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871328)

<a id="sym-1870855"></a>

## openvdb::OPENVDB_VERSION_NAME::points::SampleWithRounding::sample

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointSample.h, строка 88 · prototype

```
ValueT openvdb::OPENVDB_VERSION_NAME::points::SampleWithRounding::sample(const AccessorT & accessor,const Vec3d & position) const
```

[Разбор связанной реализации](symbols-1872.md#sym-1871324)

<a id="sym-1870856"></a>

## openvdb::OPENVDB_VERSION_NAME::points::sampleGrid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointSample.h, строка 111 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::sampleGrid(size_t order,PointDataGridT & points,const SourceGridT & sourceGrid,const Name & targetAttribute,const FilterT & filter=NullFilter (),const SamplerT & sampler=SampleWithRounding (),InterrupterT * const interrupter=nullptr,const bool threaded=true)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871325)

<a id="sym-1870857"></a>

## openvdb::OPENVDB_VERSION_NAME::points::uniformPointScatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointScatter.h, строка 80 · prototype

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::uniformPointScatter(const GridT & grid,const Index64 count,const unsigned int seed=0,const float spread=1.0f,InterrupterT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871331)

<a id="sym-1870858"></a>

## openvdb::OPENVDB_VERSION_NAME::points::denseUniformPointScatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointScatter.h, строка 109 · prototype

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::denseUniformPointScatter(const GridT & grid,const float pointsPerVoxel,const unsigned int seed=0,const float spread=1.0f,InterrupterT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871334)

<a id="sym-1870859"></a>

## openvdb::OPENVDB_VERSION_NAME::points::nonUniformPointScatter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointScatter.h, строка 141 · prototype

```
PointDataGridT::Ptr openvdb::OPENVDB_VERSION_NAME::points::nonUniformPointScatter(const GridT & grid,const float pointsPerVoxel,const unsigned int seed=0,const float spread=1.0f,InterrupterT * interrupter=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871335)

<a id="sym-1870860"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalMinMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointStatistics.h, строка 51 · prototype

```
std::pair<ValueT,ValueT> openvdb::OPENVDB_VERSION_NAME::points::evalMinMax(const PointDataTreeT & points,const std::string & attribute,const FilterT & filter=NullFilter ())
```

[Разбор связанной реализации](symbols-1872.md#sym-1871372)

<a id="sym-1870861"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalAverage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointStatistics.h, строка 76 · prototype

```
ConvertElementType<ValueT,double>::Type openvdb::OPENVDB_VERSION_NAME::points::evalAverage(const PointDataTreeT & points,const std::string & attribute,const FilterT & filter=NullFilter ())
```

[Разбор связанной реализации](symbols-1872.md#sym-1871373)

<a id="sym-1870862"></a>

## openvdb::OPENVDB_VERSION_NAME::points::accumulate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointStatistics.h, строка 100 · prototype

```
PromoteType<ValueT>::Highest openvdb::OPENVDB_VERSION_NAME::points::accumulate(const PointDataTreeT & points,const std::string & attribute,const FilterT & filter=NullFilter ())
```

[Разбор связанной реализации](symbols-1872.md#sym-1871374)

<a id="sym-1870863"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalMinMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointStatistics.h, строка 129 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::evalMinMax(const PointDataTreeT & points,const std::string & attribute,ValueT & min,ValueT & max,const FilterT & filter=NullFilter (),typename PointDataTreeT::template ValueConverter<ValueT>::Type * minTree=nullptr,typename PointDataTreeT::template ValueConverter<ValueT>::Type * maxTree=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871361)

<a id="sym-1870864"></a>

## openvdb::OPENVDB_VERSION_NAME::points::evalAverage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointStatistics.h, строка 172 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::evalAverage(const PointDataTreeT & points,const std::string & attribute,typename ConvertElementType<ValueT,double>::Type & average,const FilterT & filter=NullFilter (),typename PointDataTreeT::template ValueConverter<ResultTreeT>::Type * averageTree=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871362)

<a id="sym-1870865"></a>

## openvdb::OPENVDB_VERSION_NAME::points::accumulate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointStatistics.h, строка 212 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::accumulate(const PointDataTreeT & points,const std::string & attribute,typename PromoteType<ValueT>::Highest & total,const FilterT & filter=NullFilter (),typename PointDataTreeT::template ValueConverter<ResultTreeT>::Type * totalTree=nullptr)
```

[Разбор связанной реализации](symbols-1872.md#sym-1871368)

<a id="sym-1870866"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 49 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize(const PointDataTreeOrGridT & points,TransferT & transfer)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870923)

<a id="sym-1870867"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TransformTransfer::TransformTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 201 · function

```
openvdb::OPENVDB_VERSION_NAME::points::TransformTransfer::TransformTransfer(const math::Transform & st,const math::Transform & tt)
```

AST · строки 201–204

```
203 Инициализирует — : mSourceTransform(st) , mTargetTransform(tt)
204 Пустое тело функции.
```

<a id="sym-1870868"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TransformTransfer::transformSourceToTarget

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 207 · function

```
auto openvdb::OPENVDB_VERSION_NAME::points::TransformTransfer::transformSourceToTarget(const T & value) const
```

AST · строки 207–211

```
209 Объявляет — const auto result = mSourceTransform.indexToWorld(value);
210 Возвращает mTargetTransform.worldToIndex(result)
```

<a id="sym-1870869"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TransformTransfer::transformTargetToSource

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 214 · function

```
auto openvdb::OPENVDB_VERSION_NAME::points::TransformTransfer::transformTargetToSource(const T & value) const
```

AST · строки 214–218

```
216 Объявляет — const auto result = mTargetTransform.indexToWorld(value);
217 Возвращает mSourceTransform.worldToIndex(result)
```

<a id="sym-1870870"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TransformTransfer::sourceTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 220 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::points::TransformTransfer::sourceTransform() const
```

Границы Ctags · строки 220–220

```
220 Возвращает mSourceTransform
```

<a id="sym-1870871"></a>

## openvdb::OPENVDB_VERSION_NAME::points::TransformTransfer::targetTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 221 · function

```
const math::Transform & openvdb::OPENVDB_VERSION_NAME::points::TransformTransfer::targetTransform() const
```

Границы Ctags · строки 221–221

```
221 Возвращает mTargetTransform
```

<a id="sym-1870872"></a>

## openvdb::OPENVDB_VERSION_NAME::points::InterruptableTransfer::InterruptableTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 232 · function

```
openvdb::OPENVDB_VERSION_NAME::points::InterruptableTransfer::InterruptableTransfer(util::NullInterrupter * const interrupt)
```

AST · строки 232–233

```
233 Инициализирует — : mInterrupt(interrupt)
233 Пустое тело функции.
```

<a id="sym-1870873"></a>

## openvdb::OPENVDB_VERSION_NAME::points::InterruptableTransfer::interrupted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 234 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::InterruptableTransfer::interrupted() const
```

AST · строки 234–239

```
236 Если (!util::wasInterrupted(mInterrupt))
236   Возвращает false
237 Вызывает thread::cancelGroupExecution()
238 Возвращает true
```

<a id="sym-1870874"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::FilteredTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 251 · function

```
openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::FilteredTransfer(const FilterT & filter)
```

AST · строки 251–253

```
252 Инициализирует — : mFilter(filter) , mLocalFilter(nullptr)
253 Пустое тело функции.
```

<a id="sym-1870875"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::FilteredTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 254 · function

```
openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::FilteredTransfer(const FilteredTransfer & other)
```

AST · строки 254–256

```
255 Инициализирует — : mFilter(other.mFilter) , mLocalFilter(nullptr)
256 Пустое тело функции.
```

<a id="sym-1870876"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 258 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::initialize(const Coord &,const size_t,const CoordBBox &)
```

AST · строки 258–261

```
260 Записывает в mLocalFilter значение std::make_unique<FilterT>(mFilter)
```

<a id="sym-1870877"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::startPointLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 263 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::startPointLeaf(const PointDataTree::LeafNodeType & leaf)
```

AST · строки 263–267

```
265 Вызывает mLocalFilter->reset(leaf)
266 Возвращает true
```

<a id="sym-1870878"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::filter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 269 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::filter(const Index id) const
```

Возвращает результат mLocalFilter->valid с аргументами &id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает mLocalFilter->valid(&id)
```

<a id="sym-1870879"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::FilteredTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 285 · function

```
openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::FilteredTransfer(const NullFilter &)
```

AST · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-1870880"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 286 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::initialize(const Coord &,const size_t,const CoordBBox &)
```

AST · строки 286–286

```
286 Пустое тело функции.
```

<a id="sym-1870881"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::startPointLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 287 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::startPointLeaf(const PointDataTree::LeafNodeType &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 287–287

```
287 Возвращает true
```

<a id="sym-1870882"></a>

## openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::filter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 288 · function

```
bool openvdb::OPENVDB_VERSION_NAME::points::FilteredTransfer::filter(const Index) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 288–288

```
288 Возвращает true
```

<a id="sym-1870883"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 306 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer(TreeTypes * ...trees)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870911)

<a id="sym-1870884"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 308 · function

```
openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer(TreeTypes &...trees)
```

AST · строки 308–309

```
309 Инициализирует — : VolumeTransfer(&trees...)
309 Пустое тело функции.
```

<a id="sym-1870885"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 311 · function

```
openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer(const VolumeTransfer & other)
```

AST · строки 311–318

```
312 Инициализирует — : mTreeArray(other.mTreeArray) , mBuffers() , mMasks()
316 Вызывает mBuffers.fill(nullptr)
317 Вызывает mMasks.fill(nullptr)
```

<a id="sym-1870886"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::topology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 320 · function

```
TreeType<0> & openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::topology()
```

Границы Ctags · строки 320–320

```
320 Возвращает *(std::get<0>(mTreeArray))
```

<a id="sym-1870887"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 322 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::initialize(const Coord & origin,const size_t,const CoordBBox &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1871.md#sym-1870899) · [вариант 2](symbols-1871.md#sym-1870913)

<a id="sym-1870888"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 325 · function

```
ValueType<Idx> * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer()
```

AST · строки 325–328

```
327 Возвращает static_cast<ValueType<Idx>*>(mBuffers[Idx])
```

<a id="sym-1870889"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 331 · function

```
const ValueType<Idx> * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer() const
```

AST · строки 331–334

```
333 Возвращает static_cast<ValueType<Idx>*>(mBuffers[Idx])
```

<a id="sym-1870890"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 337 · function

```
NodeMaskT * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask()
```

Возвращает результат индексирования mMasks значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа mMasks.

AST · строки 337–337

```
337 Возвращает mMasks[Idx]
```

<a id="sym-1870891"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 338 · function

```
NodeMaskT * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask(const size_t idx)
```

Возвращает результат индексирования mMasks значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа mMasks.

AST · строки 338–338

```
338 Возвращает mMasks[idx]
```

<a id="sym-1870892"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 341 · function

```
const NodeMaskT * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask() const
```

Возвращает результат индексирования mMasks значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа mMasks.

AST · строки 341–341

```
341 Возвращает mMasks[Idx]
```

<a id="sym-1870893"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 342 · function

```
const NodeMaskT * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask(const size_t idx) const
```

Возвращает результат индексирования mMasks значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа mMasks.

AST · строки 342–342

```
342 Возвращает mMasks[idx]
```

<a id="sym-1870894"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 345 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::foreach(const FunctorT & functor)
```

[Разбор связанной реализации](symbols-1871.md#sym-1870915)

<a id="sym-1870895"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 366 · function

```
openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer(TreeType * tree)
```

AST · строки 366–371

```
367 Инициализирует — : mTree(tree) , mBuffer(nullptr) , mMask(nullptr)
370 Вызывает OPENVDB_ASSERT(tree)
```

<a id="sym-1870896"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 373 · function

```
openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer(TreeType & tree)
```

AST · строки 373–374

```
374 Инициализирует — : VolumeTransfer(&tree)
374 Пустое тело функции.
```

<a id="sym-1870897"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 376 · function

```
openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer(const VolumeTransfer & other)
```

AST · строки 376–379

```
377 Инициализирует — : mTree(other.mTree) , mBuffer(nullptr) , mMask(nullptr)
379 Пустое тело функции.
```

<a id="sym-1870898"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::topology

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 381 · function

```
TreeType & openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::topology()
```

Границы Ctags · строки 381–381

```
381 Возвращает *mTree
```

<a id="sym-1870899"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 383 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::initialize(const Coord & origin,const size_t,const CoordBBox &)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVEB_POINTS_TRANSFER_HAS_BEEN_INCLUDED
```

AST · строки 383–394

```
385 Вызывает OPENVDB_ASSERT(mTree)
386 Если (auto leaf = mTree->probeLeaf(origin))
387   Записывает в mBuffer значение leaf->buffer().data()
388   Записывает в mMask значение &(leaf->getValueMask())
390 Иначе
391   Записывает в mBuffer значение nullptr
392   Записывает в mMask значение nullptr
```

<a id="sym-1870900"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 396 · function

```
ValueType * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer()
```

AST · строки 396–396

```
396 Возвращает mBuffer
```

<a id="sym-1870901"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 397 · function

```
const ValueType * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer() const
```

AST · строки 397–397

```
397 Возвращает mBuffer
```

<a id="sym-1870902"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 398 · function

```
NodeMaskT * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask()
```

AST · строки 398–398

```
398 Возвращает mMask
```

<a id="sym-1870903"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 399 · function

```
const NodeMaskT * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask() const
```

AST · строки 399–399

```
399 Возвращает mMask
```

<a id="sym-1870904"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 402 · function

```
ValueType * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer()
```

Возвращает результат this->buffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–402

```
402 Возвращает this->buffer()
```

<a id="sym-1870905"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 403 · function

```
const ValueType * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::buffer() const
```

Возвращает результат this->buffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–403

```
403 Возвращает this->buffer()
```

<a id="sym-1870906"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 404 · function

```
NodeMaskT * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask()
```

Возвращает результат this->mask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–404

```
404 Возвращает this->mask()
```

<a id="sym-1870907"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 405 · function

```
const NodeMaskT * openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::mask() const
```

Возвращает результат this->mask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–405

```
405 Возвращает this->mask()
```

<a id="sym-1870908"></a>

## openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 416 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::foreach(T && t,const F & func,std::integer_sequence<size_t,Is...>)
```

AST · строки 416–420

```
418 Объявляет — auto init = { (func(std::get<Is>(t), Is), 0)... };
419 Операция — (void)init
```

<a id="sym-1870909"></a>

## openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 423 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::foreach(void ** buffers,const F & func,std::integer_sequence<size_t,Is...>)
```

AST · строки 423–429

```
425 Объявляет — int init[sizeof...(Is)] = { (func(static_cast<typename std::tuple_element<Is, T>::type*> (*(buffers + Is)), Is), 0)... };
```

<a id="sym-1870910"></a>

## openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 432 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::foreach(void ** buffers,const F & func,std::integer_sequence<size_t,Is...>)
```

AST · строки 432–438

```
434 Объявляет — int init[sizeof...(Is)] = { (func(static_cast<typename R<typename std::tuple_element<Is, T>::type>::Type*> (*(buffers + Is)), Is), 0)... };
```

<a id="sym-1870911"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 442 · function

```
openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer(TreeTypes * ...trees)
```

Границы Ctags · строки 442–457

```
447 Вызывает transfer_internal::foreach(mTreeArray, [](auto&& tree, const size_t) { using TreeT = typename std::remove_pointer<typename std::decay<decltype(tree)>::type>::type; static_assert(std::is_base_of<TreeBase, TreeT>::value, "One or more template arguments to VolumeTransfer " "are not a valid openvdb::Tree type."); OPENVDB_ASSERT(tree); }, std::make_integer_sequence<size_t, Size>())
455 Вызывает mBuffers.fill(nullptr)
456 Вызывает mMasks.fill(nullptr)
```

<a id="sym-1870912"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer::__anona18652430102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 447 · function

```
openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::VolumeTransfer::__anona18652430102(auto&& tree, const size_t)
```

Лямбда AST · строки 447–453

```
447 Захват лямбды — []
448 Операция — using TreeT = typename std::remove_pointer<typename std::decay<decltype(tree)>::type>::type;
449 Операция — static_assert(std::is_base_of<TreeBase, TreeT>::value, "One or more template arguments to VolumeTransfer " "are not a valid openvdb::Tree type.");
452 Вызывает OPENVDB_ASSERT(tree)
```

<a id="sym-1870913"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 460 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::initialize(const Coord & origin,const size_t,const CoordBBox &)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVEB_POINTS_TRANSFER_HAS_BEEN_INCLUDED
```

AST · строки 460–474

```
462 Вызывает transfer_internal::foreach(mTreeArray, [&](auto&& tree, const size_t i) { OPENVDB_ASSERT(tree); if (auto leaf = tree->probeLeaf(origin)) { mBuffers[i] = static_cast<void*>(leaf->buffer().data()); mMasks[i] = &(leaf->getValueMask()); } else { mBuffers[i] = nullptr; mMasks[i] = nullptr; } }, std::make_integer_sequence<size_t, Size>())
```

<a id="sym-1870914"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::initialize::__anona18652430202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 463 · function

```
openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::initialize::__anona18652430202(auto&& tree, const size_t i)
```

Лямбда AST · строки 463–473

```
463 Захват лямбды — [&]
464 Вызывает OPENVDB_ASSERT(tree)
465 Если (auto leaf = tree->probeLeaf(origin))
466   Записывает в mBuffers[i] значение static_cast<void*>(leaf->buffer().data())
467   Записывает в mMasks[i] значение &(leaf->getValueMask())
469 Иначе
470   Записывает в mBuffers[i] значение nullptr
471   Записывает в mMasks[i] значение nullptr
```

<a id="sym-1870915"></a>

## openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 478 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::VolumeTransfer::foreach(const FunctorT & functor)
```

AST · строки 478–482

```
480 Вызывает transfer_internal::foreach<TreeTupleT, TypeResolver>(mBuffers.data(), functor, std::make_integer_sequence<size_t, Size>())
```

<a id="sym-1870916"></a>

## openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::RasterizePoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 510 · function

```
openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::RasterizePoints(const points::PointDataTree & tree,const TransferT & transfer,const CoordBBox & pointBounds,const PointFilterT & filter=PointFilterT (),InterrupterT * interrupter=nullptr)
```

AST · строки 510–519

```
515 Инициализирует — : mPointAccessor(tree) , mTransfer(transfer) , mPointBounds(pointBounds) , mFilter(filter) , mInterrupter(interrupter)
519 Пустое тело функции.
```

<a id="sym-1870917"></a>

## openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 521 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::operator ()(LeafNodeT & leaf,const size_t idx) const
```

AST с фрагментами · строки 521–637

```
523 Если (this->interrupted())
523   Завершает вызов без значения
525 Объявляет — const Coord& origin = leaf.origin();
526 Объявляет — auto& mask = leaf.getValueMask();
528 Объявляет — CoordBBox bounds;
530 Объявляет — bool state;
531 Если (mask.isConstant(state))
532   Если (!state)
532     Завершает вызов без значения
533   Иначе
533     Записывает в bounds значение leaf.getNodeBoundingBox()
535 Иначе
538   Вызывает leaf.evalActiveBoundingBox(bounds)
539   Вызывает OPENVDB_ASSERT(!bounds.empty())
542 Вызывает mTransfer.initialize(origin, idx, bounds)
544 Объявляет — CoordBBox search = bounds;
545 Объявляет — const Vec3i range(mTransfer.range(origin, idx));
546 Обновляет search.min() операцией -= с Coord(range)
547 Обновляет search.max() операцией += с Coord(range)
548 Вызывает this->transform<>(search)
549 Вызывает search.intersect(mPointBounds)
552 Объявляет — const Coord min = (search.min() & ~(DIM-1));
553 Объявляет — const Coord& max = search.max();
558 Объявляет — PointFilterT localFilter(mFilter);
561 Объявляет — Coord leafOrigin;
562 Цикл — for (leafOrigin[0] = min[0]; leafOrigin[0] <= max[0]; leafOrigin[0]+=DIM32)
563   Цикл — for (leafOrigin[1] = min[1]; leafOrigin[1] <= max[1]; leafOrigin[1]+=DIM32)
564     Цикл — for (leafOrigin[2] = min[2]; leafOrigin[2] <= max[2]; leafOrigin[2]+=DIM32)
567       Объявляет — CoordBBox pbox = CoordBBox::createCube(leafOrigin, DIM32);
568       Вызывает pbox.intersect(search)
569       Если (pbox.empty())
569         Переходит к следующей итерации — continue;
572       Объявляет — const auto* pointLeaf = mPointAccessor.probeConstLeaf(leafOrigin);
573       Если (!pointLeaf)
573         Переходит к следующей итерации — continue;
574       Если (!mTransfer.startPointLeaf(*pointLeaf))
574         Переходит к следующей итерации — continue;
575       Вызывает localFilter.reset(*pointLeaf)
577       Если (this->interrupted())
577         Завершает вызов без значения
585       Объявляет — const auto valiter = pointLeaf->cbeginValueAll();
588       Объявляет — const Coord& pmin(pbox.min());
589       Объявляет — const Coord& pmax(pbox.max());
590       Цикл — for (Coord ijk = pmin; ijk.x() <= pmax.x(); ++ijk.x())
591         Объявляет — const Index i = ((ijk.x() & (DIM-1u)) << 2*LOG2DIM);
592         Цикл — for (ijk.y() = pmin.y(); ijk.y() <= pmax.y(); ++ijk.y())
593           Объявляет — const Index ij = i + ((ijk.y() & (DIM-1u)) << LOG2DIM);
594           Цикл — for (ijk.z() = pmin.z(); ijk.z() <= pmax.z(); ++ijk.z())
596             Вызывает OPENVDB_ASSERT((ijk & ~(DIM-1u)) == leafOrigin)
597             Объявляет — const Index index = ij + /*k*/(ijk.z() & (DIM-1u));
598             Объявляет — const Index end = valiter.getItem(index);
599             Объявляет — Index id = (index == 0) ? 0 : Index(valiter.getItem(index - 1));
600             Если (this->interrupted())
600               Завершает вызов без значения
602             Если (UseRasterizePoints)
605               Вызывает mTransfer.rasterizePoints(ijk, id, end, bounds)
607             Иначе
607               Если (UseRasterizePoint)
609                 Цикл — for (; id < end; ++id)
610                   Если (!localFilter.valid(&id))
610                     Переходит к следующей итерации — continue;
611                   Вызывает mTransfer.rasterizePoint(ijk, id, bounds)
614               Иначе
615                 Операция — static_assert(UseRasterizePoints || UseRasterizePoint, "Invalid transfer scheme in openvdb::tools::rasterize. Must correctly Implement rasterizePoints or rasterizePoint.");
622       Если (!mTransfer.endPointLeaf(*pointLeaf))
624         Если (!mTransfer.finalize(origin, idx))
625           Вызывает this->operator()(leaf, idx)
627         Завершает вызов без значения
634 Если (!mTransfer.finalize(origin, idx))
635   Вызывает this->operator()(leaf, idx)
```

<a id="sym-1870918"></a>

## openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 639 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::operator ()(const typename LeafManagerT::LeafRange & range) const
```

AST · строки 639–644

```
641 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
642   Вызывает (*this)(*leaf, leaf.pos())
```

<a id="sym-1870919"></a>

## openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 650 · function

```
std::enable_if<std::is_base_of<TransformTransfer,EnableT>::value>::type openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::transform(CoordBBox & bounds) const
```

AST · строки 650–657

```
652 Объявляет — const TransformTransfer* transform = static_cast<TransformTransfer*>(&mTransfer);
654 Объявляет — const BBoxd bbox(bounds.min().asVec3d(), bounds.max().asVec3d());
655 Записывает в bounds значение transform->sourceTransform().worldToIndexCellCentered( transform->targetTransform().indexToWorld(bbox))
```

<a id="sym-1870920"></a>

## openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 661 · function

```
std::enable_if<!std::is_base_of<TransformTransfer,EnableT>::value>::type openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::transform(CoordBBox &) const
```

AST · строки 661–661

```
661 Пустое тело функции.
```

<a id="sym-1870921"></a>

## openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::interrupted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 665 · function

```
std::enable_if<std::is_base_of<InterruptableTransfer,EnableT>::value,bool>::type openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::interrupted() const
```

Возвращает результат mTransfer.interrupted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–668

```
667 Возвращает mTransfer.interrupted()
```

<a id="sym-1870922"></a>

## openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::interrupted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 672 · function

```
std::enable_if<!std::is_base_of<InterruptableTransfer,EnableT>::value,bool>::type openvdb::OPENVDB_VERSION_NAME::points::transfer_internal::RasterizePoints::interrupted() const
```

AST · строки 672–683

```
675 Если (std::is_same<InterrupterT, util::NullInterrupter>::value)
675   Возвращает false
676 Иначе
677   Если (util::wasInterrupted(mInterrupter))
678     Вызывает thread::cancelGroupExecution()
679     Возвращает true
681   Возвращает false
```

<a id="sym-1870923"></a>

## openvdb::OPENVDB_VERSION_NAME::points::rasterize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/PointTransfer.h, строка 700 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::rasterize(const PointDataTreeOrGridT & points,TransferT & transfer)
```

AST · строки 700–717

```
702 Операция — using PointTreeT = typename TreeAdapter<PointDataTreeOrGridT>::TreeType;
703 Операция — static_assert(std::is_base_of<TreeBase, PointTreeT>::value, "Provided points to rasterize is not a derived TreeBase type.");
706 Объявляет — const auto& tree = TreeAdapter<PointDataTreeOrGridT>::tree(points);
707 Объявляет — auto& topology = transfer.topology();
708 Операция — using TreeT = typename std::decay<decltype(topology)>::type;
711 Объявляет — CoordBBox bounds;
712 Вызывает tree.evalLeafBoundingBox(bounds)
714 Объявляет — tree::LeafManager<TreeT> manager(topology);
715 Объявляет — transfer_internal::RasterizePoints<TransferT, TreeT> raster(tree, transfer, bounds);
716 Вызывает manager.foreach(raster)
```

<a id="sym-1870924"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::bloscCanCompress

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 47 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::compression::bloscCanCompress()
```

Комментарий исходника

```
@brief Returns true if compression is available
```

<a id="sym-1870925"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::bloscUncompressedSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 52 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::compression::bloscUncompressedSize(const char * buffer)
```

Комментарий исходника

```
@brief Retrieves the uncompressed size of buffer when uncompressed

@param buffer the compressed buffer
```

<a id="sym-1870926"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::bloscCompress

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 61 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::bloscCompress(char * compressedBuffer,size_t & compressedBytes,const size_t bufferBytes,const char * uncompressedBuffer,const size_t uncompressedBytes)
```

Комментарий исходника

```
@brief Compress into the supplied buffer.

@param compressedBuffer     the buffer to compress
@param compressedBytes      number of compressed bytes
@param bufferBytes          the number of bytes in compressedBuffer available to be filled
@param uncompressedBuffer   the uncompressed buffer to compress
@param uncompressedBytes    number of uncompressed bytes
```

<a id="sym-1870927"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::bloscCompress

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 72 · prototype

```
std::unique_ptr<char[]> openvdb::OPENVDB_VERSION_NAME::compression::bloscCompress(const char * buffer,const size_t uncompressedBytes,size_t & compressedBytes,const bool resize=true)
```

Комментарий исходника

```
@brief Compress and return the heap-allocated compressed buffer.

@param buffer               the buffer to compress
@param uncompressedBytes    number of uncompressed bytes
@param compressedBytes      number of compressed bytes (written to this variable)
@param resize               the compressed buffer will be exactly resized to remove the
portion used for Blosc overhead, for efficiency this can be
skipped if it is known that the resulting buffer is temporary
```

<a id="sym-1870928"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::bloscCompressedSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 79 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::compression::bloscCompressedSize(const char * buffer,const size_t uncompressedBytes)
```

Комментарий исходника

```
@brief Convenience wrapper to retrieve the compressed size of buffer when compressed

@param buffer the uncompressed buffer
@param uncompressedBytes number of uncompressed bytes
```

<a id="sym-1870929"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::bloscDecompress

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 88 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::bloscDecompress(char * uncompressedBuffer,const size_t expectedBytes,const size_t bufferBytes,const char * compressedBuffer)
```

Комментарий исходника

```
@brief Decompress into the supplied buffer. Will throw if decompression fails or
uncompressed buffer has insufficient space in which to decompress.

@param uncompressedBuffer the uncompressed buffer to decompress into
@param expectedBytes the number of bytes expected once the buffer is decompressed
@param bufferBytes the number of bytes in uncompressedBuffer available to be filled
@param compressedBuffer the compressed buffer to decompress
```

<a id="sym-1870930"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::bloscDecompress

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 98 · prototype

```
std::unique_ptr<char[]> openvdb::OPENVDB_VERSION_NAME::compression::bloscDecompress(const char * buffer,const size_t expectedBytes,const bool resize=true)
```

Комментарий исходника

```
@brief Decompress and return the the heap-allocated uncompressed buffer.

@param buffer the buffer to decompress
@param expectedBytes the number of bytes expected once the buffer is decompressed
@param resize               the compressed buffer will be exactly resized to remove the
portion used for Blosc overhead, for efficiency this can be
skipped if it is known that the resulting buffer is temporary
```

<a id="sym-1870931"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::Page::Page

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 129 · prototype

```
openvdb::OPENVDB_VERSION_NAME::compression::Page::Page()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1870932"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::Page::load

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 132 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::Page::load() const
```

Комментарий исходника

```
@brief load the Page into memory
```

<a id="sym-1870933"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::Page::uncompressedBytes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 136 · prototype

```
long openvdb::OPENVDB_VERSION_NAME::compression::Page::uncompressedBytes() const
```

Комментарий исходника

```
@brief Uncompressed bytes of the Paged data, available
when the header has been read.
```

<a id="sym-1870934"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::Page::buffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 140 · prototype

```
const char * openvdb::OPENVDB_VERSION_NAME::compression::Page::buffer(const int index) const
```

Комментарий исходника

```
@brief Retrieves a data pointer at the specific @param index
@note Will force a Page load when called.
```

<a id="sym-1870935"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::Page::readHeader

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 143 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::Page::readHeader(std::istream &)
```

Комментарий исходника

```
@brief Read the Page header
```

<a id="sym-1870936"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::Page::readBuffers

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 147 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::Page::readBuffers(std::istream &,bool delayed)
```

Комментарий исходника

```
@brief Read the Page buffers. If @a delayed is true, stream
pointers will be stored to load the data lazily.
```

<a id="sym-1870937"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::Page::isOutOfCore

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 150 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::compression::Page::isOutOfCore() const
```

Комментарий исходника

```
@brief Test if the data is out-of-core
```

<a id="sym-1870938"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::Page::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 154 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::Page::copy(const std::unique_ptr<char[]> & temp,int pageSize)
```

Комментарий исходника

```
@brief Convenience method to store a copy of the supplied buffer
```

<a id="sym-1870939"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::Page::decompress

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 157 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::Page::decompress(const std::unique_ptr<char[]> & temp)
```

Комментарий исходника

```
@brief Decompress and store the supplied data
```

<a id="sym-1870940"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::Page::doLoad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 160 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::Page::doLoad() const
```

Комментарий исходника

```
@brief Thread-safe loading of the data
```

<a id="sym-1870941"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PageHandle::PageHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 179 · prototype

```
openvdb::OPENVDB_VERSION_NAME::compression::PageHandle::PageHandle(const Page::Ptr & page,const int index,const int size)
```

Комментарий исходника

```
@brief Create the page handle
@param page a shared ptr to the page that stores the buffer
@param index start position of the buffer to be read
@param size total size of the buffer to be read in bytes
```

<a id="sym-1870942"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PageHandle::page

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 182 · prototype

```
Page & openvdb::OPENVDB_VERSION_NAME::compression::PageHandle::page()
```

Комментарий исходника

```
@brief Retrieve a reference to the stored page
```

<a id="sym-1870943"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PageHandle::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 185 · function

```
int openvdb::OPENVDB_VERSION_NAME::compression::PageHandle::size() const
```

AST · строки 185–185

```
185 Возвращает mSize
```

<a id="sym-1870944"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PageHandle::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 189 · prototype

```
std::unique_ptr<char[]> openvdb::OPENVDB_VERSION_NAME::compression::PageHandle::read()
```

Комментарий исходника

```
@brief Read and return the buffer, loading and decompressing
the Page if necessary.
```

<a id="sym-1870945"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PageHandle::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 192 · function

```
Ptr openvdb::OPENVDB_VERSION_NAME::compression::PageHandle::copy()
```

AST · строки 192–192

```
192 Возвращает Ptr(new PageHandle(mPage, mIndex, mSize))
```

<a id="sym-1870946"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::PagedInputStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 212 · prototype

```
openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::PagedInputStream()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1870947"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::PagedInputStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 214 · prototype

```
openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::PagedInputStream(std::istream & is)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870948"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::setSizeOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 217 · function

```
void openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::setSizeOnly(bool sizeOnly)
```

Выполняет присваивание mSizeOnly из sizeOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–217

```
217 Записывает в mSizeOnly значение sizeOnly
```

<a id="sym-1870949"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::sizeOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 218 · function

```
bool openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::sizeOnly() const
```

AST · строки 218–218

```
218 Возвращает mSizeOnly
```

<a id="sym-1870950"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::getInputStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 221 · function

```
std::istream & openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::getInputStream()
```

Границы Ctags · строки 221–221

```
221 Вызывает OPENVDB_ASSERT(mIs)
221 Возвращает *mIs
```

<a id="sym-1870951"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::setInputStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 222 · function

```
void openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::setInputStream(std::istream & is)
```

AST · строки 222–222

```
222 Записывает в mIs значение &is
```

<a id="sym-1870952"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::createHandle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 225 · prototype

```
PageHandle::Ptr openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::createHandle(std::streamsize n)
```

Комментарий исходника

```
@brief Creates a PageHandle to access the next @param n bytes of the Page.
```

<a id="sym-1870953"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 230 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::PagedInputStream::read(PageHandle::Ptr & pageHandle,std::streamsize n,bool delayed=true)
```

Комментарий исходника

```
@brief Takes a @a pageHandle and updates the referenced page with the
current stream pointer position and if @a delayed is false performs
an immediate read of the data.
```

<a id="sym-1870954"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::PagedOutputStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 249 · prototype

```
openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::PagedOutputStream()
```

Вхождение вызова · строки 249–249

```
249 В теле другой функции вызывается PagedOutputStream(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1870955"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::PagedOutputStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 251 · prototype

```
openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::PagedOutputStream(std::ostream & os)
```

Реализация для этой записи пока не установлена.

<a id="sym-1870956"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::setSizeOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 254 · function

```
void openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::setSizeOnly(bool sizeOnly)
```

Выполняет присваивание mSizeOnly из sizeOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–254

```
254 Записывает в mSizeOnly значение sizeOnly
```

<a id="sym-1870957"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::sizeOnly

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 255 · function

```
bool openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::sizeOnly() const
```

AST · строки 255–255

```
255 Возвращает mSizeOnly
```

<a id="sym-1870958"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::getOutputStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 258 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::getOutputStream()
```

Границы Ctags · строки 258–258

```
258 Вызывает OPENVDB_ASSERT(mOs)
258 Возвращает *mOs
```

<a id="sym-1870959"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::setOutputStream

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 259 · function

```
void openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::setOutputStream(std::ostream & os)
```

AST · строки 259–259

```
259 Записывает в mOs значение &os
```

<a id="sym-1870960"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 262 · prototype

```
PagedOutputStream & openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::write(const char * str,std::streamsize n)
```

Комментарий исходника

```
@brief Writes the given @param str buffer of size @param n
```

<a id="sym-1870961"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::flush

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 265 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::flush()
```

Комментарий исходника

```
@brief Manually flushes the current page to disk if non-zero
```

<a id="sym-1870962"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::compressAndWrite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 270 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::compressAndWrite(const char * buffer,size_t size)
```

Комментарий исходника

```
@brief Compress the @param buffer of @param size bytes and write
out to the stream.
```

<a id="sym-1870963"></a>

## openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::resize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/StreamCompression.h, строка 273 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::compression::PagedOutputStream::resize(size_t size)
```

Комментарий исходника

```
@brief Resize the internal page buffer to @param size bytes
```

<a id="sym-1870964"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::collapseAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 23 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::collapseAttribute(AttributeArray & array,const AttributeSet::Descriptor &,const ValueType & uniformValue)
```

AST · строки 23–28

```
26 Объявляет — AttributeWriteHandle<ValueType> handle(array);
27 Вызывает handle.collapse(uniformValue)
```

<a id="sym-1870965"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::collapseAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 31 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::collapseAttribute(AttributeArray & array,const AttributeSet::Descriptor & descriptor,const Name & uniformValue)
```

AST · строки 31–36

```
34 Объявляет — StringAttributeWriteHandle handle(array, descriptor.getMetadata());
35 Вызывает handle.collapse(uniformValue)
```

<a id="sym-1870966"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::AttributeTypeConversion::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 45 · function

```
const NamePair & openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::AttributeTypeConversion::type()
```

Границы Ctags · строки 45–47

```
46 Возвращает TypedAttributeArray<ValueType, CodecType>::attributeType()
```

<a id="sym-1870967"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::AttributeTypeConversion::type

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 54 · function

```
const NamePair & openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::AttributeTypeConversion::type()
```

Возвращает результат StringAttributeArray::attributeType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 54–54

```
54 Возвращает StringAttributeArray::attributeType()
```

<a id="sym-1870968"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::MetadataStorage::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 64 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::MetadataStorage::add(PointDataTreeT &,const ValueType &)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1870969"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::MetadataStorage::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 67 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::MetadataStorage::add(PointDataTreeT &,const AttributeListType &)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1870970"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::MetadataStorage::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 74 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::MetadataStorage::add(PointDataTreeT & tree,const Name & uniformValue)
```

AST · строки 74–78

```
75 Объявляет — MetaMap& metadata = makeDescriptorUnique(tree)->getMetadata();
76 Объявляет — StringMetaInserter inserter(metadata);
77 Вызывает inserter.insert(uniformValue)
```

<a id="sym-1870971"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::MetadataStorage::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 81 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_attribute_internal::MetadataStorage::add(PointDataTreeT & tree,const AttributeListType & data)
```

AST · строки 81–90

```
82 Объявляет — MetaMap& metadata = makeDescriptorUnique(tree)->getMetadata();
83 Объявляет — StringMetaInserter inserter(metadata);
84 Объявляет — Name value;
86 Цикл — for (size_t i = 0; i < data.size(); i++)
87   Вызывает data.get(value, i)
88   Вызывает inserter.insert(value)
```

<a id="sym-1870972"></a>

## openvdb::OPENVDB_VERSION_NAME::points::appendAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 103 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::appendAttribute(PointDataTreeT & tree,const Name & name,const NamePair & type,const Index strideOrTotalSize,const bool constantStride,const Metadata * defaultValue,const bool hidden,const bool transient)
```

AST · строки 103–159

```
112 Объявляет — auto iter = tree.cbeginLeaf();
114 Если (!iter)
114   Завершает вызов без значения
118 Объявляет — const auto& descriptor = iter->attributeSet().descriptor();
119 Объявляет — const size_t index = descriptor.find(name);
121 Если (index != AttributeSet::INVALID_POS)
122   Вызывает OPENVDB_THROW(KeyError, "Cannot append an attribute with a non-unique name - " << name << ".")
128 Объявляет — auto newDescriptor = descriptor.duplicateAppend(name, type);
132 Если (defaultValue)
133   Вызывает newDescriptor->setDefaultValue(name, *defaultValue)
138 Объявляет — const size_t pos = newDescriptor->find(name);
142 Объявляет — AttributeArray::ScopedRegistryLock lock;
146 Объявляет — tree::LeafManager<PointDataTreeT> leafManager(tree);
147 Вызывает leafManager.foreach( [&](typename PointDataTreeT::LeafNodeType& leaf, size_t /*idx*/) { auto expected = leaf.attributeSet().descriptorPtr(); auto attribute = leaf.appendAttribute(*expected, newDescriptor, pos, strideOrTotalSize, constantStride, defaultValue, &lock); if (hidden) attribute->setHidden(true); if (transient) attribute->setTransient(true); }, /*threaded=*/ true )
```

<a id="sym-1870973"></a>

## openvdb::OPENVDB_VERSION_NAME::points::appendAttribute::__anon6c24f4050102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 148 · function

```
openvdb::OPENVDB_VERSION_NAME::points::appendAttribute::__anon6c24f4050102(typename PointDataTreeT::LeafNodeType& leaf, size_t )
```

Лямбда AST · строки 148–157

```
148 Захват лямбды — [&]
149 Объявляет — auto expected = leaf.attributeSet().descriptorPtr();
151 Объявляет — auto attribute = leaf.appendAttribute(*expected, newDescriptor, pos, strideOrTotalSize, constantStride, defaultValue, &lock);
155 Если (hidden)
155   Вызывает attribute->setHidden(true)
156 Если (transient)
156   Вызывает attribute->setTransient(true)
```

<a id="sym-1870974"></a>

## openvdb::OPENVDB_VERSION_NAME::points::appendAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 166 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::appendAttribute(PointDataTreeT & tree,const std::string & name,const ValueType & uniformValue,const Index strideOrTotalSize,const bool constantStride,const TypedMetadata<ValueType> * defaultValue,const bool hidden,const bool transient)
```

AST · строки 166–195

```
175 Операция — static_assert(!std::is_base_of<AttributeArray, ValueType>::value, "ValueType must not be derived from AttributeArray");
178 Объявляет — using point_attribute_internal::AttributeTypeConversion;
179 Объявляет — using point_attribute_internal::Default;
180 Объявляет — using point_attribute_internal::MetadataStorage;
182 Вызывает appendAttribute(tree, name, AttributeTypeConversion<ValueType, CodecType>::type(), strideOrTotalSize, constantStride, defaultValue, hidden, transient)
189 Объявляет — const bool uniformIsDefault = math::isExactlyEqual(uniformValue, bool(defaultValue) ? defaultValue->value() : Default<ValueType>::value());
191 Если (!uniformIsDefault)
192   Вызывает MetadataStorage<PointDataTreeT, ValueType>::add(tree, uniformValue)
193   Вызывает collapseAttribute<ValueType>(tree, name, uniformValue)
```

<a id="sym-1870975"></a>

## openvdb::OPENVDB_VERSION_NAME::points::collapseAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 202 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::collapseAttribute(PointDataTreeT & tree,const Name & name,const ValueType & uniformValue)
```

AST · строки 202–231

```
206 Операция — static_assert(!std::is_base_of<AttributeArray, ValueType>::value, "ValueType must not be derived from AttributeArray");
209 Объявляет — auto iter = tree.cbeginLeaf();
211 Если (!iter)
211   Завершает вызов без значения
213 Объявляет — const auto& descriptor = iter->attributeSet().descriptor();
217 Объявляет — const size_t index = descriptor.find(name);
218 Если (index == AttributeSet::INVALID_POS)
219   Вызывает OPENVDB_THROW(KeyError, "Cannot find attribute name in PointDataTree.")
222 Объявляет — tree::LeafManager<PointDataTreeT> leafManager(tree);
223 Вызывает leafManager.foreach( [&](typename PointDataTreeT::LeafNodeType& leaf, size_t /*idx*/) { OPENVDB_ASSERT(leaf.hasAttribute(index)); AttributeArray& array = leaf.attributeArray(index); point_attribute_internal::collapseAttribute( array, descriptor, uniformValue); }, /*threaded=*/true )
```

<a id="sym-1870976"></a>

## openvdb::OPENVDB_VERSION_NAME::points::collapseAttribute::__anon6c24f4050202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 224 · function

```
openvdb::OPENVDB_VERSION_NAME::points::collapseAttribute::__anon6c24f4050202(typename PointDataTreeT::LeafNodeType& leaf, size_t )
```

Лямбда AST · строки 224–229

```
224 Захват лямбды — [&]
225 Вызывает OPENVDB_ASSERT(leaf.hasAttribute(index))
226 Объявляет — AttributeArray& array = leaf.attributeArray(index);
227 Вызывает point_attribute_internal::collapseAttribute( array, descriptor, uniformValue)
```

<a id="sym-1870977"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 238 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::dropAttributes(PointDataTreeT & tree,const std::vector<size_t> & indices)
```

AST · строки 238–266

```
241 Объявляет — auto iter = tree.cbeginLeaf();
243 Если (!iter)
243   Завершает вызов без значения
245 Объявляет — const auto& descriptor = iter->attributeSet().descriptor();
249 Объявляет — const size_t positionIndex = descriptor.find("P");
250 Если (positionIndex!= AttributeSet::INVALID_POS && std::find(indices.begin(), indices.end(), positionIndex) != indices.end())
252   Вызывает OPENVDB_THROW(KeyError, "Cannot drop mandatory position attribute.")
257 Объявляет — auto newDescriptor = descriptor.duplicateDrop(indices);
259 Объявляет — tree::LeafManager<PointDataTreeT> leafManager(tree);
260 Вызывает leafManager.foreach( [&](typename PointDataTreeT::LeafNodeType& leaf, size_t /*idx*/) { auto expected = leaf.attributeSet().descriptorPtr(); leaf.dropAttributes(indices, *expected, newDescriptor); }, /*threaded=*/true )
```

<a id="sym-1870978"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropAttributes::__anon6c24f4050302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 261 · function

```
openvdb::OPENVDB_VERSION_NAME::points::dropAttributes::__anon6c24f4050302(typename PointDataTreeT::LeafNodeType& leaf, size_t )
```

Лямбда AST · строки 261–264

```
261 Захват лямбды — [&]
262 Объявляет — auto expected = leaf.attributeSet().descriptorPtr();
263 Вызывает leaf.dropAttributes(indices, *expected, newDescriptor)
```

<a id="sym-1870979"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 273 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::dropAttributes(PointDataTreeT & tree,const std::vector<Name> & names)
```

AST · строки 273–298

```
276 Объявляет — auto iter = tree.cbeginLeaf();
278 Если (!iter)
278   Завершает вызов без значения
280 Объявляет — const AttributeSet& attributeSet = iter->attributeSet();
281 Объявляет — const AttributeSet::Descriptor& descriptor = attributeSet.descriptor();
283 Объявляет — std::vector<size_t> indices;
285 Перебор — for (const Name& name : names)
286   Объявляет — const size_t index = descriptor.find(name);
289   Если (index == AttributeSet::INVALID_POS)
290     Вызывает OPENVDB_THROW(KeyError, "Cannot drop an attribute that does not exist - " << name << ".")
294   Вызывает indices.push_back(index)
297 Вызывает dropAttributes(tree, indices)
```

<a id="sym-1870980"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 305 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::dropAttribute(PointDataTreeT & tree,const size_t & index)
```

AST · строки 305–310

```
308 Объявляет — std::vector<size_t> indices{index};
309 Вызывает dropAttributes(tree, indices)
```

<a id="sym-1870981"></a>

## openvdb::OPENVDB_VERSION_NAME::points::dropAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 314 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::dropAttribute(PointDataTreeT & tree,const Name & name)
```

AST · строки 314–319

```
317 Объявляет — std::vector<Name> names{name};
318 Вызывает dropAttributes(tree, names)
```

<a id="sym-1870982"></a>

## openvdb::OPENVDB_VERSION_NAME::points::renameAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 326 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::renameAttributes(PointDataTreeT & tree,const std::vector<Name> & oldNames,const std::vector<Name> & newNames)
```

AST · строки 326–369

```
330 Если (oldNames.size() != newNames.size())
331   Вызывает OPENVDB_THROW(ValueError, "Mis-matching sizes of name vectors, cannot rename attributes.")
334 Операция — using Descriptor = AttributeSet::Descriptor;
336 Объявляет — auto iter = tree.beginLeaf();
338 Если (!iter)
338   Завершает вызов без значения
340 Объявляет — const AttributeSet& attributeSet = iter->attributeSet();
341 Объявляет — const Descriptor::Ptr descriptor = attributeSet.descriptorPtr();
342 Объявляет — auto newDescriptor = std::make_shared<Descriptor>(*descriptor);
344 Цикл — for (size_t i = 0; i < oldNames.size(); i++)
345   Объявляет — const Name& oldName = oldNames[i];
346   Если (descriptor->find(oldName) == AttributeSet::INVALID_POS)
347     Вызывает OPENVDB_THROW(KeyError, "Cannot find requested attribute - " << oldName << ".")
350   Объявляет — const Name& newName = newNames[i];
351   Если (descriptor->find(newName) != AttributeSet::INVALID_POS)
352     Вызывает OPENVDB_THROW(KeyError, "Cannot rename attribute as new name already exists - " << newName << ".")
356   Объявляет — const AttributeArray* array = attributeSet.getConst(oldName);
357   Вызывает OPENVDB_ASSERT(array)
359   Если (isGroup(*array))
360     Вызывает OPENVDB_THROW(KeyError, "Cannot rename group attribute - " << oldName << ".")
363   Вызывает newDescriptor->rename(oldName, newName)
366 Цикл — for (; iter; ++iter)
367   Вызывает iter->renameAttributes(*descriptor, newDescriptor)
```

<a id="sym-1870983"></a>

## openvdb::OPENVDB_VERSION_NAME::points::renameAttribute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 373 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::renameAttribute(PointDataTreeT & tree,const Name & oldName,const Name & newName)
```

Передаёт управление renameAttributes с аргументами tree, {oldName}, {newName}. Сам вызов записан как отдельная инструкция.

AST · строки 373–378

```
377 Вызывает renameAttributes(tree, {oldName}, {newName})
```

<a id="sym-1870984"></a>

## openvdb::OPENVDB_VERSION_NAME::points::compactAttributes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 385 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::compactAttributes(PointDataTreeT & tree)
```

AST · строки 385–396

```
387 Объявляет — auto iter = tree.beginLeaf();
388 Если (!iter)
388   Завершает вызов без значения
390 Объявляет — tree::LeafManager<PointDataTreeT> leafManager(tree);
391 Вызывает leafManager.foreach( [&](typename PointDataTreeT::LeafNodeType& leaf, size_t /*idx*/) { leaf.compactAttributes(); }, /*threaded=*/ true )
```

<a id="sym-1870985"></a>

## openvdb::OPENVDB_VERSION_NAME::points::compactAttributes::__anon6c24f4050402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointAttributeImpl.h, строка 392 · function

```
openvdb::OPENVDB_VERSION_NAME::points::compactAttributes::__anon6c24f4050402(typename PointDataTreeT::LeafNodeType& leaf, size_t )
```

Лямбда AST · строки 392–394

```
392 Захват лямбды — [&]
393 Вызывает leaf.compactAttributes()
```

<a id="sym-1870986"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::zero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 27 · function

```
T openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::zero()
```

AST · строки 27–27

```
27 Возвращает zeroVal<T>()
```

<a id="sym-1870987"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::handleFromLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 29 · function

```
std::unique_ptr<Handle> openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::handleFromLeaf(const LeafT & leaf,const Index index)
```

AST · строки 29–32

```
30 Объявляет — const AttributeArray& array = leaf.constAttributeArray(index);
31 Возвращает std::make_unique<Handle>(array)
```

<a id="sym-1870988"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::writeHandleFromLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 34 · function

```
std::unique_ptr<WriteHandle> openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::writeHandleFromLeaf(LeafT & leaf,const Index index)
```

AST · строки 34–37

```
35 Объявляет — AttributeArray& array = leaf.attributeArray(index);
36 Возвращает std::make_unique<WriteHandle>(array)
```

<a id="sym-1870989"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::zero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 43 · function

```
openvdb::Name openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::zero()
```

AST · строки 43–43

```
43 Возвращает ""
```

<a id="sym-1870990"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::handleFromLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 45 · function

```
std::unique_ptr<Handle> openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::handleFromLeaf(const LeafT & leaf,const Index index)
```

AST · строки 45–49

```
46 Объявляет — const AttributeArray& array = leaf.constAttributeArray(index);
47 Объявляет — const AttributeSet::Descriptor& descriptor = leaf.attributeSet().descriptor();
48 Возвращает std::make_unique<Handle>(array, descriptor.getMetadata())
```

<a id="sym-1870991"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::writeHandleFromLeaf

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 51 · function

```
std::unique_ptr<WriteHandle> openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConversionTraits::writeHandleFromLeaf(LeafT & leaf,const Index index)
```

AST · строки 51–55

```
52 Объявляет — AttributeArray& array = leaf.attributeArray(index);
53 Объявляет — const AttributeSet::Descriptor& descriptor = leaf.attributeSet().descriptor();
54 Возвращает std::make_unique<WriteHandle>(array, descriptor.getMetadata())
```

<a id="sym-1870992"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::PopulateAttributeOp::PopulateAttributeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 70 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::PopulateAttributeOp::PopulateAttributeOp(const PointIndexTreeType & pointIndexTree,const AttributeListType & data,const size_t index,const Index stride=1)
```

AST · строки 70–77

```
74 Инициализирует — : mPointIndexTree(pointIndexTree) , mData(data) , mIndex(index) , mStride(stride)
77 Пустое тело функции.
```

<a id="sym-1870993"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::PopulateAttributeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 79 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::PopulateAttributeOp::operator ()(const typename LeafManagerT::LeafRange & range) const
```

AST · строки 79–111

```
81 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
85   Объявляет — const PointIndexLeafNode* pointIndexLeaf = mPointIndexTree.probeConstLeaf(leaf->origin());
88   Если (!pointIndexLeaf)
88     Переходит к следующей итерации — continue;
90   Объявляет — auto attributeWriteHandle = ConversionTraits<ValueType>::writeHandleFromLeaf(*leaf, static_cast<Index>(mIndex));
93   Объявляет — Index64 index = 0;
95   Объявляет — const IndexArray& indices = pointIndexLeaf->indices();
97   Перебор — for (const Index64 leafIndex: indices)
99     Объявляет — ValueType value;
100     Цикл — for (Index i = 0; i < mStride; i++)
101       Вызывает mData.get(value, leafIndex, i)
102       Вызывает attributeWriteHandle->set(static_cast<Index>(index), i, value)
104     Операция — index++
109   Вызывает attributeWriteHandle->compact()
```

<a id="sym-1870994"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridPositionOp::ConvertPointDataGridPositionOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 131 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridPositionOp::ConvertPointDataGridPositionOp(Attribute & attribute,const std::vector<Index64> & pointOffsets,const Index64 startOffset,const math::Transform & transform,const size_t index,const FilterT & filter,const bool inCoreOnly)
```

AST · строки 131–150

```
138 Инициализирует — : mAttribute(attribute) , mPointOffsets(pointOffsets) , mStartOffset(startOffset) , mTransform(transform) , mIndex(index) , mFilter(filter) , mInCoreOnly(inCoreOnly)
147 Операция — static_assert(VecTraits<ValueType>::Size == 3 && std::is_floating_point<typename ValueType::ValueType>::value, "ValueType is not Vec3f");
```

<a id="sym-1870995"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridPositionOp::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 153 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridPositionOp::convert(IterT & iter,HandleT & targetHandle,SourceHandleT & sourceHandle,Index64 & offset) const
```

AST · строки 153–162

```
156 Цикл — for (; iter; ++iter)
157   Объявляет — const Vec3d xyz = iter.getCoord().asVec3d();
158   Объявляет — const Vec3d pos = sourceHandle.get(*iter);
159   Вызывает targetHandle.set(static_cast<Index>(offset++), /*stride=*/0, mTransform.indexToWorld(pos + xyz))
```

<a id="sym-1870996"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridPositionOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 164 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridPositionOp::operator ()(const LeafRangeT & range) const
```

AST · строки 164–189

```
166 Объявляет — HandleT pHandle(mAttribute);
168 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
170   Вызывает OPENVDB_ASSERT(leaf.pos() < mPointOffsets.size())
172   Если (mInCoreOnly && leaf->buffer().isOutOfCore())
172     Переходит к следующей итерации — continue;
174   Объявляет — Index64 offset = mStartOffset;
176   Если (leaf.pos() > 0)
176     Обновляет offset операцией += с mPointOffsets[leaf.pos() - 1]
178   Объявляет — auto handle = SourceHandleT::create(leaf->constAttributeArray(mIndex));
180   Если (mFilter.state() == index::ALL)
181     Объявляет — auto iter = leaf->beginIndexOn();
182     Вызывает convert(iter, pHandle, *handle, offset)
184   Иначе
185     Объявляет — auto iter = leaf->beginIndexOn(mFilter);
186     Вызывает convert(iter, pHandle, *handle, offset)
```

<a id="sym-1870997"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridAttributeOp::ConvertPointDataGridAttributeOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 213 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridAttributeOp::ConvertPointDataGridAttributeOp(Attribute & attribute,const std::vector<Index64> & pointOffsets,const Index64 startOffset,const size_t index,const Index stride,const FilterT & filter,const bool inCoreOnly)
```

AST · строки 213–226

```
220 Инициализирует — : mAttribute(attribute) , mPointOffsets(pointOffsets) , mStartOffset(startOffset) , mIndex(index) , mStride(stride) , mFilter(filter) , mInCoreOnly(inCoreOnly)
226 Пустое тело функции.
```

<a id="sym-1870998"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridAttributeOp::convert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 229 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridAttributeOp::convert(IterT & iter,HandleT & targetHandle,SourceHandleT & sourceHandle,Index64 & offset) const
```

AST · строки 229–250

```
232 Если (sourceHandle.isUniform())
233   Объявляет — const ValueType uniformValue(sourceHandle.get(0));
234   Цикл — for (; iter; ++iter)
235     Цикл — for (Index i = 0; i < mStride; i++)
236       Вызывает targetHandle.set(static_cast<Index>(offset), i, uniformValue)
238     Операция — offset++
241 Иначе
242   Цикл — for (; iter; ++iter)
243     Цикл — for (Index i = 0; i < mStride; i++)
244       Вызывает targetHandle.set(static_cast<Index>(offset), i, sourceHandle.get(*iter, /*stride=*/i))
247     Операция — offset++
```

<a id="sym-1870999"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridAttributeOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 252 · function

```
void openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridAttributeOp::operator ()(const LeafRangeT & range) const
```

AST · строки 252–277

```
254 Объявляет — HandleT pHandle(mAttribute);
256 Цикл — for (auto leaf = range.begin(); leaf; ++leaf)
258   Вызывает OPENVDB_ASSERT(leaf.pos() < mPointOffsets.size())
260   Если (mInCoreOnly && leaf->buffer().isOutOfCore())
260     Переходит к следующей итерации — continue;
262   Объявляет — Index64 offset = mStartOffset;
264   Если (leaf.pos() > 0)
264     Обновляет offset операцией += с mPointOffsets[leaf.pos() - 1]
266   Объявляет — auto handle = ConversionTraits<ValueType>::handleFromLeaf( *leaf, static_cast<Index>(mIndex));
269   Если (mFilter.state() == index::ALL)
270     Объявляет — auto iter = leaf->beginIndexOn();
271     Вызывает convert(iter, pHandle, *handle, offset)
272   Иначе
273     Объявляет — auto iter = leaf->beginIndexOn(mFilter);
274     Вызывает convert(iter, pHandle, *handle, offset)
```

<a id="sym-1871000"></a>

## openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridGroupOp::ConvertPointDataGridGroupOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/impl/PointConversionImpl.h, строка 298 · function

```
openvdb::OPENVDB_VERSION_NAME::points::point_conversion_internal::ConvertPointDataGridGroupOp::ConvertPointDataGridGroupOp(Group & group,const std::vector<Index64> & pointOffsets,const Index64 startOffset,const AttributeSet::Descriptor::GroupIndex index,const FilterT & filter,const bool inCoreOnly)
```

AST · строки 298–309

```
304 Инициализирует — : mGroup(group) , mPointOffsets(pointOffsets) , mStartOffset(startOffset) , mIndex(index) , mFilter(filter) , mInCoreOnly(inCoreOnly)
309 Пустое тело функции.
```

