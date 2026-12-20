# Записи 624001–625000

[По модулям](README.md) · [Предыдущий том](symbols-0624.md) · [Следующий том](symbols-0626.md)

<a id="sym-624001"></a>

## cs::Meridian::Meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 151 · prototype

```
PROJ_INTERNAL cs::Meridian::Meridian(const common::Angle & longitudeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624002"></a>

## cs::Meridian::Meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 156 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA cs::Meridian::Meridian(const Meridian & other)
```

Явное объявление · строки 156–156

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624003"></a>

## cs::Meridian::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 157 · prototype

```
Meridian & cs::Meridian::operator =(const Meridian & other)
```

Явное объявление · строки 157–157

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624004"></a>

## cs::CoordinateSystemAxis::~CoordinateSystemAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 176 · prototype

```
PROJ_DLL cs::CoordinateSystemAxis::~CoordinateSystemAxis()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624005"></a>

## cs::CoordinateSystemAxis::abbreviation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 179 · prototype

```
PROJ_DLL const std::string & cs::CoordinateSystemAxis::abbreviation()
```

Реализация для этой записи пока не установлена.

<a id="sym-624006"></a>

## cs::CoordinateSystemAxis::direction

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 180 · prototype

```
PROJ_DLL const AxisDirection & cs::CoordinateSystemAxis::direction()
```

Реализация для этой записи пока не установлена.

<a id="sym-624007"></a>

## cs::CoordinateSystemAxis::unit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 181 · prototype

```
PROJ_DLL const common::UnitOfMeasure & cs::CoordinateSystemAxis::unit()
```

Реализация для этой записи пока не установлена.

<a id="sym-624008"></a>

## cs::CoordinateSystemAxis::minimumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 182 · prototype

```
PROJ_DLL const util::optional<double> & cs::CoordinateSystemAxis::minimumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-624009"></a>

## cs::CoordinateSystemAxis::maximumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 183 · prototype

```
PROJ_DLL const util::optional<double> & cs::CoordinateSystemAxis::maximumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-624010"></a>

## cs::CoordinateSystemAxis::meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 184 · prototype

```
PROJ_DLL const MeridianPtr & cs::CoordinateSystemAxis::meridian()
```

Реализация для этой записи пока не установлена.

<a id="sym-624011"></a>

## cs::CoordinateSystemAxis::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 188 · prototype

```
PROJ_DLL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::create(const util::PropertyMap & properties,const std::string & abbreviationIn,const AxisDirection & directionIn,const common::UnitOfMeasure & unitIn,const MeridianPtr & meridianIn=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-624012"></a>

## cs::CoordinateSystemAxis::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 203 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystemAxis::_exportToWKT(io::WKTFormatter * formatter,int order,bool disableAbbrev) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624013"></a>

## cs::CoordinateSystemAxis::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 206 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystemAxis::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624014"></a>

## cs::CoordinateSystemAxis::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 209 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystemAxis::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624015"></a>

## cs::CoordinateSystemAxis::normalizeAxisName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 212 · prototype

```
PROJ_INTERNAL std::string cs::CoordinateSystemAxis::normalizeAxisName(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-624016"></a>

## cs::CoordinateSystemAxis::createLAT_NORTH

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 215 · prototype

```
PROJ_INTERNAL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::createLAT_NORTH(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624017"></a>

## cs::CoordinateSystemAxis::createLONG_EAST

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 217 · prototype

```
PROJ_INTERNAL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::createLONG_EAST(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624018"></a>

## cs::CoordinateSystemAxis::alterUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 220 · prototype

```
PROJ_INTERNAL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::alterUnit(const common::UnitOfMeasure & newUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624019"></a>

## cs::CoordinateSystemAxis::CoordinateSystemAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 226 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA cs::CoordinateSystemAxis::CoordinateSystemAxis(const CoordinateSystemAxis & other)
```

Явное объявление · строки 226–226

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624020"></a>

## cs::CoordinateSystemAxis::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 227 · prototype

```
CoordinateSystemAxis & cs::CoordinateSystemAxis::operator =(const CoordinateSystemAxis & other)
```

Явное объявление · строки 227–227

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624021"></a>

## cs::CoordinateSystemAxis::CoordinateSystemAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 229 · prototype

```
PROJ_INTERNAL cs::CoordinateSystemAxis::CoordinateSystemAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-624022"></a>

## cs::CoordinateSystem::~CoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 250 · prototype

```
PROJ_DLL cs::CoordinateSystem::~CoordinateSystem()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624023"></a>

## cs::CoordinateSystem::axisList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 254 · prototype

```
PROJ_DLL const std::vector<CoordinateSystemAxisNNPtr> & cs::CoordinateSystem::axisList()
```

Реализация для этой записи пока не установлена.

<a id="sym-624024"></a>

## cs::CoordinateSystem::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 263 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystem::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624025"></a>

## cs::CoordinateSystem::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 266 · prototype

```
PROJ_INTERNAL std::string cs::CoordinateSystem::getWKT2Type(bool) const
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-624026"></a>

## cs::CoordinateSystem::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 268 · prototype

```
PROJ_INTERNAL bool cs::CoordinateSystem::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624027"></a>

## cs::CoordinateSystem::CoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 276 · prototype

```
PROJ_INTERNAL cs::CoordinateSystem::CoordinateSystem(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624028"></a>

## cs::CoordinateSystem::CoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 281 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA cs::CoordinateSystem::CoordinateSystem(const CoordinateSystem & other)
```

Явное объявление · строки 281–281

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624029"></a>

## cs::CoordinateSystem::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 282 · prototype

```
CoordinateSystem & cs::CoordinateSystem::operator =(const CoordinateSystem & other)
```

Явное объявление · строки 282–282

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624030"></a>

## cs::SphericalCS::~SphericalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 310 · prototype

```
PROJ_DLL cs::SphericalCS::~SphericalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624031"></a>

## cs::SphericalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 316 · prototype

```
PROJ_DLL SphericalCSNNPtr cs::SphericalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2,const CoordinateSystemAxisNNPtr & axis3)
```

Реализация для этой записи пока не установлена.

<a id="sym-624032"></a>

## cs::SphericalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 322 · prototype

```
PROJ_DLL SphericalCSNNPtr cs::SphericalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2)
```

Реализация для этой записи пока не установлена.

<a id="sym-624033"></a>

## cs::SphericalCS::SphericalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 327 · prototype

```
PROJ_INTERNAL cs::SphericalCS::SphericalCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624034"></a>

## cs::SphericalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 331 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::SphericalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 331–333

```
332 Возвращает "spherical"
```

<a id="sym-624035"></a>

## cs::SphericalCS::SphericalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 336 · prototype

```
cs::SphericalCS::SphericalCS(const SphericalCS & other)
```

Явное объявление · строки 336–336

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624036"></a>

## cs::EllipsoidalCS::~EllipsoidalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 358 · prototype

```
PROJ_DLL cs::EllipsoidalCS::~EllipsoidalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624037"></a>

## cs::EllipsoidalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 363 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2)
```

Реализация для этой записи пока не установлена.

<a id="sym-624038"></a>

## cs::EllipsoidalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 368 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2,const CoordinateSystemAxisNNPtr & axis3)
```

Реализация для этой записи пока не установлена.

<a id="sym-624039"></a>

## cs::EllipsoidalCS::createLatitudeLongitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 374 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLatitudeLongitude(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624040"></a>

## cs::EllipsoidalCS::createLatitudeLongitudeEllipsoidalHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 376 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLatitudeLongitudeEllipsoidalHeight(const common::UnitOfMeasure & angularUnit,const common::UnitOfMeasure & linearUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624041"></a>

## cs::EllipsoidalCS::createLongitudeLatitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 381 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLongitudeLatitude(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624042"></a>

## cs::EllipsoidalCS::createLongitudeLatitudeEllipsoidalHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 383 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLongitudeLatitudeEllipsoidalHeight(const common::UnitOfMeasure & angularUnit,const common::UnitOfMeasure & linearUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624043"></a>

## cs::EllipsoidalCS::axisOrder

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 403 · prototype

```
PROJ_INTERNAL AxisOrder cs::EllipsoidalCS::axisOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624044"></a>

## cs::EllipsoidalCS::alterAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 406 · prototype

```
PROJ_INTERNAL EllipsoidalCSNNPtr cs::EllipsoidalCS::alterAngularUnit(const common::UnitOfMeasure & angularUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624045"></a>

## cs::EllipsoidalCS::alterLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 409 · prototype

```
PROJ_INTERNAL EllipsoidalCSNNPtr cs::EllipsoidalCS::alterLinearUnit(const common::UnitOfMeasure & linearUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624046"></a>

## cs::EllipsoidalCS::EllipsoidalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 414 · prototype

```
PROJ_INTERNAL cs::EllipsoidalCS::EllipsoidalCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624047"></a>

## cs::EllipsoidalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 418 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::EllipsoidalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 418–420

```
419 Возвращает "ellipsoidal"
```

<a id="sym-624048"></a>

## cs::EllipsoidalCS::EllipsoidalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 423 · prototype

```
cs::EllipsoidalCS::EllipsoidalCS(const EllipsoidalCS & other)
```

Явное объявление · строки 423–423

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624049"></a>

## cs::VerticalCS::~VerticalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 445 · prototype

```
PROJ_DLL cs::VerticalCS::~VerticalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624050"></a>

## cs::VerticalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 449 · prototype

```
PROJ_DLL VerticalCSNNPtr cs::VerticalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-624051"></a>

## cs::VerticalCS::createGravityRelatedHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 453 · prototype

```
PROJ_DLL VerticalCSNNPtr cs::VerticalCS::createGravityRelatedHeight(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624052"></a>

## cs::VerticalCS::VerticalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 463 · prototype

```
PROJ_INTERNAL cs::VerticalCS::VerticalCS(const CoordinateSystemAxisNNPtr & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624053"></a>

## cs::VerticalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 466 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::VerticalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 466–468

```
467 Возвращает "vertical"
```

<a id="sym-624054"></a>

## cs::VerticalCS::VerticalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 471 · prototype

```
cs::VerticalCS::VerticalCS(const VerticalCS & other)
```

Явное объявление · строки 471–471

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624055"></a>

## cs::CartesianCS::~CartesianCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 494 · prototype

```
PROJ_DLL cs::CartesianCS::~CartesianCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624056"></a>

## cs::CartesianCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 498 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2)
```

Реализация для этой записи пока не установлена.

<a id="sym-624057"></a>

## cs::CartesianCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 502 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2,const CoordinateSystemAxisNNPtr & axis3)
```

Реализация для этой записи пока не установлена.

<a id="sym-624058"></a>

## cs::CartesianCS::createEastingNorthing

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 508 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createEastingNorthing(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624059"></a>

## cs::CartesianCS::createNorthingEasting

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 511 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createNorthingEasting(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624060"></a>

## cs::CartesianCS::createNorthPoleEastingSouthNorthingSouth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 514 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createNorthPoleEastingSouthNorthingSouth(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624061"></a>

## cs::CartesianCS::createSouthPoleEastingNorthNorthingNorth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 517 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createSouthPoleEastingNorthNorthingNorth(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624062"></a>

## cs::CartesianCS::createWestingSouthing

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 520 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createWestingSouthing(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624063"></a>

## cs::CartesianCS::createGeocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 523 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createGeocentric(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624064"></a>

## cs::CartesianCS::CartesianCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 533 · prototype

```
PROJ_INTERNAL cs::CartesianCS::CartesianCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624065"></a>

## cs::CartesianCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 537 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::CartesianCS::getWKT2Type(bool) const
```

Границы Ctags · строки 537–539

```
538 Возвращает "Cartesian"
```

<a id="sym-624066"></a>

## cs::CartesianCS::CartesianCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 542 · prototype

```
cs::CartesianCS::CartesianCS(const CartesianCS & other)
```

Явное объявление · строки 542–542

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624067"></a>

## cs::OrdinalCS::~OrdinalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 563 · prototype

```
PROJ_DLL cs::OrdinalCS::~OrdinalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624068"></a>

## cs::OrdinalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 567 · prototype

```
PROJ_DLL OrdinalCSNNPtr cs::OrdinalCS::create(const util::PropertyMap & properties,const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624069"></a>

## cs::OrdinalCS::OrdinalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 571 · prototype

```
PROJ_INTERNAL cs::OrdinalCS::OrdinalCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624070"></a>

## cs::OrdinalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 575 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::OrdinalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 575–577

```
576 Возвращает "ordinal"
```

<a id="sym-624071"></a>

## cs::OrdinalCS::OrdinalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 580 · prototype

```
cs::OrdinalCS::OrdinalCS(const OrdinalCS & other)
```

Явное объявление · строки 580–580

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624072"></a>

## cs::ParametricCS::~ParametricCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 599 · prototype

```
PROJ_DLL cs::ParametricCS::~ParametricCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624073"></a>

## cs::ParametricCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 603 · prototype

```
PROJ_DLL ParametricCSNNPtr cs::ParametricCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624074"></a>

## cs::ParametricCS::ParametricCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 607 · prototype

```
PROJ_INTERNAL cs::ParametricCS::ParametricCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624075"></a>

## cs::ParametricCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 611 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::ParametricCS::getWKT2Type(bool) const
```

Границы Ctags · строки 611–613

```
612 Возвращает "parametric"
```

<a id="sym-624076"></a>

## cs::ParametricCS::ParametricCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 616 · prototype

```
cs::ParametricCS::ParametricCS(const ParametricCS & other)
```

Явное объявление · строки 616–616

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624077"></a>

## cs::TemporalCS::~TemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 637 · prototype

```
PROJ_DLL cs::TemporalCS::~TemporalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624078"></a>

## cs::TemporalCS::TemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 641 · prototype

```
PROJ_INTERNAL cs::TemporalCS::TemporalCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-624079"></a>

## cs::TemporalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 645 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::TemporalCS::getWKT2Type(bool use2019Keywords) const
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-624080"></a>

## cs::TemporalCS::TemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 648 · prototype

```
cs::TemporalCS::TemporalCS(const TemporalCS & other)
```

Явное объявление · строки 648–648

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624081"></a>

## cs::DateTimeTemporalCS::~DateTimeTemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 671 · prototype

```
PROJ_DLL cs::DateTimeTemporalCS::~DateTimeTemporalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624082"></a>

## cs::DateTimeTemporalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 675 · prototype

```
PROJ_DLL DateTimeTemporalCSNNPtr cs::DateTimeTemporalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-624083"></a>

## cs::DateTimeTemporalCS::DateTimeTemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 679 · prototype

```
PROJ_INTERNAL cs::DateTimeTemporalCS::DateTimeTemporalCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-624084"></a>

## cs::DateTimeTemporalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 683 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::DateTimeTemporalCS::getWKT2Type(bool use2019Keywords) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624085"></a>

## cs::DateTimeTemporalCS::DateTimeTemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 686 · prototype

```
cs::DateTimeTemporalCS::DateTimeTemporalCS(const DateTimeTemporalCS & other)
```

Явное объявление · строки 686–686

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624086"></a>

## cs::TemporalCountCS::~TemporalCountCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 707 · prototype

```
PROJ_DLL cs::TemporalCountCS::~TemporalCountCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624087"></a>

## cs::TemporalCountCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 711 · prototype

```
PROJ_DLL TemporalCountCSNNPtr cs::TemporalCountCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-624088"></a>

## cs::TemporalCountCS::TemporalCountCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 715 · prototype

```
PROJ_INTERNAL cs::TemporalCountCS::TemporalCountCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-624089"></a>

## cs::TemporalCountCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 719 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::TemporalCountCS::getWKT2Type(bool use2019Keywords) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624090"></a>

## cs::TemporalCountCS::TemporalCountCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 722 · prototype

```
cs::TemporalCountCS::TemporalCountCS(const TemporalCountCS & other)
```

Явное объявление · строки 722–722

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624091"></a>

## cs::TemporalMeasureCS::~TemporalMeasureCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 743 · prototype

```
PROJ_DLL cs::TemporalMeasureCS::~TemporalMeasureCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624092"></a>

## cs::TemporalMeasureCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 747 · prototype

```
PROJ_DLL TemporalMeasureCSNNPtr cs::TemporalMeasureCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-624093"></a>

## cs::TemporalMeasureCS::TemporalMeasureCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 751 · prototype

```
PROJ_INTERNAL cs::TemporalMeasureCS::TemporalMeasureCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-624094"></a>

## cs::TemporalMeasureCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 755 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::TemporalMeasureCS::getWKT2Type(bool use2019Keywords) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624095"></a>

## cs::TemporalMeasureCS::TemporalMeasureCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/coordinatesystem.hpp, строка 758 · prototype

```
cs::TemporalMeasureCS::TemporalMeasureCS(const TemporalMeasureCS & other)
```

Явное объявление · строки 758–758

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624096"></a>

## crs::CRS::~CRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 94 · prototype

```
PROJ_DLL crs::CRS::~CRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624097"></a>

## crs::CRS::extractGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 99 · prototype

```
PROJ_DLL GeodeticCRSPtr crs::CRS::extractGeodeticCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624098"></a>

## crs::CRS::extractGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 100 · prototype

```
PROJ_DLL GeographicCRSPtr crs::CRS::extractGeographicCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624099"></a>

## crs::CRS::extractVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 101 · prototype

```
PROJ_DLL VerticalCRSPtr crs::CRS::extractVerticalCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624100"></a>

## crs::CRS::createBoundCRSToWGS84IfPossible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 102 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::createBoundCRSToWGS84IfPossible(const io::DatabaseContextPtr & dbContext,operation::CoordinateOperationContext::IntermediateCRSUse allowIntermediateCRSUse) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624101"></a>

## crs::CRS::stripVerticalComponent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 106 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::stripVerticalComponent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624102"></a>

## crs::CRS::canonicalBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 108 · prototype

```
PROJ_DLL const BoundCRSPtr & crs::CRS::canonicalBoundCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-624103"></a>

## crs::CRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 111 · prototype

```
PROJ_DLL std::list<std::pair<CRSNNPtr,int>> crs::CRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Вхождение вызова · строки 111–111

```
111 В теле другой функции вызывается identify(const io::AuthorityFactoryPtr &authorityFactory). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-624104"></a>

## crs::CRS::getNonDeprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 114 · prototype

```
PROJ_DLL std::list<CRSNNPtr> crs::CRS::getNonDeprecated(const io::DatabaseContextNNPtr & dbContext) const
```

Вхождение вызова · строки 114–114

```
114 В теле другой функции вызывается getNonDeprecated(const io::DatabaseContextNNPtr &dbContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-624105"></a>

## crs::CRS::promoteTo3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 117 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::promoteTo3D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Вхождение вызова · строки 117–118

```
117 В теле другой функции вызывается promoteTo3D(const std::string &newName, const io::DatabaseContextPtr &dbContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-624106"></a>

## crs::CRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 120 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624107"></a>

## crs::CRS::shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 128 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624108"></a>

## crs::CRS::alterName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 130 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterName(const std::string & newName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624109"></a>

## crs::CRS::alterId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 132 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterId(const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624110"></a>

## crs::CRS::getExtensionProj4

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 135 · prototype

```
PROJ_INTERNAL const std::string & crs::CRS::getExtensionProj4() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624111"></a>

## crs::CRS::alterGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 138 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterGeodeticCRS(const GeodeticCRSNNPtr & newGeodCRS) const
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается alterGeodeticCRS(const GeodeticCRSNNPtr &newGeodCRS). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-624112"></a>

## crs::CRS::alterCSLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 141 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterCSLinearUnit(const common::UnitOfMeasure & unit) const
```

Вхождение вызова · строки 141–141

```
141 В теле другой функции вызывается alterCSLinearUnit(const common::UnitOfMeasure &unit). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-624113"></a>

## crs::CRS::mustAxisOrderBeSwitchedForVisualization

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 143 · prototype

```
PROJ_INTERNAL bool crs::CRS::mustAxisOrderBeSwitchedForVisualization() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624114"></a>

## crs::CRS::applyAxisOrderReversal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 145 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::applyAxisOrderReversal(const char * nameSuffix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624115"></a>

## crs::CRS::normalizeForVisualization

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 147 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::normalizeForVisualization() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624116"></a>

## crs::CRS::allowNonConformantWKT1Export

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 149 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::allowNonConformantWKT1Export() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624117"></a>

## crs::CRS::attachOriginalCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 152 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::attachOriginalCompoundCRS(const CompoundCRSNNPtr & compoundCRS) const
```

Вхождение вызова · строки 152–152

```
152 В теле другой функции вызывается attachOriginalCompoundCRS(const CompoundCRSNNPtr &compoundCRS). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-624118"></a>

## crs::CRS::promoteTo3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 154 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::promoteTo3D(const std::string & newName,const io::DatabaseContextPtr & dbContext,const cs::CoordinateSystemAxisNNPtr & verticalAxisIfNotAlreadyPresent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624119"></a>

## crs::CRS::hasImplicitCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 159 · prototype

```
PROJ_INTERNAL bool crs::CRS::hasImplicitCS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624120"></a>

## crs::CRS::hasOver

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 161 · prototype

```
PROJ_INTERNAL bool crs::CRS::hasOver() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624121"></a>

## crs::CRS::getResolvedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 164 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::getResolvedCRS(const CRSNNPtr & crs,const io::AuthorityFactoryPtr & authFactory,metadata::ExtentPtr & extentOut)
```

Вхождение вызова · строки 164–166

```
164 В теле другой функции вызывается getResolvedCRS(const CRSNNPtr &crs, const io::AuthorityFactoryPtr &authFactory, metadata::ExtentPtr &extentOut). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-624122"></a>

## crs::CRS::CRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 170 · prototype

```
PROJ_INTERNAL crs::CRS::CRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-624123"></a>

## crs::CRS::CRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 171 · prototype

```
PROJ_INTERNAL crs::CRS::CRS(const CRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624124"></a>

## crs::CRS::setCanonicalBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 173 · prototype

```
PROJ_INTERNAL void crs::CRS::setCanonicalBoundCRS(const BoundCRSNNPtr & boundCRS)
```

Реализация для этой записи пока не установлена.

<a id="sym-624125"></a>

## crs::CRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 175 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::_shallowClone() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-624126"></a>

## crs::CRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 178 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::CRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624127"></a>

## crs::CRS::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 181 · prototype

```
PROJ_INTERNAL void crs::CRS::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-624128"></a>

## crs::SingleCRS::~SingleCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 199 · prototype

```
PROJ_DLL crs::SingleCRS::~SingleCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624129"></a>

## crs::SingleCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 202 · prototype

```
PROJ_DLL const datum::DatumPtr & crs::SingleCRS::datum()
```

Реализация для этой записи пока не установлена.

<a id="sym-624130"></a>

## crs::SingleCRS::datumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 203 · prototype

```
PROJ_DLL const datum::DatumEnsemblePtr & crs::SingleCRS::datumEnsemble()
```

Реализация для этой записи пока не установлена.

<a id="sym-624131"></a>

## crs::SingleCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 204 · prototype

```
PROJ_DLL const cs::CoordinateSystemNNPtr & crs::SingleCRS::coordinateSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-624132"></a>

## crs::SingleCRS::datumNonNull

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 213 · prototype

```
PROJ_INTERNAL const datum::DatumNNPtr crs::SingleCRS::datumNonNull(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624133"></a>

## crs::SingleCRS::SingleCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 217 · prototype

```
PROJ_INTERNAL crs::SingleCRS::SingleCRS(const datum::DatumPtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624134"></a>

## crs::SingleCRS::SingleCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 220 · prototype

```
PROJ_INTERNAL crs::SingleCRS::SingleCRS(const SingleCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624135"></a>

## crs::SingleCRS::baseIsEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 223 · prototype

```
PROJ_INTERNAL bool crs::SingleCRS::baseIsEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624136"></a>

## crs::SingleCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 230 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA SingleCRS & crs::SingleCRS::operator =(const SingleCRS & other)
```

Явное объявление · строки 230–230

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624137"></a>

## crs::GeodeticCRS::~GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 259 · prototype

```
PROJ_DLL crs::GeodeticCRS::~GeodeticCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624138"></a>

## crs::GeodeticCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 262 · prototype

```
PROJ_DLL const datum::GeodeticReferenceFramePtr & crs::GeodeticCRS::datum()
```

Реализация для этой записи пока не установлена.

<a id="sym-624139"></a>

## crs::GeodeticCRS::primeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 264 · prototype

```
PROJ_DLL const datum::PrimeMeridianNNPtr & crs::GeodeticCRS::primeMeridian()
```

Реализация для этой записи пока не установлена.

<a id="sym-624140"></a>

## crs::GeodeticCRS::ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 265 · prototype

```
PROJ_DLL const datum::EllipsoidNNPtr & crs::GeodeticCRS::ellipsoid()
```

Реализация для этой записи пока не установлена.

<a id="sym-624141"></a>

## crs::GeodeticCRS::velocityModel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 271 · prototype

```
PROJ_DLL const std::vector<operation::PointMotionOperationNNPtr> & crs::GeodeticCRS::velocityModel()
```

Вхождение вызова · строки 271–271

```
271 В теле другой функции вызывается velocityModel(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-624142"></a>

## crs::GeodeticCRS::isGeocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 275 · prototype

```
PROJ_DLL bool crs::GeodeticCRS::isGeocentric()
```

Реализация для этой записи пока не установлена.

<a id="sym-624143"></a>

## crs::GeodeticCRS::isSphericalPlanetocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 277 · prototype

```
PROJ_DLL bool crs::GeodeticCRS::isSphericalPlanetocentric()
```

Реализация для этой записи пока не установлена.

<a id="sym-624144"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 280 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFrameNNPtr & datum,const cs::SphericalCSNNPtr & cs)
```

Вхождение вызова · строки 280–282

```
280 В теле другой функции вызывается create(const util::PropertyMap &properties, const datum::GeodeticReferenceFrameNNPtr &datum, const cs::SphericalCSNNPtr &cs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-624145"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 285 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFrameNNPtr & datum,const cs::CartesianCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-624146"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 290 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFramePtr & datum,const datum::DatumEnsemblePtr & datumEnsemble,const cs::SphericalCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-624147"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 296 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFramePtr & datum,const datum::DatumEnsemblePtr & datumEnsemble,const cs::CartesianCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-624148"></a>

## crs::GeodeticCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 304 · prototype

```
PROJ_DLL std::list<std::pair<GeodeticCRSNNPtr,int>> crs::GeodeticCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624149"></a>

## crs::GeodeticCRS::datumNonNull

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 312 · prototype

```
PROJ_INTERNAL const datum::GeodeticReferenceFrameNNPtr crs::GeodeticCRS::datumNonNull(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624150"></a>

## crs::GeodeticCRS::addGeocentricUnitConversionIntoPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 314 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::addGeocentricUnitConversionIntoPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624151"></a>

## crs::GeodeticCRS::addAngularUnitConvertAndAxisSwap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 318 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::addAngularUnitConvertAndAxisSwap(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624152"></a>

## crs::GeodeticCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 320 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624153"></a>

## crs::GeodeticCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 323 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624154"></a>

## crs::GeodeticCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 326 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624155"></a>

## crs::GeodeticCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 329 · prototype

```
PROJ_INTERNAL bool crs::GeodeticCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624156"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 338 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624157"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 341 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::SphericalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624158"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 344 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624159"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 347 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const GeodeticCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624160"></a>

## crs::GeodeticCRS::createEPSG_4978

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 349 · prototype

```
PROJ_INTERNAL GeodeticCRSNNPtr crs::GeodeticCRS::createEPSG_4978()
```

Реализация для этой записи пока не установлена.

<a id="sym-624161"></a>

## crs::GeodeticCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 351 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::GeodeticCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624162"></a>

## crs::GeodeticCRS::_exportToJSONInternal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 353 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToJSONInternal(io::JSONFormatter * formatter,const char * objectName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624163"></a>

## crs::GeodeticCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 358 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::GeodeticCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624164"></a>

## crs::GeodeticCRS::_isEquivalentToNoTypeCheck

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 361 · prototype

```
PROJ_INTERNAL bool crs::GeodeticCRS::_isEquivalentToNoTypeCheck(const util::IComparable * other,util::IComparable::Criterion criterion,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624165"></a>

## crs::GeodeticCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 370 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GeodeticCRS & crs::GeodeticCRS::operator =(const GeodeticCRS & other)
```

Явное объявление · строки 370–370

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624166"></a>

## crs::GeographicCRS::~GeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 387 · prototype

```
PROJ_DLL crs::GeographicCRS::~GeographicCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624167"></a>

## crs::GeographicCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 390 · prototype

```
PROJ_DLL const cs::EllipsoidalCSNNPtr & crs::GeographicCRS::coordinateSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-624168"></a>

## crs::GeographicCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 394 · prototype

```
PROJ_DLL GeographicCRSNNPtr crs::GeographicCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFrameNNPtr & datum,const cs::EllipsoidalCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-624169"></a>

## crs::GeographicCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 398 · prototype

```
PROJ_DLL GeographicCRSNNPtr crs::GeographicCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFramePtr & datum,const datum::DatumEnsemblePtr & datumEnsemble,const cs::EllipsoidalCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-624170"></a>

## crs::GeographicCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 404 · prototype

```
PROJ_DLL GeographicCRSNNPtr crs::GeographicCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624171"></a>

## crs::GeographicCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 421 · prototype

```
PROJ_INTERNAL void crs::GeographicCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624172"></a>

## crs::GeographicCRS::is2DPartOf3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 424 · prototype

```
PROJ_DLL bool crs::GeographicCRS::is2DPartOf3D(util::nn<const GeographicCRS * > other,const io::DatabaseContextPtr & dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-624173"></a>

## crs::GeographicCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 428 · prototype

```
PROJ_INTERNAL bool crs::GeographicCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624174"></a>

## crs::GeographicCRS::GeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 437 · prototype

```
PROJ_INTERNAL crs::GeographicCRS::GeographicCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624175"></a>

## crs::GeographicCRS::GeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 440 · prototype

```
PROJ_INTERNAL crs::GeographicCRS::GeographicCRS(const GeographicCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624176"></a>

## crs::GeographicCRS::createEPSG_4267

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 442 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4267()
```

Реализация для этой записи пока не установлена.

<a id="sym-624177"></a>

## crs::GeographicCRS::createEPSG_4269

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 443 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4269()
```

Реализация для этой записи пока не установлена.

<a id="sym-624178"></a>

## crs::GeographicCRS::createEPSG_4326

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 444 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4326()
```

Реализация для этой записи пока не установлена.

<a id="sym-624179"></a>

## crs::GeographicCRS::createOGC_CRS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 445 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createOGC_CRS84()
```

Реализация для этой записи пока не установлена.

<a id="sym-624180"></a>

## crs::GeographicCRS::createEPSG_4807

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 446 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4807()
```

Реализация для этой записи пока не установлена.

<a id="sym-624181"></a>

## crs::GeographicCRS::createEPSG_4979

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 447 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4979()
```

Реализация для этой записи пока не установлена.

<a id="sym-624182"></a>

## crs::GeographicCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 449 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::GeographicCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624183"></a>

## crs::GeographicCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 456 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GeographicCRS & crs::GeographicCRS::operator =(const GeographicCRS & other)
```

Явное объявление · строки 456–456

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624184"></a>

## crs::VerticalCRS::~VerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 481 · prototype

```
PROJ_DLL crs::VerticalCRS::~VerticalCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624185"></a>

## crs::VerticalCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 484 · prototype

```
PROJ_DLL const datum::VerticalReferenceFramePtr crs::VerticalCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624186"></a>

## crs::VerticalCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 485 · prototype

```
PROJ_DLL const cs::VerticalCSNNPtr crs::VerticalCRS::coordinateSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624187"></a>

## crs::VerticalCRS::geoidModel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 487 · prototype

```
PROJ_DLL const std::vector<operation::TransformationNNPtr> & crs::VerticalCRS::geoidModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-624188"></a>

## crs::VerticalCRS::velocityModel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 489 · prototype

```
PROJ_DLL const std::vector<operation::PointMotionOperationNNPtr> & crs::VerticalCRS::velocityModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-624189"></a>

## crs::VerticalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 492 · prototype

```
PROJ_DLL VerticalCRSNNPtr crs::VerticalCRS::create(const util::PropertyMap & properties,const datum::VerticalReferenceFrameNNPtr & datumIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624190"></a>

## crs::VerticalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 497 · prototype

```
PROJ_DLL VerticalCRSNNPtr crs::VerticalCRS::create(const util::PropertyMap & properties,const datum::VerticalReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624191"></a>

## crs::VerticalCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 503 · prototype

```
PROJ_DLL std::list<std::pair<VerticalCRSNNPtr,int>> crs::VerticalCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624192"></a>

## crs::VerticalCRS::datumNonNull

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 511 · prototype

```
PROJ_INTERNAL const datum::VerticalReferenceFrameNNPtr crs::VerticalCRS::datumNonNull(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624193"></a>

## crs::VerticalCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 513 · prototype

```
PROJ_INTERNAL void crs::VerticalCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624194"></a>

## crs::VerticalCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 516 · prototype

```
PROJ_INTERNAL void crs::VerticalCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624195"></a>

## crs::VerticalCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 519 · prototype

```
PROJ_INTERNAL void crs::VerticalCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624196"></a>

## crs::VerticalCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 522 · prototype

```
PROJ_INTERNAL bool crs::VerticalCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624197"></a>

## crs::VerticalCRS::VerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 531 · prototype

```
PROJ_INTERNAL crs::VerticalCRS::VerticalCRS(const datum::VerticalReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624198"></a>

## crs::VerticalCRS::VerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 534 · prototype

```
PROJ_INTERNAL crs::VerticalCRS::VerticalCRS(const VerticalCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624199"></a>

## crs::VerticalCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 537 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::VerticalCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624200"></a>

## crs::VerticalCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 541 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL CRSNNPtr crs::VerticalCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624201"></a>

## crs::VerticalCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 545 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA VerticalCRS & crs::VerticalCRS::operator =(const VerticalCRS & other)
```

Явное объявление · строки 545–545

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624202"></a>

## crs::DerivedCRS::~DerivedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 565 · prototype

```
PROJ_DLL crs::DerivedCRS::~DerivedCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624203"></a>

## crs::DerivedCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 568 · prototype

```
PROJ_DLL const SingleCRSNNPtr & crs::DerivedCRS::baseCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-624204"></a>

## crs::DerivedCRS::derivingConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 569 · prototype

```
PROJ_DLL const operation::ConversionNNPtr crs::DerivedCRS::derivingConversion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624205"></a>

## crs::DerivedCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 579 · prototype

```
PROJ_INTERNAL void crs::DerivedCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624206"></a>

## crs::DerivedCRS::DerivedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 586 · prototype

```
PROJ_INTERNAL crs::DerivedCRS::DerivedCRS(const SingleCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CoordinateSystemNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-624207"></a>

## crs::DerivedCRS::DerivedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 589 · prototype

```
PROJ_INTERNAL crs::DerivedCRS::DerivedCRS(const DerivedCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624208"></a>

## crs::DerivedCRS::setDerivingConversionCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 591 · prototype

```
PROJ_INTERNAL void crs::DerivedCRS::setDerivingConversionCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-624209"></a>

## crs::DerivedCRS::baseExportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 593 · prototype

```
PROJ_INTERNAL void crs::DerivedCRS::baseExportToWKT(io::WKTFormatter * formatter,const std::string & keyword,const std::string & baseKeyword) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624210"></a>

## crs::DerivedCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 597 · prototype

```
PROJ_INTERNAL bool crs::DerivedCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624211"></a>

## crs::DerivedCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 603 · prototype

```
PROJ_INTERNAL const char * crs::DerivedCRS::className() const
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-624212"></a>

## crs::DerivedCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 607 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedCRS & crs::DerivedCRS::operator =(const DerivedCRS & other)
```

Явное объявление · строки 607–607

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624213"></a>

## crs::ProjectedCRS::~ProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 639 · prototype

```
PROJ_DLL crs::ProjectedCRS::~ProjectedCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624214"></a>

## crs::ProjectedCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 642 · prototype

```
PROJ_DLL const GeodeticCRSNNPtr & crs::ProjectedCRS::baseCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-624215"></a>

## crs::ProjectedCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 643 · prototype

```
PROJ_DLL const cs::CartesianCSNNPtr & crs::ProjectedCRS::coordinateSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-624216"></a>

## crs::ProjectedCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 646 · prototype

```
PROJ_DLL ProjectedCRSNNPtr crs::ProjectedCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624217"></a>

## crs::ProjectedCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 652 · prototype

```
PROJ_DLL std::list<std::pair<ProjectedCRSNNPtr,int>> crs::ProjectedCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624218"></a>

## crs::ProjectedCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 655 · prototype

```
PROJ_DLL ProjectedCRSNNPtr crs::ProjectedCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624219"></a>

## crs::ProjectedCRS::addUnitConvertAndAxisSwap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 664 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::addUnitConvertAndAxisSwap(const std::vector<cs::CoordinateSystemAxisNNPtr> & axisListIn,io::PROJStringFormatter * formatter,bool axisSpecFound)
```

Реализация для этой записи пока не установлена.

<a id="sym-624220"></a>

## crs::ProjectedCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 668 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624221"></a>

## crs::ProjectedCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 671 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624222"></a>

## crs::ProjectedCRS::alterParametersLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 674 · prototype

```
PROJ_FOR_TEST ProjectedCRSNNPtr crs::ProjectedCRS::alterParametersLinearUnit(const common::UnitOfMeasure & unit,bool convertToNewUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624223"></a>

## crs::ProjectedCRS::ProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 681 · prototype

```
PROJ_INTERNAL crs::ProjectedCRS::ProjectedCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624224"></a>

## crs::ProjectedCRS::ProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 684 · prototype

```
PROJ_INTERNAL crs::ProjectedCRS::ProjectedCRS(const ProjectedCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624225"></a>

## crs::ProjectedCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 686 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624226"></a>

## crs::ProjectedCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 689 · prototype

```
PROJ_INTERNAL bool crs::ProjectedCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624227"></a>

## crs::ProjectedCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 696 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::ProjectedCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624228"></a>

## crs::ProjectedCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 698 · function

```
PROJ_INTERNAL const char * crs::ProjectedCRS::className() const
```

AST · строки 698–700

```
699 Возвращает "ProjectedCRS"
```

<a id="sym-624229"></a>

## crs::ProjectedCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 704 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL CRSNNPtr crs::ProjectedCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624230"></a>

## crs::ProjectedCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 708 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ProjectedCRS & crs::ProjectedCRS::operator =(const ProjectedCRS & other)
```

Явное объявление · строки 708–708

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624231"></a>

## crs::TemporalCRS::~TemporalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 727 · prototype

```
PROJ_DLL crs::TemporalCRS::~TemporalCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624232"></a>

## crs::TemporalCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 730 · prototype

```
PROJ_DLL const datum::TemporalDatumNNPtr crs::TemporalCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624233"></a>

## crs::TemporalCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 732 · prototype

```
PROJ_DLL const cs::TemporalCSNNPtr crs::TemporalCRS::coordinateSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624234"></a>

## crs::TemporalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 735 · prototype

```
PROJ_DLL TemporalCRSNNPtr crs::TemporalCRS::create(const util::PropertyMap & properties,const datum::TemporalDatumNNPtr & datumIn,const cs::TemporalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624235"></a>

## crs::TemporalCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 740 · prototype

```
PROJ_INTERNAL void crs::TemporalCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624236"></a>

## crs::TemporalCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 743 · prototype

```
PROJ_INTERNAL void crs::TemporalCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624237"></a>

## crs::TemporalCRS::TemporalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 749 · prototype

```
PROJ_INTERNAL crs::TemporalCRS::TemporalCRS(const datum::TemporalDatumNNPtr & datumIn,const cs::TemporalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624238"></a>

## crs::TemporalCRS::TemporalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 751 · prototype

```
PROJ_INTERNAL crs::TemporalCRS::TemporalCRS(const TemporalCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624239"></a>

## crs::TemporalCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 755 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL CRSNNPtr crs::TemporalCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624240"></a>

## crs::TemporalCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 757 · prototype

```
PROJ_INTERNAL bool crs::TemporalCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624241"></a>

## crs::TemporalCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 765 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA TemporalCRS & crs::TemporalCRS::operator =(const TemporalCRS & other)
```

Явное объявление · строки 765–765

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624242"></a>

## crs::EngineeringCRS::~EngineeringCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 791 · prototype

```
PROJ_DLL crs::EngineeringCRS::~EngineeringCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624243"></a>

## crs::EngineeringCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 794 · prototype

```
PROJ_DLL const datum::EngineeringDatumNNPtr crs::EngineeringCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624244"></a>

## crs::EngineeringCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 797 · prototype

```
PROJ_DLL EngineeringCRSNNPtr crs::EngineeringCRS::create(const util::PropertyMap & properties,const datum::EngineeringDatumNNPtr & datumIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624245"></a>

## crs::EngineeringCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 802 · prototype

```
PROJ_INTERNAL void crs::EngineeringCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624246"></a>

## crs::EngineeringCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 805 · prototype

```
PROJ_INTERNAL void crs::EngineeringCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624247"></a>

## crs::EngineeringCRS::EngineeringCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 811 · prototype

```
PROJ_INTERNAL crs::EngineeringCRS::EngineeringCRS(const datum::EngineeringDatumNNPtr & datumIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624248"></a>

## crs::EngineeringCRS::EngineeringCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 813 · prototype

```
PROJ_INTERNAL crs::EngineeringCRS::EngineeringCRS(const EngineeringCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624249"></a>

## crs::EngineeringCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 815 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::EngineeringCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624250"></a>

## crs::EngineeringCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 817 · prototype

```
PROJ_INTERNAL bool crs::EngineeringCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624251"></a>

## crs::EngineeringCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 827 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA EngineeringCRS & crs::EngineeringCRS::operator =(const EngineeringCRS & other)
```

Явное объявление · строки 827–827

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624252"></a>

## crs::ParametricCRS::~ParametricCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 850 · prototype

```
PROJ_DLL crs::ParametricCRS::~ParametricCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624253"></a>

## crs::ParametricCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 853 · prototype

```
PROJ_DLL const datum::ParametricDatumNNPtr crs::ParametricCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624254"></a>

## crs::ParametricCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 855 · prototype

```
PROJ_DLL const cs::ParametricCSNNPtr crs::ParametricCRS::coordinateSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624255"></a>

## crs::ParametricCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 858 · prototype

```
PROJ_DLL ParametricCRSNNPtr crs::ParametricCRS::create(const util::PropertyMap & properties,const datum::ParametricDatumNNPtr & datumIn,const cs::ParametricCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624256"></a>

## crs::ParametricCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 863 · prototype

```
PROJ_INTERNAL void crs::ParametricCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624257"></a>

## crs::ParametricCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 866 · prototype

```
PROJ_INTERNAL void crs::ParametricCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624258"></a>

## crs::ParametricCRS::ParametricCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 872 · prototype

```
PROJ_INTERNAL crs::ParametricCRS::ParametricCRS(const datum::ParametricDatumNNPtr & datumIn,const cs::ParametricCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624259"></a>

## crs::ParametricCRS::ParametricCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 874 · prototype

```
PROJ_INTERNAL crs::ParametricCRS::ParametricCRS(const ParametricCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624260"></a>

## crs::ParametricCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 876 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::ParametricCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624261"></a>

## crs::ParametricCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 878 · prototype

```
PROJ_INTERNAL bool crs::ParametricCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624262"></a>

## crs::ParametricCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 888 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ParametricCRS & crs::ParametricCRS::operator =(const ParametricCRS & other)
```

Явное объявление · строки 888–888

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624263"></a>

## crs::InvalidCompoundCRSException::InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 898 · prototype

```
PROJ_INTERNAL crs::InvalidCompoundCRSException::InvalidCompoundCRSException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624264"></a>

## crs::InvalidCompoundCRSException::InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 899 · prototype

```
PROJ_INTERNAL crs::InvalidCompoundCRSException::InvalidCompoundCRSException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-624265"></a>

## crs::InvalidCompoundCRSException::InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 902 · prototype

```
PROJ_DLL crs::InvalidCompoundCRSException::InvalidCompoundCRSException(const InvalidCompoundCRSException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624266"></a>

## crs::InvalidCompoundCRSException::~InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 903 · prototype

```
PROJ_DLL crs::InvalidCompoundCRSException::~InvalidCompoundCRSException()
```

Реализация для этой записи пока не установлена.

<a id="sym-624267"></a>

## crs::CompoundCRS::~CompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 926 · prototype

```
PROJ_DLL crs::CompoundCRS::~CompoundCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624268"></a>

## crs::CompoundCRS::componentReferenceSystems

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 930 · prototype

```
PROJ_DLL const std::vector<CRSNNPtr> & crs::CompoundCRS::componentReferenceSystems()
```

Реализация для этой записи пока не установлена.

<a id="sym-624269"></a>

## crs::CompoundCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 933 · prototype

```
PROJ_DLL std::list<std::pair<CompoundCRSNNPtr,int>> crs::CompoundCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624270"></a>

## crs::CompoundCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 936 · prototype

```
PROJ_INTERNAL void crs::CompoundCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624271"></a>

## crs::CompoundCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 941 · prototype

```
PROJ_DLL CompoundCRSNNPtr crs::CompoundCRS::create(const util::PropertyMap & properties,const std::vector<CRSNNPtr> & components)
```

Реализация для этой записи пока не установлена.

<a id="sym-624272"></a>

## crs::CompoundCRS::createLax

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 947 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CompoundCRS::createLax(const util::PropertyMap & properties,const std::vector<CRSNNPtr> & components,const io::DatabaseContextPtr & dbContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-624273"></a>

## crs::CompoundCRS::CompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 955 · prototype

```
PROJ_INTERNAL crs::CompoundCRS::CompoundCRS(const std::vector<CRSNNPtr> & components)
```

Комментарий исходника

```
relaxed: standard say SingleCRSNNPtr
```

<a id="sym-624274"></a>

## crs::CompoundCRS::CompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 956 · prototype

```
PROJ_INTERNAL crs::CompoundCRS::CompoundCRS(const CompoundCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624275"></a>

## crs::CompoundCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 958 · prototype

```
PROJ_INTERNAL void crs::CompoundCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624276"></a>

## crs::CompoundCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 961 · prototype

```
PROJ_INTERNAL void crs::CompoundCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624277"></a>

## crs::CompoundCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 964 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CompoundCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624278"></a>

## crs::CompoundCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 966 · prototype

```
PROJ_INTERNAL bool crs::CompoundCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624279"></a>

## crs::CompoundCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 973 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::CompoundCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624280"></a>

## crs::CompoundCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 979 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA CompoundCRS & crs::CompoundCRS::operator =(const CompoundCRS & other)
```

Явное объявление · строки 979–979

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624281"></a>

## crs::BoundCRS::~BoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1013 · prototype

```
PROJ_DLL crs::BoundCRS::~BoundCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624282"></a>

## crs::BoundCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1016 · prototype

```
PROJ_DLL const CRSNNPtr & crs::BoundCRS::baseCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-624283"></a>

## crs::BoundCRS::baseCRSWithCanonicalBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1017 · prototype

```
PROJ_DLL CRSNNPtr crs::BoundCRS::baseCRSWithCanonicalBoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624284"></a>

## crs::BoundCRS::hubCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1019 · prototype

```
PROJ_DLL const CRSNNPtr & crs::BoundCRS::hubCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-624285"></a>

## crs::BoundCRS::transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1021 · prototype

```
PROJ_DLL const operation::TransformationNNPtr & crs::BoundCRS::transformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-624286"></a>

## crs::BoundCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1024 · prototype

```
PROJ_INTERNAL void crs::BoundCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624287"></a>

## crs::BoundCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1029 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::create(const util::PropertyMap & properties,const CRSNNPtr & baseCRSIn,const CRSNNPtr & hubCRSIn,const operation::TransformationNNPtr & transformationIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624288"></a>

## crs::BoundCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1034 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::create(const CRSNNPtr & baseCRSIn,const CRSNNPtr & hubCRSIn,const operation::TransformationNNPtr & transformationIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624289"></a>

## crs::BoundCRS::createFromTOWGS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1038 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::createFromTOWGS84(const CRSNNPtr & baseCRSIn,const std::vector<double> & TOWGS84Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-624290"></a>

## crs::BoundCRS::createFromNadgrids

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1042 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::createFromNadgrids(const CRSNNPtr & baseCRSIn,const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-624291"></a>

## crs::BoundCRS::BoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1046 · prototype

```
PROJ_INTERNAL crs::BoundCRS::BoundCRS(const CRSNNPtr & baseCRSIn,const CRSNNPtr & hubCRSIn,const operation::TransformationNNPtr & transformationIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624292"></a>

## crs::BoundCRS::BoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1048 · prototype

```
PROJ_INTERNAL crs::BoundCRS::BoundCRS(const BoundCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624293"></a>

## crs::BoundCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1050 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::BoundCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624294"></a>

## crs::BoundCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1052 · prototype

```
PROJ_INTERNAL void crs::BoundCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624295"></a>

## crs::BoundCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1055 · prototype

```
PROJ_INTERNAL void crs::BoundCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624296"></a>

## crs::BoundCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1058 · prototype

```
PROJ_INTERNAL bool crs::BoundCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624297"></a>

## crs::BoundCRS::shallowCloneAsBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1064 · prototype

```
PROJ_INTERNAL BoundCRSNNPtr crs::BoundCRS::shallowCloneAsBoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624298"></a>

## crs::BoundCRS::isTOWGS84Compatible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1065 · prototype

```
PROJ_INTERNAL bool crs::BoundCRS::isTOWGS84Compatible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624299"></a>

## crs::BoundCRS::getHDatumPROJ4GRIDS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1066 · prototype

```
PROJ_INTERNAL std::string crs::BoundCRS::getHDatumPROJ4GRIDS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624300"></a>

## crs::BoundCRS::getVDatumPROJ4GRIDS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1068 · prototype

```
PROJ_INTERNAL std::string crs::BoundCRS::getVDatumPROJ4GRIDS(const crs::GeographicCRS * geogCRSOfCompoundCRS,const char ** outGeoidCRSValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624301"></a>

## crs::BoundCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1072 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::BoundCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624302"></a>

## crs::BoundCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1078 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA BoundCRS & crs::BoundCRS::operator =(const BoundCRS & other)
```

Явное объявление · строки 1078–1078

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624303"></a>

## crs::DerivedGeodeticCRS::~DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1100 · prototype

```
PROJ_DLL crs::DerivedGeodeticCRS::~DerivedGeodeticCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624304"></a>

## crs::DerivedGeodeticCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1103 · prototype

```
PROJ_DLL const GeodeticCRSNNPtr crs::DerivedGeodeticCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624305"></a>

## crs::DerivedGeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1106 · prototype

```
PROJ_DLL DerivedGeodeticCRSNNPtr crs::DerivedGeodeticCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624306"></a>

## crs::DerivedGeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1112 · prototype

```
PROJ_DLL DerivedGeodeticCRSNNPtr crs::DerivedGeodeticCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::SphericalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624307"></a>

## crs::DerivedGeodeticCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1118 · prototype

```
void crs::DerivedGeodeticCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624308"></a>

## crs::DerivedGeodeticCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1122 · function

```
PROJ_INTERNAL void crs::DerivedGeodeticCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1122–1124

```
1123 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-624309"></a>

## crs::DerivedGeodeticCRS::DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1130 · prototype

```
PROJ_INTERNAL crs::DerivedGeodeticCRS::DerivedGeodeticCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624310"></a>

## crs::DerivedGeodeticCRS::DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1134 · prototype

```
PROJ_INTERNAL crs::DerivedGeodeticCRS::DerivedGeodeticCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::SphericalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624311"></a>

## crs::DerivedGeodeticCRS::DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1137 · prototype

```
PROJ_INTERNAL crs::DerivedGeodeticCRS::DerivedGeodeticCRS(const DerivedGeodeticCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624312"></a>

## crs::DerivedGeodeticCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1139 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedGeodeticCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624313"></a>

## crs::DerivedGeodeticCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1141 · prototype

```
PROJ_INTERNAL bool crs::DerivedGeodeticCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624314"></a>

## crs::DerivedGeodeticCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1148 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::DerivedGeodeticCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624315"></a>

## crs::DerivedGeodeticCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1151 · prototype

```
PROJ_INTERNAL void crs::DerivedGeodeticCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-624316"></a>

## crs::DerivedGeodeticCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1154 · function

```
PROJ_INTERNAL const char * crs::DerivedGeodeticCRS::className() const
```

AST · строки 1154–1156

```
1155 Возвращает "DerivedGeodeticCRS"
```

<a id="sym-624317"></a>

## crs::DerivedGeodeticCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1162 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedGeodeticCRS & crs::DerivedGeodeticCRS::operator =(const DerivedGeodeticCRS & other)
```

Явное объявление · строки 1162–1162

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624318"></a>

## crs::DerivedGeographicCRS::~DerivedGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1186 · prototype

```
PROJ_DLL crs::DerivedGeographicCRS::~DerivedGeographicCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624319"></a>

## crs::DerivedGeographicCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1189 · prototype

```
PROJ_DLL const GeodeticCRSNNPtr crs::DerivedGeographicCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624320"></a>

## crs::DerivedGeographicCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1192 · prototype

```
PROJ_DLL DerivedGeographicCRSNNPtr crs::DerivedGeographicCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624321"></a>

## crs::DerivedGeographicCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1198 · prototype

```
PROJ_DLL DerivedGeographicCRSNNPtr crs::DerivedGeographicCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624322"></a>

## crs::DerivedGeographicCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1202 · prototype

```
PROJ_INTERNAL void crs::DerivedGeographicCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624323"></a>

## crs::DerivedGeographicCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1206 · function

```
PROJ_INTERNAL void crs::DerivedGeographicCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1206–1208

```
1207 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-624324"></a>

## crs::DerivedGeographicCRS::DerivedGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1214 · prototype

```
PROJ_INTERNAL crs::DerivedGeographicCRS::DerivedGeographicCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624325"></a>

## crs::DerivedGeographicCRS::DerivedGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1217 · prototype

```
PROJ_INTERNAL crs::DerivedGeographicCRS::DerivedGeographicCRS(const DerivedGeographicCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624326"></a>

## crs::DerivedGeographicCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1219 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedGeographicCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624327"></a>

## crs::DerivedGeographicCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1221 · prototype

```
PROJ_INTERNAL bool crs::DerivedGeographicCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624328"></a>

## crs::DerivedGeographicCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1228 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::DerivedGeographicCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624329"></a>

## crs::DerivedGeographicCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1230 · function

```
PROJ_INTERNAL const char * crs::DerivedGeographicCRS::className() const
```

AST · строки 1230–1232

```
1231 Возвращает "DerivedGeographicCRS"
```

<a id="sym-624330"></a>

## crs::DerivedGeographicCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1235 · prototype

```
PROJ_INTERNAL void crs::DerivedGeographicCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-624331"></a>

## crs::DerivedGeographicCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1242 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedGeographicCRS & crs::DerivedGeographicCRS::operator =(const DerivedGeographicCRS & other)
```

Явное объявление · строки 1242–1242

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624332"></a>

## crs::DerivedProjectedCRS::~DerivedProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1265 · prototype

```
PROJ_DLL crs::DerivedProjectedCRS::~DerivedProjectedCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624333"></a>

## crs::DerivedProjectedCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1268 · prototype

```
PROJ_DLL const ProjectedCRSNNPtr crs::DerivedProjectedCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624334"></a>

## crs::DerivedProjectedCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1271 · prototype

```
PROJ_DLL DerivedProjectedCRSNNPtr crs::DerivedProjectedCRS::create(const util::PropertyMap & properties,const ProjectedCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624335"></a>

## crs::DerivedProjectedCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1277 · prototype

```
PROJ_DLL DerivedProjectedCRSNNPtr crs::DerivedProjectedCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624336"></a>

## crs::DerivedProjectedCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1281 · prototype

```
PROJ_INTERNAL void crs::DerivedProjectedCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624337"></a>

## crs::DerivedProjectedCRS::addUnitConvertAndAxisSwap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1285 · prototype

```
PROJ_INTERNAL void crs::DerivedProjectedCRS::addUnitConvertAndAxisSwap(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624338"></a>

## crs::DerivedProjectedCRS::DerivedProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1290 · prototype

```
PROJ_INTERNAL crs::DerivedProjectedCRS::DerivedProjectedCRS(const ProjectedCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624339"></a>

## crs::DerivedProjectedCRS::DerivedProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1293 · prototype

```
PROJ_INTERNAL crs::DerivedProjectedCRS::DerivedProjectedCRS(const DerivedProjectedCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624340"></a>

## crs::DerivedProjectedCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1295 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedProjectedCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624341"></a>

## crs::DerivedProjectedCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1297 · prototype

```
PROJ_INTERNAL bool crs::DerivedProjectedCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624342"></a>

## crs::DerivedProjectedCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1303 · function

```
PROJ_INTERNAL const char * crs::DerivedProjectedCRS::className() const
```

AST · строки 1303–1305

```
1304 Возвращает "DerivedProjectedCRS"
```

<a id="sym-624343"></a>

## crs::DerivedProjectedCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1311 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedProjectedCRS & crs::DerivedProjectedCRS::operator =(const DerivedProjectedCRS & other)
```

Явное объявление · строки 1311–1311

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624344"></a>

## crs::DerivedVerticalCRS::~DerivedVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1332 · prototype

```
PROJ_DLL crs::DerivedVerticalCRS::~DerivedVerticalCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624345"></a>

## crs::DerivedVerticalCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1335 · prototype

```
PROJ_DLL const VerticalCRSNNPtr crs::DerivedVerticalCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624346"></a>

## crs::DerivedVerticalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1338 · prototype

```
PROJ_DLL DerivedVerticalCRSNNPtr crs::DerivedVerticalCRS::create(const util::PropertyMap & properties,const VerticalCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624347"></a>

## crs::DerivedVerticalCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1344 · prototype

```
PROJ_INTERNAL void crs::DerivedVerticalCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624348"></a>

## crs::DerivedVerticalCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1348 · function

```
PROJ_INTERNAL void crs::DerivedVerticalCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1348–1350

```
1349 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-624349"></a>

## crs::DerivedVerticalCRS::DerivedVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1356 · prototype

```
PROJ_INTERNAL crs::DerivedVerticalCRS::DerivedVerticalCRS(const VerticalCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624350"></a>

## crs::DerivedVerticalCRS::DerivedVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1359 · prototype

```
PROJ_INTERNAL crs::DerivedVerticalCRS::DerivedVerticalCRS(const DerivedVerticalCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624351"></a>

## crs::DerivedVerticalCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1361 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedVerticalCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624352"></a>

## crs::DerivedVerticalCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1363 · prototype

```
PROJ_INTERNAL bool crs::DerivedVerticalCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624353"></a>

## crs::DerivedVerticalCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1370 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::DerivedVerticalCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624354"></a>

## crs::DerivedVerticalCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1372 · function

```
PROJ_INTERNAL const char * crs::DerivedVerticalCRS::className() const
```

AST · строки 1372–1374

```
1373 Возвращает "DerivedVerticalCRS"
```

<a id="sym-624355"></a>

## crs::DerivedVerticalCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1377 · prototype

```
PROJ_INTERNAL void crs::DerivedVerticalCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-624356"></a>

## crs::DerivedVerticalCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1384 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedVerticalCRS & crs::DerivedVerticalCRS::operator =(const DerivedVerticalCRS & other)
```

Явное объявление · строки 1384–1384

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624357"></a>

## crs::DerivedCRSTemplate::~DerivedCRSTemplate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1402 · prototype

```
PROJ_DLL crs::DerivedCRSTemplate::~DerivedCRSTemplate()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624358"></a>

## crs::DerivedCRSTemplate::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1416 · prototype

```
PROJ_DLL const BaseNNPtr crs::DerivedCRSTemplate::baseCRS() const
```

Комментарий исходника

```
\brief Return the base CRS of a DerivedCRSTemplate.

@return the base CRS.
```

<a id="sym-624359"></a>

## crs::DerivedCRSTemplate::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1431 · prototype

```
PROJ_DLL NNPtr crs::DerivedCRSTemplate::create(const util::PropertyMap & properties,const BaseNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const CSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624360"></a>

## crs::DerivedCRSTemplate::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1436 · prototype

```
PROJ_INTERNAL void crs::DerivedCRSTemplate::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624361"></a>

## crs::DerivedCRSTemplate::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1440 · function

```
PROJ_INTERNAL void crs::DerivedCRSTemplate::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1440–1442

```
1441 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-624362"></a>

## crs::DerivedCRSTemplate::DerivedCRSTemplate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1447 · prototype

```
PROJ_INTERNAL crs::DerivedCRSTemplate::DerivedCRSTemplate(const BaseNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const CSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624363"></a>

## crs::DerivedCRSTemplate::DerivedCRSTemplate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1451 · prototype

```
PROJ_INTERNAL crs::DerivedCRSTemplate::DerivedCRSTemplate(const DerivedCRSTemplate & other)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-624364"></a>

## crs::DerivedCRSTemplate::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1453 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedCRSTemplate::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624365"></a>

## crs::DerivedCRSTemplate::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1455 · prototype

```
PROJ_INTERNAL bool crs::DerivedCRSTemplate::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624366"></a>

## crs::DerivedCRSTemplate::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1461 · prototype

```
PROJ_INTERNAL const char * crs::DerivedCRSTemplate::className() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624367"></a>

## crs::DerivedCRSTemplate::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1469 · prototype

```
DerivedCRSTemplate & crs::DerivedCRSTemplate::operator =(const DerivedCRSTemplate & other)
```

Явное объявление · строки 1469–1469

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624368"></a>

## crs::DerivedEngineeringCRSTraits::CRSName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1480 · prototype

```
const std::string & crs::DerivedEngineeringCRSTraits::CRSName()
```

Комментарий исходника

```
old x86_64-w64-mingw32-g++ has issues with static variables. use method
instead
```

<a id="sym-624369"></a>

## crs::DerivedEngineeringCRSTraits::WKTKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1481 · prototype

```
const std::string & crs::DerivedEngineeringCRSTraits::WKTKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-624370"></a>

## crs::DerivedEngineeringCRSTraits::WKTBaseKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1482 · prototype

```
const std::string & crs::DerivedEngineeringCRSTraits::WKTBaseKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-624371"></a>

## crs::DerivedParametricCRSTraits::CRSName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1518 · prototype

```
const std::string & crs::DerivedParametricCRSTraits::CRSName()
```

Комментарий исходника

```
old x86_64-w64-mingw32-g++ has issues with static variables. use method
instead
```

<a id="sym-624372"></a>

## crs::DerivedParametricCRSTraits::WKTKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1519 · prototype

```
const std::string & crs::DerivedParametricCRSTraits::WKTKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-624373"></a>

## crs::DerivedParametricCRSTraits::WKTBaseKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1520 · prototype

```
const std::string & crs::DerivedParametricCRSTraits::WKTBaseKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-624374"></a>

## crs::DerivedTemporalCRSTraits::CRSName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1555 · prototype

```
const std::string & crs::DerivedTemporalCRSTraits::CRSName()
```

Комментарий исходника

```
old x86_64-w64-mingw32-g++ has issues with static variables. use method
instead
```

<a id="sym-624375"></a>

## crs::DerivedTemporalCRSTraits::WKTKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1556 · prototype

```
const std::string & crs::DerivedTemporalCRSTraits::WKTKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-624376"></a>

## crs::DerivedTemporalCRSTraits::WKTBaseKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/crs.hpp, строка 1557 · prototype

```
const std::string & crs::DerivedTemporalCRSTraits::WKTBaseKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-624377"></a>

## datum::Datum::~Datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 68 · prototype

```
PROJ_DLL datum::Datum::~Datum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624378"></a>

## datum::Datum::anchorDefinition

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 71 · prototype

```
PROJ_DLL const util::optional<std::string> & datum::Datum::anchorDefinition() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624379"></a>

## datum::Datum::publicationDate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 72 · prototype

```
PROJ_DLL const util::optional<common::DateTime> & datum::Datum::publicationDate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624380"></a>

## datum::Datum::conventionalRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 73 · prototype

```
PROJ_DLL const common::IdentifiedObjectPtr & datum::Datum::conventionalRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624381"></a>

## datum::Datum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 76 · prototype

```
PROJ_INTERNAL bool datum::Datum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624382"></a>

## datum::Datum::Datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 84 · prototype

```
PROJ_INTERNAL datum::Datum::Datum()
```

Реализация для этой записи пока не установлена.

<a id="sym-624383"></a>

## datum::Datum::setAnchor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 93 · prototype

```
PROJ_INTERNAL void datum::Datum::setAnchor(const util::optional<std::string> & anchor)
```

Реализация для этой записи пока не установлена.

<a id="sym-624384"></a>

## datum::Datum::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 96 · prototype

```
PROJ_INTERNAL void datum::Datum::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-624385"></a>

## datum::Datum::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 101 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Datum & datum::Datum::operator =(const Datum & other)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624386"></a>

## datum::Datum::Datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 102 · prototype

```
datum::Datum::Datum(const Datum & other)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624387"></a>

## datum::DatumEnsemble::~DatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 132 · prototype

```
PROJ_DLL datum::DatumEnsemble::~DatumEnsemble()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624388"></a>

## datum::DatumEnsemble::datums

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 135 · prototype

```
PROJ_DLL const std::vector<DatumNNPtr> & datum::DatumEnsemble::datums() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624389"></a>

## datum::DatumEnsemble::positionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 137 · prototype

```
PROJ_DLL const metadata::PositionalAccuracyNNPtr & datum::DatumEnsemble::positionalAccuracy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624390"></a>

## datum::DatumEnsemble::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 139 · prototype

```
PROJ_DLL DatumEnsembleNNPtr datum::DatumEnsemble::create(const util::PropertyMap & properties,const std::vector<DatumNNPtr> & datumsIn,const metadata::PositionalAccuracyNNPtr & accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-624391"></a>

## datum::DatumEnsemble::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 145 · prototype

```
PROJ_INTERNAL void datum::DatumEnsemble::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624392"></a>

## datum::DatumEnsemble::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 148 · prototype

```
PROJ_INTERNAL void datum::DatumEnsemble::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624393"></a>

## datum::DatumEnsemble::asDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 152 · prototype

```
PROJ_FOR_TEST DatumNNPtr datum::DatumEnsemble::asDatum(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624394"></a>

## datum::DatumEnsemble::DatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 162 · prototype

```
PROJ_INTERNAL datum::DatumEnsemble::DatumEnsemble(const std::vector<DatumNNPtr> & datumsIn,const metadata::PositionalAccuracyNNPtr & accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-624395"></a>

## datum::DatumEnsemble::DatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 169 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::DatumEnsemble::DatumEnsemble(const DatumEnsemble & other)
```

Явное объявление · строки 169–169

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624396"></a>

## datum::DatumEnsemble::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 170 · prototype

```
DatumEnsemble & datum::DatumEnsemble::operator =(const DatumEnsemble & other)
```

Явное объявление · строки 170–170

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624397"></a>

## datum::PrimeMeridian::~PrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 193 · prototype

```
PROJ_DLL datum::PrimeMeridian::~PrimeMeridian()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624398"></a>

## datum::PrimeMeridian::longitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 196 · prototype

```
PROJ_DLL const common::Angle & datum::PrimeMeridian::longitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-624399"></a>

## datum::PrimeMeridian::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 200 · prototype

```
PROJ_DLL PrimeMeridianNNPtr datum::PrimeMeridian::create(const util::PropertyMap & properties,const common::Angle & longitudeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624400"></a>

## datum::PrimeMeridian::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 214 · prototype

```
PROJ_INTERNAL void datum::PrimeMeridian::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624401"></a>

## datum::PrimeMeridian::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 217 · prototype

```
PROJ_INTERNAL void datum::PrimeMeridian::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624402"></a>

## datum::PrimeMeridian::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 220 · prototype

```
PROJ_INTERNAL bool datum::PrimeMeridian::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624403"></a>

## datum::PrimeMeridian::getPROJStringWellKnownName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 227 · prototype

```
PROJ_INTERNAL std::string datum::PrimeMeridian::getPROJStringWellKnownName(const common::Angle & angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-624404"></a>

## datum::PrimeMeridian::PrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 235 · prototype

```
PROJ_INTERNAL datum::PrimeMeridian::PrimeMeridian(const common::Angle & angle=common::Angle ())
```

Реализация для этой записи пока не установлена.

<a id="sym-624405"></a>

## datum::PrimeMeridian::PrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 241 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::PrimeMeridian::PrimeMeridian(const PrimeMeridian & other)
```

Явное объявление · строки 241–241

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624406"></a>

## datum::PrimeMeridian::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 242 · prototype

```
PrimeMeridian & datum::PrimeMeridian::operator =(const PrimeMeridian & other)
```

Явное объявление · строки 242–242

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624407"></a>

## datum::PrimeMeridian::createGREENWICH

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 244 · prototype

```
PROJ_INTERNAL const PrimeMeridianNNPtr datum::PrimeMeridian::createGREENWICH()
```

Реализация для этой записи пока не установлена.

<a id="sym-624408"></a>

## datum::PrimeMeridian::createREFERENCE_MERIDIAN

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 245 · prototype

```
PROJ_INTERNAL const PrimeMeridianNNPtr datum::PrimeMeridian::createREFERENCE_MERIDIAN()
```

Реализация для этой записи пока не установлена.

<a id="sym-624409"></a>

## datum::PrimeMeridian::createPARIS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 246 · prototype

```
PROJ_INTERNAL const PrimeMeridianNNPtr datum::PrimeMeridian::createPARIS()
```

Реализация для этой записи пока не установлена.

<a id="sym-624410"></a>

## datum::Ellipsoid::~Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 270 · prototype

```
PROJ_DLL datum::Ellipsoid::~Ellipsoid()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624411"></a>

## datum::Ellipsoid::semiMajorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 273 · prototype

```
PROJ_DLL const common::Length & datum::Ellipsoid::semiMajorAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-624412"></a>

## datum::Ellipsoid::inverseFlattening

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 277 · prototype

```
PROJ_DLL const util::optional<common::Scale> & datum::Ellipsoid::inverseFlattening()
```

Реализация для этой записи пока не установлена.

<a id="sym-624413"></a>

## datum::Ellipsoid::semiMinorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 279 · prototype

```
PROJ_DLL const util::optional<common::Length> & datum::Ellipsoid::semiMinorAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-624414"></a>

## datum::Ellipsoid::isSphere

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 280 · prototype

```
PROJ_DLL bool datum::Ellipsoid::isSphere()
```

Реализация для этой записи пока не установлена.

<a id="sym-624415"></a>

## datum::Ellipsoid::semiMedianAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 283 · prototype

```
PROJ_DLL const util::optional<common::Length> & datum::Ellipsoid::semiMedianAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-624416"></a>

## datum::Ellipsoid::computedInverseFlattening

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 287 · prototype

```
PROJ_DLL double datum::Ellipsoid::computedInverseFlattening()
```

Реализация для этой записи пока не установлена.

<a id="sym-624417"></a>

## datum::Ellipsoid::squaredEccentricity

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 288 · prototype

```
PROJ_DLL double datum::Ellipsoid::squaredEccentricity()
```

Реализация для этой записи пока не установлена.

<a id="sym-624418"></a>

## datum::Ellipsoid::computeSemiMinorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 289 · prototype

```
PROJ_DLL common::Length datum::Ellipsoid::computeSemiMinorAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624419"></a>

## datum::Ellipsoid::celestialBody

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 291 · prototype

```
PROJ_DLL const std::string & datum::Ellipsoid::celestialBody()
```

Реализация для этой записи пока не установлена.

<a id="sym-624420"></a>

## datum::Ellipsoid::createSphere

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 296 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::createSphere(const util::PropertyMap & properties,const common::Length & radius,const std::string & celestialBody=EARTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-624421"></a>

## datum::Ellipsoid::createFlattenedSphere

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 301 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::createFlattenedSphere(const util::PropertyMap & properties,const common::Length & semiMajorAxisIn,const common::Scale & invFlattening,const std::string & celestialBody=EARTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-624422"></a>

## datum::Ellipsoid::createTwoAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 307 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::createTwoAxis(const util::PropertyMap & properties,const common::Length & semiMajorAxisIn,const common::Length & semiMinorAxisIn,const std::string & celestialBody=EARTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-624423"></a>

## datum::Ellipsoid::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 312 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::identify() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624424"></a>

## datum::Ellipsoid::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 324 · prototype

```
PROJ_INTERNAL void datum::Ellipsoid::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624425"></a>

## datum::Ellipsoid::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 327 · prototype

```
PROJ_INTERNAL bool datum::Ellipsoid::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624426"></a>

## datum::Ellipsoid::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 333 · prototype

```
PROJ_INTERNAL void datum::Ellipsoid::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624427"></a>

## datum::Ellipsoid::guessBodyName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 338 · prototype

```
PROJ_INTERNAL std::string datum::Ellipsoid::guessBodyName(const io::DatabaseContextPtr & dbContext,double a)
```

Реализация для этой записи пока не установлена.

<a id="sym-624428"></a>

## datum::Ellipsoid::lookForProjWellKnownEllps

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 340 · prototype

```
PROJ_INTERNAL bool datum::Ellipsoid::lookForProjWellKnownEllps(std::string & projEllpsName,std::string & ellpsName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624429"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 352 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const common::Length & radius,const std::string & celestialBody)
```

Реализация для этой записи пока не установлена.

<a id="sym-624430"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 355 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const common::Length & semiMajorAxisIn,const common::Scale & invFlattening,const std::string & celestialBody)
```

Реализация для этой записи пока не установлена.

<a id="sym-624431"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 359 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const common::Length & semiMajorAxisIn,const common::Length & semiMinorAxisIn,const std::string & celestialBody)
```

Реализация для этой записи пока не установлена.

<a id="sym-624432"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 363 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const Ellipsoid & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624433"></a>

## datum::Ellipsoid::createCLARKE_1866

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 367 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL const EllipsoidNNPtr datum::Ellipsoid::createCLARKE_1866()
```

Реализация для этой записи пока не установлена.

<a id="sym-624434"></a>

## datum::Ellipsoid::createWGS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 368 · prototype

```
PROJ_INTERNAL const EllipsoidNNPtr datum::Ellipsoid::createWGS84()
```

Реализация для этой записи пока не установлена.

<a id="sym-624435"></a>

## datum::Ellipsoid::createGRS1980

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 369 · prototype

```
PROJ_INTERNAL const EllipsoidNNPtr datum::Ellipsoid::createGRS1980()
```

Реализация для этой записи пока не установлена.

<a id="sym-624436"></a>

## datum::Ellipsoid::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 373 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Ellipsoid & datum::Ellipsoid::operator =(const Ellipsoid & other)
```

Явное объявление · строки 373–373

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624437"></a>

## datum::GeodeticReferenceFrame::~GeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 402 · prototype

```
PROJ_DLL datum::GeodeticReferenceFrame::~GeodeticReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624438"></a>

## datum::GeodeticReferenceFrame::primeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 405 · prototype

```
PROJ_DLL const PrimeMeridianNNPtr & datum::GeodeticReferenceFrame::primeMeridian()
```

Реализация для этой записи пока не установлена.

<a id="sym-624439"></a>

## datum::GeodeticReferenceFrame::ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 409 · prototype

```
PROJ_DLL const EllipsoidNNPtr & datum::GeodeticReferenceFrame::ellipsoid()
```

Комментарий исходника

```
We constraint more than the standard into which the ellipsoid might
be omitted for a CRS with a non-ellipsoidal CS
```

<a id="sym-624440"></a>

## datum::GeodeticReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 413 · prototype

```
PROJ_DLL GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::create(const util::PropertyMap & properties,const EllipsoidNNPtr & ellipsoid,const util::optional<std::string> & anchor,const PrimeMeridianNNPtr & primeMeridian)
```

Реализация для этой записи пока не установлена.

<a id="sym-624441"></a>

## datum::GeodeticReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 424 · prototype

```
PROJ_INTERNAL void datum::GeodeticReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624442"></a>

## datum::GeodeticReferenceFrame::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 427 · prototype

```
PROJ_INTERNAL void datum::GeodeticReferenceFrame::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624443"></a>

## datum::GeodeticReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 430 · prototype

```
PROJ_INTERNAL bool datum::GeodeticReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624444"></a>

## datum::GeodeticReferenceFrame::isEquivalentToNoExactTypeCheck

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 436 · prototype

```
PROJ_INTERNAL bool datum::GeodeticReferenceFrame::isEquivalentToNoExactTypeCheck(const util::IComparable * other,util::IComparable::Criterion criterion,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624445"></a>

## datum::GeodeticReferenceFrame::GeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 448 · prototype

```
PROJ_INTERNAL datum::GeodeticReferenceFrame::GeodeticReferenceFrame(const EllipsoidNNPtr & ellipsoidIn,const PrimeMeridianNNPtr & primeMeridianIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624446"></a>

## datum::GeodeticReferenceFrame::createEPSG_6267

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 452 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL const GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::createEPSG_6267()
```

Реализация для этой записи пока не установлена.

<a id="sym-624447"></a>

## datum::GeodeticReferenceFrame::createEPSG_6269

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 453 · prototype

```
PROJ_INTERNAL const GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::createEPSG_6269()
```

Реализация для этой записи пока не установлена.

<a id="sym-624448"></a>

## datum::GeodeticReferenceFrame::createEPSG_6326

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 454 · prototype

```
PROJ_INTERNAL const GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::createEPSG_6326()
```

Реализация для этой записи пока не установлена.

<a id="sym-624449"></a>

## datum::GeodeticReferenceFrame::hasEquivalentNameToUsingAlias

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 456 · prototype

```
bool datum::GeodeticReferenceFrame::hasEquivalentNameToUsingAlias(const IdentifiedObject * other,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624450"></a>

## datum::GeodeticReferenceFrame::GeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 462 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::GeodeticReferenceFrame::GeodeticReferenceFrame(const GeodeticReferenceFrame & other)
```

Явное объявление · строки 462–462

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624451"></a>

## datum::GeodeticReferenceFrame::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 464 · prototype

```
GeodeticReferenceFrame & datum::GeodeticReferenceFrame::operator =(const GeodeticReferenceFrame & other)
```

Явное объявление · строки 464–464

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624452"></a>

## datum::DynamicGeodeticReferenceFrame::~DynamicGeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 489 · prototype

```
PROJ_DLL datum::DynamicGeodeticReferenceFrame::~DynamicGeodeticReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624453"></a>

## datum::DynamicGeodeticReferenceFrame::frameReferenceEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 492 · prototype

```
PROJ_DLL const common::Measure & datum::DynamicGeodeticReferenceFrame::frameReferenceEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624454"></a>

## datum::DynamicGeodeticReferenceFrame::deformationModelName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 493 · prototype

```
PROJ_DLL const util::optional<std::string> & datum::DynamicGeodeticReferenceFrame::deformationModelName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624455"></a>

## datum::DynamicGeodeticReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 497 · prototype

```
PROJ_DLL DynamicGeodeticReferenceFrameNNPtr datum::DynamicGeodeticReferenceFrame::create(const util::PropertyMap & properties,const EllipsoidNNPtr & ellipsoid,const util::optional<std::string> & anchor,const PrimeMeridianNNPtr & primeMeridian,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624456"></a>

## datum::DynamicGeodeticReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 504 · prototype

```
PROJ_INTERNAL bool datum::DynamicGeodeticReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624457"></a>

## datum::DynamicGeodeticReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 510 · prototype

```
PROJ_INTERNAL void datum::DynamicGeodeticReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624458"></a>

## datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 519 · prototype

```
PROJ_INTERNAL datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame(const EllipsoidNNPtr & ellipsoidIn,const PrimeMeridianNNPtr & primeMeridianIn,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624459"></a>

## datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 528 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame(const DynamicGeodeticReferenceFrame & other)
```

Явное объявление · строки 528–528

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624460"></a>

## datum::DynamicGeodeticReferenceFrame::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 531 · prototype

```
DynamicGeodeticReferenceFrame & datum::DynamicGeodeticReferenceFrame::operator =(const DynamicGeodeticReferenceFrame & other)
```

Явное объявление · строки 531–531

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624461"></a>

## datum::RealizationMethod::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 548 · prototype

```
datum::RealizationMethod::PROJ_FRIEND_OPTIONAL(RealizationMethod)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-624462"></a>

## datum::RealizationMethod::RealizationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 549 · prototype

```
PROJ_DLL datum::RealizationMethod::RealizationMethod(const std::string & nameIn=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-624463"></a>

## datum::RealizationMethod::RealizationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 551 · prototype

```
PROJ_DLL datum::RealizationMethod::RealizationMethod(const RealizationMethod & other)
```

Явное объявление · строки 551–551

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-624464"></a>

## datum::RealizationMethod::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 552 · prototype

```
PROJ_DLL RealizationMethod & datum::RealizationMethod::operator =(const RealizationMethod & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624465"></a>

## datum::VerticalReferenceFrame::~VerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 574 · prototype

```
PROJ_DLL datum::VerticalReferenceFrame::~VerticalReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624466"></a>

## datum::VerticalReferenceFrame::realizationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 577 · prototype

```
PROJ_DLL const util::optional<RealizationMethod> & datum::VerticalReferenceFrame::realizationMethod() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624467"></a>

## datum::VerticalReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 581 · prototype

```
PROJ_DLL VerticalReferenceFrameNNPtr datum::VerticalReferenceFrame::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor=util::optional<std::string> (),const util::optional<RealizationMethod> & realizationMethodIn=util::optional<RealizationMethod> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-624468"></a>

## datum::VerticalReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 588 · prototype

```
PROJ_INTERNAL bool datum::VerticalReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624469"></a>

## datum::VerticalReferenceFrame::isEquivalentToNoExactTypeCheck

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 594 · prototype

```
PROJ_INTERNAL bool datum::VerticalReferenceFrame::isEquivalentToNoExactTypeCheck(const util::IComparable * other,util::IComparable::Criterion criterion,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624470"></a>

## datum::VerticalReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 598 · prototype

```
PROJ_INTERNAL void datum::VerticalReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624471"></a>

## datum::VerticalReferenceFrame::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 601 · prototype

```
PROJ_INTERNAL void datum::VerticalReferenceFrame::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624472"></a>

## datum::VerticalReferenceFrame::getWKT1DatumType

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 604 · prototype

```
PROJ_INTERNAL const std::string & datum::VerticalReferenceFrame::getWKT1DatumType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624473"></a>

## datum::VerticalReferenceFrame::VerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 613 · prototype

```
PROJ_INTERNAL datum::VerticalReferenceFrame::VerticalReferenceFrame(const util::optional<RealizationMethod> & realizationMethodIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624474"></a>

## datum::DynamicVerticalReferenceFrame::~DynamicVerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 643 · prototype

```
PROJ_DLL datum::DynamicVerticalReferenceFrame::~DynamicVerticalReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624475"></a>

## datum::DynamicVerticalReferenceFrame::frameReferenceEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 646 · prototype

```
PROJ_DLL const common::Measure & datum::DynamicVerticalReferenceFrame::frameReferenceEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624476"></a>

## datum::DynamicVerticalReferenceFrame::deformationModelName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 647 · prototype

```
PROJ_DLL const util::optional<std::string> & datum::DynamicVerticalReferenceFrame::deformationModelName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624477"></a>

## datum::DynamicVerticalReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 651 · prototype

```
PROJ_DLL DynamicVerticalReferenceFrameNNPtr datum::DynamicVerticalReferenceFrame::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor,const util::optional<RealizationMethod> & realizationMethodIn,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624478"></a>

## datum::DynamicVerticalReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 658 · prototype

```
PROJ_INTERNAL bool datum::DynamicVerticalReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624479"></a>

## datum::DynamicVerticalReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 664 · prototype

```
PROJ_INTERNAL void datum::DynamicVerticalReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624480"></a>

## datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 673 · prototype

```
PROJ_INTERNAL datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame(const util::optional<RealizationMethod> & realizationMethodIn,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624481"></a>

## datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 681 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame(const DynamicVerticalReferenceFrame & other)
```

Явное объявление · строки 681–681

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624482"></a>

## datum::DynamicVerticalReferenceFrame::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 684 · prototype

```
DynamicVerticalReferenceFrame & datum::DynamicVerticalReferenceFrame::operator =(const DynamicVerticalReferenceFrame & other)
```

Явное объявление · строки 684–684

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624483"></a>

## datum::TemporalDatum::~TemporalDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 703 · prototype

```
PROJ_DLL datum::TemporalDatum::~TemporalDatum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624484"></a>

## datum::TemporalDatum::temporalOrigin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 706 · prototype

```
PROJ_DLL const common::DateTime & datum::TemporalDatum::temporalOrigin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624485"></a>

## datum::TemporalDatum::calendar

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 707 · prototype

```
PROJ_DLL const std::string & datum::TemporalDatum::calendar() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624486"></a>

## datum::TemporalDatum::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 713 · prototype

```
PROJ_DLL TemporalDatumNNPtr datum::TemporalDatum::create(const util::PropertyMap & properties,const common::DateTime & temporalOriginIn,const std::string & calendarIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624487"></a>

## datum::TemporalDatum::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 718 · prototype

```
PROJ_INTERNAL void datum::TemporalDatum::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624488"></a>

## datum::TemporalDatum::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 721 · prototype

```
PROJ_INTERNAL void datum::TemporalDatum::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624489"></a>

## datum::TemporalDatum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 724 · prototype

```
PROJ_INTERNAL bool datum::TemporalDatum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624490"></a>

## datum::TemporalDatum::TemporalDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 732 · prototype

```
PROJ_INTERNAL datum::TemporalDatum::TemporalDatum(const common::DateTime & temporalOriginIn,const std::string & calendarIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624491"></a>

## datum::EngineeringDatum::~EngineeringDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 760 · prototype

```
PROJ_DLL datum::EngineeringDatum::~EngineeringDatum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624492"></a>

## datum::EngineeringDatum::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 765 · prototype

```
PROJ_DLL EngineeringDatumNNPtr datum::EngineeringDatum::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor=util::optional<std::string> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-624493"></a>

## datum::EngineeringDatum::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 770 · prototype

```
PROJ_INTERNAL void datum::EngineeringDatum::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624494"></a>

## datum::EngineeringDatum::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 773 · prototype

```
PROJ_INTERNAL void datum::EngineeringDatum::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624495"></a>

## datum::EngineeringDatum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 776 · prototype

```
PROJ_INTERNAL bool datum::EngineeringDatum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624496"></a>

## datum::EngineeringDatum::EngineeringDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 784 · prototype

```
PROJ_INTERNAL datum::EngineeringDatum::EngineeringDatum()
```

Реализация для этой записи пока не установлена.

<a id="sym-624497"></a>

## datum::ParametricDatum::~ParametricDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 808 · prototype

```
PROJ_DLL datum::ParametricDatum::~ParametricDatum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624498"></a>

## datum::ParametricDatum::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 813 · prototype

```
PROJ_DLL ParametricDatumNNPtr datum::ParametricDatum::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor=util::optional<std::string> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-624499"></a>

## datum::ParametricDatum::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 818 · prototype

```
PROJ_INTERNAL void datum::ParametricDatum::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624500"></a>

## datum::ParametricDatum::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 821 · prototype

```
PROJ_INTERNAL void datum::ParametricDatum::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624501"></a>

## datum::ParametricDatum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 824 · prototype

```
PROJ_INTERNAL bool datum::ParametricDatum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624502"></a>

## datum::ParametricDatum::ParametricDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/datum.hpp, строка 832 · prototype

```
PROJ_INTERNAL datum::ParametricDatum::ParametricDatum()
```

Реализация для этой записи пока не установлена.

<a id="sym-624503"></a>

## io::WKTFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 221 · prototype

```
PROJ_DLL WKTFormatterNNPtr io::WKTFormatter::create(Convention convention=Convention::WKT2,DatabaseContextPtr dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-624504"></a>

## io::WKTFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 223 · prototype

```
PROJ_DLL WKTFormatterNNPtr io::WKTFormatter::create(const WKTFormatterNNPtr & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624505"></a>

## io::WKTFormatter::~WKTFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 225 · prototype

```
PROJ_DLL io::WKTFormatter::~WKTFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624506"></a>

## io::WKTFormatter::setMultiLine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 228 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setMultiLine(bool multiLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-624507"></a>

## io::WKTFormatter::setIndentationWidth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 229 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setIndentationWidth(int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-624508"></a>

## io::WKTFormatter::setOutputAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 242 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setOutputAxis(OutputAxisRule outputAxis)
```

Реализация для этой записи пока не установлена.

<a id="sym-624509"></a>

## io::WKTFormatter::setStrict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 243 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setStrict(bool strict)
```

Реализация для этой записи пока не установлена.

<a id="sym-624510"></a>

## io::WKTFormatter::isStrict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 244 · prototype

```
PROJ_DLL bool io::WKTFormatter::isStrict() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624511"></a>

## io::WKTFormatter::setAllowEllipsoidalHeightAsVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 247 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setAllowEllipsoidalHeightAsVerticalCRS(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-624512"></a>

## io::WKTFormatter::isAllowedEllipsoidalHeightAsVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 248 · prototype

```
PROJ_DLL bool io::WKTFormatter::isAllowedEllipsoidalHeightAsVerticalCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624513"></a>

## io::WKTFormatter::setAllowLINUNITNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 250 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setAllowLINUNITNode(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-624514"></a>

## io::WKTFormatter::isAllowedLINUNITNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 251 · prototype

```
PROJ_DLL bool io::WKTFormatter::isAllowedLINUNITNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624515"></a>

## io::WKTFormatter::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 253 · prototype

```
PROJ_DLL const std::string & io::WKTFormatter::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624516"></a>

## io::WKTFormatter::enter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 260 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::enter()
```

Реализация для этой записи пока не установлена.

<a id="sym-624517"></a>

## io::WKTFormatter::leave

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 261 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::leave()
```

Реализация для этой записи пока не установлена.

<a id="sym-624518"></a>

## io::WKTFormatter::startNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 263 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::startNode(const std::string & keyword,bool hasId)
```

Реализация для этой записи пока не установлена.

<a id="sym-624519"></a>

## io::WKTFormatter::endNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 264 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::endNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-624520"></a>

## io::WKTFormatter::isAtTopLevel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 266 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::isAtTopLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624521"></a>

## io::WKTFormatter::simulCurNodeHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 268 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::simulCurNodeHasId()
```

Реализация для этой записи пока не установлена.

<a id="sym-624522"></a>

## io::WKTFormatter::addQuotedString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 270 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::addQuotedString(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-624523"></a>

## io::WKTFormatter::addQuotedString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 271 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::addQuotedString(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-624524"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 272 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-624525"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 273 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-624526"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 274 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(size_t number)
```

Явное объявление · строки 274–274

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624527"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 275 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(double number,int precision=15)
```

Реализация для этой записи пока не установлена.

<a id="sym-624528"></a>

## io::WKTFormatter::pushOutputUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 277 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushOutputUnit(bool outputUnitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624529"></a>

## io::WKTFormatter::popOutputUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 278 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popOutputUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-624530"></a>

## io::WKTFormatter::outputUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 279 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624531"></a>

## io::WKTFormatter::pushOutputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 281 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushOutputId(bool outputIdIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624532"></a>

## io::WKTFormatter::popOutputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 282 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popOutputId()
```

Реализация для этой записи пока не установлена.

<a id="sym-624533"></a>

## io::WKTFormatter::outputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 283 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624534"></a>

## io::WKTFormatter::pushHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 285 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushHasId(bool hasId)
```

Реализация для этой записи пока не установлена.

<a id="sym-624535"></a>

## io::WKTFormatter::popHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 286 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popHasId()
```

Реализация для этой записи пока не установлена.

<a id="sym-624536"></a>

## io::WKTFormatter::pushDisableUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 288 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushDisableUsage()
```

Реализация для этой записи пока не установлена.

<a id="sym-624537"></a>

## io::WKTFormatter::popDisableUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 289 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popDisableUsage()
```

Реализация для этой записи пока не установлена.

<a id="sym-624538"></a>

## io::WKTFormatter::outputUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 290 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputUsage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624539"></a>

## io::WKTFormatter::pushAxisLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 293 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushAxisLinearUnit(const common::UnitOfMeasureNNPtr & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624540"></a>

## io::WKTFormatter::popAxisLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 294 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popAxisLinearUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-624541"></a>

## io::WKTFormatter::axisLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 295 · prototype

```
PROJ_INTERNAL const common::UnitOfMeasureNNPtr & io::WKTFormatter::axisLinearUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624542"></a>

## io::WKTFormatter::pushAxisAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 298 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushAxisAngularUnit(const common::UnitOfMeasureNNPtr & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624543"></a>

## io::WKTFormatter::popAxisAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 299 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popAxisAngularUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-624544"></a>

## io::WKTFormatter::axisAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 300 · prototype

```
PROJ_INTERNAL const common::UnitOfMeasureNNPtr & io::WKTFormatter::axisAngularUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624545"></a>

## io::WKTFormatter::setAbridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 302 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setAbridgedTransformation(bool abriged)
```

Реализация для этой записи пока не установлена.

<a id="sym-624546"></a>

## io::WKTFormatter::abridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 303 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::abridgedTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624547"></a>

## io::WKTFormatter::setUseDerivingConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 305 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setUseDerivingConversion(bool useDerivingConversionIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624548"></a>

## io::WKTFormatter::useDerivingConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 306 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::useDerivingConversion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624549"></a>

## io::WKTFormatter::setTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 308 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setTOWGS84Parameters(const std::vector<double> & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-624550"></a>

## io::WKTFormatter::getTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 309 · prototype

```
PROJ_INTERNAL const std::vector<double> & io::WKTFormatter::getTOWGS84Parameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624551"></a>

## io::WKTFormatter::setVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 311 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setVDatumExtension(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-624552"></a>

## io::WKTFormatter::getVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 312 · prototype

```
PROJ_INTERNAL const std::string & io::WKTFormatter::getVDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624553"></a>

## io::WKTFormatter::setHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 314 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setHDatumExtension(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-624554"></a>

## io::WKTFormatter::getHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 315 · prototype

```
PROJ_INTERNAL const std::string & io::WKTFormatter::getHDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624555"></a>

## io::WKTFormatter::setGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 318 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setGeogCRSOfCompoundCRS(const crs::GeographicCRSPtr & crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-624556"></a>

## io::WKTFormatter::getGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 319 · prototype

```
PROJ_INTERNAL const crs::GeographicCRSPtr & io::WKTFormatter::getGeogCRSOfCompoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624557"></a>

## io::WKTFormatter::morphNameToESRI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 321 · prototype

```
PROJ_INTERNAL std::string io::WKTFormatter::morphNameToESRI(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-624558"></a>

## io::WKTFormatter::startInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 324 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::startInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-624559"></a>

## io::WKTFormatter::stopInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 325 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::stopInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-624560"></a>

## io::WKTFormatter::isInverted

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 326 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::isInverted() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624561"></a>

## io::WKTFormatter::outputAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 329 · prototype

```
PROJ_INTERNAL OutputAxisRule io::WKTFormatter::outputAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624562"></a>

## io::WKTFormatter::outputAxisOrder

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 330 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputAxisOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624563"></a>

## io::WKTFormatter::primeMeridianOmittedIfGreenwich

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 331 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::primeMeridianOmittedIfGreenwich() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624564"></a>

## io::WKTFormatter::ellipsoidUnitOmittedIfMetre

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 332 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::ellipsoidUnitOmittedIfMetre() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624565"></a>

## io::WKTFormatter::forceUNITKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 333 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::forceUNITKeyword() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624566"></a>

## io::WKTFormatter::primeMeridianOrParameterUnitOmittedIfSameAsAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 334 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::primeMeridianOrParameterUnitOmittedIfSameAsAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624567"></a>

## io::WKTFormatter::primeMeridianInDegree

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 335 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::primeMeridianInDegree() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624568"></a>

## io::WKTFormatter::outputCSUnitOnlyOnceIfSame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 336 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputCSUnitOnlyOnceIfSame() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624569"></a>

## io::WKTFormatter::idOnTopLevelOnly

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 337 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::idOnTopLevelOnly() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624570"></a>

## io::WKTFormatter::topLevelHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 338 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::topLevelHasId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624571"></a>

## io::WKTFormatter::version

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 348 · prototype

```
PROJ_INTERNAL Version io::WKTFormatter::version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624572"></a>

## io::WKTFormatter::use2019Keywords

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 349 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::use2019Keywords() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624573"></a>

## io::WKTFormatter::useESRIDialect

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 350 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::useESRIDialect() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624574"></a>

## io::WKTFormatter::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 352 · prototype

```
PROJ_INTERNAL const DatabaseContextPtr & io::WKTFormatter::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624575"></a>

## io::WKTFormatter::ingestWKTNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 354 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::ingestWKTNode(const WKTNodeNNPtr & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-624576"></a>

## io::WKTFormatter::WKTFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 360 · prototype

```
PROJ_INTERNAL io::WKTFormatter::WKTFormatter(Convention convention)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624577"></a>

## io::WKTFormatter::WKTFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 361 · prototype

```
io::WKTFormatter::WKTFormatter(const WKTFormatter & other)
```

Явное объявление · строки 361–361

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624578"></a>

## io::PROJStringFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 395 · prototype

```
PROJ_DLL PROJStringFormatterNNPtr io::PROJStringFormatter::create(Convention conventionIn=Convention::PROJ_5,DatabaseContextPtr dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-624579"></a>

## io::PROJStringFormatter::~PROJStringFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 398 · prototype

```
PROJ_DLL io::PROJStringFormatter::~PROJStringFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624580"></a>

## io::PROJStringFormatter::setMultiLine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 401 · prototype

```
PROJ_DLL PROJStringFormatter & io::PROJStringFormatter::setMultiLine(bool multiLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-624581"></a>

## io::PROJStringFormatter::setIndentationWidth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 402 · prototype

```
PROJ_DLL PROJStringFormatter & io::PROJStringFormatter::setIndentationWidth(int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-624582"></a>

## io::PROJStringFormatter::setMaxLineLength

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 403 · prototype

```
PROJ_DLL PROJStringFormatter & io::PROJStringFormatter::setMaxLineLength(int maxLineLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-624583"></a>

## io::PROJStringFormatter::setUseApproxTMerc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 405 · prototype

```
PROJ_DLL void io::PROJStringFormatter::setUseApproxTMerc(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-624584"></a>

## io::PROJStringFormatter::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 407 · prototype

```
PROJ_DLL const std::string & io::PROJStringFormatter::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624585"></a>

## io::PROJStringFormatter::getCRSExport

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 414 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getCRSExport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624586"></a>

## io::PROJStringFormatter::startInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 415 · prototype

```
PROJ_DLL void io::PROJStringFormatter::startInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-624587"></a>

## io::PROJStringFormatter::stopInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 416 · prototype

```
PROJ_DLL void io::PROJStringFormatter::stopInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-624588"></a>

## io::PROJStringFormatter::isInverted

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 417 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::isInverted() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624589"></a>

## io::PROJStringFormatter::getUseApproxTMerc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 418 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getUseApproxTMerc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624590"></a>

## io::PROJStringFormatter::setCoordinateOperationOptimizations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 419 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setCoordinateOperationOptimizations(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-624591"></a>

## io::PROJStringFormatter::ingestPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 422 · prototype

```
PROJ_DLL void io::PROJStringFormatter::ingestPROJString(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-624592"></a>

## io::PROJStringFormatter::addStep

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 424 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addStep(const char * step)
```

Реализация для этой записи пока не установлена.

<a id="sym-624593"></a>

## io::PROJStringFormatter::addStep

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 425 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addStep(const std::string & step)
```

Реализация для этой записи пока не установлена.

<a id="sym-624594"></a>

## io::PROJStringFormatter::setCurrentStepInverted

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 426 · prototype

```
PROJ_DLL void io::PROJStringFormatter::setCurrentStepInverted(bool inverted)
```

Реализация для этой записи пока не установлена.

<a id="sym-624595"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 427 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName)
```

Реализация для этой записи пока не установлена.

<a id="sym-624596"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 428 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,double val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624597"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 429 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,double val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624598"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 430 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624599"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 431 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624600"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 432 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,const char * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624601"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 433 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,const std::string & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624602"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 434 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,const char * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624603"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 435 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,const std::string & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624604"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 437 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,const std::vector<double> & vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-624605"></a>

## io::PROJStringFormatter::hasParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 440 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::hasParam(const char * paramName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624606"></a>

## io::PROJStringFormatter::addNoDefs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 442 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::addNoDefs(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-624607"></a>

## io::PROJStringFormatter::getAddNoDefs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 443 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getAddNoDefs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624608"></a>

## io::PROJStringFormatter::getUsedGridNames

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 445 · prototype

```
PROJ_INTERNAL std::set<std::string> io::PROJStringFormatter::getUsedGridNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624609"></a>

## io::PROJStringFormatter::setTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 447 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setTOWGS84Parameters(const std::vector<double> & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-624610"></a>

## io::PROJStringFormatter::getTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 448 · prototype

```
PROJ_INTERNAL const std::vector<double> & io::PROJStringFormatter::getTOWGS84Parameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624611"></a>

## io::PROJStringFormatter::setVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 450 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setVDatumExtension(const std::string & filename,const std::string & geoidCRSValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-624612"></a>

## io::PROJStringFormatter::getVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 452 · prototype

```
PROJ_INTERNAL const std::string & io::PROJStringFormatter::getVDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624613"></a>

## io::PROJStringFormatter::getGeoidCRSValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 453 · prototype

```
PROJ_INTERNAL const std::string & io::PROJStringFormatter::getGeoidCRSValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624614"></a>

## io::PROJStringFormatter::setHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 455 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setHDatumExtension(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-624615"></a>

## io::PROJStringFormatter::getHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 456 · prototype

```
PROJ_INTERNAL const std::string & io::PROJStringFormatter::getHDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624616"></a>

## io::PROJStringFormatter::setGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 459 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setGeogCRSOfCompoundCRS(const crs::GeographicCRSPtr & crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-624617"></a>

## io::PROJStringFormatter::getGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 460 · prototype

```
PROJ_INTERNAL const crs::GeographicCRSPtr & io::PROJStringFormatter::getGeogCRSOfCompoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624618"></a>

## io::PROJStringFormatter::setOmitProjLongLatIfPossible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 462 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setOmitProjLongLatIfPossible(bool omit)
```

Реализация для этой записи пока не установлена.

<a id="sym-624619"></a>

## io::PROJStringFormatter::omitProjLongLatIfPossible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 463 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::omitProjLongLatIfPossible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624620"></a>

## io::PROJStringFormatter::pushOmitZUnitConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 465 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::pushOmitZUnitConversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-624621"></a>

## io::PROJStringFormatter::popOmitZUnitConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 466 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::popOmitZUnitConversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-624622"></a>

## io::PROJStringFormatter::omitZUnitConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 467 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::omitZUnitConversion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624623"></a>

## io::PROJStringFormatter::pushOmitHorizontalConversionInVertTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 469 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::pushOmitHorizontalConversionInVertTransformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-624624"></a>

## io::PROJStringFormatter::popOmitHorizontalConversionInVertTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 470 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::popOmitHorizontalConversionInVertTransformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-624625"></a>

## io::PROJStringFormatter::omitHorizontalConversionInVertTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 471 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::omitHorizontalConversionInVertTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624626"></a>

## io::PROJStringFormatter::setLegacyCRSToCRSContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 473 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setLegacyCRSToCRSContext(bool legacyContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-624627"></a>

## io::PROJStringFormatter::getLegacyCRSToCRSContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 474 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getLegacyCRSToCRSContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624628"></a>

## io::PROJStringFormatter::setNormalizeOutput

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 476 · prototype

```
PROJ_INTERNAL PROJStringFormatter & io::PROJStringFormatter::setNormalizeOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-624629"></a>

## io::PROJStringFormatter::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 478 · prototype

```
PROJ_INTERNAL const DatabaseContextPtr & io::PROJStringFormatter::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624630"></a>

## io::PROJStringFormatter::convention

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 480 · prototype

```
PROJ_INTERNAL Convention io::PROJStringFormatter::convention() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624631"></a>

## io::PROJStringFormatter::getStepCount

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 482 · prototype

```
PROJ_INTERNAL size_t io::PROJStringFormatter::getStepCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624632"></a>

## io::PROJStringFormatter::PROJStringFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 488 · prototype

```
PROJ_INTERNAL io::PROJStringFormatter::PROJStringFormatter(Convention conventionIn,const DatabaseContextPtr & dbContext)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624633"></a>

## io::PROJStringFormatter::PROJStringFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 490 · prototype

```
io::PROJStringFormatter::PROJStringFormatter(const PROJStringFormatter & other)
```

Явное объявление · строки 490–490

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624634"></a>

## io::JSONFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 515 · prototype

```
PROJ_DLL JSONFormatterNNPtr io::JSONFormatter::create(DatabaseContextPtr dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-624635"></a>

## io::JSONFormatter::~JSONFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 517 · prototype

```
PROJ_DLL io::JSONFormatter::~JSONFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624636"></a>

## io::JSONFormatter::setMultiLine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 520 · prototype

```
PROJ_DLL JSONFormatter & io::JSONFormatter::setMultiLine(bool multiLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-624637"></a>

## io::JSONFormatter::setIndentationWidth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 521 · prototype

```
PROJ_DLL JSONFormatter & io::JSONFormatter::setIndentationWidth(int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-624638"></a>

## io::JSONFormatter::setSchema

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 522 · prototype

```
PROJ_DLL JSONFormatter & io::JSONFormatter::setSchema(const std::string & schema)
```

Реализация для этой записи пока не установлена.

<a id="sym-624639"></a>

## io::JSONFormatter::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 524 · prototype

```
PROJ_DLL const std::string & io::JSONFormatter::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624640"></a>

## io::JSONFormatter::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 532 · prototype

```
PROJ_INTERNAL const DatabaseContextPtr & io::JSONFormatter::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624641"></a>

## io::JSONFormatter::ObjectContext::ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 537 · prototype

```
io::JSONFormatter::ObjectContext::ObjectContext(const ObjectContext &)
```

Явное объявление · строки 537–537

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624642"></a>

## io::JSONFormatter::ObjectContext::ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 538 · prototype

```
io::JSONFormatter::ObjectContext::ObjectContext(ObjectContext &&)
```

Явное объявление · строки 538–538

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-624643"></a>

## io::JSONFormatter::ObjectContext::ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 540 · prototype

```
io::JSONFormatter::ObjectContext::ObjectContext(JSONFormatter & formatter,const char * objectType,bool hasId)
```

Реализация для этой записи пока не установлена.

<a id="sym-624644"></a>

## io::JSONFormatter::ObjectContext::~ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 542 · prototype

```
io::JSONFormatter::ObjectContext::~ObjectContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-624645"></a>

## io::JSONFormatter::MakeObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 544 · function

```
PROJ_INTERNAL ObjectContext io::JSONFormatter::MakeObjectContext(const char * objectType,bool hasId)
```

Возвращает результат ObjectContext с аргументами *this, objectType, hasId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает ObjectContext(*this, objectType, hasId)
```

<a id="sym-624646"></a>

## io::JSONFormatter::setAllowIDInImmediateChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 549 · prototype

```
PROJ_INTERNAL void io::JSONFormatter::setAllowIDInImmediateChild()
```

Реализация для этой записи пока не установлена.

<a id="sym-624647"></a>

## io::JSONFormatter::setOmitTypeInImmediateChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 551 · prototype

```
PROJ_INTERNAL void io::JSONFormatter::setOmitTypeInImmediateChild()
```

Реализация для этой записи пока не установлена.

<a id="sym-624648"></a>

## io::JSONFormatter::setAbridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 553 · prototype

```
PROJ_INTERNAL void io::JSONFormatter::setAbridgedTransformation(bool abriged)
```

Реализация для этой записи пока не установлена.

<a id="sym-624649"></a>

## io::JSONFormatter::abridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 554 · prototype

```
PROJ_INTERNAL bool io::JSONFormatter::abridgedTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624650"></a>

## io::JSONFormatter::outputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 557 · prototype

```
PROJ_INTERNAL bool io::JSONFormatter::outputId() const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-624651"></a>

## io::JSONFormatter::outputUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 560 · prototype

```
PROJ_INTERNAL bool io::JSONFormatter::outputUsage(bool calledBeforeObjectContext=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624652"></a>

## io::JSONFormatter::JSONFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 568 · prototype

```
PROJ_INTERNAL io::JSONFormatter::JSONFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624653"></a>

## io::JSONFormatter::JSONFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 569 · prototype

```
io::JSONFormatter::JSONFormatter(const JSONFormatter & other)
```

Явное объявление · строки 569–569

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624654"></a>

## io::IJSONExportable::~IJSONExportable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 584 · prototype

```
PROJ_DLL io::IJSONExportable::~IJSONExportable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624655"></a>

## io::IJSONExportable::exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 589 · prototype

```
PROJ_DLL std::string io::IJSONExportable::exportToJSON(JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624656"></a>

## io::FormattingException::FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 607 · prototype

```
PROJ_INTERNAL io::FormattingException::FormattingException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624657"></a>

## io::FormattingException::FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 608 · prototype

```
PROJ_INTERNAL io::FormattingException::FormattingException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-624658"></a>

## io::FormattingException::FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 609 · prototype

```
PROJ_DLL io::FormattingException::FormattingException(const FormattingException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624659"></a>

## io::FormattingException::~FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 610 · prototype

```
PROJ_DLL io::FormattingException::~FormattingException()
```

Реализация для этой записи пока не установлена.

<a id="sym-624660"></a>

## io::FormattingException::Throw

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 612 · prototype

```
PROJ_INTERNAL void io::FormattingException::Throw(const char * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-624661"></a>

## io::FormattingException::Throw

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 613 · prototype

```
PROJ_INTERNAL void io::FormattingException::Throw(const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-624662"></a>

## io::ParsingException::ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 624 · prototype

```
PROJ_INTERNAL io::ParsingException::ParsingException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624663"></a>

## io::ParsingException::ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 625 · prototype

```
PROJ_INTERNAL io::ParsingException::ParsingException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-624664"></a>

## io::ParsingException::ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 626 · prototype

```
PROJ_DLL io::ParsingException::ParsingException(const ParsingException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624665"></a>

## io::ParsingException::~ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 627 · prototype

```
PROJ_DLL io::ParsingException::~ParsingException()
```

Реализация для этой записи пока не установлена.

<a id="sym-624666"></a>

## io::IWKTExportable::~IWKTExportable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 637 · prototype

```
PROJ_DLL io::IWKTExportable::~IWKTExportable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624667"></a>

## io::IWKTExportable::exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 642 · prototype

```
PROJ_DLL std::string io::IWKTExportable::exportToWKT(WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624668"></a>

## io::IPROJStringExportable::~IPROJStringExportable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 665 · prototype

```
PROJ_DLL io::IPROJStringExportable::~IPROJStringExportable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624669"></a>

## io::IPROJStringExportable::exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 707 · prototype

```
PROJ_DLL std::string io::IPROJStringExportable::exportToPROJString(PROJStringFormatter * formatter) const
```

Комментарий исходника

```
\brief Builds a PROJ string representation.

<ul>
<li>For PROJStringFormatter::Convention::PROJ_5 (the default),
<ul>
<li>For a crs::CRS, returns the same as
PROJStringFormatter::Convention::PROJ_4. It should be noted that the
export of a CRS as a PROJ string may cause loss of many important aspects
of a CRS definition. Consequently it is discouraged to use it for
interoperability in newer projects. The choice of a WKT representation
will be a better option.</li>
<li>For operation::CoordinateOperation, returns a PROJ
pipeline.</li>
</ul>

<li>For PROJStringFormatter::Convention::PROJ_4, format a string
compatible with the OGRSpatialReference::exportToProj4() of GDAL
&lt;=2.3. It is only compatible of a few CRS objects. The PROJ string
will also contain a +type=crs parameter to disambiguate the nature of
the string from a CoordinateOperation.
<ul>
<li>For a crs::GeographicCRS, returns a proj=longlat string, with
ellipsoid / datum / prime meridian information, ignoring axis order
and unit information.</li>
<li>For a geocentric crs::GeodeticCRS, returns the transformation from
geographic coordinates into geocentric coordinates.</li>
<li>For a crs::ProjectedCRS, returns the projection method, ignoring
axis order.</li>
<li>For a crs::BoundCRS, returns the PROJ string of its source/base CRS,
amended with towgs84 / nadgrids parameter when the deriving conversion
can be expressed in that way.</li>
</ul>
</li>

</ul>

@param formatter PROJ string formatter.
@return a PROJ string.
@throw FormattingException
```

<a id="sym-624670"></a>

## io::WKTNode::WKTNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 725 · prototype

```
PROJ_DLL io::WKTNode::WKTNode(const std::string & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624671"></a>

## io::WKTNode::~WKTNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 727 · prototype

```
PROJ_DLL io::WKTNode::~WKTNode()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624672"></a>

## io::WKTNode::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 730 · prototype

```
PROJ_DLL const std::string & io::WKTNode::value() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624673"></a>

## io::WKTNode::children

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 731 · prototype

```
PROJ_DLL const std::vector<WKTNodeNNPtr> & io::WKTNode::children() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624674"></a>

## io::WKTNode::addChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 733 · prototype

```
PROJ_DLL void io::WKTNode::addChild(WKTNodeNNPtr && child)
```

Реализация для этой записи пока не установлена.

<a id="sym-624675"></a>

## io::WKTNode::lookForChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 734 · prototype

```
PROJ_DLL const WKTNodePtr & io::WKTNode::lookForChild(const std::string & childName,int occurrence=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624676"></a>

## io::WKTNode::countChildrenOfName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 737 · prototype

```
PROJ_DLL int io::WKTNode::countChildrenOfName(const std::string & childName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624677"></a>

## io::WKTNode::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 739 · prototype

```
PROJ_DLL std::string io::WKTNode::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624678"></a>

## io::WKTNode::createFrom

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 741 · prototype

```
PROJ_DLL WKTNodeNNPtr io::WKTNode::createFrom(const std::string & wkt,size_t indexStart=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-624679"></a>

## io::WKTNode::createFrom

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 746 · prototype

```
PROJ_INTERNAL WKTNodeNNPtr io::WKTNode::createFrom(const std::string & wkt,size_t indexStart,int recLevel,size_t & indexEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-624680"></a>

## io::createFromUserInput

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 757 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::createFromUserInput(const std::string & text,const DatabaseContextPtr & dbContext,bool usePROJ4InitRules=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-624681"></a>

## io::createFromUserInput

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 761 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::createFromUserInput(const std::string & text,PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-624682"></a>

## io::WKTParser::WKTParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 770 · prototype

```
PROJ_DLL io::WKTParser::WKTParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-624683"></a>

## io::WKTParser::~WKTParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 772 · prototype

```
PROJ_DLL io::WKTParser::~WKTParser()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624684"></a>

## io::WKTParser::attachDatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 776 · prototype

```
PROJ_DLL WKTParser & io::WKTParser::attachDatabaseContext(const DatabaseContextPtr & dbContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-624685"></a>

## io::WKTParser::setStrict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 778 · prototype

```
PROJ_DLL WKTParser & io::WKTParser::setStrict(bool strict)
```

Реализация для этой записи пока не установлена.

<a id="sym-624686"></a>

## io::WKTParser::warningList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 779 · prototype

```
PROJ_DLL std::list<std::string> io::WKTParser::warningList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624687"></a>

## io::WKTParser::setUnsetIdentifiersIfIncompatibleDef

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 781 · prototype

```
PROJ_DLL WKTParser & io::WKTParser::setUnsetIdentifiersIfIncompatibleDef(bool unset)
```

Реализация для этой записи пока не установлена.

<a id="sym-624688"></a>

## io::WKTParser::createFromWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 784 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::WKTParser::createFromWKT(const std::string & wkt)
```

Реализация для этой записи пока не установлена.

<a id="sym-624689"></a>

## io::WKTParser::guessDialect

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 803 · prototype

```
PROJ_DLL WKTGuessedDialect io::WKTParser::guessDialect(const std::string & wkt)
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-624690"></a>

## io::PROJStringParser::PROJStringParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 816 · prototype

```
PROJ_DLL io::PROJStringParser::PROJStringParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-624691"></a>

## io::PROJStringParser::~PROJStringParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 818 · prototype

```
PROJ_DLL io::PROJStringParser::~PROJStringParser()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624692"></a>

## io::PROJStringParser::attachDatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 822 · prototype

```
PROJ_DLL PROJStringParser & io::PROJStringParser::attachDatabaseContext(const DatabaseContextPtr & dbContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-624693"></a>

## io::PROJStringParser::setUsePROJ4InitRules

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 824 · prototype

```
PROJ_DLL PROJStringParser & io::PROJStringParser::setUsePROJ4InitRules(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-624694"></a>

## io::PROJStringParser::warningList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 826 · prototype

```
PROJ_DLL std::vector<std::string> io::PROJStringParser::warningList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624695"></a>

## io::PROJStringParser::createFromPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 828 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::PROJStringParser::createFromPROJString(const std::string & projString)
```

Реализация для этой записи пока не установлена.

<a id="sym-624696"></a>

## io::DatabaseContext::~DatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 849 · prototype

```
PROJ_DLL io::DatabaseContext::~DatabaseContext()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624697"></a>

## io::DatabaseContext::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 853 · prototype

```
PROJ_DLL DatabaseContextNNPtr io::DatabaseContext::create(const std::string & databasePath=std::string (),const std::vector<std::string> & auxiliaryDatabasePaths=std::vector<std::string> (),PJ_CONTEXT * ctx=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-624698"></a>

## io::DatabaseContext::getPath

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 858 · prototype

```
PROJ_DLL const std::string & io::DatabaseContext::getPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624699"></a>

## io::DatabaseContext::getMetadata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 860 · prototype

```
PROJ_DLL const char * io::DatabaseContext::getMetadata(const char * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624700"></a>

## io::DatabaseContext::getAuthorities

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 862 · prototype

```
PROJ_DLL std::set<std::string> io::DatabaseContext::getAuthorities() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624701"></a>

## io::DatabaseContext::getDatabaseStructure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 864 · prototype

```
PROJ_DLL std::vector<std::string> io::DatabaseContext::getDatabaseStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624702"></a>

## io::DatabaseContext::startInsertStatementsSession

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 866 · prototype

```
PROJ_DLL void io::DatabaseContext::startInsertStatementsSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-624703"></a>

## io::DatabaseContext::suggestsCodeFor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 869 · prototype

```
PROJ_DLL std::string io::DatabaseContext::suggestsCodeFor(const common::IdentifiedObjectNNPtr & object,const std::string & authName,bool numericCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-624704"></a>

## io::DatabaseContext::getInsertStatementsFor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 872 · prototype

```
PROJ_DLL std::vector<std::string> io::DatabaseContext::getInsertStatementsFor(const common::IdentifiedObjectNNPtr & object,const std::string & authName,const std::string & code,bool numericCode,const std::vector<std::string> & allowedAuthorities={"EPSG", "PROJ"})
```

Реализация для этой записи пока не установлена.

<a id="sym-624705"></a>

## io::DatabaseContext::stopInsertStatementsSession

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 877 · prototype

```
PROJ_DLL void io::DatabaseContext::stopInsertStatementsSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-624706"></a>

## io::DatabaseContext::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 884 · prototype

```
PROJ_DLL DatabaseContextNNPtr io::DatabaseContext::create(void * sqlite_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-624707"></a>

## io::DatabaseContext::lookForGridAlternative

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 886 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::lookForGridAlternative(const std::string & officialName,std::string & projFilename,std::string & projFormat,bool & inverse) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624708"></a>

## io::DatabaseContext::lookForGridInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 891 · prototype

```
PROJ_DLL bool io::DatabaseContext::lookForGridInfo(const std::string & projFilename,bool considerKnownGridsAsAvailable,std::string & fullFilename,std::string & packageName,std::string & url,bool & directDownload,bool & openLicense,bool & gridAvailable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624709"></a>

## io::DatabaseContext::getProjGridName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 899 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getProjGridName(const std::string & oldProjGridName)
```

Реализация для этой записи пока не установлена.

<a id="sym-624710"></a>

## io::DatabaseContext::getOldProjGridName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 901 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getOldProjGridName(const std::string & gridName)
```

Реализация для этой записи пока не установлена.

<a id="sym-624711"></a>

## io::DatabaseContext::getAliasFromOfficialName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 904 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getAliasFromOfficialName(const std::string & officialName,const std::string & tableName,const std::string & source) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624712"></a>

## io::DatabaseContext::getAliases

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 909 · prototype

```
PROJ_INTERNAL std::list<std::string> io::DatabaseContext::getAliases(const std::string & authName,const std::string & code,const std::string & officialName,const std::string & tableName,const std::string & source) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624713"></a>

## io::DatabaseContext::isKnownName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 913 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::isKnownName(const std::string & name,const std::string & tableName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624714"></a>

## io::DatabaseContext::getName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 916 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getName(const std::string & tableName,const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624715"></a>

## io::DatabaseContext::getTextDefinition

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 920 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getTextDefinition(const std::string & tableName,const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624716"></a>

## io::DatabaseContext::getAllowedAuthorities

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 925 · prototype

```
PROJ_INTERNAL std::vector<std::string> io::DatabaseContext::getAllowedAuthorities(const std::string & sourceAuthName,const std::string & targetAuthName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624717"></a>

## io::DatabaseContext::getNonDeprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 929 · prototype

```
PROJ_INTERNAL std::list<std::pair<std::string,std::string>> io::DatabaseContext::getNonDeprecated(const std::string & tableName,const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624718"></a>

## io::DatabaseContext::getTransformationsForGridName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 933 · prototype

```
PROJ_INTERNAL std::vector<operation::CoordinateOperationNNPtr> io::DatabaseContext::getTransformationsForGridName(const DatabaseContextNNPtr & databaseContext,const std::string & gridName)
```

Реализация для этой записи пока не установлена.

<a id="sym-624719"></a>

## io::DatabaseContext::getAuthorityAndVersion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 937 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::getAuthorityAndVersion(const std::string & versionedAuthName,std::string & authNameOut,std::string & versionOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-624720"></a>

## io::DatabaseContext::getVersionedAuthority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 940 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::getVersionedAuthority(const std::string & authName,const std::string & version,std::string & versionedAuthNameOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-624721"></a>

## io::DatabaseContext::getVersionedAuthoritiesFromName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 945 · prototype

```
PROJ_DLL std::vector<std::string> io::DatabaseContext::getVersionedAuthoritiesFromName(const std::string & authName)
```

Реализация для этой записи пока не установлена.

<a id="sym-624722"></a>

## io::DatabaseContext::DatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 950 · prototype

```
PROJ_INTERNAL io::DatabaseContext::DatabaseContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-624723"></a>

## io::DatabaseContext::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 952 · prototype

```
INLINED_MAKE_SHARED io::DatabaseContext::PROJ_FRIEND(AuthorityFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-624724"></a>

## io::DatabaseContext::DatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 956 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA io::DatabaseContext::DatabaseContext(const DatabaseContext &)
```

Явное объявление · строки 956–956

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624725"></a>

## io::DatabaseContext::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 957 · prototype

```
DatabaseContext & io::DatabaseContext::operator =(const DatabaseContext & other)
```

Явное объявление · строки 957–957

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624726"></a>

## io::AuthorityFactory::~AuthorityFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 979 · prototype

```
PROJ_DLL io::AuthorityFactory::~AuthorityFactory()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624727"></a>

## io::AuthorityFactory::createObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 982 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::AuthorityFactory::createObject(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624728"></a>

## io::AuthorityFactory::createUnitOfMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 985 · prototype

```
PROJ_DLL common::UnitOfMeasureNNPtr io::AuthorityFactory::createUnitOfMeasure(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624729"></a>

## io::AuthorityFactory::createExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 987 · prototype

```
PROJ_DLL metadata::ExtentNNPtr io::AuthorityFactory::createExtent(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624730"></a>

## io::AuthorityFactory::createPrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 990 · prototype

```
PROJ_DLL datum::PrimeMeridianNNPtr io::AuthorityFactory::createPrimeMeridian(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624731"></a>

## io::AuthorityFactory::identifyBodyFromSemiMajorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 992 · prototype

```
PROJ_DLL std::string io::AuthorityFactory::identifyBodyFromSemiMajorAxis(double a,double tolerance) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624732"></a>

## io::AuthorityFactory::createEllipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 996 · prototype

```
PROJ_DLL datum::EllipsoidNNPtr io::AuthorityFactory::createEllipsoid(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624733"></a>

## io::AuthorityFactory::createDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 998 · prototype

```
PROJ_DLL datum::DatumNNPtr io::AuthorityFactory::createDatum(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624734"></a>

## io::AuthorityFactory::createDatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1001 · prototype

```
PROJ_DLL datum::DatumEnsembleNNPtr io::AuthorityFactory::createDatumEnsemble(const std::string & code,const std::string & type=std::string ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624735"></a>

## io::AuthorityFactory::createGeodeticDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1005 · prototype

```
PROJ_DLL datum::GeodeticReferenceFrameNNPtr io::AuthorityFactory::createGeodeticDatum(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624736"></a>

## io::AuthorityFactory::createVerticalDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1008 · prototype

```
PROJ_DLL datum::VerticalReferenceFrameNNPtr io::AuthorityFactory::createVerticalDatum(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624737"></a>

## io::AuthorityFactory::createCoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1011 · prototype

```
PROJ_DLL cs::CoordinateSystemNNPtr io::AuthorityFactory::createCoordinateSystem(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624738"></a>

## io::AuthorityFactory::createGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1014 · prototype

```
PROJ_DLL crs::GeodeticCRSNNPtr io::AuthorityFactory::createGeodeticCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624739"></a>

## io::AuthorityFactory::createGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1017 · prototype

```
PROJ_DLL crs::GeographicCRSNNPtr io::AuthorityFactory::createGeographicCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624740"></a>

## io::AuthorityFactory::createVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1020 · prototype

```
PROJ_DLL crs::VerticalCRSNNPtr io::AuthorityFactory::createVerticalCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624741"></a>

## io::AuthorityFactory::createConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1023 · prototype

```
PROJ_DLL operation::ConversionNNPtr io::AuthorityFactory::createConversion(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624742"></a>

## io::AuthorityFactory::createProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1026 · prototype

```
PROJ_DLL crs::ProjectedCRSNNPtr io::AuthorityFactory::createProjectedCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624743"></a>

## io::AuthorityFactory::createCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1029 · prototype

```
PROJ_DLL crs::CompoundCRSNNPtr io::AuthorityFactory::createCompoundCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624744"></a>

## io::AuthorityFactory::createCoordinateReferenceSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1032 · prototype

```
PROJ_DLL crs::CRSNNPtr io::AuthorityFactory::createCoordinateReferenceSystem(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624745"></a>

## io::AuthorityFactory::createCoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1035 · prototype

```
PROJ_DLL operation::CoordinateOperationNNPtr io::AuthorityFactory::createCoordinateOperation(const std::string & code,bool usePROJAlternativeGridNames) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624746"></a>

## io::AuthorityFactory::createFromCoordinateReferenceSystemCodes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1039 · prototype

```
PROJ_DLL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createFromCoordinateReferenceSystemCodes(const std::string & sourceCRSCode,const std::string & targetCRSCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624747"></a>

## io::AuthorityFactory::getGeoidModels

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1044 · prototype

```
PROJ_DLL std::list<std::string> io::AuthorityFactory::getGeoidModels(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624748"></a>

## io::AuthorityFactory::getAuthority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1046 · prototype

```
PROJ_DLL const std::string & io::AuthorityFactory::getAuthority()
```

Реализация для этой записи пока не установлена.

<a id="sym-624749"></a>

## io::AuthorityFactory::getAuthorityCodes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1100 · prototype

```
PROJ_DLL std::set<std::string> io::AuthorityFactory::getAuthorityCodes(const ObjectType & type,bool allowDeprecated=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624750"></a>

## io::AuthorityFactory::getDescriptionText

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1103 · prototype

```
PROJ_DLL std::string io::AuthorityFactory::getDescriptionText(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624751"></a>

## io::AuthorityFactory::CRSInfo::CRSInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1139 · prototype

```
io::AuthorityFactory::CRSInfo::CRSInfo()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624752"></a>

## io::AuthorityFactory::getCRSInfoList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1143 · prototype

```
PROJ_DLL std::list<CRSInfo> io::AuthorityFactory::getCRSInfoList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624753"></a>

## io::AuthorityFactory::UnitInfo::UnitInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1166 · prototype

```
io::AuthorityFactory::UnitInfo::UnitInfo()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624754"></a>

## io::AuthorityFactory::getUnitList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1170 · prototype

```
PROJ_DLL std::list<UnitInfo> io::AuthorityFactory::getUnitList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624755"></a>

## io::AuthorityFactory::CelestialBodyInfo::CelestialBodyInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1179 · prototype

```
io::AuthorityFactory::CelestialBodyInfo::CelestialBodyInfo()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624756"></a>

## io::AuthorityFactory::getCelestialBodyList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1183 · prototype

```
PROJ_DLL std::list<CelestialBodyInfo> io::AuthorityFactory::getCelestialBodyList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624757"></a>

## io::AuthorityFactory::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1186 · prototype

```
PROJ_DLL AuthorityFactoryNNPtr io::AuthorityFactory::create(const DatabaseContextNNPtr & context,const std::string & authorityName)
```

Реализация для этой записи пока не установлена.

<a id="sym-624758"></a>

## io::AuthorityFactory::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1189 · prototype

```
PROJ_DLL const DatabaseContextNNPtr & io::AuthorityFactory::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624759"></a>

## io::AuthorityFactory::createFromCoordinateReferenceSystemCodes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1192 · prototype

```
PROJ_DLL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createFromCoordinateReferenceSystemCodes(const std::string & sourceCRSAuthName,const std::string & sourceCRSCode,const std::string & targetCRSAuthName,const std::string & targetCRSCode,bool usePROJAlternativeGridNames,bool discardIfMissingGrid,bool considerKnownGridsAsAvailable,bool discardSuperseded,bool tryReverseOrder=false,bool reportOnlyIntersectingTransformations=false,const metadata::ExtentPtr & intersectingExtent1=nullptr,const metadata::ExtentPtr & intersectingExtent2=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624760"></a>

## io::AuthorityFactory::createFromCRSCodesWithIntermediates

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1203 · prototype

```
PROJ_DLL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createFromCRSCodesWithIntermediates(const std::string & sourceCRSAuthName,const std::string & sourceCRSCode,const std::string & targetCRSAuthName,const std::string & targetCRSCode,bool usePROJAlternativeGridNames,bool discardIfMissingGrid,bool considerKnownGridsAsAvailable,bool discardSuperseded,const std::vector<std::pair<std::string,std::string>> & intermediateCRSAuthCodes,ObjectType allowedIntermediateObjectType=ObjectType::CRS,const std::vector<std::string> & allowedAuthorities=std::vector<std::string> (),const metadata::ExtentPtr & intersectingExtent1=nullptr,const metadata::ExtentPtr & intersectingExtent2=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624761"></a>

## io::AuthorityFactory::getOfficialNameFromAlias

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1216 · prototype

```
PROJ_DLL std::string io::AuthorityFactory::getOfficialNameFromAlias(const std::string & aliasedName,const std::string & tableName,const std::string & source,bool tryEquivalentNameSpelling,std::string & outTableName,std::string & outAuthName,std::string & outCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624762"></a>

## io::AuthorityFactory::createObjectsFromName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1223 · prototype

```
PROJ_DLL std::list<common::IdentifiedObjectNNPtr> io::AuthorityFactory::createObjectsFromName(const std::string & name,const std::vector<ObjectType> & allowedObjectTypes=std::vector<ObjectType> (),bool approximateMatch=true,size_t limitResultCount=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624763"></a>

## io::AuthorityFactory::listAreaOfUseFromName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1230 · prototype

```
PROJ_DLL std::list<std::pair<std::string,std::string>> io::AuthorityFactory::listAreaOfUseFromName(const std::string & name,bool approximateMatch) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624764"></a>

## io::AuthorityFactory::createGeodeticCRSFromDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1240 · prototype

```
PROJ_INTERNAL std::list<crs::GeodeticCRSNNPtr> io::AuthorityFactory::createGeodeticCRSFromDatum(const std::string & datum_auth_name,const std::string & datum_code,const std::string & geodetic_crs_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624765"></a>

## io::AuthorityFactory::createVerticalCRSFromDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1245 · prototype

```
PROJ_INTERNAL std::list<crs::VerticalCRSNNPtr> io::AuthorityFactory::createVerticalCRSFromDatum(const std::string & datum_auth_name,const std::string & datum_code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624766"></a>

## io::AuthorityFactory::createGeodeticCRSFromEllipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1249 · prototype

```
PROJ_INTERNAL std::list<crs::GeodeticCRSNNPtr> io::AuthorityFactory::createGeodeticCRSFromEllipsoid(const std::string & ellipsoid_auth_name,const std::string & ellipsoid_code,const std::string & geodetic_crs_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624767"></a>

## io::AuthorityFactory::createProjectedCRSFromExisting

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1254 · prototype

```
PROJ_INTERNAL std::list<crs::ProjectedCRSNNPtr> io::AuthorityFactory::createProjectedCRSFromExisting(const crs::ProjectedCRSNNPtr & crs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624768"></a>

## io::AuthorityFactory::createCompoundCRSFromExisting

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1257 · prototype

```
PROJ_INTERNAL std::list<crs::CompoundCRSNNPtr> io::AuthorityFactory::createCompoundCRSFromExisting(const crs::CompoundCRSNNPtr & crs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624769"></a>

## io::AuthorityFactory::createCoordinateReferenceSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1260 · prototype

```
PROJ_INTERNAL crs::CRSNNPtr io::AuthorityFactory::createCoordinateReferenceSystem(const std::string & code,bool allowCompound) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624770"></a>

## io::AuthorityFactory::getTransformationsForGeoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1264 · prototype

```
PROJ_INTERNAL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::getTransformationsForGeoid(const std::string & geoidName,bool usePROJAlternativeGridNames) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624771"></a>

## io::AuthorityFactory::createBetweenGeodeticCRSWithDatumBasedIntermediates

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1268 · prototype

```
PROJ_INTERNAL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createBetweenGeodeticCRSWithDatumBasedIntermediates(const crs::CRSNNPtr & sourceCRS,const std::string & sourceCRSAuthName,const std::string & sourceCRSCode,const crs::CRSNNPtr & targetCRS,const std::string & targetCRSAuthName,const std::string & targetCRSCode,bool usePROJAlternativeGridNames,bool discardIfMissingGrid,bool considerKnownGridsAsAvailable,bool discardSuperseded,const std::vector<std::string> & allowedAuthorities,const metadata::ExtentPtr & intersectingExtent1,const metadata::ExtentPtr & intersectingExtent2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624772"></a>

## io::AuthorityFactory::createObjectsFromNameEx

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1281 · prototype

```
PROJ_INTERNAL std::list<PairObjectName> io::AuthorityFactory::createObjectsFromNameEx(const std::string & name,const std::vector<ObjectType> & allowedObjectTypes=std::vector<ObjectType> (),bool approximateMatch=true,size_t limitResultCount=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624773"></a>

## io::AuthorityFactory::AuthorityFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1290 · prototype

```
PROJ_INTERNAL io::AuthorityFactory::AuthorityFactory(const DatabaseContextNNPtr & context,const std::string & authorityName)
```

Реализация для этой записи пока не установлена.

<a id="sym-624774"></a>

## io::AuthorityFactory::createGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1294 · prototype

```
PROJ_INTERNAL crs::GeodeticCRSNNPtr io::AuthorityFactory::createGeodeticCRS(const std::string & code,bool geographicOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624775"></a>

## io::AuthorityFactory::createCoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1297 · prototype

```
PROJ_INTERNAL operation::CoordinateOperationNNPtr io::AuthorityFactory::createCoordinateOperation(const std::string & code,bool allowConcatenated,bool usePROJAlternativeGridNames,const std::string & type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624776"></a>

## io::AuthorityFactory::createGeodeticDatumOrEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1307 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA PROJ_INTERNAL void io::AuthorityFactory::createGeodeticDatumOrEnsemble(const std::string & code,datum::GeodeticReferenceFramePtr & outDatum,datum::DatumEnsemblePtr & outDatumEnsemble,bool turnEnsembleAsDatum) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624777"></a>

## io::AuthorityFactory::createVerticalDatumOrEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1313 · prototype

```
PROJ_INTERNAL void io::AuthorityFactory::createVerticalDatumOrEnsemble(const std::string & code,datum::VerticalReferenceFramePtr & outDatum,datum::DatumEnsemblePtr & outDatumEnsemble,bool turnEnsembleAsDatum) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624778"></a>

## io::FactoryException::FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1327 · prototype

```
PROJ_DLL io::FactoryException::FactoryException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624779"></a>

## io::FactoryException::FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1328 · prototype

```
PROJ_DLL io::FactoryException::FactoryException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-624780"></a>

## io::FactoryException::FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1330 · prototype

```
PROJ_DLL io::FactoryException::FactoryException(const FactoryException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624781"></a>

## io::FactoryException::~FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1331 · prototype

```
PROJ_DLL io::FactoryException::~FactoryException()
```

Реализация для этой записи пока не установлена.

<a id="sym-624782"></a>

## io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1343 · prototype

```
PROJ_DLL io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException(const std::string & message,const std::string & authority,const std::string & code)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624783"></a>

## io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1347 · prototype

```
PROJ_DLL io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException(const NoSuchAuthorityCodeException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624784"></a>

## io::NoSuchAuthorityCodeException::~NoSuchAuthorityCodeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1348 · prototype

```
PROJ_DLL io::NoSuchAuthorityCodeException::~NoSuchAuthorityCodeException()
```

Реализация для этой записи пока не установлена.

<a id="sym-624785"></a>

## io::NoSuchAuthorityCodeException::getAuthority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1351 · prototype

```
PROJ_DLL const std::string & io::NoSuchAuthorityCodeException::getAuthority() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624786"></a>

## io::NoSuchAuthorityCodeException::getAuthorityCode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/io.hpp, строка 1352 · prototype

```
PROJ_DLL const std::string & io::NoSuchAuthorityCodeException::getAuthorityCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624787"></a>

## metadata::Citation::Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 66 · prototype

```
PROJ_DLL metadata::Citation::Citation(const std::string & titleIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624788"></a>

## metadata::Citation::Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 68 · prototype

```
PROJ_DLL metadata::Citation::Citation()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624789"></a>

## metadata::Citation::Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 69 · prototype

```
PROJ_DLL metadata::Citation::Citation(const Citation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624790"></a>

## metadata::Citation::~Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 70 · prototype

```
PROJ_DLL metadata::Citation::~Citation()
```

Реализация для этой записи пока не установлена.

<a id="sym-624791"></a>

## metadata::Citation::title

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 73 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Citation::title()
```

Реализация для этой записи пока не установлена.

<a id="sym-624792"></a>

## metadata::Citation::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 76 · prototype

```
metadata::Citation::PROJ_FRIEND_OPTIONAL(Citation)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-624793"></a>

## metadata::Citation::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 77 · prototype

```
PROJ_INTERNAL Citation & metadata::Citation::operator =(const Citation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624794"></a>

## metadata::GeographicExtent::~GeographicExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 101 · prototype

```
PROJ_DLL metadata::GeographicExtent::~GeographicExtent()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624795"></a>

## metadata::GeographicExtent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 108 · prototype

```
PROJ_INTERNAL bool metadata::GeographicExtent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-624796"></a>

## metadata::GeographicExtent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 117 · prototype

```
PROJ_DLL bool metadata::GeographicExtent::contains(const GeographicExtentNNPtr & other) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-624797"></a>

## metadata::GeographicExtent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 121 · prototype

```
PROJ_DLL bool metadata::GeographicExtent::intersects(const GeographicExtentNNPtr & other) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-624798"></a>

## metadata::GeographicExtent::intersection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 125 · prototype

```
PROJ_DLL GeographicExtentPtr metadata::GeographicExtent::intersection(const GeographicExtentNNPtr & other) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-624799"></a>

## metadata::GeographicExtent::GeographicExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 128 · prototype

```
PROJ_INTERNAL metadata::GeographicExtent::GeographicExtent()
```

Реализация для этой записи пока не установлена.

<a id="sym-624800"></a>

## metadata::GeographicBoundingBox::~GeographicBoundingBox

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 154 · prototype

```
PROJ_DLL metadata::GeographicBoundingBox::~GeographicBoundingBox()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624801"></a>

## metadata::GeographicBoundingBox::westBoundLongitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 157 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::westBoundLongitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-624802"></a>

## metadata::GeographicBoundingBox::southBoundLatitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 158 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::southBoundLatitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-624803"></a>

## metadata::GeographicBoundingBox::eastBoundLongitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 159 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::eastBoundLongitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-624804"></a>

## metadata::GeographicBoundingBox::northBoundLatitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 160 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::northBoundLatitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-624805"></a>

## metadata::GeographicBoundingBox::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 163 · prototype

```
PROJ_DLL GeographicBoundingBoxNNPtr metadata::GeographicBoundingBox::create(double west,double south,double east,double north)
```

Реализация для этой записи пока не установлена.

<a id="sym-624806"></a>

## metadata::GeographicBoundingBox::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 166 · prototype

```
PROJ_INTERNAL bool metadata::GeographicBoundingBox::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624807"></a>

## metadata::GeographicBoundingBox::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 174 · prototype

```
PROJ_INTERNAL bool metadata::GeographicBoundingBox::contains(const GeographicExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624808"></a>

## metadata::GeographicBoundingBox::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 177 · prototype

```
PROJ_INTERNAL bool metadata::GeographicBoundingBox::intersects(const GeographicExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624809"></a>

## metadata::GeographicBoundingBox::intersection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 180 · prototype

```
PROJ_INTERNAL GeographicExtentPtr metadata::GeographicBoundingBox::intersection(const GeographicExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624810"></a>

## metadata::GeographicBoundingBox::GeographicBoundingBox

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 183 · prototype

```
PROJ_INTERNAL metadata::GeographicBoundingBox::GeographicBoundingBox(double west,double south,double east,double north)
```

Реализация для этой записи пока не установлена.

<a id="sym-624811"></a>

## metadata::TemporalExtent::~TemporalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 209 · prototype

```
PROJ_DLL metadata::TemporalExtent::~TemporalExtent()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624812"></a>

## metadata::TemporalExtent::start

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 212 · prototype

```
PROJ_DLL const std::string & metadata::TemporalExtent::start()
```

Реализация для этой записи пока не установлена.

<a id="sym-624813"></a>

## metadata::TemporalExtent::stop

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 213 · prototype

```
PROJ_DLL const std::string & metadata::TemporalExtent::stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-624814"></a>

## metadata::TemporalExtent::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 215 · prototype

```
PROJ_DLL TemporalExtentNNPtr metadata::TemporalExtent::create(const std::string & start,const std::string & stop)
```

Реализация для этой записи пока не установлена.

<a id="sym-624815"></a>

## metadata::TemporalExtent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 219 · prototype

```
PROJ_INTERNAL bool metadata::TemporalExtent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624816"></a>

## metadata::TemporalExtent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 226 · prototype

```
PROJ_DLL bool metadata::TemporalExtent::contains(const TemporalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624817"></a>

## metadata::TemporalExtent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 228 · prototype

```
PROJ_DLL bool metadata::TemporalExtent::intersects(const TemporalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624818"></a>

## metadata::TemporalExtent::TemporalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 231 · prototype

```
PROJ_INTERNAL metadata::TemporalExtent::TemporalExtent(const std::string & start,const std::string & stop)
```

Реализация для этой записи пока не установлена.

<a id="sym-624819"></a>

## metadata::VerticalExtent::~VerticalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 257 · prototype

```
PROJ_DLL metadata::VerticalExtent::~VerticalExtent()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624820"></a>

## metadata::VerticalExtent::minimumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 260 · prototype

```
PROJ_DLL double metadata::VerticalExtent::minimumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-624821"></a>

## metadata::VerticalExtent::maximumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 261 · prototype

```
PROJ_DLL double metadata::VerticalExtent::maximumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-624822"></a>

## metadata::VerticalExtent::unit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 262 · prototype

```
PROJ_DLL common::UnitOfMeasureNNPtr & metadata::VerticalExtent::unit()
```

Реализация для этой записи пока не установлена.

<a id="sym-624823"></a>

## metadata::VerticalExtent::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 265 · prototype

```
PROJ_DLL VerticalExtentNNPtr metadata::VerticalExtent::create(double minimumValue,double maximumValue,const common::UnitOfMeasureNNPtr & unitIn)
```

Вхождение вызова · строки 265–266

```
265 В теле другой функции вызывается create(double minimumValue, double maximumValue, const common::UnitOfMeasureNNPtr &unitIn). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-624824"></a>

## metadata::VerticalExtent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 269 · prototype

```
PROJ_INTERNAL bool metadata::VerticalExtent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624825"></a>

## metadata::VerticalExtent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 276 · prototype

```
PROJ_DLL bool metadata::VerticalExtent::contains(const VerticalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624826"></a>

## metadata::VerticalExtent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 278 · prototype

```
PROJ_DLL bool metadata::VerticalExtent::intersects(const VerticalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624827"></a>

## metadata::VerticalExtent::VerticalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 281 · prototype

```
PROJ_INTERNAL metadata::VerticalExtent::VerticalExtent(double minimumValue,double maximumValue,const common::UnitOfMeasureNNPtr & unitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624828"></a>

## metadata::Extent::Extent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 306 · prototype

```
PROJ_DLL metadata::Extent::Extent(const Extent & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624829"></a>

## metadata::Extent::~Extent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 307 · prototype

```
PROJ_DLL metadata::Extent::~Extent()
```

Реализация для этой записи пока не установлена.

<a id="sym-624830"></a>

## metadata::Extent::description

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 310 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Extent::description()
```

Реализация для этой записи пока не установлена.

<a id="sym-624831"></a>

## metadata::Extent::geographicElements

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 312 · prototype

```
PROJ_DLL const std::vector<GeographicExtentNNPtr> & metadata::Extent::geographicElements()
```

Реализация для этой записи пока не установлена.

<a id="sym-624832"></a>

## metadata::Extent::temporalElements

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 314 · prototype

```
PROJ_DLL const std::vector<TemporalExtentNNPtr> & metadata::Extent::temporalElements()
```

Реализация для этой записи пока не установлена.

<a id="sym-624833"></a>

## metadata::Extent::verticalElements

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 316 · prototype

```
PROJ_DLL const std::vector<VerticalExtentNNPtr> & metadata::Extent::verticalElements()
```

Реализация для этой записи пока не установлена.

<a id="sym-624834"></a>

## metadata::Extent::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 319 · prototype

```
PROJ_DLL ExtentNNPtr metadata::Extent::create(const util::optional<std::string> & descriptionIn,const std::vector<GeographicExtentNNPtr> & geographicElementsIn,const std::vector<VerticalExtentNNPtr> & verticalElementsIn,const std::vector<TemporalExtentNNPtr> & temporalElementsIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624835"></a>

## metadata::Extent::createFromBBOX

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 325 · prototype

```
PROJ_DLL ExtentNNPtr metadata::Extent::createFromBBOX(double west,double south,double east,double north,const util::optional<std::string> & descriptionIn=util::optional<std::string> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-624836"></a>

## metadata::Extent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 330 · prototype

```
PROJ_INTERNAL bool metadata::Extent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624837"></a>

## metadata::Extent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 337 · prototype

```
PROJ_DLL bool metadata::Extent::contains(const ExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624838"></a>

## metadata::Extent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 339 · prototype

```
PROJ_DLL bool metadata::Extent::intersects(const ExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624839"></a>

## metadata::Extent::intersection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 341 · prototype

```
PROJ_DLL ExtentPtr metadata::Extent::intersection(const ExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624840"></a>

## metadata::Extent::Extent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 346 · prototype

```
PROJ_INTERNAL metadata::Extent::Extent()
```

Реализация для этой записи пока не установлена.

<a id="sym-624841"></a>

## metadata::Extent::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 351 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Extent & metadata::Extent::operator =(const Extent & other)
```

Явное объявление · строки 351–351

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624842"></a>

## metadata::Identifier::Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 372 · prototype

```
PROJ_DLL metadata::Identifier::Identifier(const Identifier & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624843"></a>

## metadata::Identifier::~Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 373 · prototype

```
PROJ_DLL metadata::Identifier::~Identifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-624844"></a>

## metadata::Identifier::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 377 · prototype

```
PROJ_DLL IdentifierNNPtr metadata::Identifier::create(const std::string & codeIn=std::string (),const util::PropertyMap & properties=util::PropertyMap ())
```

Реализация для этой записи пока не установлена.

<a id="sym-624845"></a>

## metadata::Identifier::authority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 391 · prototype

```
PROJ_DLL const util::optional<Citation> & metadata::Identifier::authority()
```

Реализация для этой записи пока не установлена.

<a id="sym-624846"></a>

## metadata::Identifier::code

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 392 · prototype

```
PROJ_DLL const std::string & metadata::Identifier::code()
```

Реализация для этой записи пока не установлена.

<a id="sym-624847"></a>

## metadata::Identifier::codeSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 393 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::codeSpace()
```

Реализация для этой записи пока не установлена.

<a id="sym-624848"></a>

## metadata::Identifier::version

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 394 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::version()
```

Реализация для этой записи пока не установлена.

<a id="sym-624849"></a>

## metadata::Identifier::description

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 395 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::description()
```

Реализация для этой записи пока не установлена.

<a id="sym-624850"></a>

## metadata::Identifier::uri

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 396 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::uri()
```

Реализация для этой записи пока не установлена.

<a id="sym-624851"></a>

## metadata::Identifier::isEquivalentName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 398 · prototype

```
PROJ_DLL bool metadata::Identifier::isEquivalentName(const char * a,const char * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-624852"></a>

## metadata::Identifier::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 406 · prototype

```
PROJ_INTERNAL void metadata::Identifier::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624853"></a>

## metadata::Identifier::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 409 · prototype

```
PROJ_INTERNAL void metadata::Identifier::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624854"></a>

## metadata::Identifier::Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 415 · prototype

```
PROJ_INTERNAL metadata::Identifier::Identifier(const std::string & codeIn,const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-624855"></a>

## metadata::Identifier::Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 417 · prototype

```
PROJ_INTERNAL metadata::Identifier::Identifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-624856"></a>

## metadata::Identifier::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 419 · prototype

```
metadata::Identifier::PROJ_FRIEND_OPTIONAL(Identifier)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-624857"></a>

## metadata::Identifier::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 421 · prototype

```
INLINED_MAKE_SHARED Identifier & metadata::Identifier::operator =(const Identifier & other)
```

Явное объявление · строки 421–421

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624858"></a>

## metadata::Identifier::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 423 · prototype

```
metadata::Identifier::PROJ_FRIEND(common::IdentifiedObject)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-624859"></a>

## metadata::Identifier::createFromDescription

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 426 · prototype

```
PROJ_INTERNAL IdentifierNNPtr metadata::Identifier::createFromDescription(const std::string & descriptionIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624860"></a>

## metadata::PositionalAccuracy::~PositionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 449 · prototype

```
PROJ_DLL metadata::PositionalAccuracy::~PositionalAccuracy()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624861"></a>

## metadata::PositionalAccuracy::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 452 · prototype

```
PROJ_DLL const std::string & metadata::PositionalAccuracy::value()
```

Реализация для этой записи пока не установлена.

<a id="sym-624862"></a>

## metadata::PositionalAccuracy::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 454 · prototype

```
PROJ_DLL PositionalAccuracyNNPtr metadata::PositionalAccuracy::create(const std::string & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624863"></a>

## metadata::PositionalAccuracy::PositionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 457 · prototype

```
PROJ_INTERNAL metadata::PositionalAccuracy::PositionalAccuracy(const std::string & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624864"></a>

## metadata::PositionalAccuracy::PositionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 462 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA metadata::PositionalAccuracy::PositionalAccuracy(const PositionalAccuracy & other)
```

Явное объявление · строки 462–462

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624865"></a>

## metadata::PositionalAccuracy::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/metadata.hpp, строка 463 · prototype

```
PositionalAccuracy & metadata::PositionalAccuracy::operator =(const PositionalAccuracy & other)
```

Явное объявление · строки 463–463

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624866"></a>

## dropbox::oxygen::nn::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 96 · function

```
element_type & dropbox::oxygen::nn::operator *() const
```

Границы Ctags · строки 96–96

```
96 Возвращает *ptr
```

<a id="sym-624867"></a>

## dropbox::oxygen::nn::operator ->

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 97 · function

```
element_type * dropbox::oxygen::nn::operator ->() const
```

AST · строки 97–97

```
97 Возвращает &*ptr
```

<a id="sym-624868"></a>

## dropbox::oxygen::nn::operator const PtrType&

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 100 · function

```
dropbox::oxygen::nn::operator const PtrType&() const
```

Границы Ctags · строки 100–100

```
100 Возвращает ptr
```

<a id="sym-624869"></a>

## dropbox::oxygen::nn::operator PtrType&&

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 101 · function

```
dropbox::oxygen::nn::operator PtrType&&()
```

Возвращает результат std::move с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–101

```
101 Возвращает std::move(ptr)
```

<a id="sym-624870"></a>

## dropbox::oxygen::nn::as_nullable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 111 · function

```
const PtrType & dropbox::oxygen::nn::as_nullable() const
```

Границы Ctags · строки 111–111

```
111 Возвращает ptr
```

<a id="sym-624871"></a>

## dropbox::oxygen::nn::as_nullable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 112 · function

```
PtrType && dropbox::oxygen::nn::as_nullable()
```

Возвращает результат std::move с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–112

```
112 Возвращает std::move(ptr)
```

<a id="sym-624872"></a>

## dropbox::oxygen::nn::operator bool

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 118 · prototype

```
dropbox::oxygen::nn::operator bool() const
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624873"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 124 · prototype

```
dropbox::oxygen::nn::nn(std::nullptr_t)
```

Явное объявление · строки 124–124

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624874"></a>

## dropbox::oxygen::nn::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 125 · prototype

```
nn & dropbox::oxygen::nn::operator =(std::nullptr_t)
```

Явное объявление · строки 125–125

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624875"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 126 · prototype

```
dropbox::oxygen::nn::nn(PtrType)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624876"></a>

## dropbox::oxygen::nn::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 127 · prototype

```
nn & dropbox::oxygen::nn::operator =(PtrType)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624877"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 131 · function

```
dropbox::oxygen::nn::nn(i_promise_i_checked_for_null_t,const PtrType & arg)
```

AST · строки 131–132

```
131 Инициализирует — : ptr(arg)
131 Пустое тело функции.
```

<a id="sym-624878"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 133 · function

```
dropbox::oxygen::nn::nn(i_promise_i_checked_for_null_t,PtrType && arg)
```

AST · строки 133–135

```
134 Инициализирует — : ptr(std::move(arg))
134 Пустое тело функции.
```

<a id="sym-624879"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 145 · function

```
dropbox::oxygen::nn::nn(const nn<OtherType> & other)
```

AST · строки 145–146

```
146 Инициализирует — : ptr(other.operator const OtherType &())
146 Пустое тело функции.
```

<a id="sym-624880"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 154 · function

```
dropbox::oxygen::nn::nn(nn<OtherType> && other)
```

AST · строки 154–155

```
155 Инициализирует — : ptr(std::move(other).operator OtherType &&())
155 Пустое тело функции.
```

<a id="sym-624881"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 160 · function

```
dropbox::oxygen::nn::nn(const nn<OtherType> & other)
```

AST · строки 160–160

```
160 Инициализирует — : ptr(other.operator const OtherType &())
160 Пустое тело функции.
```

<a id="sym-624882"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 167 · function

```
dropbox::oxygen::nn::nn(nn<OtherType> && other)
```

AST · строки 167–167

```
167 Инициализирует — : ptr(std::move(other).operator OtherType &&())
167 Пустое тело функции.
```

<a id="sym-624883"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 184 · function

```
dropbox::oxygen::nn::nn(const nn<OtherType> & ownership_ptr,nn<element_type * > target_ptr)
```

AST · строки 184–185

```
185 Инициализирует — : ptr(ownership_ptr.operator const OtherType &(), target_ptr)
185 Пустое тело функции.
```

<a id="sym-624884"></a>

## dropbox::oxygen::nn::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 206 · function

```
element_type * dropbox::oxygen::nn::get() const
```

Возвращает результат ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает ptr.get()
```

<a id="sym-624885"></a>

## dropbox::oxygen::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 217 · function

```
bool dropbox::oxygen::operator ==(const nn<L> & l,const R & r)
```

Результат определяет оператор == для левого операнда l.ptr и правого операнда r.

AST · строки 217–219

```
218 Возвращает l.ptr == r
```

<a id="sym-624886"></a>

## dropbox::oxygen::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 220 · function

```
bool dropbox::oxygen::operator ==(const L & l,const nn<R> & r)
```

Результат определяет оператор == для левого операнда l и правого операнда r.ptr.

AST · строки 220–222

```
221 Возвращает l == r.ptr
```

<a id="sym-624887"></a>

## dropbox::oxygen::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 224 · function

```
bool dropbox::oxygen::operator ==(const nn<L> & l,const nn<R> & r)
```

Результат определяет оператор == для левого операнда l.ptr и правого операнда r.ptr.

AST · строки 224–226

```
225 Возвращает l.ptr == r.ptr
```

<a id="sym-624888"></a>

## dropbox::oxygen::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 227 · function

```
bool dropbox::oxygen::operator <(const nn<L> & l,const R & r)
```

Результат определяет оператор < для левого операнда l.ptr и правого операнда r.

AST · строки 227–229

```
228 Возвращает l.ptr < r
```

<a id="sym-624889"></a>

## dropbox::oxygen::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 230 · function

```
bool dropbox::oxygen::operator <(const L & l,const nn<R> & r)
```

Результат определяет оператор < для левого операнда l и правого операнда r.ptr.

AST · строки 230–232

```
231 Возвращает l < r.ptr
```

<a id="sym-624890"></a>

## dropbox::oxygen::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 234 · function

```
bool dropbox::oxygen::operator <(const nn<L> & l,const nn<R> & r)
```

Результат определяет оператор < для левого операнда l.ptr и правого операнда r.ptr.

AST · строки 234–236

```
235 Возвращает l.ptr < r.ptr
```

<a id="sym-624891"></a>

## dropbox::oxygen::operator <<

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 238 · function

```
std::ostream & dropbox::oxygen::operator <<(std::ostream & os,const nn<T> & p)
```

Границы Ctags · строки 238–240

```
239 Возвращает os << p.ptr
```

<a id="sym-624892"></a>

## dropbox::oxygen::nn_make_unique

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 268 · function

```
nn_unique_ptr<T> dropbox::oxygen::nn_make_unique(Args &&...args)
```

AST · строки 268–272

```
269 Возвращает nn_unique_ptr<T>( i_promise_i_checked_for_null, std::unique_ptr<T>(new T(std::forward<Args>(args)...)))
```

<a id="sym-624893"></a>

## dropbox::oxygen::nn_make_shared

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 275 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_make_shared(Args &&...args)
```

AST · строки 275–278

```
276 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, std::make_shared<T>(std::forward<Args>(args)...))
```

<a id="sym-624894"></a>

## dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 284 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this()
```

AST · строки 284–287

```
285 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, this->shared_from_this())
```

<a id="sym-624895"></a>

## dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 288 · function

```
nn_shared_ptr<const T> dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this() const
```

AST · строки 288–291

```
289 Возвращает nn_shared_ptr<const T>(i_promise_i_checked_for_null, this->shared_from_this())
```

<a id="sym-624896"></a>

## dropbox::oxygen::nn_addr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 294 · function

```
nn<T * > dropbox::oxygen::nn_addr(T & object)
```

AST · строки 294–296

```
295 Возвращает nn<T *>(i_promise_i_checked_for_null, &object)
```

<a id="sym-624897"></a>

## dropbox::oxygen::nn_addr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 298 · function

```
nn<const T * > dropbox::oxygen::nn_addr(const T & object)
```

AST · строки 298–300

```
299 Возвращает nn<const T *>(i_promise_i_checked_for_null, &object)
```

<a id="sym-624898"></a>

## dropbox::oxygen::nn_static_pointer_cast

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 308 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_static_pointer_cast(const nn_shared_ptr<U> & org_ptr)
```

AST · строки 308–314

```
309 Объявляет — auto raw_ptr = static_cast<typename nn_shared_ptr<T>::element_type *>(org_ptr.get());
311 Объявляет — std::shared_ptr<T> nullable_ptr(org_ptr.as_nullable(), raw_ptr);
312 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, std::move(nullable_ptr))
```

<a id="sym-624899"></a>

## dropbox::oxygen::nn_dynamic_pointer_cast

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 317 · function

```
std::shared_ptr<T> dropbox::oxygen::nn_dynamic_pointer_cast(const nn_shared_ptr<U> & org_ptr)
```

AST · строки 317–325

```
318 Объявляет — auto raw_ptr = dynamic_cast<typename std::shared_ptr<T>::element_type *>(org_ptr.get());
320 Если (!raw_ptr)
321   Возвращает nullptr
322 Иначе
323   Возвращает std::shared_ptr<T>(org_ptr.as_nullable(), raw_ptr)
```

<a id="sym-624900"></a>

## dropbox::oxygen::nn_const_pointer_cast

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 328 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_const_pointer_cast(const nn_shared_ptr<U> & org_ptr)
```

AST · строки 328–334

```
329 Объявляет — auto raw_ptr = const_cast<typename nn_shared_ptr<T>::element_type *>(org_ptr.get());
331 Объявляет — std::shared_ptr<T> nullable_ptr(org_ptr.as_nullable(), raw_ptr);
332 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, std::move(nullable_ptr))
```

<a id="sym-624901"></a>

## std::hash::operator ()

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/nn.hpp, строка 342 · function

```
result_type std::hash::operator ()(const argument_type & obj) const
```

AST · строки 342–344

```
343 Возвращает std::hash<T>{}(obj.as_nullable())
```

<a id="sym-624902"></a>

## util::isOfExactType

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 219 · function

```
bool util::isOfExactType(const ObjectT & o)
```

AST · строки 219–221

```
220 Возвращает typeid(TemplateT).hash_code() == typeid(o).hash_code()
```

<a id="sym-624903"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 229 · function

```
util::optional::optional()
```

AST · строки 229–229

```
229 Инициализирует — : hasVal_(false)
229 Пустое тело функции.
```

<a id="sym-624904"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 230 · function

```
util::optional::optional(const T & val)
```

AST · строки 230–230

```
230 Инициализирует — : hasVal_(true), val_(val)
230 Пустое тело функции.
```

<a id="sym-624905"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 231 · function

```
util::optional::optional(T && val)
```

AST · строки 231–232

```
232 Инициализирует — : hasVal_(true), val_(std::forward<T>(val))
232 Пустое тело функции.
```

<a id="sym-624906"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 234 · prototype

```
util::optional::optional(const optional &)
```

Явное объявление · строки 234–234

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-624907"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 235 · function

```
util::optional::optional(optional && other)
```

AST · строки 235–240

```
236 Инициализирует — : hasVal_(other.hasVal_), // cppcheck-suppress functionStatic val_(std::forward<T>(other.val_))
239 Записывает в other.hasVal_ значение false
```

<a id="sym-624908"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 242 · function

```
optional & util::optional::operator =(const T & val)
```

Границы Ctags · строки 242–246

```
243 Записывает в hasVal_ значение true
244 Записывает в val_ значение val
245 Возвращает *this
```

<a id="sym-624909"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 247 · function

```
optional & util::optional::operator =(T && val)
```

Границы Ctags · строки 247–251

```
248 Записывает в hasVal_ значение true
249 Записывает в val_ значение std::forward<T>(val)
250 Возвращает *this
```

<a id="sym-624910"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 252 · prototype

```
optional & util::optional::operator =(const optional &)
```

Явное объявление · строки 252–252

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-624911"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 253 · function

```
optional & util::optional::operator =(optional && other)
```

Границы Ctags · строки 253–258

```
254 Записывает в hasVal_ значение other.hasVal_
255 Записывает в val_ значение std::forward<T>(other.val_)
256 Записывает в other.hasVal_ значение false
257 Возвращает *this
```

<a id="sym-624912"></a>

## util::optional::operator ->

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 260 · function

```
T * util::optional::operator ->()
```

Применяет унарный оператор & к val_ и возвращает результат.

AST · строки 260–260

```
260 Возвращает &val_
```

<a id="sym-624913"></a>

## util::optional::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 261 · function

```
T & util::optional::operator *()
```

Границы Ctags · строки 261–261

```
261 Возвращает val_
```

<a id="sym-624914"></a>

## util::optional::operator ->

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 266 · function

```
const T * util::optional::operator ->() const
```

Применяет унарный оператор & к val_ и возвращает результат.

AST · строки 266–266

```
266 Возвращает &val_
```

<a id="sym-624915"></a>

## util::optional::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 269 · function

```
const T & util::optional::operator *() const
```

Границы Ctags · строки 269–269

```
269 Возвращает val_
```

<a id="sym-624916"></a>

## util::optional::operator bool

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 272 · function

```
util::optional::operator bool() const
```

Границы Ctags · строки 272–272

```
272 Возвращает hasVal_
```

<a id="sym-624917"></a>

## util::optional::has_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 275 · function

```
bool util::optional::has_value() const
```

AST · строки 275–275

```
275 Возвращает hasVal_
```

<a id="sym-624918"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 295 · function

```
util::BaseObjectNNPtr::BaseObjectNNPtr(const util::nn<std::shared_ptr<T>> & x)
```

AST · строки 295–296

```
296 Инициализирует — : util::nn<BaseObjectPtr>(x)
296 Пустое тело функции.
```

<a id="sym-624919"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 300 · function

```
util::BaseObjectNNPtr::BaseObjectNNPtr(util::nn<std::shared_ptr<T>> && x)
```

AST · строки 300–301

```
301 Инициализирует — : util::nn<BaseObjectPtr>(NN_NO_CHECK(std::move(x.as_nullable())))
301 Пустое тело функции.
```

<a id="sym-624920"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 303 · function

```
util::BaseObjectNNPtr::BaseObjectNNPtr(::dropbox::oxygen::i_promise_i_checked_for_null_t,BaseObjectPtr && arg)
```

AST · строки 303–306

```
305 Инициализирует — : util::nn<BaseObjectPtr>(i_promise_i_checked_for_null, std::move(arg))
306 Пустое тело функции.
```

<a id="sym-624921"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 307 · prototype

```
util::BaseObjectNNPtr::BaseObjectNNPtr(const BaseObjectNNPtr &)
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-624922"></a>

## util::BaseObjectNNPtr::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 308 · prototype

```
BaseObjectNNPtr & util::BaseObjectNNPtr::operator =(const BaseObjectNNPtr &)
```

Явное объявление · строки 308–308

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-624923"></a>

## util::BaseObjectNNPtr::~BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 310 · prototype

```
PROJ_DLL util::BaseObjectNNPtr::~BaseObjectNNPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-624924"></a>

## util::BaseObject::~BaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 322 · prototype

```
PROJ_DLL util::BaseObject::~BaseObject()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624925"></a>

## util::BaseObject::BaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 332 · prototype

```
PROJ_INTERNAL util::BaseObject::BaseObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-624926"></a>

## util::BaseObject::assignSelf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 333 · prototype

```
PROJ_INTERNAL void util::BaseObject::assignSelf(const BaseObjectNNPtr & self)
```

Реализация для этой записи пока не установлена.

<a id="sym-624927"></a>

## util::BaseObject::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 334 · prototype

```
PROJ_INTERNAL BaseObject & util::BaseObject::operator =(BaseObject && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624928"></a>

## util::IComparable::~IComparable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 347 · prototype

```
PROJ_DLL util::IComparable::~IComparable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624929"></a>

## util::IComparable::isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 372 · prototype

```
PROJ_DLL bool util::IComparable::isEquivalentTo(const IComparable * other,Criterion criterion=Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624930"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 405 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(const char * stringValueIn)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-624931"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 408 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(const std::string & stringValueIn)
```

Комментарий исходника

```
constructor to be taken !
cppcheck-suppress noExplicitConstructor
```

<a id="sym-624932"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 410 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(int integerValueIn)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-624933"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 412 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(bool booleanValueIn)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-624934"></a>

## util::BoxedValue::~BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 419 · prototype

```
PROJ_DLL util::BoxedValue::~BoxedValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-624935"></a>

## util::BoxedValue::type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 421 · prototype

```
PROJ_INTERNAL const Type & util::BoxedValue::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624936"></a>

## util::BoxedValue::stringValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 422 · prototype

```
PROJ_INTERNAL const std::string & util::BoxedValue::stringValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624937"></a>

## util::BoxedValue::integerValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 423 · prototype

```
PROJ_INTERNAL int util::BoxedValue::integerValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624938"></a>

## util::BoxedValue::booleanValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 424 · prototype

```
PROJ_INTERNAL bool util::BoxedValue::booleanValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624939"></a>

## util::BoxedValue::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 429 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA BoxedValue & util::BoxedValue::operator =(const BoxedValue &)
```

Явное объявление · строки 429–429

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624940"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 431 · prototype

```
PROJ_INTERNAL util::BoxedValue::BoxedValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-624941"></a>

## util::ArrayOfBaseObject::~ArrayOfBaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 452 · prototype

```
PROJ_DLL util::ArrayOfBaseObject::~ArrayOfBaseObject()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624942"></a>

## util::ArrayOfBaseObject::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 455 · prototype

```
PROJ_DLL void util::ArrayOfBaseObject::add(const BaseObjectNNPtr & obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-624943"></a>

## util::ArrayOfBaseObject::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 457 · prototype

```
PROJ_DLL ArrayOfBaseObjectNNPtr util::ArrayOfBaseObject::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-624944"></a>

## util::ArrayOfBaseObject::end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 463 · prototype

```
std::vector<BaseObjectNNPtr>::const_iterator util::ArrayOfBaseObject::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624945"></a>

## util::ArrayOfBaseObject::empty

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 464 · prototype

```
bool util::ArrayOfBaseObject::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624946"></a>

## util::ArrayOfBaseObject::ArrayOfBaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 468 · prototype

```
util::ArrayOfBaseObject::ArrayOfBaseObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-624947"></a>

## util::ArrayOfBaseObject::ArrayOfBaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 472 · prototype

```
util::ArrayOfBaseObject::ArrayOfBaseObject(const ArrayOfBaseObject & other)
```

Явное объявление · строки 472–472

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-624948"></a>

## util::ArrayOfBaseObject::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 473 · prototype

```
ArrayOfBaseObject & util::ArrayOfBaseObject::operator =(const ArrayOfBaseObject & other)
```

Явное объявление · строки 473–473

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624949"></a>

## util::PropertyMap::PropertyMap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 482 · prototype

```
PROJ_DLL util::PropertyMap::PropertyMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-624950"></a>

## util::PropertyMap::PropertyMap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 484 · prototype

```
PROJ_DLL util::PropertyMap::PropertyMap(const PropertyMap & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624951"></a>

## util::PropertyMap::~PropertyMap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 485 · prototype

```
PROJ_DLL util::PropertyMap::~PropertyMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-624952"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 488 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,const BaseObjectNNPtr & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624953"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 493 · function

```
PropertyMap & util::PropertyMap::set(const std::string & key,const nn_shared_ptr<T> & val)
```

Границы Ctags · строки 493–498

```
495 Возвращает set( key, BaseObjectNNPtr(i_promise_i_checked_for_null, BaseObjectPtr(val.as_nullable(), val.get())))
```

<a id="sym-624954"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 502 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,const char * val)
```

Комментарий исходника

```
needed to avoid the bool constructor to be taken !
```

<a id="sym-624955"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 504 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,const std::string & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624956"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 506 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624957"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 508 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,bool val)
```

Реализация для этой записи пока не установлена.

<a id="sym-624958"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 510 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,const std::vector<std::string> & array)
```

Реализация для этой записи пока не установлена.

<a id="sym-624959"></a>

## util::PropertyMap::getStringValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 519 · prototype

```
bool util::PropertyMap::getStringValue(const std::string & key,std::string & outVal) const
```

Комментарий исходника

```
throw(InvalidValueTypeException)
```

<a id="sym-624960"></a>

## util::PropertyMap::getStringValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 520 · prototype

```
bool util::PropertyMap::getStringValue(const std::string & key,optional<std::string> & outVal) const
```

Реализация для этой записи пока не установлена.

<a id="sym-624961"></a>

## util::PropertyMap::unset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 522 · prototype

```
void util::PropertyMap::unset(const std::string & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-624962"></a>

## util::PropertyMap::createAndSetName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 524 · prototype

```
PropertyMap util::PropertyMap::createAndSetName(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-624963"></a>

## util::PropertyMap::createAndSetName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 525 · prototype

```
PropertyMap util::PropertyMap::createAndSetName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-624964"></a>

## util::PropertyMap::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 529 · prototype

```
PropertyMap & util::PropertyMap::operator =(const PropertyMap &)
```

Явное объявление · строки 529–529

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624965"></a>

## util::GenericName::~GenericName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 565 · prototype

```
PROJ_DLL util::GenericName::~GenericName()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624966"></a>

## util::GenericName::scope

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 569 · prototype

```
PROJ_DLL const NameSpacePtr util::GenericName::scope() const
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-624967"></a>

## util::GenericName::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 572 · prototype

```
PROJ_DLL std::string util::GenericName::toString() const
```

Явное объявление · строки 572–572

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-624968"></a>

## util::GenericName::toFullyQualifiedName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 578 · prototype

```
PROJ_DLL GenericNameNNPtr util::GenericName::toFullyQualifiedName() const
```

Явное объявление · строки 578–578

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-624969"></a>

## util::GenericName::GenericName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 581 · prototype

```
util::GenericName::GenericName()
```

Реализация для этой записи пока не установлена.

<a id="sym-624970"></a>

## util::GenericName::GenericName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 582 · prototype

```
util::GenericName::GenericName(const GenericName & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624971"></a>

## util::GenericName::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 586 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GenericName & util::GenericName::operator =(const GenericName & other)
```

Явное объявление · строки 586–586

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624972"></a>

## util::NameSpace::~NameSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 600 · prototype

```
PROJ_DLL util::NameSpace::~NameSpace()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624973"></a>

## util::NameSpace::isGlobal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 603 · prototype

```
PROJ_DLL bool util::NameSpace::isGlobal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624974"></a>

## util::NameSpace::name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 604 · prototype

```
PROJ_DLL const GenericNamePtr & util::NameSpace::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624975"></a>

## util::NameSpace::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 607 · prototype

```
util::NameSpace::PROJ_FRIEND(NameFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-624976"></a>

## util::NameSpace::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 608 · prototype

```
util::NameSpace::PROJ_FRIEND(LocalName)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-624977"></a>

## util::NameSpace::NameSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 609 · prototype

```
util::NameSpace::NameSpace(const GenericNamePtr & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-624978"></a>

## util::NameSpace::NameSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 610 · prototype

```
util::NameSpace::NameSpace(const NameSpace & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624979"></a>

## util::NameSpace::getGlobalFromThis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 611 · prototype

```
NameSpaceNNPtr util::NameSpace::getGlobalFromThis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624980"></a>

## util::NameSpace::separator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 612 · prototype

```
const std::string & util::NameSpace::separator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624981"></a>

## util::NameSpace::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 618 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA NameSpace & util::NameSpace::operator =(const NameSpace & other)
```

Явное объявление · строки 618–618

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624982"></a>

## util::NameSpace::createGLOBAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 620 · prototype

```
NameSpaceNNPtr util::NameSpace::createGLOBAL()
```

Реализация для этой записи пока не установлена.

<a id="sym-624983"></a>

## util::LocalName::~LocalName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 637 · prototype

```
PROJ_DLL util::LocalName::~LocalName()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624984"></a>

## util::LocalName::scope

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 640 · prototype

```
PROJ_DLL const NameSpacePtr util::LocalName::scope() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624985"></a>

## util::LocalName::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 641 · prototype

```
PROJ_DLL std::string util::LocalName::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624986"></a>

## util::LocalName::toFullyQualifiedName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 642 · prototype

```
PROJ_DLL GenericNameNNPtr util::LocalName::toFullyQualifiedName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-624987"></a>

## util::LocalName::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 645 · prototype

```
util::LocalName::PROJ_FRIEND(NameFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-624988"></a>

## util::LocalName::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 646 · prototype

```
util::LocalName::PROJ_FRIEND(NameSpace)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-624989"></a>

## util::LocalName::LocalName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 647 · prototype

```
util::LocalName::LocalName(const std::string & nameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-624990"></a>

## util::LocalName::LocalName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 648 · prototype

```
util::LocalName::LocalName(const LocalName & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-624991"></a>

## util::LocalName::LocalName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 649 · prototype

```
util::LocalName::LocalName(const NameSpacePtr & ns,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-624992"></a>

## util::LocalName::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 654 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA LocalName & util::LocalName::operator =(const LocalName & other)
```

Явное объявление · строки 654–654

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-624993"></a>

## util::NameFactory::createNameSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 668 · prototype

```
PROJ_DLL NameSpaceNNPtr util::NameFactory::createNameSpace(const GenericNameNNPtr & name,const PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-624994"></a>

## util::NameFactory::createLocalName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 670 · prototype

```
PROJ_DLL LocalNameNNPtr util::NameFactory::createLocalName(const NameSpacePtr & scope,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-624995"></a>

## util::NameFactory::createGenericName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 673 · prototype

```
PROJ_DLL GenericNameNNPtr util::NameFactory::createGenericName(const NameSpacePtr & scope,const std::vector<std::string> & parsedNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-624996"></a>

## util::CodeList::~CodeList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 684 · prototype

```
PROJ_DLL util::CodeList::~CodeList()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-624997"></a>

## util::CodeList::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 689 · function

```
const std::string & util::CodeList::toString()
```

Границы Ctags · строки 689–689

```
689 Возвращает name_
```

<a id="sym-624998"></a>

## util::CodeList::operator std::string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 692 · function

```
util::CodeList::operator std::string()
```

Возвращает результат toString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 692–692

```
692 Возвращает toString()
```

<a id="sym-624999"></a>

## util::CodeList::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 695 · function

```
bool util::CodeList::operator ==(const CodeList & other)
```

Результат определяет оператор == для левого операнда name_ и правого операнда other.name_.

AST · строки 695–697

```
696 Возвращает name_ == other.name_
```

<a id="sym-625000"></a>

## util::CodeList::operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/overlay-x64-linux/include/proj/util.hpp, строка 698 · function

```
bool util::CodeList::operator !=(const CodeList & other)
```

Результат определяет оператор != для левого операнда name_ и правого операнда other.name_.

AST · строки 698–700

```
699 Возвращает name_ != other.name_
```

