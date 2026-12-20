# Записи 633001–634000

[По модулям](README.md) · [Предыдущий том](symbols-0633.md) · [Следующий том](symbols-0635.md)

<a id="sym-633001"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 341 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::SphericalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633002"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 344 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633003"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 347 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const GeodeticCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633004"></a>

## crs::GeodeticCRS::createEPSG_4978

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 349 · prototype

```
PROJ_INTERNAL GeodeticCRSNNPtr crs::GeodeticCRS::createEPSG_4978()
```

Реализация для этой записи пока не установлена.

<a id="sym-633005"></a>

## crs::GeodeticCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 351 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::GeodeticCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633006"></a>

## crs::GeodeticCRS::_exportToJSONInternal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 353 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToJSONInternal(io::JSONFormatter * formatter,const char * objectName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633007"></a>

## crs::GeodeticCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 358 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::GeodeticCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633008"></a>

## crs::GeodeticCRS::_isEquivalentToNoTypeCheck

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 361 · prototype

```
PROJ_INTERNAL bool crs::GeodeticCRS::_isEquivalentToNoTypeCheck(const util::IComparable * other,util::IComparable::Criterion criterion,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633009"></a>

## crs::GeodeticCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 370 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GeodeticCRS & crs::GeodeticCRS::operator =(const GeodeticCRS & other)
```

Явное объявление · строки 370–370

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633010"></a>

## crs::GeographicCRS::~GeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 387 · prototype

```
PROJ_DLL crs::GeographicCRS::~GeographicCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633011"></a>

## crs::GeographicCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 390 · prototype

```
PROJ_DLL const cs::EllipsoidalCSNNPtr & crs::GeographicCRS::coordinateSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-633012"></a>

## crs::GeographicCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 394 · prototype

```
PROJ_DLL GeographicCRSNNPtr crs::GeographicCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFrameNNPtr & datum,const cs::EllipsoidalCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633013"></a>

## crs::GeographicCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 398 · prototype

```
PROJ_DLL GeographicCRSNNPtr crs::GeographicCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFramePtr & datum,const datum::DatumEnsemblePtr & datumEnsemble,const cs::EllipsoidalCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633014"></a>

## crs::GeographicCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 404 · prototype

```
PROJ_DLL GeographicCRSNNPtr crs::GeographicCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633015"></a>

## crs::GeographicCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 421 · prototype

```
PROJ_INTERNAL void crs::GeographicCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633016"></a>

## crs::GeographicCRS::is2DPartOf3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 424 · prototype

```
PROJ_DLL bool crs::GeographicCRS::is2DPartOf3D(util::nn<const GeographicCRS * > other,const io::DatabaseContextPtr & dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-633017"></a>

## crs::GeographicCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 428 · prototype

```
PROJ_INTERNAL bool crs::GeographicCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633018"></a>

## crs::GeographicCRS::GeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 437 · prototype

```
PROJ_INTERNAL crs::GeographicCRS::GeographicCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633019"></a>

## crs::GeographicCRS::GeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 440 · prototype

```
PROJ_INTERNAL crs::GeographicCRS::GeographicCRS(const GeographicCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633020"></a>

## crs::GeographicCRS::createEPSG_4267

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 442 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4267()
```

Реализация для этой записи пока не установлена.

<a id="sym-633021"></a>

## crs::GeographicCRS::createEPSG_4269

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 443 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4269()
```

Реализация для этой записи пока не установлена.

<a id="sym-633022"></a>

## crs::GeographicCRS::createEPSG_4326

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 444 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4326()
```

Реализация для этой записи пока не установлена.

<a id="sym-633023"></a>

## crs::GeographicCRS::createOGC_CRS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 445 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createOGC_CRS84()
```

Реализация для этой записи пока не установлена.

<a id="sym-633024"></a>

## crs::GeographicCRS::createEPSG_4807

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 446 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4807()
```

Реализация для этой записи пока не установлена.

<a id="sym-633025"></a>

## crs::GeographicCRS::createEPSG_4979

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 447 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4979()
```

Реализация для этой записи пока не установлена.

<a id="sym-633026"></a>

## crs::GeographicCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 449 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::GeographicCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633027"></a>

## crs::GeographicCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 456 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GeographicCRS & crs::GeographicCRS::operator =(const GeographicCRS & other)
```

Явное объявление · строки 456–456

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633028"></a>

## crs::VerticalCRS::~VerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 481 · prototype

```
PROJ_DLL crs::VerticalCRS::~VerticalCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633029"></a>

## crs::VerticalCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 484 · prototype

```
PROJ_DLL const datum::VerticalReferenceFramePtr crs::VerticalCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633030"></a>

## crs::VerticalCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 485 · prototype

```
PROJ_DLL const cs::VerticalCSNNPtr crs::VerticalCRS::coordinateSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633031"></a>

## crs::VerticalCRS::geoidModel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 487 · prototype

```
PROJ_DLL const std::vector<operation::TransformationNNPtr> & crs::VerticalCRS::geoidModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-633032"></a>

## crs::VerticalCRS::velocityModel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 489 · prototype

```
PROJ_DLL const std::vector<operation::PointMotionOperationNNPtr> & crs::VerticalCRS::velocityModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-633033"></a>

## crs::VerticalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 492 · prototype

```
PROJ_DLL VerticalCRSNNPtr crs::VerticalCRS::create(const util::PropertyMap & properties,const datum::VerticalReferenceFrameNNPtr & datumIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633034"></a>

## crs::VerticalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 497 · prototype

```
PROJ_DLL VerticalCRSNNPtr crs::VerticalCRS::create(const util::PropertyMap & properties,const datum::VerticalReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633035"></a>

## crs::VerticalCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 503 · prototype

```
PROJ_DLL std::list<std::pair<VerticalCRSNNPtr,int>> crs::VerticalCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633036"></a>

## crs::VerticalCRS::datumNonNull

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 511 · prototype

```
PROJ_INTERNAL const datum::VerticalReferenceFrameNNPtr crs::VerticalCRS::datumNonNull(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633037"></a>

## crs::VerticalCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 513 · prototype

```
PROJ_INTERNAL void crs::VerticalCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633038"></a>

## crs::VerticalCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 516 · prototype

```
PROJ_INTERNAL void crs::VerticalCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633039"></a>

## crs::VerticalCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 519 · prototype

```
PROJ_INTERNAL void crs::VerticalCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633040"></a>

## crs::VerticalCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 522 · prototype

```
PROJ_INTERNAL bool crs::VerticalCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633041"></a>

## crs::VerticalCRS::VerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 531 · prototype

```
PROJ_INTERNAL crs::VerticalCRS::VerticalCRS(const datum::VerticalReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633042"></a>

## crs::VerticalCRS::VerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 534 · prototype

```
PROJ_INTERNAL crs::VerticalCRS::VerticalCRS(const VerticalCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633043"></a>

## crs::VerticalCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 537 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::VerticalCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633044"></a>

## crs::VerticalCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 541 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL CRSNNPtr crs::VerticalCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633045"></a>

## crs::VerticalCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 545 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA VerticalCRS & crs::VerticalCRS::operator =(const VerticalCRS & other)
```

Явное объявление · строки 545–545

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633046"></a>

## crs::DerivedCRS::~DerivedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 565 · prototype

```
PROJ_DLL crs::DerivedCRS::~DerivedCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633047"></a>

## crs::DerivedCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 568 · prototype

```
PROJ_DLL const SingleCRSNNPtr & crs::DerivedCRS::baseCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-633048"></a>

## crs::DerivedCRS::derivingConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 569 · prototype

```
PROJ_DLL const operation::ConversionNNPtr crs::DerivedCRS::derivingConversion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633049"></a>

## crs::DerivedCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 579 · prototype

```
PROJ_INTERNAL void crs::DerivedCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633050"></a>

## crs::DerivedCRS::DerivedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 586 · prototype

```
PROJ_INTERNAL crs::DerivedCRS::DerivedCRS(const SingleCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CoordinateSystemNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633051"></a>

## crs::DerivedCRS::DerivedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 589 · prototype

```
PROJ_INTERNAL crs::DerivedCRS::DerivedCRS(const DerivedCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633052"></a>

## crs::DerivedCRS::setDerivingConversionCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 591 · prototype

```
PROJ_INTERNAL void crs::DerivedCRS::setDerivingConversionCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-633053"></a>

## crs::DerivedCRS::baseExportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 593 · prototype

```
PROJ_INTERNAL void crs::DerivedCRS::baseExportToWKT(io::WKTFormatter * formatter,const std::string & keyword,const std::string & baseKeyword) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633054"></a>

## crs::DerivedCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 597 · prototype

```
PROJ_INTERNAL bool crs::DerivedCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633055"></a>

## crs::DerivedCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 603 · prototype

```
PROJ_INTERNAL const char * crs::DerivedCRS::className() const
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-633056"></a>

## crs::DerivedCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 607 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedCRS & crs::DerivedCRS::operator =(const DerivedCRS & other)
```

Явное объявление · строки 607–607

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633057"></a>

## crs::ProjectedCRS::~ProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 639 · prototype

```
PROJ_DLL crs::ProjectedCRS::~ProjectedCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633058"></a>

## crs::ProjectedCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 642 · prototype

```
PROJ_DLL const GeodeticCRSNNPtr & crs::ProjectedCRS::baseCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-633059"></a>

## crs::ProjectedCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 643 · prototype

```
PROJ_DLL const cs::CartesianCSNNPtr & crs::ProjectedCRS::coordinateSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-633060"></a>

## crs::ProjectedCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 646 · prototype

```
PROJ_DLL ProjectedCRSNNPtr crs::ProjectedCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633061"></a>

## crs::ProjectedCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 652 · prototype

```
PROJ_DLL std::list<std::pair<ProjectedCRSNNPtr,int>> crs::ProjectedCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633062"></a>

## crs::ProjectedCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 655 · prototype

```
PROJ_DLL ProjectedCRSNNPtr crs::ProjectedCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633063"></a>

## crs::ProjectedCRS::addUnitConvertAndAxisSwap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 664 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::addUnitConvertAndAxisSwap(const std::vector<cs::CoordinateSystemAxisNNPtr> & axisListIn,io::PROJStringFormatter * formatter,bool axisSpecFound)
```

Реализация для этой записи пока не установлена.

<a id="sym-633064"></a>

## crs::ProjectedCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 668 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633065"></a>

## crs::ProjectedCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 671 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633066"></a>

## crs::ProjectedCRS::alterParametersLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 674 · prototype

```
PROJ_FOR_TEST ProjectedCRSNNPtr crs::ProjectedCRS::alterParametersLinearUnit(const common::UnitOfMeasure & unit,bool convertToNewUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633067"></a>

## crs::ProjectedCRS::ProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 681 · prototype

```
PROJ_INTERNAL crs::ProjectedCRS::ProjectedCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633068"></a>

## crs::ProjectedCRS::ProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 684 · prototype

```
PROJ_INTERNAL crs::ProjectedCRS::ProjectedCRS(const ProjectedCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633069"></a>

## crs::ProjectedCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 686 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633070"></a>

## crs::ProjectedCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 689 · prototype

```
PROJ_INTERNAL bool crs::ProjectedCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633071"></a>

## crs::ProjectedCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 696 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::ProjectedCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633072"></a>

## crs::ProjectedCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 698 · function

```
PROJ_INTERNAL const char * crs::ProjectedCRS::className() const
```

AST · строки 698–700

```
699 Возвращает "ProjectedCRS"
```

<a id="sym-633073"></a>

## crs::ProjectedCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 704 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL CRSNNPtr crs::ProjectedCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633074"></a>

## crs::ProjectedCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 708 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ProjectedCRS & crs::ProjectedCRS::operator =(const ProjectedCRS & other)
```

Явное объявление · строки 708–708

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633075"></a>

## crs::TemporalCRS::~TemporalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 727 · prototype

```
PROJ_DLL crs::TemporalCRS::~TemporalCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633076"></a>

## crs::TemporalCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 730 · prototype

```
PROJ_DLL const datum::TemporalDatumNNPtr crs::TemporalCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633077"></a>

## crs::TemporalCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 732 · prototype

```
PROJ_DLL const cs::TemporalCSNNPtr crs::TemporalCRS::coordinateSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633078"></a>

## crs::TemporalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 735 · prototype

```
PROJ_DLL TemporalCRSNNPtr crs::TemporalCRS::create(const util::PropertyMap & properties,const datum::TemporalDatumNNPtr & datumIn,const cs::TemporalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633079"></a>

## crs::TemporalCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 740 · prototype

```
PROJ_INTERNAL void crs::TemporalCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633080"></a>

## crs::TemporalCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 743 · prototype

```
PROJ_INTERNAL void crs::TemporalCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633081"></a>

## crs::TemporalCRS::TemporalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 749 · prototype

```
PROJ_INTERNAL crs::TemporalCRS::TemporalCRS(const datum::TemporalDatumNNPtr & datumIn,const cs::TemporalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633082"></a>

## crs::TemporalCRS::TemporalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 751 · prototype

```
PROJ_INTERNAL crs::TemporalCRS::TemporalCRS(const TemporalCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633083"></a>

## crs::TemporalCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 755 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL CRSNNPtr crs::TemporalCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633084"></a>

## crs::TemporalCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 757 · prototype

```
PROJ_INTERNAL bool crs::TemporalCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633085"></a>

## crs::TemporalCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 765 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA TemporalCRS & crs::TemporalCRS::operator =(const TemporalCRS & other)
```

Явное объявление · строки 765–765

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633086"></a>

## crs::EngineeringCRS::~EngineeringCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 791 · prototype

```
PROJ_DLL crs::EngineeringCRS::~EngineeringCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633087"></a>

## crs::EngineeringCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 794 · prototype

```
PROJ_DLL const datum::EngineeringDatumNNPtr crs::EngineeringCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633088"></a>

## crs::EngineeringCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 797 · prototype

```
PROJ_DLL EngineeringCRSNNPtr crs::EngineeringCRS::create(const util::PropertyMap & properties,const datum::EngineeringDatumNNPtr & datumIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633089"></a>

## crs::EngineeringCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 802 · prototype

```
PROJ_INTERNAL void crs::EngineeringCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633090"></a>

## crs::EngineeringCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 805 · prototype

```
PROJ_INTERNAL void crs::EngineeringCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633091"></a>

## crs::EngineeringCRS::EngineeringCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 811 · prototype

```
PROJ_INTERNAL crs::EngineeringCRS::EngineeringCRS(const datum::EngineeringDatumNNPtr & datumIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633092"></a>

## crs::EngineeringCRS::EngineeringCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 813 · prototype

```
PROJ_INTERNAL crs::EngineeringCRS::EngineeringCRS(const EngineeringCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633093"></a>

## crs::EngineeringCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 815 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::EngineeringCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633094"></a>

## crs::EngineeringCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 817 · prototype

```
PROJ_INTERNAL bool crs::EngineeringCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633095"></a>

## crs::EngineeringCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 827 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA EngineeringCRS & crs::EngineeringCRS::operator =(const EngineeringCRS & other)
```

Явное объявление · строки 827–827

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633096"></a>

## crs::ParametricCRS::~ParametricCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 850 · prototype

```
PROJ_DLL crs::ParametricCRS::~ParametricCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633097"></a>

## crs::ParametricCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 853 · prototype

```
PROJ_DLL const datum::ParametricDatumNNPtr crs::ParametricCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633098"></a>

## crs::ParametricCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 855 · prototype

```
PROJ_DLL const cs::ParametricCSNNPtr crs::ParametricCRS::coordinateSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633099"></a>

## crs::ParametricCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 858 · prototype

```
PROJ_DLL ParametricCRSNNPtr crs::ParametricCRS::create(const util::PropertyMap & properties,const datum::ParametricDatumNNPtr & datumIn,const cs::ParametricCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633100"></a>

## crs::ParametricCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 863 · prototype

```
PROJ_INTERNAL void crs::ParametricCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633101"></a>

## crs::ParametricCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 866 · prototype

```
PROJ_INTERNAL void crs::ParametricCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633102"></a>

## crs::ParametricCRS::ParametricCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 872 · prototype

```
PROJ_INTERNAL crs::ParametricCRS::ParametricCRS(const datum::ParametricDatumNNPtr & datumIn,const cs::ParametricCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633103"></a>

## crs::ParametricCRS::ParametricCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 874 · prototype

```
PROJ_INTERNAL crs::ParametricCRS::ParametricCRS(const ParametricCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633104"></a>

## crs::ParametricCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 876 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::ParametricCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633105"></a>

## crs::ParametricCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 878 · prototype

```
PROJ_INTERNAL bool crs::ParametricCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633106"></a>

## crs::ParametricCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 888 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ParametricCRS & crs::ParametricCRS::operator =(const ParametricCRS & other)
```

Явное объявление · строки 888–888

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633107"></a>

## crs::InvalidCompoundCRSException::InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 898 · prototype

```
PROJ_INTERNAL crs::InvalidCompoundCRSException::InvalidCompoundCRSException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633108"></a>

## crs::InvalidCompoundCRSException::InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 899 · prototype

```
PROJ_INTERNAL crs::InvalidCompoundCRSException::InvalidCompoundCRSException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-633109"></a>

## crs::InvalidCompoundCRSException::InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 902 · prototype

```
PROJ_DLL crs::InvalidCompoundCRSException::InvalidCompoundCRSException(const InvalidCompoundCRSException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633110"></a>

## crs::InvalidCompoundCRSException::~InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 903 · prototype

```
PROJ_DLL crs::InvalidCompoundCRSException::~InvalidCompoundCRSException()
```

Реализация для этой записи пока не установлена.

<a id="sym-633111"></a>

## crs::CompoundCRS::~CompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 926 · prototype

```
PROJ_DLL crs::CompoundCRS::~CompoundCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633112"></a>

## crs::CompoundCRS::componentReferenceSystems

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 930 · prototype

```
PROJ_DLL const std::vector<CRSNNPtr> & crs::CompoundCRS::componentReferenceSystems()
```

Реализация для этой записи пока не установлена.

<a id="sym-633113"></a>

## crs::CompoundCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 933 · prototype

```
PROJ_DLL std::list<std::pair<CompoundCRSNNPtr,int>> crs::CompoundCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633114"></a>

## crs::CompoundCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 936 · prototype

```
PROJ_INTERNAL void crs::CompoundCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633115"></a>

## crs::CompoundCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 941 · prototype

```
PROJ_DLL CompoundCRSNNPtr crs::CompoundCRS::create(const util::PropertyMap & properties,const std::vector<CRSNNPtr> & components)
```

Реализация для этой записи пока не установлена.

<a id="sym-633116"></a>

## crs::CompoundCRS::createLax

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 947 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CompoundCRS::createLax(const util::PropertyMap & properties,const std::vector<CRSNNPtr> & components,const io::DatabaseContextPtr & dbContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-633117"></a>

## crs::CompoundCRS::CompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 955 · prototype

```
PROJ_INTERNAL crs::CompoundCRS::CompoundCRS(const std::vector<CRSNNPtr> & components)
```

Комментарий исходника

```
relaxed: standard say SingleCRSNNPtr
```

<a id="sym-633118"></a>

## crs::CompoundCRS::CompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 956 · prototype

```
PROJ_INTERNAL crs::CompoundCRS::CompoundCRS(const CompoundCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633119"></a>

## crs::CompoundCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 958 · prototype

```
PROJ_INTERNAL void crs::CompoundCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633120"></a>

## crs::CompoundCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 961 · prototype

```
PROJ_INTERNAL void crs::CompoundCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633121"></a>

## crs::CompoundCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 964 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CompoundCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633122"></a>

## crs::CompoundCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 966 · prototype

```
PROJ_INTERNAL bool crs::CompoundCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633123"></a>

## crs::CompoundCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 973 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::CompoundCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633124"></a>

## crs::CompoundCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 979 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA CompoundCRS & crs::CompoundCRS::operator =(const CompoundCRS & other)
```

Явное объявление · строки 979–979

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633125"></a>

## crs::BoundCRS::~BoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1013 · prototype

```
PROJ_DLL crs::BoundCRS::~BoundCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633126"></a>

## crs::BoundCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1016 · prototype

```
PROJ_DLL const CRSNNPtr & crs::BoundCRS::baseCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-633127"></a>

## crs::BoundCRS::baseCRSWithCanonicalBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1017 · prototype

```
PROJ_DLL CRSNNPtr crs::BoundCRS::baseCRSWithCanonicalBoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633128"></a>

## crs::BoundCRS::hubCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1019 · prototype

```
PROJ_DLL const CRSNNPtr & crs::BoundCRS::hubCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-633129"></a>

## crs::BoundCRS::transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1021 · prototype

```
PROJ_DLL const operation::TransformationNNPtr & crs::BoundCRS::transformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-633130"></a>

## crs::BoundCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1024 · prototype

```
PROJ_INTERNAL void crs::BoundCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633131"></a>

## crs::BoundCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1029 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::create(const util::PropertyMap & properties,const CRSNNPtr & baseCRSIn,const CRSNNPtr & hubCRSIn,const operation::TransformationNNPtr & transformationIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633132"></a>

## crs::BoundCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1034 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::create(const CRSNNPtr & baseCRSIn,const CRSNNPtr & hubCRSIn,const operation::TransformationNNPtr & transformationIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633133"></a>

## crs::BoundCRS::createFromTOWGS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1038 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::createFromTOWGS84(const CRSNNPtr & baseCRSIn,const std::vector<double> & TOWGS84Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-633134"></a>

## crs::BoundCRS::createFromNadgrids

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1042 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::createFromNadgrids(const CRSNNPtr & baseCRSIn,const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-633135"></a>

## crs::BoundCRS::BoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1046 · prototype

```
PROJ_INTERNAL crs::BoundCRS::BoundCRS(const CRSNNPtr & baseCRSIn,const CRSNNPtr & hubCRSIn,const operation::TransformationNNPtr & transformationIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633136"></a>

## crs::BoundCRS::BoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1048 · prototype

```
PROJ_INTERNAL crs::BoundCRS::BoundCRS(const BoundCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633137"></a>

## crs::BoundCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1050 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::BoundCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633138"></a>

## crs::BoundCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1052 · prototype

```
PROJ_INTERNAL void crs::BoundCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633139"></a>

## crs::BoundCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1055 · prototype

```
PROJ_INTERNAL void crs::BoundCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633140"></a>

## crs::BoundCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1058 · prototype

```
PROJ_INTERNAL bool crs::BoundCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633141"></a>

## crs::BoundCRS::shallowCloneAsBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1064 · prototype

```
PROJ_INTERNAL BoundCRSNNPtr crs::BoundCRS::shallowCloneAsBoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633142"></a>

## crs::BoundCRS::isTOWGS84Compatible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1065 · prototype

```
PROJ_INTERNAL bool crs::BoundCRS::isTOWGS84Compatible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633143"></a>

## crs::BoundCRS::getHDatumPROJ4GRIDS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1066 · prototype

```
PROJ_INTERNAL std::string crs::BoundCRS::getHDatumPROJ4GRIDS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633144"></a>

## crs::BoundCRS::getVDatumPROJ4GRIDS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1068 · prototype

```
PROJ_INTERNAL std::string crs::BoundCRS::getVDatumPROJ4GRIDS(const crs::GeographicCRS * geogCRSOfCompoundCRS,const char ** outGeoidCRSValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633145"></a>

## crs::BoundCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1072 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::BoundCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633146"></a>

## crs::BoundCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1078 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA BoundCRS & crs::BoundCRS::operator =(const BoundCRS & other)
```

Явное объявление · строки 1078–1078

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633147"></a>

## crs::DerivedGeodeticCRS::~DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1100 · prototype

```
PROJ_DLL crs::DerivedGeodeticCRS::~DerivedGeodeticCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633148"></a>

## crs::DerivedGeodeticCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1103 · prototype

```
PROJ_DLL const GeodeticCRSNNPtr crs::DerivedGeodeticCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633149"></a>

## crs::DerivedGeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1106 · prototype

```
PROJ_DLL DerivedGeodeticCRSNNPtr crs::DerivedGeodeticCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633150"></a>

## crs::DerivedGeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1112 · prototype

```
PROJ_DLL DerivedGeodeticCRSNNPtr crs::DerivedGeodeticCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::SphericalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633151"></a>

## crs::DerivedGeodeticCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1118 · prototype

```
void crs::DerivedGeodeticCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633152"></a>

## crs::DerivedGeodeticCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1122 · function

```
PROJ_INTERNAL void crs::DerivedGeodeticCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1122–1124

```
1123 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-633153"></a>

## crs::DerivedGeodeticCRS::DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1130 · prototype

```
PROJ_INTERNAL crs::DerivedGeodeticCRS::DerivedGeodeticCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633154"></a>

## crs::DerivedGeodeticCRS::DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1134 · prototype

```
PROJ_INTERNAL crs::DerivedGeodeticCRS::DerivedGeodeticCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::SphericalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633155"></a>

## crs::DerivedGeodeticCRS::DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1137 · prototype

```
PROJ_INTERNAL crs::DerivedGeodeticCRS::DerivedGeodeticCRS(const DerivedGeodeticCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633156"></a>

## crs::DerivedGeodeticCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1139 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedGeodeticCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633157"></a>

## crs::DerivedGeodeticCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1141 · prototype

```
PROJ_INTERNAL bool crs::DerivedGeodeticCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633158"></a>

## crs::DerivedGeodeticCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1148 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::DerivedGeodeticCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633159"></a>

## crs::DerivedGeodeticCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1151 · prototype

```
PROJ_INTERNAL void crs::DerivedGeodeticCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-633160"></a>

## crs::DerivedGeodeticCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1154 · function

```
PROJ_INTERNAL const char * crs::DerivedGeodeticCRS::className() const
```

AST · строки 1154–1156

```
1155 Возвращает "DerivedGeodeticCRS"
```

<a id="sym-633161"></a>

## crs::DerivedGeodeticCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1162 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedGeodeticCRS & crs::DerivedGeodeticCRS::operator =(const DerivedGeodeticCRS & other)
```

Явное объявление · строки 1162–1162

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633162"></a>

## crs::DerivedGeographicCRS::~DerivedGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1186 · prototype

```
PROJ_DLL crs::DerivedGeographicCRS::~DerivedGeographicCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633163"></a>

## crs::DerivedGeographicCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1189 · prototype

```
PROJ_DLL const GeodeticCRSNNPtr crs::DerivedGeographicCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633164"></a>

## crs::DerivedGeographicCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1192 · prototype

```
PROJ_DLL DerivedGeographicCRSNNPtr crs::DerivedGeographicCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633165"></a>

## crs::DerivedGeographicCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1198 · prototype

```
PROJ_DLL DerivedGeographicCRSNNPtr crs::DerivedGeographicCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633166"></a>

## crs::DerivedGeographicCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1202 · prototype

```
PROJ_INTERNAL void crs::DerivedGeographicCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633167"></a>

## crs::DerivedGeographicCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1206 · function

```
PROJ_INTERNAL void crs::DerivedGeographicCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1206–1208

```
1207 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-633168"></a>

## crs::DerivedGeographicCRS::DerivedGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1214 · prototype

```
PROJ_INTERNAL crs::DerivedGeographicCRS::DerivedGeographicCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633169"></a>

## crs::DerivedGeographicCRS::DerivedGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1217 · prototype

```
PROJ_INTERNAL crs::DerivedGeographicCRS::DerivedGeographicCRS(const DerivedGeographicCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633170"></a>

## crs::DerivedGeographicCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1219 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedGeographicCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633171"></a>

## crs::DerivedGeographicCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1221 · prototype

```
PROJ_INTERNAL bool crs::DerivedGeographicCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633172"></a>

## crs::DerivedGeographicCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1228 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::DerivedGeographicCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633173"></a>

## crs::DerivedGeographicCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1230 · function

```
PROJ_INTERNAL const char * crs::DerivedGeographicCRS::className() const
```

AST · строки 1230–1232

```
1231 Возвращает "DerivedGeographicCRS"
```

<a id="sym-633174"></a>

## crs::DerivedGeographicCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1235 · prototype

```
PROJ_INTERNAL void crs::DerivedGeographicCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-633175"></a>

## crs::DerivedGeographicCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1242 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedGeographicCRS & crs::DerivedGeographicCRS::operator =(const DerivedGeographicCRS & other)
```

Явное объявление · строки 1242–1242

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633176"></a>

## crs::DerivedProjectedCRS::~DerivedProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1265 · prototype

```
PROJ_DLL crs::DerivedProjectedCRS::~DerivedProjectedCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633177"></a>

## crs::DerivedProjectedCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1268 · prototype

```
PROJ_DLL const ProjectedCRSNNPtr crs::DerivedProjectedCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633178"></a>

## crs::DerivedProjectedCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1271 · prototype

```
PROJ_DLL DerivedProjectedCRSNNPtr crs::DerivedProjectedCRS::create(const util::PropertyMap & properties,const ProjectedCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633179"></a>

## crs::DerivedProjectedCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1277 · prototype

```
PROJ_DLL DerivedProjectedCRSNNPtr crs::DerivedProjectedCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633180"></a>

## crs::DerivedProjectedCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1281 · prototype

```
PROJ_INTERNAL void crs::DerivedProjectedCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633181"></a>

## crs::DerivedProjectedCRS::addUnitConvertAndAxisSwap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1285 · prototype

```
PROJ_INTERNAL void crs::DerivedProjectedCRS::addUnitConvertAndAxisSwap(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633182"></a>

## crs::DerivedProjectedCRS::DerivedProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1290 · prototype

```
PROJ_INTERNAL crs::DerivedProjectedCRS::DerivedProjectedCRS(const ProjectedCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633183"></a>

## crs::DerivedProjectedCRS::DerivedProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1293 · prototype

```
PROJ_INTERNAL crs::DerivedProjectedCRS::DerivedProjectedCRS(const DerivedProjectedCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633184"></a>

## crs::DerivedProjectedCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1295 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedProjectedCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633185"></a>

## crs::DerivedProjectedCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1297 · prototype

```
PROJ_INTERNAL bool crs::DerivedProjectedCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633186"></a>

## crs::DerivedProjectedCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1303 · function

```
PROJ_INTERNAL const char * crs::DerivedProjectedCRS::className() const
```

AST · строки 1303–1305

```
1304 Возвращает "DerivedProjectedCRS"
```

<a id="sym-633187"></a>

## crs::DerivedProjectedCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1311 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedProjectedCRS & crs::DerivedProjectedCRS::operator =(const DerivedProjectedCRS & other)
```

Явное объявление · строки 1311–1311

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633188"></a>

## crs::DerivedVerticalCRS::~DerivedVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1332 · prototype

```
PROJ_DLL crs::DerivedVerticalCRS::~DerivedVerticalCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633189"></a>

## crs::DerivedVerticalCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1335 · prototype

```
PROJ_DLL const VerticalCRSNNPtr crs::DerivedVerticalCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633190"></a>

## crs::DerivedVerticalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1338 · prototype

```
PROJ_DLL DerivedVerticalCRSNNPtr crs::DerivedVerticalCRS::create(const util::PropertyMap & properties,const VerticalCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633191"></a>

## crs::DerivedVerticalCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1344 · prototype

```
PROJ_INTERNAL void crs::DerivedVerticalCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633192"></a>

## crs::DerivedVerticalCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1348 · function

```
PROJ_INTERNAL void crs::DerivedVerticalCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1348–1350

```
1349 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-633193"></a>

## crs::DerivedVerticalCRS::DerivedVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1356 · prototype

```
PROJ_INTERNAL crs::DerivedVerticalCRS::DerivedVerticalCRS(const VerticalCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633194"></a>

## crs::DerivedVerticalCRS::DerivedVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1359 · prototype

```
PROJ_INTERNAL crs::DerivedVerticalCRS::DerivedVerticalCRS(const DerivedVerticalCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633195"></a>

## crs::DerivedVerticalCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1361 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedVerticalCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633196"></a>

## crs::DerivedVerticalCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1363 · prototype

```
PROJ_INTERNAL bool crs::DerivedVerticalCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633197"></a>

## crs::DerivedVerticalCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1370 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::DerivedVerticalCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633198"></a>

## crs::DerivedVerticalCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1372 · function

```
PROJ_INTERNAL const char * crs::DerivedVerticalCRS::className() const
```

AST · строки 1372–1374

```
1373 Возвращает "DerivedVerticalCRS"
```

<a id="sym-633199"></a>

## crs::DerivedVerticalCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1377 · prototype

```
PROJ_INTERNAL void crs::DerivedVerticalCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-633200"></a>

## crs::DerivedVerticalCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1384 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedVerticalCRS & crs::DerivedVerticalCRS::operator =(const DerivedVerticalCRS & other)
```

Явное объявление · строки 1384–1384

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633201"></a>

## crs::DerivedCRSTemplate::~DerivedCRSTemplate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1402 · prototype

```
PROJ_DLL crs::DerivedCRSTemplate::~DerivedCRSTemplate()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633202"></a>

## crs::DerivedCRSTemplate::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1416 · prototype

```
PROJ_DLL const BaseNNPtr crs::DerivedCRSTemplate::baseCRS() const
```

Комментарий исходника

```
\brief Return the base CRS of a DerivedCRSTemplate.

@return the base CRS.
```

<a id="sym-633203"></a>

## crs::DerivedCRSTemplate::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1431 · prototype

```
PROJ_DLL NNPtr crs::DerivedCRSTemplate::create(const util::PropertyMap & properties,const BaseNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const CSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633204"></a>

## crs::DerivedCRSTemplate::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1436 · prototype

```
PROJ_INTERNAL void crs::DerivedCRSTemplate::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633205"></a>

## crs::DerivedCRSTemplate::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1440 · function

```
PROJ_INTERNAL void crs::DerivedCRSTemplate::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1440–1442

```
1441 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-633206"></a>

## crs::DerivedCRSTemplate::DerivedCRSTemplate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1447 · prototype

```
PROJ_INTERNAL crs::DerivedCRSTemplate::DerivedCRSTemplate(const BaseNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const CSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633207"></a>

## crs::DerivedCRSTemplate::DerivedCRSTemplate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1451 · prototype

```
PROJ_INTERNAL crs::DerivedCRSTemplate::DerivedCRSTemplate(const DerivedCRSTemplate & other)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-633208"></a>

## crs::DerivedCRSTemplate::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1453 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedCRSTemplate::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633209"></a>

## crs::DerivedCRSTemplate::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1455 · prototype

```
PROJ_INTERNAL bool crs::DerivedCRSTemplate::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633210"></a>

## crs::DerivedCRSTemplate::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1461 · prototype

```
PROJ_INTERNAL const char * crs::DerivedCRSTemplate::className() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633211"></a>

## crs::DerivedCRSTemplate::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1469 · prototype

```
DerivedCRSTemplate & crs::DerivedCRSTemplate::operator =(const DerivedCRSTemplate & other)
```

Явное объявление · строки 1469–1469

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633212"></a>

## crs::DerivedEngineeringCRSTraits::CRSName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1480 · prototype

```
const std::string & crs::DerivedEngineeringCRSTraits::CRSName()
```

Комментарий исходника

```
old x86_64-w64-mingw32-g++ has issues with static variables. use method
instead
```

<a id="sym-633213"></a>

## crs::DerivedEngineeringCRSTraits::WKTKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1481 · prototype

```
const std::string & crs::DerivedEngineeringCRSTraits::WKTKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-633214"></a>

## crs::DerivedEngineeringCRSTraits::WKTBaseKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1482 · prototype

```
const std::string & crs::DerivedEngineeringCRSTraits::WKTBaseKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-633215"></a>

## crs::DerivedParametricCRSTraits::CRSName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1518 · prototype

```
const std::string & crs::DerivedParametricCRSTraits::CRSName()
```

Комментарий исходника

```
old x86_64-w64-mingw32-g++ has issues with static variables. use method
instead
```

<a id="sym-633216"></a>

## crs::DerivedParametricCRSTraits::WKTKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1519 · prototype

```
const std::string & crs::DerivedParametricCRSTraits::WKTKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-633217"></a>

## crs::DerivedParametricCRSTraits::WKTBaseKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1520 · prototype

```
const std::string & crs::DerivedParametricCRSTraits::WKTBaseKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-633218"></a>

## crs::DerivedTemporalCRSTraits::CRSName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1555 · prototype

```
const std::string & crs::DerivedTemporalCRSTraits::CRSName()
```

Комментарий исходника

```
old x86_64-w64-mingw32-g++ has issues with static variables. use method
instead
```

<a id="sym-633219"></a>

## crs::DerivedTemporalCRSTraits::WKTKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1556 · prototype

```
const std::string & crs::DerivedTemporalCRSTraits::WKTKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-633220"></a>

## crs::DerivedTemporalCRSTraits::WKTBaseKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 1557 · prototype

```
const std::string & crs::DerivedTemporalCRSTraits::WKTBaseKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-633221"></a>

## datum::Datum::~Datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 68 · prototype

```
PROJ_DLL datum::Datum::~Datum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633222"></a>

## datum::Datum::anchorDefinition

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 71 · prototype

```
PROJ_DLL const util::optional<std::string> & datum::Datum::anchorDefinition() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633223"></a>

## datum::Datum::publicationDate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 72 · prototype

```
PROJ_DLL const util::optional<common::DateTime> & datum::Datum::publicationDate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633224"></a>

## datum::Datum::conventionalRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 73 · prototype

```
PROJ_DLL const common::IdentifiedObjectPtr & datum::Datum::conventionalRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633225"></a>

## datum::Datum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 76 · prototype

```
PROJ_INTERNAL bool datum::Datum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633226"></a>

## datum::Datum::Datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 84 · prototype

```
PROJ_INTERNAL datum::Datum::Datum()
```

Реализация для этой записи пока не установлена.

<a id="sym-633227"></a>

## datum::Datum::setAnchor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 93 · prototype

```
PROJ_INTERNAL void datum::Datum::setAnchor(const util::optional<std::string> & anchor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633228"></a>

## datum::Datum::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 96 · prototype

```
PROJ_INTERNAL void datum::Datum::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-633229"></a>

## datum::Datum::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 101 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Datum & datum::Datum::operator =(const Datum & other)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633230"></a>

## datum::Datum::Datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 102 · prototype

```
datum::Datum::Datum(const Datum & other)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633231"></a>

## datum::DatumEnsemble::~DatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 132 · prototype

```
PROJ_DLL datum::DatumEnsemble::~DatumEnsemble()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633232"></a>

## datum::DatumEnsemble::datums

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 135 · prototype

```
PROJ_DLL const std::vector<DatumNNPtr> & datum::DatumEnsemble::datums() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633233"></a>

## datum::DatumEnsemble::positionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 137 · prototype

```
PROJ_DLL const metadata::PositionalAccuracyNNPtr & datum::DatumEnsemble::positionalAccuracy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633234"></a>

## datum::DatumEnsemble::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 139 · prototype

```
PROJ_DLL DatumEnsembleNNPtr datum::DatumEnsemble::create(const util::PropertyMap & properties,const std::vector<DatumNNPtr> & datumsIn,const metadata::PositionalAccuracyNNPtr & accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-633235"></a>

## datum::DatumEnsemble::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 145 · prototype

```
PROJ_INTERNAL void datum::DatumEnsemble::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633236"></a>

## datum::DatumEnsemble::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 148 · prototype

```
PROJ_INTERNAL void datum::DatumEnsemble::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633237"></a>

## datum::DatumEnsemble::asDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 152 · prototype

```
PROJ_FOR_TEST DatumNNPtr datum::DatumEnsemble::asDatum(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633238"></a>

## datum::DatumEnsemble::DatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 162 · prototype

```
PROJ_INTERNAL datum::DatumEnsemble::DatumEnsemble(const std::vector<DatumNNPtr> & datumsIn,const metadata::PositionalAccuracyNNPtr & accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-633239"></a>

## datum::DatumEnsemble::DatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 169 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::DatumEnsemble::DatumEnsemble(const DatumEnsemble & other)
```

Явное объявление · строки 169–169

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633240"></a>

## datum::DatumEnsemble::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 170 · prototype

```
DatumEnsemble & datum::DatumEnsemble::operator =(const DatumEnsemble & other)
```

Явное объявление · строки 170–170

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633241"></a>

## datum::PrimeMeridian::~PrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 193 · prototype

```
PROJ_DLL datum::PrimeMeridian::~PrimeMeridian()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633242"></a>

## datum::PrimeMeridian::longitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 196 · prototype

```
PROJ_DLL const common::Angle & datum::PrimeMeridian::longitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-633243"></a>

## datum::PrimeMeridian::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 200 · prototype

```
PROJ_DLL PrimeMeridianNNPtr datum::PrimeMeridian::create(const util::PropertyMap & properties,const common::Angle & longitudeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633244"></a>

## datum::PrimeMeridian::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 214 · prototype

```
PROJ_INTERNAL void datum::PrimeMeridian::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633245"></a>

## datum::PrimeMeridian::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 217 · prototype

```
PROJ_INTERNAL void datum::PrimeMeridian::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633246"></a>

## datum::PrimeMeridian::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 220 · prototype

```
PROJ_INTERNAL bool datum::PrimeMeridian::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633247"></a>

## datum::PrimeMeridian::getPROJStringWellKnownName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 227 · prototype

```
PROJ_INTERNAL std::string datum::PrimeMeridian::getPROJStringWellKnownName(const common::Angle & angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-633248"></a>

## datum::PrimeMeridian::PrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 235 · prototype

```
PROJ_INTERNAL datum::PrimeMeridian::PrimeMeridian(const common::Angle & angle=common::Angle ())
```

Реализация для этой записи пока не установлена.

<a id="sym-633249"></a>

## datum::PrimeMeridian::PrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 241 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::PrimeMeridian::PrimeMeridian(const PrimeMeridian & other)
```

Явное объявление · строки 241–241

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633250"></a>

## datum::PrimeMeridian::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 242 · prototype

```
PrimeMeridian & datum::PrimeMeridian::operator =(const PrimeMeridian & other)
```

Явное объявление · строки 242–242

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633251"></a>

## datum::PrimeMeridian::createGREENWICH

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 244 · prototype

```
PROJ_INTERNAL const PrimeMeridianNNPtr datum::PrimeMeridian::createGREENWICH()
```

Реализация для этой записи пока не установлена.

<a id="sym-633252"></a>

## datum::PrimeMeridian::createREFERENCE_MERIDIAN

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 245 · prototype

```
PROJ_INTERNAL const PrimeMeridianNNPtr datum::PrimeMeridian::createREFERENCE_MERIDIAN()
```

Реализация для этой записи пока не установлена.

<a id="sym-633253"></a>

## datum::PrimeMeridian::createPARIS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 246 · prototype

```
PROJ_INTERNAL const PrimeMeridianNNPtr datum::PrimeMeridian::createPARIS()
```

Реализация для этой записи пока не установлена.

<a id="sym-633254"></a>

## datum::Ellipsoid::~Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 270 · prototype

```
PROJ_DLL datum::Ellipsoid::~Ellipsoid()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633255"></a>

## datum::Ellipsoid::semiMajorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 273 · prototype

```
PROJ_DLL const common::Length & datum::Ellipsoid::semiMajorAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-633256"></a>

## datum::Ellipsoid::inverseFlattening

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 277 · prototype

```
PROJ_DLL const util::optional<common::Scale> & datum::Ellipsoid::inverseFlattening()
```

Реализация для этой записи пока не установлена.

<a id="sym-633257"></a>

## datum::Ellipsoid::semiMinorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 279 · prototype

```
PROJ_DLL const util::optional<common::Length> & datum::Ellipsoid::semiMinorAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-633258"></a>

## datum::Ellipsoid::isSphere

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 280 · prototype

```
PROJ_DLL bool datum::Ellipsoid::isSphere()
```

Реализация для этой записи пока не установлена.

<a id="sym-633259"></a>

## datum::Ellipsoid::semiMedianAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 283 · prototype

```
PROJ_DLL const util::optional<common::Length> & datum::Ellipsoid::semiMedianAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-633260"></a>

## datum::Ellipsoid::computedInverseFlattening

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 287 · prototype

```
PROJ_DLL double datum::Ellipsoid::computedInverseFlattening()
```

Реализация для этой записи пока не установлена.

<a id="sym-633261"></a>

## datum::Ellipsoid::squaredEccentricity

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 288 · prototype

```
PROJ_DLL double datum::Ellipsoid::squaredEccentricity()
```

Реализация для этой записи пока не установлена.

<a id="sym-633262"></a>

## datum::Ellipsoid::computeSemiMinorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 289 · prototype

```
PROJ_DLL common::Length datum::Ellipsoid::computeSemiMinorAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633263"></a>

## datum::Ellipsoid::celestialBody

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 291 · prototype

```
PROJ_DLL const std::string & datum::Ellipsoid::celestialBody()
```

Реализация для этой записи пока не установлена.

<a id="sym-633264"></a>

## datum::Ellipsoid::createSphere

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 296 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::createSphere(const util::PropertyMap & properties,const common::Length & radius,const std::string & celestialBody=EARTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-633265"></a>

## datum::Ellipsoid::createFlattenedSphere

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 301 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::createFlattenedSphere(const util::PropertyMap & properties,const common::Length & semiMajorAxisIn,const common::Scale & invFlattening,const std::string & celestialBody=EARTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-633266"></a>

## datum::Ellipsoid::createTwoAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 307 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::createTwoAxis(const util::PropertyMap & properties,const common::Length & semiMajorAxisIn,const common::Length & semiMinorAxisIn,const std::string & celestialBody=EARTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-633267"></a>

## datum::Ellipsoid::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 312 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::identify() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633268"></a>

## datum::Ellipsoid::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 324 · prototype

```
PROJ_INTERNAL void datum::Ellipsoid::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633269"></a>

## datum::Ellipsoid::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 327 · prototype

```
PROJ_INTERNAL bool datum::Ellipsoid::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633270"></a>

## datum::Ellipsoid::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 333 · prototype

```
PROJ_INTERNAL void datum::Ellipsoid::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633271"></a>

## datum::Ellipsoid::guessBodyName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 338 · prototype

```
PROJ_INTERNAL std::string datum::Ellipsoid::guessBodyName(const io::DatabaseContextPtr & dbContext,double a)
```

Реализация для этой записи пока не установлена.

<a id="sym-633272"></a>

## datum::Ellipsoid::lookForProjWellKnownEllps

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 340 · prototype

```
PROJ_INTERNAL bool datum::Ellipsoid::lookForProjWellKnownEllps(std::string & projEllpsName,std::string & ellpsName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633273"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 352 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const common::Length & radius,const std::string & celestialBody)
```

Реализация для этой записи пока не установлена.

<a id="sym-633274"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 355 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const common::Length & semiMajorAxisIn,const common::Scale & invFlattening,const std::string & celestialBody)
```

Реализация для этой записи пока не установлена.

<a id="sym-633275"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 359 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const common::Length & semiMajorAxisIn,const common::Length & semiMinorAxisIn,const std::string & celestialBody)
```

Реализация для этой записи пока не установлена.

<a id="sym-633276"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 363 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const Ellipsoid & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633277"></a>

## datum::Ellipsoid::createCLARKE_1866

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 367 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL const EllipsoidNNPtr datum::Ellipsoid::createCLARKE_1866()
```

Реализация для этой записи пока не установлена.

<a id="sym-633278"></a>

## datum::Ellipsoid::createWGS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 368 · prototype

```
PROJ_INTERNAL const EllipsoidNNPtr datum::Ellipsoid::createWGS84()
```

Реализация для этой записи пока не установлена.

<a id="sym-633279"></a>

## datum::Ellipsoid::createGRS1980

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 369 · prototype

```
PROJ_INTERNAL const EllipsoidNNPtr datum::Ellipsoid::createGRS1980()
```

Реализация для этой записи пока не установлена.

<a id="sym-633280"></a>

## datum::Ellipsoid::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 373 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Ellipsoid & datum::Ellipsoid::operator =(const Ellipsoid & other)
```

Явное объявление · строки 373–373

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633281"></a>

## datum::GeodeticReferenceFrame::~GeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 402 · prototype

```
PROJ_DLL datum::GeodeticReferenceFrame::~GeodeticReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633282"></a>

## datum::GeodeticReferenceFrame::primeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 405 · prototype

```
PROJ_DLL const PrimeMeridianNNPtr & datum::GeodeticReferenceFrame::primeMeridian()
```

Реализация для этой записи пока не установлена.

<a id="sym-633283"></a>

## datum::GeodeticReferenceFrame::ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 409 · prototype

```
PROJ_DLL const EllipsoidNNPtr & datum::GeodeticReferenceFrame::ellipsoid()
```

Комментарий исходника

```
We constraint more than the standard into which the ellipsoid might
be omitted for a CRS with a non-ellipsoidal CS
```

<a id="sym-633284"></a>

## datum::GeodeticReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 413 · prototype

```
PROJ_DLL GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::create(const util::PropertyMap & properties,const EllipsoidNNPtr & ellipsoid,const util::optional<std::string> & anchor,const PrimeMeridianNNPtr & primeMeridian)
```

Реализация для этой записи пока не установлена.

<a id="sym-633285"></a>

## datum::GeodeticReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 424 · prototype

```
PROJ_INTERNAL void datum::GeodeticReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633286"></a>

## datum::GeodeticReferenceFrame::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 427 · prototype

```
PROJ_INTERNAL void datum::GeodeticReferenceFrame::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633287"></a>

## datum::GeodeticReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 430 · prototype

```
PROJ_INTERNAL bool datum::GeodeticReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633288"></a>

## datum::GeodeticReferenceFrame::isEquivalentToNoExactTypeCheck

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 436 · prototype

```
PROJ_INTERNAL bool datum::GeodeticReferenceFrame::isEquivalentToNoExactTypeCheck(const util::IComparable * other,util::IComparable::Criterion criterion,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633289"></a>

## datum::GeodeticReferenceFrame::GeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 448 · prototype

```
PROJ_INTERNAL datum::GeodeticReferenceFrame::GeodeticReferenceFrame(const EllipsoidNNPtr & ellipsoidIn,const PrimeMeridianNNPtr & primeMeridianIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633290"></a>

## datum::GeodeticReferenceFrame::createEPSG_6267

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 452 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL const GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::createEPSG_6267()
```

Реализация для этой записи пока не установлена.

<a id="sym-633291"></a>

## datum::GeodeticReferenceFrame::createEPSG_6269

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 453 · prototype

```
PROJ_INTERNAL const GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::createEPSG_6269()
```

Реализация для этой записи пока не установлена.

<a id="sym-633292"></a>

## datum::GeodeticReferenceFrame::createEPSG_6326

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 454 · prototype

```
PROJ_INTERNAL const GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::createEPSG_6326()
```

Реализация для этой записи пока не установлена.

<a id="sym-633293"></a>

## datum::GeodeticReferenceFrame::hasEquivalentNameToUsingAlias

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 456 · prototype

```
bool datum::GeodeticReferenceFrame::hasEquivalentNameToUsingAlias(const IdentifiedObject * other,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633294"></a>

## datum::GeodeticReferenceFrame::GeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 462 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::GeodeticReferenceFrame::GeodeticReferenceFrame(const GeodeticReferenceFrame & other)
```

Явное объявление · строки 462–462

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633295"></a>

## datum::GeodeticReferenceFrame::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 464 · prototype

```
GeodeticReferenceFrame & datum::GeodeticReferenceFrame::operator =(const GeodeticReferenceFrame & other)
```

Явное объявление · строки 464–464

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633296"></a>

## datum::DynamicGeodeticReferenceFrame::~DynamicGeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 489 · prototype

```
PROJ_DLL datum::DynamicGeodeticReferenceFrame::~DynamicGeodeticReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633297"></a>

## datum::DynamicGeodeticReferenceFrame::frameReferenceEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 492 · prototype

```
PROJ_DLL const common::Measure & datum::DynamicGeodeticReferenceFrame::frameReferenceEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633298"></a>

## datum::DynamicGeodeticReferenceFrame::deformationModelName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 493 · prototype

```
PROJ_DLL const util::optional<std::string> & datum::DynamicGeodeticReferenceFrame::deformationModelName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633299"></a>

## datum::DynamicGeodeticReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 497 · prototype

```
PROJ_DLL DynamicGeodeticReferenceFrameNNPtr datum::DynamicGeodeticReferenceFrame::create(const util::PropertyMap & properties,const EllipsoidNNPtr & ellipsoid,const util::optional<std::string> & anchor,const PrimeMeridianNNPtr & primeMeridian,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633300"></a>

## datum::DynamicGeodeticReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 504 · prototype

```
PROJ_INTERNAL bool datum::DynamicGeodeticReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633301"></a>

## datum::DynamicGeodeticReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 510 · prototype

```
PROJ_INTERNAL void datum::DynamicGeodeticReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633302"></a>

## datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 519 · prototype

```
PROJ_INTERNAL datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame(const EllipsoidNNPtr & ellipsoidIn,const PrimeMeridianNNPtr & primeMeridianIn,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633303"></a>

## datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 528 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame(const DynamicGeodeticReferenceFrame & other)
```

Явное объявление · строки 528–528

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633304"></a>

## datum::DynamicGeodeticReferenceFrame::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 531 · prototype

```
DynamicGeodeticReferenceFrame & datum::DynamicGeodeticReferenceFrame::operator =(const DynamicGeodeticReferenceFrame & other)
```

Явное объявление · строки 531–531

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633305"></a>

## datum::RealizationMethod::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 548 · prototype

```
datum::RealizationMethod::PROJ_FRIEND_OPTIONAL(RealizationMethod)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-633306"></a>

## datum::RealizationMethod::RealizationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 549 · prototype

```
PROJ_DLL datum::RealizationMethod::RealizationMethod(const std::string & nameIn=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-633307"></a>

## datum::RealizationMethod::RealizationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 551 · prototype

```
PROJ_DLL datum::RealizationMethod::RealizationMethod(const RealizationMethod & other)
```

Явное объявление · строки 551–551

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-633308"></a>

## datum::RealizationMethod::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 552 · prototype

```
PROJ_DLL RealizationMethod & datum::RealizationMethod::operator =(const RealizationMethod & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633309"></a>

## datum::VerticalReferenceFrame::~VerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 574 · prototype

```
PROJ_DLL datum::VerticalReferenceFrame::~VerticalReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633310"></a>

## datum::VerticalReferenceFrame::realizationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 577 · prototype

```
PROJ_DLL const util::optional<RealizationMethod> & datum::VerticalReferenceFrame::realizationMethod() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633311"></a>

## datum::VerticalReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 581 · prototype

```
PROJ_DLL VerticalReferenceFrameNNPtr datum::VerticalReferenceFrame::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor=util::optional<std::string> (),const util::optional<RealizationMethod> & realizationMethodIn=util::optional<RealizationMethod> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-633312"></a>

## datum::VerticalReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 588 · prototype

```
PROJ_INTERNAL bool datum::VerticalReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633313"></a>

## datum::VerticalReferenceFrame::isEquivalentToNoExactTypeCheck

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 594 · prototype

```
PROJ_INTERNAL bool datum::VerticalReferenceFrame::isEquivalentToNoExactTypeCheck(const util::IComparable * other,util::IComparable::Criterion criterion,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633314"></a>

## datum::VerticalReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 598 · prototype

```
PROJ_INTERNAL void datum::VerticalReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633315"></a>

## datum::VerticalReferenceFrame::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 601 · prototype

```
PROJ_INTERNAL void datum::VerticalReferenceFrame::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633316"></a>

## datum::VerticalReferenceFrame::getWKT1DatumType

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 604 · prototype

```
PROJ_INTERNAL const std::string & datum::VerticalReferenceFrame::getWKT1DatumType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633317"></a>

## datum::VerticalReferenceFrame::VerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 613 · prototype

```
PROJ_INTERNAL datum::VerticalReferenceFrame::VerticalReferenceFrame(const util::optional<RealizationMethod> & realizationMethodIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633318"></a>

## datum::DynamicVerticalReferenceFrame::~DynamicVerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 643 · prototype

```
PROJ_DLL datum::DynamicVerticalReferenceFrame::~DynamicVerticalReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633319"></a>

## datum::DynamicVerticalReferenceFrame::frameReferenceEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 646 · prototype

```
PROJ_DLL const common::Measure & datum::DynamicVerticalReferenceFrame::frameReferenceEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633320"></a>

## datum::DynamicVerticalReferenceFrame::deformationModelName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 647 · prototype

```
PROJ_DLL const util::optional<std::string> & datum::DynamicVerticalReferenceFrame::deformationModelName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633321"></a>

## datum::DynamicVerticalReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 651 · prototype

```
PROJ_DLL DynamicVerticalReferenceFrameNNPtr datum::DynamicVerticalReferenceFrame::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor,const util::optional<RealizationMethod> & realizationMethodIn,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633322"></a>

## datum::DynamicVerticalReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 658 · prototype

```
PROJ_INTERNAL bool datum::DynamicVerticalReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633323"></a>

## datum::DynamicVerticalReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 664 · prototype

```
PROJ_INTERNAL void datum::DynamicVerticalReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633324"></a>

## datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 673 · prototype

```
PROJ_INTERNAL datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame(const util::optional<RealizationMethod> & realizationMethodIn,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633325"></a>

## datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 681 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame(const DynamicVerticalReferenceFrame & other)
```

Явное объявление · строки 681–681

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633326"></a>

## datum::DynamicVerticalReferenceFrame::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 684 · prototype

```
DynamicVerticalReferenceFrame & datum::DynamicVerticalReferenceFrame::operator =(const DynamicVerticalReferenceFrame & other)
```

Явное объявление · строки 684–684

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633327"></a>

## datum::TemporalDatum::~TemporalDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 703 · prototype

```
PROJ_DLL datum::TemporalDatum::~TemporalDatum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633328"></a>

## datum::TemporalDatum::temporalOrigin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 706 · prototype

```
PROJ_DLL const common::DateTime & datum::TemporalDatum::temporalOrigin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633329"></a>

## datum::TemporalDatum::calendar

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 707 · prototype

```
PROJ_DLL const std::string & datum::TemporalDatum::calendar() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633330"></a>

## datum::TemporalDatum::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 713 · prototype

```
PROJ_DLL TemporalDatumNNPtr datum::TemporalDatum::create(const util::PropertyMap & properties,const common::DateTime & temporalOriginIn,const std::string & calendarIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633331"></a>

## datum::TemporalDatum::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 718 · prototype

```
PROJ_INTERNAL void datum::TemporalDatum::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633332"></a>

## datum::TemporalDatum::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 721 · prototype

```
PROJ_INTERNAL void datum::TemporalDatum::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633333"></a>

## datum::TemporalDatum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 724 · prototype

```
PROJ_INTERNAL bool datum::TemporalDatum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633334"></a>

## datum::TemporalDatum::TemporalDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 732 · prototype

```
PROJ_INTERNAL datum::TemporalDatum::TemporalDatum(const common::DateTime & temporalOriginIn,const std::string & calendarIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633335"></a>

## datum::EngineeringDatum::~EngineeringDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 760 · prototype

```
PROJ_DLL datum::EngineeringDatum::~EngineeringDatum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633336"></a>

## datum::EngineeringDatum::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 765 · prototype

```
PROJ_DLL EngineeringDatumNNPtr datum::EngineeringDatum::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor=util::optional<std::string> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-633337"></a>

## datum::EngineeringDatum::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 770 · prototype

```
PROJ_INTERNAL void datum::EngineeringDatum::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633338"></a>

## datum::EngineeringDatum::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 773 · prototype

```
PROJ_INTERNAL void datum::EngineeringDatum::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633339"></a>

## datum::EngineeringDatum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 776 · prototype

```
PROJ_INTERNAL bool datum::EngineeringDatum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633340"></a>

## datum::EngineeringDatum::EngineeringDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 784 · prototype

```
PROJ_INTERNAL datum::EngineeringDatum::EngineeringDatum()
```

Реализация для этой записи пока не установлена.

<a id="sym-633341"></a>

## datum::ParametricDatum::~ParametricDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 808 · prototype

```
PROJ_DLL datum::ParametricDatum::~ParametricDatum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633342"></a>

## datum::ParametricDatum::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 813 · prototype

```
PROJ_DLL ParametricDatumNNPtr datum::ParametricDatum::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor=util::optional<std::string> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-633343"></a>

## datum::ParametricDatum::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 818 · prototype

```
PROJ_INTERNAL void datum::ParametricDatum::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633344"></a>

## datum::ParametricDatum::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 821 · prototype

```
PROJ_INTERNAL void datum::ParametricDatum::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633345"></a>

## datum::ParametricDatum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 824 · prototype

```
PROJ_INTERNAL bool datum::ParametricDatum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633346"></a>

## datum::ParametricDatum::ParametricDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/datum.hpp, строка 832 · prototype

```
PROJ_INTERNAL datum::ParametricDatum::ParametricDatum()
```

Реализация для этой записи пока не установлена.

<a id="sym-633347"></a>

## io::WKTFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 221 · prototype

```
PROJ_DLL WKTFormatterNNPtr io::WKTFormatter::create(Convention convention=Convention::WKT2,DatabaseContextPtr dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-633348"></a>

## io::WKTFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 223 · prototype

```
PROJ_DLL WKTFormatterNNPtr io::WKTFormatter::create(const WKTFormatterNNPtr & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633349"></a>

## io::WKTFormatter::~WKTFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 225 · prototype

```
PROJ_DLL io::WKTFormatter::~WKTFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633350"></a>

## io::WKTFormatter::setMultiLine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 228 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setMultiLine(bool multiLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-633351"></a>

## io::WKTFormatter::setIndentationWidth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 229 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setIndentationWidth(int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-633352"></a>

## io::WKTFormatter::setOutputAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 242 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setOutputAxis(OutputAxisRule outputAxis)
```

Реализация для этой записи пока не установлена.

<a id="sym-633353"></a>

## io::WKTFormatter::setStrict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 243 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setStrict(bool strict)
```

Реализация для этой записи пока не установлена.

<a id="sym-633354"></a>

## io::WKTFormatter::isStrict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 244 · prototype

```
PROJ_DLL bool io::WKTFormatter::isStrict() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633355"></a>

## io::WKTFormatter::setAllowEllipsoidalHeightAsVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 247 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setAllowEllipsoidalHeightAsVerticalCRS(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-633356"></a>

## io::WKTFormatter::isAllowedEllipsoidalHeightAsVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 248 · prototype

```
PROJ_DLL bool io::WKTFormatter::isAllowedEllipsoidalHeightAsVerticalCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633357"></a>

## io::WKTFormatter::setAllowLINUNITNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 250 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setAllowLINUNITNode(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-633358"></a>

## io::WKTFormatter::isAllowedLINUNITNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 251 · prototype

```
PROJ_DLL bool io::WKTFormatter::isAllowedLINUNITNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633359"></a>

## io::WKTFormatter::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 253 · prototype

```
PROJ_DLL const std::string & io::WKTFormatter::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633360"></a>

## io::WKTFormatter::enter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 260 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::enter()
```

Реализация для этой записи пока не установлена.

<a id="sym-633361"></a>

## io::WKTFormatter::leave

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 261 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::leave()
```

Реализация для этой записи пока не установлена.

<a id="sym-633362"></a>

## io::WKTFormatter::startNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 263 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::startNode(const std::string & keyword,bool hasId)
```

Реализация для этой записи пока не установлена.

<a id="sym-633363"></a>

## io::WKTFormatter::endNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 264 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::endNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-633364"></a>

## io::WKTFormatter::isAtTopLevel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 266 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::isAtTopLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633365"></a>

## io::WKTFormatter::simulCurNodeHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 268 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::simulCurNodeHasId()
```

Реализация для этой записи пока не установлена.

<a id="sym-633366"></a>

## io::WKTFormatter::addQuotedString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 270 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::addQuotedString(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-633367"></a>

## io::WKTFormatter::addQuotedString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 271 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::addQuotedString(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-633368"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 272 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-633369"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 273 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-633370"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 274 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(size_t number)
```

Явное объявление · строки 274–274

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633371"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 275 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(double number,int precision=15)
```

Реализация для этой записи пока не установлена.

<a id="sym-633372"></a>

## io::WKTFormatter::pushOutputUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 277 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushOutputUnit(bool outputUnitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633373"></a>

## io::WKTFormatter::popOutputUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 278 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popOutputUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-633374"></a>

## io::WKTFormatter::outputUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 279 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633375"></a>

## io::WKTFormatter::pushOutputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 281 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushOutputId(bool outputIdIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633376"></a>

## io::WKTFormatter::popOutputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 282 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popOutputId()
```

Реализация для этой записи пока не установлена.

<a id="sym-633377"></a>

## io::WKTFormatter::outputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 283 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633378"></a>

## io::WKTFormatter::pushHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 285 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushHasId(bool hasId)
```

Реализация для этой записи пока не установлена.

<a id="sym-633379"></a>

## io::WKTFormatter::popHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 286 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popHasId()
```

Реализация для этой записи пока не установлена.

<a id="sym-633380"></a>

## io::WKTFormatter::pushDisableUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 288 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushDisableUsage()
```

Реализация для этой записи пока не установлена.

<a id="sym-633381"></a>

## io::WKTFormatter::popDisableUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 289 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popDisableUsage()
```

Реализация для этой записи пока не установлена.

<a id="sym-633382"></a>

## io::WKTFormatter::outputUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 290 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputUsage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633383"></a>

## io::WKTFormatter::pushAxisLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 293 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushAxisLinearUnit(const common::UnitOfMeasureNNPtr & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-633384"></a>

## io::WKTFormatter::popAxisLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 294 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popAxisLinearUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-633385"></a>

## io::WKTFormatter::axisLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 295 · prototype

```
PROJ_INTERNAL const common::UnitOfMeasureNNPtr & io::WKTFormatter::axisLinearUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633386"></a>

## io::WKTFormatter::pushAxisAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 298 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushAxisAngularUnit(const common::UnitOfMeasureNNPtr & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-633387"></a>

## io::WKTFormatter::popAxisAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 299 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popAxisAngularUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-633388"></a>

## io::WKTFormatter::axisAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 300 · prototype

```
PROJ_INTERNAL const common::UnitOfMeasureNNPtr & io::WKTFormatter::axisAngularUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633389"></a>

## io::WKTFormatter::setAbridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 302 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setAbridgedTransformation(bool abriged)
```

Реализация для этой записи пока не установлена.

<a id="sym-633390"></a>

## io::WKTFormatter::abridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 303 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::abridgedTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633391"></a>

## io::WKTFormatter::setUseDerivingConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 305 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setUseDerivingConversion(bool useDerivingConversionIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633392"></a>

## io::WKTFormatter::useDerivingConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 306 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::useDerivingConversion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633393"></a>

## io::WKTFormatter::setTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 308 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setTOWGS84Parameters(const std::vector<double> & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-633394"></a>

## io::WKTFormatter::getTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 309 · prototype

```
PROJ_INTERNAL const std::vector<double> & io::WKTFormatter::getTOWGS84Parameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633395"></a>

## io::WKTFormatter::setVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 311 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setVDatumExtension(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-633396"></a>

## io::WKTFormatter::getVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 312 · prototype

```
PROJ_INTERNAL const std::string & io::WKTFormatter::getVDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633397"></a>

## io::WKTFormatter::setHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 314 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setHDatumExtension(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-633398"></a>

## io::WKTFormatter::getHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 315 · prototype

```
PROJ_INTERNAL const std::string & io::WKTFormatter::getHDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633399"></a>

## io::WKTFormatter::setGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 318 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setGeogCRSOfCompoundCRS(const crs::GeographicCRSPtr & crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633400"></a>

## io::WKTFormatter::getGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 319 · prototype

```
PROJ_INTERNAL const crs::GeographicCRSPtr & io::WKTFormatter::getGeogCRSOfCompoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633401"></a>

## io::WKTFormatter::morphNameToESRI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 321 · prototype

```
PROJ_INTERNAL std::string io::WKTFormatter::morphNameToESRI(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-633402"></a>

## io::WKTFormatter::startInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 324 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::startInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-633403"></a>

## io::WKTFormatter::stopInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 325 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::stopInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-633404"></a>

## io::WKTFormatter::isInverted

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 326 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::isInverted() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633405"></a>

## io::WKTFormatter::outputAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 329 · prototype

```
PROJ_INTERNAL OutputAxisRule io::WKTFormatter::outputAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633406"></a>

## io::WKTFormatter::outputAxisOrder

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 330 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputAxisOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633407"></a>

## io::WKTFormatter::primeMeridianOmittedIfGreenwich

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 331 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::primeMeridianOmittedIfGreenwich() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633408"></a>

## io::WKTFormatter::ellipsoidUnitOmittedIfMetre

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 332 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::ellipsoidUnitOmittedIfMetre() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633409"></a>

## io::WKTFormatter::forceUNITKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 333 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::forceUNITKeyword() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633410"></a>

## io::WKTFormatter::primeMeridianOrParameterUnitOmittedIfSameAsAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 334 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::primeMeridianOrParameterUnitOmittedIfSameAsAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633411"></a>

## io::WKTFormatter::primeMeridianInDegree

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 335 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::primeMeridianInDegree() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633412"></a>

## io::WKTFormatter::outputCSUnitOnlyOnceIfSame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 336 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputCSUnitOnlyOnceIfSame() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633413"></a>

## io::WKTFormatter::idOnTopLevelOnly

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 337 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::idOnTopLevelOnly() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633414"></a>

## io::WKTFormatter::topLevelHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 338 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::topLevelHasId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633415"></a>

## io::WKTFormatter::version

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 348 · prototype

```
PROJ_INTERNAL Version io::WKTFormatter::version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633416"></a>

## io::WKTFormatter::use2019Keywords

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 349 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::use2019Keywords() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633417"></a>

## io::WKTFormatter::useESRIDialect

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 350 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::useESRIDialect() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633418"></a>

## io::WKTFormatter::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 352 · prototype

```
PROJ_INTERNAL const DatabaseContextPtr & io::WKTFormatter::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633419"></a>

## io::WKTFormatter::ingestWKTNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 354 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::ingestWKTNode(const WKTNodeNNPtr & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-633420"></a>

## io::WKTFormatter::WKTFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 360 · prototype

```
PROJ_INTERNAL io::WKTFormatter::WKTFormatter(Convention convention)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633421"></a>

## io::WKTFormatter::WKTFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 361 · prototype

```
io::WKTFormatter::WKTFormatter(const WKTFormatter & other)
```

Явное объявление · строки 361–361

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633422"></a>

## io::PROJStringFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 395 · prototype

```
PROJ_DLL PROJStringFormatterNNPtr io::PROJStringFormatter::create(Convention conventionIn=Convention::PROJ_5,DatabaseContextPtr dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-633423"></a>

## io::PROJStringFormatter::~PROJStringFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 398 · prototype

```
PROJ_DLL io::PROJStringFormatter::~PROJStringFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633424"></a>

## io::PROJStringFormatter::setMultiLine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 401 · prototype

```
PROJ_DLL PROJStringFormatter & io::PROJStringFormatter::setMultiLine(bool multiLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-633425"></a>

## io::PROJStringFormatter::setIndentationWidth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 402 · prototype

```
PROJ_DLL PROJStringFormatter & io::PROJStringFormatter::setIndentationWidth(int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-633426"></a>

## io::PROJStringFormatter::setMaxLineLength

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 403 · prototype

```
PROJ_DLL PROJStringFormatter & io::PROJStringFormatter::setMaxLineLength(int maxLineLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-633427"></a>

## io::PROJStringFormatter::setUseApproxTMerc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 405 · prototype

```
PROJ_DLL void io::PROJStringFormatter::setUseApproxTMerc(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-633428"></a>

## io::PROJStringFormatter::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 407 · prototype

```
PROJ_DLL const std::string & io::PROJStringFormatter::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633429"></a>

## io::PROJStringFormatter::getCRSExport

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 414 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getCRSExport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633430"></a>

## io::PROJStringFormatter::startInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 415 · prototype

```
PROJ_DLL void io::PROJStringFormatter::startInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-633431"></a>

## io::PROJStringFormatter::stopInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 416 · prototype

```
PROJ_DLL void io::PROJStringFormatter::stopInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-633432"></a>

## io::PROJStringFormatter::isInverted

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 417 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::isInverted() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633433"></a>

## io::PROJStringFormatter::getUseApproxTMerc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 418 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getUseApproxTMerc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633434"></a>

## io::PROJStringFormatter::setCoordinateOperationOptimizations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 419 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setCoordinateOperationOptimizations(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-633435"></a>

## io::PROJStringFormatter::ingestPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 422 · prototype

```
PROJ_DLL void io::PROJStringFormatter::ingestPROJString(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-633436"></a>

## io::PROJStringFormatter::addStep

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 424 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addStep(const char * step)
```

Реализация для этой записи пока не установлена.

<a id="sym-633437"></a>

## io::PROJStringFormatter::addStep

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 425 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addStep(const std::string & step)
```

Реализация для этой записи пока не установлена.

<a id="sym-633438"></a>

## io::PROJStringFormatter::setCurrentStepInverted

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 426 · prototype

```
PROJ_DLL void io::PROJStringFormatter::setCurrentStepInverted(bool inverted)
```

Реализация для этой записи пока не установлена.

<a id="sym-633439"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 427 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName)
```

Реализация для этой записи пока не установлена.

<a id="sym-633440"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 428 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,double val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633441"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 429 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,double val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633442"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 430 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633443"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 431 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633444"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 432 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,const char * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633445"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 433 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,const std::string & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633446"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 434 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,const char * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633447"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 435 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,const std::string & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633448"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 437 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,const std::vector<double> & vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-633449"></a>

## io::PROJStringFormatter::hasParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 440 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::hasParam(const char * paramName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633450"></a>

## io::PROJStringFormatter::addNoDefs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 442 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::addNoDefs(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-633451"></a>

## io::PROJStringFormatter::getAddNoDefs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 443 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getAddNoDefs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633452"></a>

## io::PROJStringFormatter::getUsedGridNames

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 445 · prototype

```
PROJ_INTERNAL std::set<std::string> io::PROJStringFormatter::getUsedGridNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633453"></a>

## io::PROJStringFormatter::setTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 447 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setTOWGS84Parameters(const std::vector<double> & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-633454"></a>

## io::PROJStringFormatter::getTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 448 · prototype

```
PROJ_INTERNAL const std::vector<double> & io::PROJStringFormatter::getTOWGS84Parameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633455"></a>

## io::PROJStringFormatter::setVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 450 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setVDatumExtension(const std::string & filename,const std::string & geoidCRSValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-633456"></a>

## io::PROJStringFormatter::getVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 452 · prototype

```
PROJ_INTERNAL const std::string & io::PROJStringFormatter::getVDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633457"></a>

## io::PROJStringFormatter::getGeoidCRSValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 453 · prototype

```
PROJ_INTERNAL const std::string & io::PROJStringFormatter::getGeoidCRSValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633458"></a>

## io::PROJStringFormatter::setHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 455 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setHDatumExtension(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-633459"></a>

## io::PROJStringFormatter::getHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 456 · prototype

```
PROJ_INTERNAL const std::string & io::PROJStringFormatter::getHDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633460"></a>

## io::PROJStringFormatter::setGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 459 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setGeogCRSOfCompoundCRS(const crs::GeographicCRSPtr & crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633461"></a>

## io::PROJStringFormatter::getGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 460 · prototype

```
PROJ_INTERNAL const crs::GeographicCRSPtr & io::PROJStringFormatter::getGeogCRSOfCompoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633462"></a>

## io::PROJStringFormatter::setOmitProjLongLatIfPossible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 462 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setOmitProjLongLatIfPossible(bool omit)
```

Реализация для этой записи пока не установлена.

<a id="sym-633463"></a>

## io::PROJStringFormatter::omitProjLongLatIfPossible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 463 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::omitProjLongLatIfPossible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633464"></a>

## io::PROJStringFormatter::pushOmitZUnitConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 465 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::pushOmitZUnitConversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-633465"></a>

## io::PROJStringFormatter::popOmitZUnitConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 466 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::popOmitZUnitConversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-633466"></a>

## io::PROJStringFormatter::omitZUnitConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 467 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::omitZUnitConversion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633467"></a>

## io::PROJStringFormatter::pushOmitHorizontalConversionInVertTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 469 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::pushOmitHorizontalConversionInVertTransformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-633468"></a>

## io::PROJStringFormatter::popOmitHorizontalConversionInVertTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 470 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::popOmitHorizontalConversionInVertTransformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-633469"></a>

## io::PROJStringFormatter::omitHorizontalConversionInVertTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 471 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::omitHorizontalConversionInVertTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633470"></a>

## io::PROJStringFormatter::setLegacyCRSToCRSContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 473 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setLegacyCRSToCRSContext(bool legacyContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-633471"></a>

## io::PROJStringFormatter::getLegacyCRSToCRSContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 474 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getLegacyCRSToCRSContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633472"></a>

## io::PROJStringFormatter::setNormalizeOutput

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 476 · prototype

```
PROJ_INTERNAL PROJStringFormatter & io::PROJStringFormatter::setNormalizeOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-633473"></a>

## io::PROJStringFormatter::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 478 · prototype

```
PROJ_INTERNAL const DatabaseContextPtr & io::PROJStringFormatter::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633474"></a>

## io::PROJStringFormatter::convention

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 480 · prototype

```
PROJ_INTERNAL Convention io::PROJStringFormatter::convention() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633475"></a>

## io::PROJStringFormatter::getStepCount

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 482 · prototype

```
PROJ_INTERNAL size_t io::PROJStringFormatter::getStepCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633476"></a>

## io::PROJStringFormatter::PROJStringFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 488 · prototype

```
PROJ_INTERNAL io::PROJStringFormatter::PROJStringFormatter(Convention conventionIn,const DatabaseContextPtr & dbContext)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633477"></a>

## io::PROJStringFormatter::PROJStringFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 490 · prototype

```
io::PROJStringFormatter::PROJStringFormatter(const PROJStringFormatter & other)
```

Явное объявление · строки 490–490

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633478"></a>

## io::JSONFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 515 · prototype

```
PROJ_DLL JSONFormatterNNPtr io::JSONFormatter::create(DatabaseContextPtr dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-633479"></a>

## io::JSONFormatter::~JSONFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 517 · prototype

```
PROJ_DLL io::JSONFormatter::~JSONFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633480"></a>

## io::JSONFormatter::setMultiLine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 520 · prototype

```
PROJ_DLL JSONFormatter & io::JSONFormatter::setMultiLine(bool multiLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-633481"></a>

## io::JSONFormatter::setIndentationWidth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 521 · prototype

```
PROJ_DLL JSONFormatter & io::JSONFormatter::setIndentationWidth(int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-633482"></a>

## io::JSONFormatter::setSchema

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 522 · prototype

```
PROJ_DLL JSONFormatter & io::JSONFormatter::setSchema(const std::string & schema)
```

Реализация для этой записи пока не установлена.

<a id="sym-633483"></a>

## io::JSONFormatter::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 524 · prototype

```
PROJ_DLL const std::string & io::JSONFormatter::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633484"></a>

## io::JSONFormatter::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 532 · prototype

```
PROJ_INTERNAL const DatabaseContextPtr & io::JSONFormatter::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633485"></a>

## io::JSONFormatter::ObjectContext::ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 537 · prototype

```
io::JSONFormatter::ObjectContext::ObjectContext(const ObjectContext &)
```

Явное объявление · строки 537–537

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633486"></a>

## io::JSONFormatter::ObjectContext::ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 538 · prototype

```
io::JSONFormatter::ObjectContext::ObjectContext(ObjectContext &&)
```

Явное объявление · строки 538–538

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-633487"></a>

## io::JSONFormatter::ObjectContext::ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 540 · prototype

```
io::JSONFormatter::ObjectContext::ObjectContext(JSONFormatter & formatter,const char * objectType,bool hasId)
```

Реализация для этой записи пока не установлена.

<a id="sym-633488"></a>

## io::JSONFormatter::ObjectContext::~ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 542 · prototype

```
io::JSONFormatter::ObjectContext::~ObjectContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-633489"></a>

## io::JSONFormatter::MakeObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 544 · function

```
PROJ_INTERNAL ObjectContext io::JSONFormatter::MakeObjectContext(const char * objectType,bool hasId)
```

Возвращает результат ObjectContext с аргументами *this, objectType, hasId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает ObjectContext(*this, objectType, hasId)
```

<a id="sym-633490"></a>

## io::JSONFormatter::setAllowIDInImmediateChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 549 · prototype

```
PROJ_INTERNAL void io::JSONFormatter::setAllowIDInImmediateChild()
```

Реализация для этой записи пока не установлена.

<a id="sym-633491"></a>

## io::JSONFormatter::setOmitTypeInImmediateChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 551 · prototype

```
PROJ_INTERNAL void io::JSONFormatter::setOmitTypeInImmediateChild()
```

Реализация для этой записи пока не установлена.

<a id="sym-633492"></a>

## io::JSONFormatter::setAbridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 553 · prototype

```
PROJ_INTERNAL void io::JSONFormatter::setAbridgedTransformation(bool abriged)
```

Реализация для этой записи пока не установлена.

<a id="sym-633493"></a>

## io::JSONFormatter::abridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 554 · prototype

```
PROJ_INTERNAL bool io::JSONFormatter::abridgedTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633494"></a>

## io::JSONFormatter::outputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 557 · prototype

```
PROJ_INTERNAL bool io::JSONFormatter::outputId() const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-633495"></a>

## io::JSONFormatter::outputUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 560 · prototype

```
PROJ_INTERNAL bool io::JSONFormatter::outputUsage(bool calledBeforeObjectContext=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633496"></a>

## io::JSONFormatter::JSONFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 568 · prototype

```
PROJ_INTERNAL io::JSONFormatter::JSONFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633497"></a>

## io::JSONFormatter::JSONFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 569 · prototype

```
io::JSONFormatter::JSONFormatter(const JSONFormatter & other)
```

Явное объявление · строки 569–569

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633498"></a>

## io::IJSONExportable::~IJSONExportable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 584 · prototype

```
PROJ_DLL io::IJSONExportable::~IJSONExportable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633499"></a>

## io::IJSONExportable::exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 589 · prototype

```
PROJ_DLL std::string io::IJSONExportable::exportToJSON(JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633500"></a>

## io::FormattingException::FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 607 · prototype

```
PROJ_INTERNAL io::FormattingException::FormattingException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633501"></a>

## io::FormattingException::FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 608 · prototype

```
PROJ_INTERNAL io::FormattingException::FormattingException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-633502"></a>

## io::FormattingException::FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 609 · prototype

```
PROJ_DLL io::FormattingException::FormattingException(const FormattingException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633503"></a>

## io::FormattingException::~FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 610 · prototype

```
PROJ_DLL io::FormattingException::~FormattingException()
```

Реализация для этой записи пока не установлена.

<a id="sym-633504"></a>

## io::FormattingException::Throw

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 612 · prototype

```
PROJ_INTERNAL void io::FormattingException::Throw(const char * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-633505"></a>

## io::FormattingException::Throw

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 613 · prototype

```
PROJ_INTERNAL void io::FormattingException::Throw(const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-633506"></a>

## io::ParsingException::ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 624 · prototype

```
PROJ_INTERNAL io::ParsingException::ParsingException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633507"></a>

## io::ParsingException::ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 625 · prototype

```
PROJ_INTERNAL io::ParsingException::ParsingException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-633508"></a>

## io::ParsingException::ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 626 · prototype

```
PROJ_DLL io::ParsingException::ParsingException(const ParsingException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633509"></a>

## io::ParsingException::~ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 627 · prototype

```
PROJ_DLL io::ParsingException::~ParsingException()
```

Реализация для этой записи пока не установлена.

<a id="sym-633510"></a>

## io::IWKTExportable::~IWKTExportable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 637 · prototype

```
PROJ_DLL io::IWKTExportable::~IWKTExportable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633511"></a>

## io::IWKTExportable::exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 642 · prototype

```
PROJ_DLL std::string io::IWKTExportable::exportToWKT(WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633512"></a>

## io::IPROJStringExportable::~IPROJStringExportable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 665 · prototype

```
PROJ_DLL io::IPROJStringExportable::~IPROJStringExportable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633513"></a>

## io::IPROJStringExportable::exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 707 · prototype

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

<a id="sym-633514"></a>

## io::WKTNode::WKTNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 725 · prototype

```
PROJ_DLL io::WKTNode::WKTNode(const std::string & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633515"></a>

## io::WKTNode::~WKTNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 727 · prototype

```
PROJ_DLL io::WKTNode::~WKTNode()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633516"></a>

## io::WKTNode::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 730 · prototype

```
PROJ_DLL const std::string & io::WKTNode::value() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633517"></a>

## io::WKTNode::children

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 731 · prototype

```
PROJ_DLL const std::vector<WKTNodeNNPtr> & io::WKTNode::children() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633518"></a>

## io::WKTNode::addChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 733 · prototype

```
PROJ_DLL void io::WKTNode::addChild(WKTNodeNNPtr && child)
```

Реализация для этой записи пока не установлена.

<a id="sym-633519"></a>

## io::WKTNode::lookForChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 734 · prototype

```
PROJ_DLL const WKTNodePtr & io::WKTNode::lookForChild(const std::string & childName,int occurrence=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633520"></a>

## io::WKTNode::countChildrenOfName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 737 · prototype

```
PROJ_DLL int io::WKTNode::countChildrenOfName(const std::string & childName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633521"></a>

## io::WKTNode::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 739 · prototype

```
PROJ_DLL std::string io::WKTNode::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633522"></a>

## io::WKTNode::createFrom

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 741 · prototype

```
PROJ_DLL WKTNodeNNPtr io::WKTNode::createFrom(const std::string & wkt,size_t indexStart=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-633523"></a>

## io::WKTNode::createFrom

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 746 · prototype

```
PROJ_INTERNAL WKTNodeNNPtr io::WKTNode::createFrom(const std::string & wkt,size_t indexStart,int recLevel,size_t & indexEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-633524"></a>

## io::createFromUserInput

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 757 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::createFromUserInput(const std::string & text,const DatabaseContextPtr & dbContext,bool usePROJ4InitRules=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-633525"></a>

## io::createFromUserInput

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 761 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::createFromUserInput(const std::string & text,PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-633526"></a>

## io::WKTParser::WKTParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 770 · prototype

```
PROJ_DLL io::WKTParser::WKTParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-633527"></a>

## io::WKTParser::~WKTParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 772 · prototype

```
PROJ_DLL io::WKTParser::~WKTParser()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633528"></a>

## io::WKTParser::attachDatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 776 · prototype

```
PROJ_DLL WKTParser & io::WKTParser::attachDatabaseContext(const DatabaseContextPtr & dbContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-633529"></a>

## io::WKTParser::setStrict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 778 · prototype

```
PROJ_DLL WKTParser & io::WKTParser::setStrict(bool strict)
```

Реализация для этой записи пока не установлена.

<a id="sym-633530"></a>

## io::WKTParser::warningList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 779 · prototype

```
PROJ_DLL std::list<std::string> io::WKTParser::warningList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633531"></a>

## io::WKTParser::setUnsetIdentifiersIfIncompatibleDef

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 781 · prototype

```
PROJ_DLL WKTParser & io::WKTParser::setUnsetIdentifiersIfIncompatibleDef(bool unset)
```

Реализация для этой записи пока не установлена.

<a id="sym-633532"></a>

## io::WKTParser::createFromWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 784 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::WKTParser::createFromWKT(const std::string & wkt)
```

Реализация для этой записи пока не установлена.

<a id="sym-633533"></a>

## io::WKTParser::guessDialect

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 803 · prototype

```
PROJ_DLL WKTGuessedDialect io::WKTParser::guessDialect(const std::string & wkt)
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-633534"></a>

## io::PROJStringParser::PROJStringParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 816 · prototype

```
PROJ_DLL io::PROJStringParser::PROJStringParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-633535"></a>

## io::PROJStringParser::~PROJStringParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 818 · prototype

```
PROJ_DLL io::PROJStringParser::~PROJStringParser()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633536"></a>

## io::PROJStringParser::attachDatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 822 · prototype

```
PROJ_DLL PROJStringParser & io::PROJStringParser::attachDatabaseContext(const DatabaseContextPtr & dbContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-633537"></a>

## io::PROJStringParser::setUsePROJ4InitRules

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 824 · prototype

```
PROJ_DLL PROJStringParser & io::PROJStringParser::setUsePROJ4InitRules(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-633538"></a>

## io::PROJStringParser::warningList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 826 · prototype

```
PROJ_DLL std::vector<std::string> io::PROJStringParser::warningList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633539"></a>

## io::PROJStringParser::createFromPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 828 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::PROJStringParser::createFromPROJString(const std::string & projString)
```

Реализация для этой записи пока не установлена.

<a id="sym-633540"></a>

## io::DatabaseContext::~DatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 849 · prototype

```
PROJ_DLL io::DatabaseContext::~DatabaseContext()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633541"></a>

## io::DatabaseContext::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 853 · prototype

```
PROJ_DLL DatabaseContextNNPtr io::DatabaseContext::create(const std::string & databasePath=std::string (),const std::vector<std::string> & auxiliaryDatabasePaths=std::vector<std::string> (),PJ_CONTEXT * ctx=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-633542"></a>

## io::DatabaseContext::getPath

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 858 · prototype

```
PROJ_DLL const std::string & io::DatabaseContext::getPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633543"></a>

## io::DatabaseContext::getMetadata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 860 · prototype

```
PROJ_DLL const char * io::DatabaseContext::getMetadata(const char * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633544"></a>

## io::DatabaseContext::getAuthorities

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 862 · prototype

```
PROJ_DLL std::set<std::string> io::DatabaseContext::getAuthorities() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633545"></a>

## io::DatabaseContext::getDatabaseStructure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 864 · prototype

```
PROJ_DLL std::vector<std::string> io::DatabaseContext::getDatabaseStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633546"></a>

## io::DatabaseContext::startInsertStatementsSession

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 866 · prototype

```
PROJ_DLL void io::DatabaseContext::startInsertStatementsSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-633547"></a>

## io::DatabaseContext::suggestsCodeFor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 869 · prototype

```
PROJ_DLL std::string io::DatabaseContext::suggestsCodeFor(const common::IdentifiedObjectNNPtr & object,const std::string & authName,bool numericCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-633548"></a>

## io::DatabaseContext::getInsertStatementsFor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 872 · prototype

```
PROJ_DLL std::vector<std::string> io::DatabaseContext::getInsertStatementsFor(const common::IdentifiedObjectNNPtr & object,const std::string & authName,const std::string & code,bool numericCode,const std::vector<std::string> & allowedAuthorities={"EPSG", "PROJ"})
```

Реализация для этой записи пока не установлена.

<a id="sym-633549"></a>

## io::DatabaseContext::stopInsertStatementsSession

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 877 · prototype

```
PROJ_DLL void io::DatabaseContext::stopInsertStatementsSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-633550"></a>

## io::DatabaseContext::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 884 · prototype

```
PROJ_DLL DatabaseContextNNPtr io::DatabaseContext::create(void * sqlite_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-633551"></a>

## io::DatabaseContext::lookForGridAlternative

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 886 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::lookForGridAlternative(const std::string & officialName,std::string & projFilename,std::string & projFormat,bool & inverse) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633552"></a>

## io::DatabaseContext::lookForGridInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 891 · prototype

```
PROJ_DLL bool io::DatabaseContext::lookForGridInfo(const std::string & projFilename,bool considerKnownGridsAsAvailable,std::string & fullFilename,std::string & packageName,std::string & url,bool & directDownload,bool & openLicense,bool & gridAvailable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633553"></a>

## io::DatabaseContext::getProjGridName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 899 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getProjGridName(const std::string & oldProjGridName)
```

Реализация для этой записи пока не установлена.

<a id="sym-633554"></a>

## io::DatabaseContext::getOldProjGridName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 901 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getOldProjGridName(const std::string & gridName)
```

Реализация для этой записи пока не установлена.

<a id="sym-633555"></a>

## io::DatabaseContext::getAliasFromOfficialName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 904 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getAliasFromOfficialName(const std::string & officialName,const std::string & tableName,const std::string & source) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633556"></a>

## io::DatabaseContext::getAliases

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 909 · prototype

```
PROJ_INTERNAL std::list<std::string> io::DatabaseContext::getAliases(const std::string & authName,const std::string & code,const std::string & officialName,const std::string & tableName,const std::string & source) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633557"></a>

## io::DatabaseContext::isKnownName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 913 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::isKnownName(const std::string & name,const std::string & tableName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633558"></a>

## io::DatabaseContext::getName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 916 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getName(const std::string & tableName,const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633559"></a>

## io::DatabaseContext::getTextDefinition

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 920 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getTextDefinition(const std::string & tableName,const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633560"></a>

## io::DatabaseContext::getAllowedAuthorities

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 925 · prototype

```
PROJ_INTERNAL std::vector<std::string> io::DatabaseContext::getAllowedAuthorities(const std::string & sourceAuthName,const std::string & targetAuthName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633561"></a>

## io::DatabaseContext::getNonDeprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 929 · prototype

```
PROJ_INTERNAL std::list<std::pair<std::string,std::string>> io::DatabaseContext::getNonDeprecated(const std::string & tableName,const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633562"></a>

## io::DatabaseContext::getTransformationsForGridName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 933 · prototype

```
PROJ_INTERNAL std::vector<operation::CoordinateOperationNNPtr> io::DatabaseContext::getTransformationsForGridName(const DatabaseContextNNPtr & databaseContext,const std::string & gridName)
```

Реализация для этой записи пока не установлена.

<a id="sym-633563"></a>

## io::DatabaseContext::getAuthorityAndVersion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 937 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::getAuthorityAndVersion(const std::string & versionedAuthName,std::string & authNameOut,std::string & versionOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-633564"></a>

## io::DatabaseContext::getVersionedAuthority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 940 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::getVersionedAuthority(const std::string & authName,const std::string & version,std::string & versionedAuthNameOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-633565"></a>

## io::DatabaseContext::getVersionedAuthoritiesFromName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 945 · prototype

```
PROJ_DLL std::vector<std::string> io::DatabaseContext::getVersionedAuthoritiesFromName(const std::string & authName)
```

Реализация для этой записи пока не установлена.

<a id="sym-633566"></a>

## io::DatabaseContext::DatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 950 · prototype

```
PROJ_INTERNAL io::DatabaseContext::DatabaseContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-633567"></a>

## io::DatabaseContext::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 952 · prototype

```
INLINED_MAKE_SHARED io::DatabaseContext::PROJ_FRIEND(AuthorityFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-633568"></a>

## io::DatabaseContext::DatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 956 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA io::DatabaseContext::DatabaseContext(const DatabaseContext &)
```

Явное объявление · строки 956–956

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633569"></a>

## io::DatabaseContext::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 957 · prototype

```
DatabaseContext & io::DatabaseContext::operator =(const DatabaseContext & other)
```

Явное объявление · строки 957–957

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633570"></a>

## io::AuthorityFactory::~AuthorityFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 979 · prototype

```
PROJ_DLL io::AuthorityFactory::~AuthorityFactory()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633571"></a>

## io::AuthorityFactory::createObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 982 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::AuthorityFactory::createObject(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633572"></a>

## io::AuthorityFactory::createUnitOfMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 985 · prototype

```
PROJ_DLL common::UnitOfMeasureNNPtr io::AuthorityFactory::createUnitOfMeasure(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633573"></a>

## io::AuthorityFactory::createExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 987 · prototype

```
PROJ_DLL metadata::ExtentNNPtr io::AuthorityFactory::createExtent(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633574"></a>

## io::AuthorityFactory::createPrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 990 · prototype

```
PROJ_DLL datum::PrimeMeridianNNPtr io::AuthorityFactory::createPrimeMeridian(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633575"></a>

## io::AuthorityFactory::identifyBodyFromSemiMajorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 992 · prototype

```
PROJ_DLL std::string io::AuthorityFactory::identifyBodyFromSemiMajorAxis(double a,double tolerance) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633576"></a>

## io::AuthorityFactory::createEllipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 996 · prototype

```
PROJ_DLL datum::EllipsoidNNPtr io::AuthorityFactory::createEllipsoid(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633577"></a>

## io::AuthorityFactory::createDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 998 · prototype

```
PROJ_DLL datum::DatumNNPtr io::AuthorityFactory::createDatum(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633578"></a>

## io::AuthorityFactory::createDatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1001 · prototype

```
PROJ_DLL datum::DatumEnsembleNNPtr io::AuthorityFactory::createDatumEnsemble(const std::string & code,const std::string & type=std::string ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633579"></a>

## io::AuthorityFactory::createGeodeticDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1005 · prototype

```
PROJ_DLL datum::GeodeticReferenceFrameNNPtr io::AuthorityFactory::createGeodeticDatum(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633580"></a>

## io::AuthorityFactory::createVerticalDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1008 · prototype

```
PROJ_DLL datum::VerticalReferenceFrameNNPtr io::AuthorityFactory::createVerticalDatum(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633581"></a>

## io::AuthorityFactory::createCoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1011 · prototype

```
PROJ_DLL cs::CoordinateSystemNNPtr io::AuthorityFactory::createCoordinateSystem(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633582"></a>

## io::AuthorityFactory::createGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1014 · prototype

```
PROJ_DLL crs::GeodeticCRSNNPtr io::AuthorityFactory::createGeodeticCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633583"></a>

## io::AuthorityFactory::createGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1017 · prototype

```
PROJ_DLL crs::GeographicCRSNNPtr io::AuthorityFactory::createGeographicCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633584"></a>

## io::AuthorityFactory::createVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1020 · prototype

```
PROJ_DLL crs::VerticalCRSNNPtr io::AuthorityFactory::createVerticalCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633585"></a>

## io::AuthorityFactory::createConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1023 · prototype

```
PROJ_DLL operation::ConversionNNPtr io::AuthorityFactory::createConversion(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633586"></a>

## io::AuthorityFactory::createProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1026 · prototype

```
PROJ_DLL crs::ProjectedCRSNNPtr io::AuthorityFactory::createProjectedCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633587"></a>

## io::AuthorityFactory::createCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1029 · prototype

```
PROJ_DLL crs::CompoundCRSNNPtr io::AuthorityFactory::createCompoundCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633588"></a>

## io::AuthorityFactory::createCoordinateReferenceSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1032 · prototype

```
PROJ_DLL crs::CRSNNPtr io::AuthorityFactory::createCoordinateReferenceSystem(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633589"></a>

## io::AuthorityFactory::createCoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1035 · prototype

```
PROJ_DLL operation::CoordinateOperationNNPtr io::AuthorityFactory::createCoordinateOperation(const std::string & code,bool usePROJAlternativeGridNames) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633590"></a>

## io::AuthorityFactory::createFromCoordinateReferenceSystemCodes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1039 · prototype

```
PROJ_DLL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createFromCoordinateReferenceSystemCodes(const std::string & sourceCRSCode,const std::string & targetCRSCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633591"></a>

## io::AuthorityFactory::getGeoidModels

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1044 · prototype

```
PROJ_DLL std::list<std::string> io::AuthorityFactory::getGeoidModels(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633592"></a>

## io::AuthorityFactory::getAuthority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1046 · prototype

```
PROJ_DLL const std::string & io::AuthorityFactory::getAuthority()
```

Реализация для этой записи пока не установлена.

<a id="sym-633593"></a>

## io::AuthorityFactory::getAuthorityCodes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1100 · prototype

```
PROJ_DLL std::set<std::string> io::AuthorityFactory::getAuthorityCodes(const ObjectType & type,bool allowDeprecated=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633594"></a>

## io::AuthorityFactory::getDescriptionText

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1103 · prototype

```
PROJ_DLL std::string io::AuthorityFactory::getDescriptionText(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633595"></a>

## io::AuthorityFactory::CRSInfo::CRSInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1139 · prototype

```
io::AuthorityFactory::CRSInfo::CRSInfo()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633596"></a>

## io::AuthorityFactory::getCRSInfoList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1143 · prototype

```
PROJ_DLL std::list<CRSInfo> io::AuthorityFactory::getCRSInfoList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633597"></a>

## io::AuthorityFactory::UnitInfo::UnitInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1166 · prototype

```
io::AuthorityFactory::UnitInfo::UnitInfo()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633598"></a>

## io::AuthorityFactory::getUnitList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1170 · prototype

```
PROJ_DLL std::list<UnitInfo> io::AuthorityFactory::getUnitList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633599"></a>

## io::AuthorityFactory::CelestialBodyInfo::CelestialBodyInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1179 · prototype

```
io::AuthorityFactory::CelestialBodyInfo::CelestialBodyInfo()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633600"></a>

## io::AuthorityFactory::getCelestialBodyList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1183 · prototype

```
PROJ_DLL std::list<CelestialBodyInfo> io::AuthorityFactory::getCelestialBodyList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633601"></a>

## io::AuthorityFactory::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1186 · prototype

```
PROJ_DLL AuthorityFactoryNNPtr io::AuthorityFactory::create(const DatabaseContextNNPtr & context,const std::string & authorityName)
```

Реализация для этой записи пока не установлена.

<a id="sym-633602"></a>

## io::AuthorityFactory::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1189 · prototype

```
PROJ_DLL const DatabaseContextNNPtr & io::AuthorityFactory::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633603"></a>

## io::AuthorityFactory::createFromCoordinateReferenceSystemCodes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1192 · prototype

```
PROJ_DLL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createFromCoordinateReferenceSystemCodes(const std::string & sourceCRSAuthName,const std::string & sourceCRSCode,const std::string & targetCRSAuthName,const std::string & targetCRSCode,bool usePROJAlternativeGridNames,bool discardIfMissingGrid,bool considerKnownGridsAsAvailable,bool discardSuperseded,bool tryReverseOrder=false,bool reportOnlyIntersectingTransformations=false,const metadata::ExtentPtr & intersectingExtent1=nullptr,const metadata::ExtentPtr & intersectingExtent2=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633604"></a>

## io::AuthorityFactory::createFromCRSCodesWithIntermediates

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1203 · prototype

```
PROJ_DLL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createFromCRSCodesWithIntermediates(const std::string & sourceCRSAuthName,const std::string & sourceCRSCode,const std::string & targetCRSAuthName,const std::string & targetCRSCode,bool usePROJAlternativeGridNames,bool discardIfMissingGrid,bool considerKnownGridsAsAvailable,bool discardSuperseded,const std::vector<std::pair<std::string,std::string>> & intermediateCRSAuthCodes,ObjectType allowedIntermediateObjectType=ObjectType::CRS,const std::vector<std::string> & allowedAuthorities=std::vector<std::string> (),const metadata::ExtentPtr & intersectingExtent1=nullptr,const metadata::ExtentPtr & intersectingExtent2=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633605"></a>

## io::AuthorityFactory::getOfficialNameFromAlias

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1216 · prototype

```
PROJ_DLL std::string io::AuthorityFactory::getOfficialNameFromAlias(const std::string & aliasedName,const std::string & tableName,const std::string & source,bool tryEquivalentNameSpelling,std::string & outTableName,std::string & outAuthName,std::string & outCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633606"></a>

## io::AuthorityFactory::createObjectsFromName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1223 · prototype

```
PROJ_DLL std::list<common::IdentifiedObjectNNPtr> io::AuthorityFactory::createObjectsFromName(const std::string & name,const std::vector<ObjectType> & allowedObjectTypes=std::vector<ObjectType> (),bool approximateMatch=true,size_t limitResultCount=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633607"></a>

## io::AuthorityFactory::listAreaOfUseFromName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1230 · prototype

```
PROJ_DLL std::list<std::pair<std::string,std::string>> io::AuthorityFactory::listAreaOfUseFromName(const std::string & name,bool approximateMatch) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633608"></a>

## io::AuthorityFactory::createGeodeticCRSFromDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1240 · prototype

```
PROJ_INTERNAL std::list<crs::GeodeticCRSNNPtr> io::AuthorityFactory::createGeodeticCRSFromDatum(const std::string & datum_auth_name,const std::string & datum_code,const std::string & geodetic_crs_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633609"></a>

## io::AuthorityFactory::createVerticalCRSFromDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1245 · prototype

```
PROJ_INTERNAL std::list<crs::VerticalCRSNNPtr> io::AuthorityFactory::createVerticalCRSFromDatum(const std::string & datum_auth_name,const std::string & datum_code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633610"></a>

## io::AuthorityFactory::createGeodeticCRSFromEllipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1249 · prototype

```
PROJ_INTERNAL std::list<crs::GeodeticCRSNNPtr> io::AuthorityFactory::createGeodeticCRSFromEllipsoid(const std::string & ellipsoid_auth_name,const std::string & ellipsoid_code,const std::string & geodetic_crs_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633611"></a>

## io::AuthorityFactory::createProjectedCRSFromExisting

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1254 · prototype

```
PROJ_INTERNAL std::list<crs::ProjectedCRSNNPtr> io::AuthorityFactory::createProjectedCRSFromExisting(const crs::ProjectedCRSNNPtr & crs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633612"></a>

## io::AuthorityFactory::createCompoundCRSFromExisting

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1257 · prototype

```
PROJ_INTERNAL std::list<crs::CompoundCRSNNPtr> io::AuthorityFactory::createCompoundCRSFromExisting(const crs::CompoundCRSNNPtr & crs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633613"></a>

## io::AuthorityFactory::createCoordinateReferenceSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1260 · prototype

```
PROJ_INTERNAL crs::CRSNNPtr io::AuthorityFactory::createCoordinateReferenceSystem(const std::string & code,bool allowCompound) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633614"></a>

## io::AuthorityFactory::getTransformationsForGeoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1264 · prototype

```
PROJ_INTERNAL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::getTransformationsForGeoid(const std::string & geoidName,bool usePROJAlternativeGridNames) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633615"></a>

## io::AuthorityFactory::createBetweenGeodeticCRSWithDatumBasedIntermediates

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1268 · prototype

```
PROJ_INTERNAL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createBetweenGeodeticCRSWithDatumBasedIntermediates(const crs::CRSNNPtr & sourceCRS,const std::string & sourceCRSAuthName,const std::string & sourceCRSCode,const crs::CRSNNPtr & targetCRS,const std::string & targetCRSAuthName,const std::string & targetCRSCode,bool usePROJAlternativeGridNames,bool discardIfMissingGrid,bool considerKnownGridsAsAvailable,bool discardSuperseded,const std::vector<std::string> & allowedAuthorities,const metadata::ExtentPtr & intersectingExtent1,const metadata::ExtentPtr & intersectingExtent2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633616"></a>

## io::AuthorityFactory::createObjectsFromNameEx

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1281 · prototype

```
PROJ_INTERNAL std::list<PairObjectName> io::AuthorityFactory::createObjectsFromNameEx(const std::string & name,const std::vector<ObjectType> & allowedObjectTypes=std::vector<ObjectType> (),bool approximateMatch=true,size_t limitResultCount=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633617"></a>

## io::AuthorityFactory::AuthorityFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1290 · prototype

```
PROJ_INTERNAL io::AuthorityFactory::AuthorityFactory(const DatabaseContextNNPtr & context,const std::string & authorityName)
```

Реализация для этой записи пока не установлена.

<a id="sym-633618"></a>

## io::AuthorityFactory::createGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1294 · prototype

```
PROJ_INTERNAL crs::GeodeticCRSNNPtr io::AuthorityFactory::createGeodeticCRS(const std::string & code,bool geographicOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633619"></a>

## io::AuthorityFactory::createCoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1297 · prototype

```
PROJ_INTERNAL operation::CoordinateOperationNNPtr io::AuthorityFactory::createCoordinateOperation(const std::string & code,bool allowConcatenated,bool usePROJAlternativeGridNames,const std::string & type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633620"></a>

## io::AuthorityFactory::createGeodeticDatumOrEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1307 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA PROJ_INTERNAL void io::AuthorityFactory::createGeodeticDatumOrEnsemble(const std::string & code,datum::GeodeticReferenceFramePtr & outDatum,datum::DatumEnsemblePtr & outDatumEnsemble,bool turnEnsembleAsDatum) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633621"></a>

## io::AuthorityFactory::createVerticalDatumOrEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1313 · prototype

```
PROJ_INTERNAL void io::AuthorityFactory::createVerticalDatumOrEnsemble(const std::string & code,datum::VerticalReferenceFramePtr & outDatum,datum::DatumEnsemblePtr & outDatumEnsemble,bool turnEnsembleAsDatum) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633622"></a>

## io::FactoryException::FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1327 · prototype

```
PROJ_DLL io::FactoryException::FactoryException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633623"></a>

## io::FactoryException::FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1328 · prototype

```
PROJ_DLL io::FactoryException::FactoryException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-633624"></a>

## io::FactoryException::FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1330 · prototype

```
PROJ_DLL io::FactoryException::FactoryException(const FactoryException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633625"></a>

## io::FactoryException::~FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1331 · prototype

```
PROJ_DLL io::FactoryException::~FactoryException()
```

Реализация для этой записи пока не установлена.

<a id="sym-633626"></a>

## io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1343 · prototype

```
PROJ_DLL io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException(const std::string & message,const std::string & authority,const std::string & code)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633627"></a>

## io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1347 · prototype

```
PROJ_DLL io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException(const NoSuchAuthorityCodeException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633628"></a>

## io::NoSuchAuthorityCodeException::~NoSuchAuthorityCodeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1348 · prototype

```
PROJ_DLL io::NoSuchAuthorityCodeException::~NoSuchAuthorityCodeException()
```

Реализация для этой записи пока не установлена.

<a id="sym-633629"></a>

## io::NoSuchAuthorityCodeException::getAuthority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1351 · prototype

```
PROJ_DLL const std::string & io::NoSuchAuthorityCodeException::getAuthority() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633630"></a>

## io::NoSuchAuthorityCodeException::getAuthorityCode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/io.hpp, строка 1352 · prototype

```
PROJ_DLL const std::string & io::NoSuchAuthorityCodeException::getAuthorityCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633631"></a>

## metadata::Citation::Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 66 · prototype

```
PROJ_DLL metadata::Citation::Citation(const std::string & titleIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633632"></a>

## metadata::Citation::Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 68 · prototype

```
PROJ_DLL metadata::Citation::Citation()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633633"></a>

## metadata::Citation::Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 69 · prototype

```
PROJ_DLL metadata::Citation::Citation(const Citation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633634"></a>

## metadata::Citation::~Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 70 · prototype

```
PROJ_DLL metadata::Citation::~Citation()
```

Реализация для этой записи пока не установлена.

<a id="sym-633635"></a>

## metadata::Citation::title

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 73 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Citation::title()
```

Реализация для этой записи пока не установлена.

<a id="sym-633636"></a>

## metadata::Citation::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 76 · prototype

```
metadata::Citation::PROJ_FRIEND_OPTIONAL(Citation)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-633637"></a>

## metadata::Citation::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 77 · prototype

```
PROJ_INTERNAL Citation & metadata::Citation::operator =(const Citation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633638"></a>

## metadata::GeographicExtent::~GeographicExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 101 · prototype

```
PROJ_DLL metadata::GeographicExtent::~GeographicExtent()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633639"></a>

## metadata::GeographicExtent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 108 · prototype

```
PROJ_INTERNAL bool metadata::GeographicExtent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-633640"></a>

## metadata::GeographicExtent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 117 · prototype

```
PROJ_DLL bool metadata::GeographicExtent::contains(const GeographicExtentNNPtr & other) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-633641"></a>

## metadata::GeographicExtent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 121 · prototype

```
PROJ_DLL bool metadata::GeographicExtent::intersects(const GeographicExtentNNPtr & other) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-633642"></a>

## metadata::GeographicExtent::intersection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 125 · prototype

```
PROJ_DLL GeographicExtentPtr metadata::GeographicExtent::intersection(const GeographicExtentNNPtr & other) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-633643"></a>

## metadata::GeographicExtent::GeographicExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 128 · prototype

```
PROJ_INTERNAL metadata::GeographicExtent::GeographicExtent()
```

Реализация для этой записи пока не установлена.

<a id="sym-633644"></a>

## metadata::GeographicBoundingBox::~GeographicBoundingBox

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 154 · prototype

```
PROJ_DLL metadata::GeographicBoundingBox::~GeographicBoundingBox()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633645"></a>

## metadata::GeographicBoundingBox::westBoundLongitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 157 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::westBoundLongitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-633646"></a>

## metadata::GeographicBoundingBox::southBoundLatitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 158 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::southBoundLatitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-633647"></a>

## metadata::GeographicBoundingBox::eastBoundLongitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 159 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::eastBoundLongitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-633648"></a>

## metadata::GeographicBoundingBox::northBoundLatitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 160 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::northBoundLatitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-633649"></a>

## metadata::GeographicBoundingBox::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 163 · prototype

```
PROJ_DLL GeographicBoundingBoxNNPtr metadata::GeographicBoundingBox::create(double west,double south,double east,double north)
```

Реализация для этой записи пока не установлена.

<a id="sym-633650"></a>

## metadata::GeographicBoundingBox::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 166 · prototype

```
PROJ_INTERNAL bool metadata::GeographicBoundingBox::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633651"></a>

## metadata::GeographicBoundingBox::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 174 · prototype

```
PROJ_INTERNAL bool metadata::GeographicBoundingBox::contains(const GeographicExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633652"></a>

## metadata::GeographicBoundingBox::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 177 · prototype

```
PROJ_INTERNAL bool metadata::GeographicBoundingBox::intersects(const GeographicExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633653"></a>

## metadata::GeographicBoundingBox::intersection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 180 · prototype

```
PROJ_INTERNAL GeographicExtentPtr metadata::GeographicBoundingBox::intersection(const GeographicExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633654"></a>

## metadata::GeographicBoundingBox::GeographicBoundingBox

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 183 · prototype

```
PROJ_INTERNAL metadata::GeographicBoundingBox::GeographicBoundingBox(double west,double south,double east,double north)
```

Реализация для этой записи пока не установлена.

<a id="sym-633655"></a>

## metadata::TemporalExtent::~TemporalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 209 · prototype

```
PROJ_DLL metadata::TemporalExtent::~TemporalExtent()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633656"></a>

## metadata::TemporalExtent::start

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 212 · prototype

```
PROJ_DLL const std::string & metadata::TemporalExtent::start()
```

Реализация для этой записи пока не установлена.

<a id="sym-633657"></a>

## metadata::TemporalExtent::stop

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 213 · prototype

```
PROJ_DLL const std::string & metadata::TemporalExtent::stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-633658"></a>

## metadata::TemporalExtent::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 215 · prototype

```
PROJ_DLL TemporalExtentNNPtr metadata::TemporalExtent::create(const std::string & start,const std::string & stop)
```

Реализация для этой записи пока не установлена.

<a id="sym-633659"></a>

## metadata::TemporalExtent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 219 · prototype

```
PROJ_INTERNAL bool metadata::TemporalExtent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633660"></a>

## metadata::TemporalExtent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 226 · prototype

```
PROJ_DLL bool metadata::TemporalExtent::contains(const TemporalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633661"></a>

## metadata::TemporalExtent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 228 · prototype

```
PROJ_DLL bool metadata::TemporalExtent::intersects(const TemporalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633662"></a>

## metadata::TemporalExtent::TemporalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 231 · prototype

```
PROJ_INTERNAL metadata::TemporalExtent::TemporalExtent(const std::string & start,const std::string & stop)
```

Реализация для этой записи пока не установлена.

<a id="sym-633663"></a>

## metadata::VerticalExtent::~VerticalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 257 · prototype

```
PROJ_DLL metadata::VerticalExtent::~VerticalExtent()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633664"></a>

## metadata::VerticalExtent::minimumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 260 · prototype

```
PROJ_DLL double metadata::VerticalExtent::minimumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-633665"></a>

## metadata::VerticalExtent::maximumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 261 · prototype

```
PROJ_DLL double metadata::VerticalExtent::maximumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-633666"></a>

## metadata::VerticalExtent::unit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 262 · prototype

```
PROJ_DLL common::UnitOfMeasureNNPtr & metadata::VerticalExtent::unit()
```

Реализация для этой записи пока не установлена.

<a id="sym-633667"></a>

## metadata::VerticalExtent::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 265 · prototype

```
PROJ_DLL VerticalExtentNNPtr metadata::VerticalExtent::create(double minimumValue,double maximumValue,const common::UnitOfMeasureNNPtr & unitIn)
```

Вхождение вызова · строки 265–266

```
265 В теле другой функции вызывается create(double minimumValue, double maximumValue, const common::UnitOfMeasureNNPtr &unitIn). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-633668"></a>

## metadata::VerticalExtent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 269 · prototype

```
PROJ_INTERNAL bool metadata::VerticalExtent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633669"></a>

## metadata::VerticalExtent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 276 · prototype

```
PROJ_DLL bool metadata::VerticalExtent::contains(const VerticalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633670"></a>

## metadata::VerticalExtent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 278 · prototype

```
PROJ_DLL bool metadata::VerticalExtent::intersects(const VerticalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633671"></a>

## metadata::VerticalExtent::VerticalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 281 · prototype

```
PROJ_INTERNAL metadata::VerticalExtent::VerticalExtent(double minimumValue,double maximumValue,const common::UnitOfMeasureNNPtr & unitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633672"></a>

## metadata::Extent::Extent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 306 · prototype

```
PROJ_DLL metadata::Extent::Extent(const Extent & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633673"></a>

## metadata::Extent::~Extent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 307 · prototype

```
PROJ_DLL metadata::Extent::~Extent()
```

Реализация для этой записи пока не установлена.

<a id="sym-633674"></a>

## metadata::Extent::description

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 310 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Extent::description()
```

Реализация для этой записи пока не установлена.

<a id="sym-633675"></a>

## metadata::Extent::geographicElements

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 312 · prototype

```
PROJ_DLL const std::vector<GeographicExtentNNPtr> & metadata::Extent::geographicElements()
```

Реализация для этой записи пока не установлена.

<a id="sym-633676"></a>

## metadata::Extent::temporalElements

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 314 · prototype

```
PROJ_DLL const std::vector<TemporalExtentNNPtr> & metadata::Extent::temporalElements()
```

Реализация для этой записи пока не установлена.

<a id="sym-633677"></a>

## metadata::Extent::verticalElements

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 316 · prototype

```
PROJ_DLL const std::vector<VerticalExtentNNPtr> & metadata::Extent::verticalElements()
```

Реализация для этой записи пока не установлена.

<a id="sym-633678"></a>

## metadata::Extent::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 319 · prototype

```
PROJ_DLL ExtentNNPtr metadata::Extent::create(const util::optional<std::string> & descriptionIn,const std::vector<GeographicExtentNNPtr> & geographicElementsIn,const std::vector<VerticalExtentNNPtr> & verticalElementsIn,const std::vector<TemporalExtentNNPtr> & temporalElementsIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633679"></a>

## metadata::Extent::createFromBBOX

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 325 · prototype

```
PROJ_DLL ExtentNNPtr metadata::Extent::createFromBBOX(double west,double south,double east,double north,const util::optional<std::string> & descriptionIn=util::optional<std::string> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-633680"></a>

## metadata::Extent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 330 · prototype

```
PROJ_INTERNAL bool metadata::Extent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633681"></a>

## metadata::Extent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 337 · prototype

```
PROJ_DLL bool metadata::Extent::contains(const ExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633682"></a>

## metadata::Extent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 339 · prototype

```
PROJ_DLL bool metadata::Extent::intersects(const ExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633683"></a>

## metadata::Extent::intersection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 341 · prototype

```
PROJ_DLL ExtentPtr metadata::Extent::intersection(const ExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633684"></a>

## metadata::Extent::Extent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 346 · prototype

```
PROJ_INTERNAL metadata::Extent::Extent()
```

Реализация для этой записи пока не установлена.

<a id="sym-633685"></a>

## metadata::Extent::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 351 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Extent & metadata::Extent::operator =(const Extent & other)
```

Явное объявление · строки 351–351

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633686"></a>

## metadata::Identifier::Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 372 · prototype

```
PROJ_DLL metadata::Identifier::Identifier(const Identifier & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633687"></a>

## metadata::Identifier::~Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 373 · prototype

```
PROJ_DLL metadata::Identifier::~Identifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-633688"></a>

## metadata::Identifier::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 377 · prototype

```
PROJ_DLL IdentifierNNPtr metadata::Identifier::create(const std::string & codeIn=std::string (),const util::PropertyMap & properties=util::PropertyMap ())
```

Реализация для этой записи пока не установлена.

<a id="sym-633689"></a>

## metadata::Identifier::authority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 391 · prototype

```
PROJ_DLL const util::optional<Citation> & metadata::Identifier::authority()
```

Реализация для этой записи пока не установлена.

<a id="sym-633690"></a>

## metadata::Identifier::code

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 392 · prototype

```
PROJ_DLL const std::string & metadata::Identifier::code()
```

Реализация для этой записи пока не установлена.

<a id="sym-633691"></a>

## metadata::Identifier::codeSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 393 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::codeSpace()
```

Реализация для этой записи пока не установлена.

<a id="sym-633692"></a>

## metadata::Identifier::version

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 394 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::version()
```

Реализация для этой записи пока не установлена.

<a id="sym-633693"></a>

## metadata::Identifier::description

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 395 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::description()
```

Реализация для этой записи пока не установлена.

<a id="sym-633694"></a>

## metadata::Identifier::uri

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 396 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::uri()
```

Реализация для этой записи пока не установлена.

<a id="sym-633695"></a>

## metadata::Identifier::isEquivalentName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 398 · prototype

```
PROJ_DLL bool metadata::Identifier::isEquivalentName(const char * a,const char * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-633696"></a>

## metadata::Identifier::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 406 · prototype

```
PROJ_INTERNAL void metadata::Identifier::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633697"></a>

## metadata::Identifier::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 409 · prototype

```
PROJ_INTERNAL void metadata::Identifier::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633698"></a>

## metadata::Identifier::Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 415 · prototype

```
PROJ_INTERNAL metadata::Identifier::Identifier(const std::string & codeIn,const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-633699"></a>

## metadata::Identifier::Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 417 · prototype

```
PROJ_INTERNAL metadata::Identifier::Identifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-633700"></a>

## metadata::Identifier::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 419 · prototype

```
metadata::Identifier::PROJ_FRIEND_OPTIONAL(Identifier)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-633701"></a>

## metadata::Identifier::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 421 · prototype

```
INLINED_MAKE_SHARED Identifier & metadata::Identifier::operator =(const Identifier & other)
```

Явное объявление · строки 421–421

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633702"></a>

## metadata::Identifier::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 423 · prototype

```
metadata::Identifier::PROJ_FRIEND(common::IdentifiedObject)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-633703"></a>

## metadata::Identifier::createFromDescription

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 426 · prototype

```
PROJ_INTERNAL IdentifierNNPtr metadata::Identifier::createFromDescription(const std::string & descriptionIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633704"></a>

## metadata::PositionalAccuracy::~PositionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 449 · prototype

```
PROJ_DLL metadata::PositionalAccuracy::~PositionalAccuracy()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633705"></a>

## metadata::PositionalAccuracy::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 452 · prototype

```
PROJ_DLL const std::string & metadata::PositionalAccuracy::value()
```

Реализация для этой записи пока не установлена.

<a id="sym-633706"></a>

## metadata::PositionalAccuracy::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 454 · prototype

```
PROJ_DLL PositionalAccuracyNNPtr metadata::PositionalAccuracy::create(const std::string & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633707"></a>

## metadata::PositionalAccuracy::PositionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 457 · prototype

```
PROJ_INTERNAL metadata::PositionalAccuracy::PositionalAccuracy(const std::string & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633708"></a>

## metadata::PositionalAccuracy::PositionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 462 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA metadata::PositionalAccuracy::PositionalAccuracy(const PositionalAccuracy & other)
```

Явное объявление · строки 462–462

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633709"></a>

## metadata::PositionalAccuracy::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/metadata.hpp, строка 463 · prototype

```
PositionalAccuracy & metadata::PositionalAccuracy::operator =(const PositionalAccuracy & other)
```

Явное объявление · строки 463–463

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633710"></a>

## dropbox::oxygen::nn::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 96 · function

```
element_type & dropbox::oxygen::nn::operator *() const
```

Границы Ctags · строки 96–96

```
96 Возвращает *ptr
```

<a id="sym-633711"></a>

## dropbox::oxygen::nn::operator ->

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 97 · function

```
element_type * dropbox::oxygen::nn::operator ->() const
```

AST · строки 97–97

```
97 Возвращает &*ptr
```

<a id="sym-633712"></a>

## dropbox::oxygen::nn::operator const PtrType&

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 100 · function

```
dropbox::oxygen::nn::operator const PtrType&() const
```

Границы Ctags · строки 100–100

```
100 Возвращает ptr
```

<a id="sym-633713"></a>

## dropbox::oxygen::nn::operator PtrType&&

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 101 · function

```
dropbox::oxygen::nn::operator PtrType&&()
```

Возвращает результат std::move с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–101

```
101 Возвращает std::move(ptr)
```

<a id="sym-633714"></a>

## dropbox::oxygen::nn::as_nullable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 111 · function

```
const PtrType & dropbox::oxygen::nn::as_nullable() const
```

Границы Ctags · строки 111–111

```
111 Возвращает ptr
```

<a id="sym-633715"></a>

## dropbox::oxygen::nn::as_nullable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 112 · function

```
PtrType && dropbox::oxygen::nn::as_nullable()
```

Возвращает результат std::move с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–112

```
112 Возвращает std::move(ptr)
```

<a id="sym-633716"></a>

## dropbox::oxygen::nn::operator bool

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 118 · prototype

```
dropbox::oxygen::nn::operator bool() const
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633717"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 124 · prototype

```
dropbox::oxygen::nn::nn(std::nullptr_t)
```

Явное объявление · строки 124–124

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633718"></a>

## dropbox::oxygen::nn::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 125 · prototype

```
nn & dropbox::oxygen::nn::operator =(std::nullptr_t)
```

Явное объявление · строки 125–125

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633719"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 126 · prototype

```
dropbox::oxygen::nn::nn(PtrType)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633720"></a>

## dropbox::oxygen::nn::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 127 · prototype

```
nn & dropbox::oxygen::nn::operator =(PtrType)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633721"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 131 · function

```
dropbox::oxygen::nn::nn(i_promise_i_checked_for_null_t,const PtrType & arg)
```

AST · строки 131–132

```
131 Инициализирует — : ptr(arg)
131 Пустое тело функции.
```

<a id="sym-633722"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 133 · function

```
dropbox::oxygen::nn::nn(i_promise_i_checked_for_null_t,PtrType && arg)
```

AST · строки 133–135

```
134 Инициализирует — : ptr(std::move(arg))
134 Пустое тело функции.
```

<a id="sym-633723"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 145 · function

```
dropbox::oxygen::nn::nn(const nn<OtherType> & other)
```

AST · строки 145–146

```
146 Инициализирует — : ptr(other.operator const OtherType &())
146 Пустое тело функции.
```

<a id="sym-633724"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 154 · function

```
dropbox::oxygen::nn::nn(nn<OtherType> && other)
```

AST · строки 154–155

```
155 Инициализирует — : ptr(std::move(other).operator OtherType &&())
155 Пустое тело функции.
```

<a id="sym-633725"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 160 · function

```
dropbox::oxygen::nn::nn(const nn<OtherType> & other)
```

AST · строки 160–160

```
160 Инициализирует — : ptr(other.operator const OtherType &())
160 Пустое тело функции.
```

<a id="sym-633726"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 167 · function

```
dropbox::oxygen::nn::nn(nn<OtherType> && other)
```

AST · строки 167–167

```
167 Инициализирует — : ptr(std::move(other).operator OtherType &&())
167 Пустое тело функции.
```

<a id="sym-633727"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 184 · function

```
dropbox::oxygen::nn::nn(const nn<OtherType> & ownership_ptr,nn<element_type * > target_ptr)
```

AST · строки 184–185

```
185 Инициализирует — : ptr(ownership_ptr.operator const OtherType &(), target_ptr)
185 Пустое тело функции.
```

<a id="sym-633728"></a>

## dropbox::oxygen::nn::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 206 · function

```
element_type * dropbox::oxygen::nn::get() const
```

Возвращает результат ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает ptr.get()
```

<a id="sym-633729"></a>

## dropbox::oxygen::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 217 · function

```
bool dropbox::oxygen::operator ==(const nn<L> & l,const R & r)
```

Результат определяет оператор == для левого операнда l.ptr и правого операнда r.

AST · строки 217–219

```
218 Возвращает l.ptr == r
```

<a id="sym-633730"></a>

## dropbox::oxygen::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 220 · function

```
bool dropbox::oxygen::operator ==(const L & l,const nn<R> & r)
```

Результат определяет оператор == для левого операнда l и правого операнда r.ptr.

AST · строки 220–222

```
221 Возвращает l == r.ptr
```

<a id="sym-633731"></a>

## dropbox::oxygen::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 224 · function

```
bool dropbox::oxygen::operator ==(const nn<L> & l,const nn<R> & r)
```

Результат определяет оператор == для левого операнда l.ptr и правого операнда r.ptr.

AST · строки 224–226

```
225 Возвращает l.ptr == r.ptr
```

<a id="sym-633732"></a>

## dropbox::oxygen::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 227 · function

```
bool dropbox::oxygen::operator <(const nn<L> & l,const R & r)
```

Результат определяет оператор < для левого операнда l.ptr и правого операнда r.

AST · строки 227–229

```
228 Возвращает l.ptr < r
```

<a id="sym-633733"></a>

## dropbox::oxygen::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 230 · function

```
bool dropbox::oxygen::operator <(const L & l,const nn<R> & r)
```

Результат определяет оператор < для левого операнда l и правого операнда r.ptr.

AST · строки 230–232

```
231 Возвращает l < r.ptr
```

<a id="sym-633734"></a>

## dropbox::oxygen::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 234 · function

```
bool dropbox::oxygen::operator <(const nn<L> & l,const nn<R> & r)
```

Результат определяет оператор < для левого операнда l.ptr и правого операнда r.ptr.

AST · строки 234–236

```
235 Возвращает l.ptr < r.ptr
```

<a id="sym-633735"></a>

## dropbox::oxygen::operator <<

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 238 · function

```
std::ostream & dropbox::oxygen::operator <<(std::ostream & os,const nn<T> & p)
```

Границы Ctags · строки 238–240

```
239 Возвращает os << p.ptr
```

<a id="sym-633736"></a>

## dropbox::oxygen::nn_make_unique

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 268 · function

```
nn_unique_ptr<T> dropbox::oxygen::nn_make_unique(Args &&...args)
```

AST · строки 268–272

```
269 Возвращает nn_unique_ptr<T>( i_promise_i_checked_for_null, std::unique_ptr<T>(new T(std::forward<Args>(args)...)))
```

<a id="sym-633737"></a>

## dropbox::oxygen::nn_make_shared

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 275 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_make_shared(Args &&...args)
```

AST · строки 275–278

```
276 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, std::make_shared<T>(std::forward<Args>(args)...))
```

<a id="sym-633738"></a>

## dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 284 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this()
```

AST · строки 284–287

```
285 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, this->shared_from_this())
```

<a id="sym-633739"></a>

## dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 288 · function

```
nn_shared_ptr<const T> dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this() const
```

AST · строки 288–291

```
289 Возвращает nn_shared_ptr<const T>(i_promise_i_checked_for_null, this->shared_from_this())
```

<a id="sym-633740"></a>

## dropbox::oxygen::nn_addr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 294 · function

```
nn<T * > dropbox::oxygen::nn_addr(T & object)
```

AST · строки 294–296

```
295 Возвращает nn<T *>(i_promise_i_checked_for_null, &object)
```

<a id="sym-633741"></a>

## dropbox::oxygen::nn_addr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 298 · function

```
nn<const T * > dropbox::oxygen::nn_addr(const T & object)
```

AST · строки 298–300

```
299 Возвращает nn<const T *>(i_promise_i_checked_for_null, &object)
```

<a id="sym-633742"></a>

## dropbox::oxygen::nn_static_pointer_cast

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 308 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_static_pointer_cast(const nn_shared_ptr<U> & org_ptr)
```

AST · строки 308–314

```
309 Объявляет — auto raw_ptr = static_cast<typename nn_shared_ptr<T>::element_type *>(org_ptr.get());
311 Объявляет — std::shared_ptr<T> nullable_ptr(org_ptr.as_nullable(), raw_ptr);
312 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, std::move(nullable_ptr))
```

<a id="sym-633743"></a>

## dropbox::oxygen::nn_dynamic_pointer_cast

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 317 · function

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

<a id="sym-633744"></a>

## dropbox::oxygen::nn_const_pointer_cast

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 328 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_const_pointer_cast(const nn_shared_ptr<U> & org_ptr)
```

AST · строки 328–334

```
329 Объявляет — auto raw_ptr = const_cast<typename nn_shared_ptr<T>::element_type *>(org_ptr.get());
331 Объявляет — std::shared_ptr<T> nullable_ptr(org_ptr.as_nullable(), raw_ptr);
332 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, std::move(nullable_ptr))
```

<a id="sym-633745"></a>

## std::hash::operator ()

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/nn.hpp, строка 342 · function

```
result_type std::hash::operator ()(const argument_type & obj) const
```

AST · строки 342–344

```
343 Возвращает std::hash<T>{}(obj.as_nullable())
```

<a id="sym-633746"></a>

## util::isOfExactType

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 219 · function

```
bool util::isOfExactType(const ObjectT & o)
```

AST · строки 219–221

```
220 Возвращает typeid(TemplateT).hash_code() == typeid(o).hash_code()
```

<a id="sym-633747"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 229 · function

```
util::optional::optional()
```

AST · строки 229–229

```
229 Инициализирует — : hasVal_(false)
229 Пустое тело функции.
```

<a id="sym-633748"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 230 · function

```
util::optional::optional(const T & val)
```

AST · строки 230–230

```
230 Инициализирует — : hasVal_(true), val_(val)
230 Пустое тело функции.
```

<a id="sym-633749"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 231 · function

```
util::optional::optional(T && val)
```

AST · строки 231–232

```
232 Инициализирует — : hasVal_(true), val_(std::forward<T>(val))
232 Пустое тело функции.
```

<a id="sym-633750"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 234 · prototype

```
util::optional::optional(const optional &)
```

Явное объявление · строки 234–234

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-633751"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 235 · function

```
util::optional::optional(optional && other)
```

AST · строки 235–240

```
236 Инициализирует — : hasVal_(other.hasVal_), // cppcheck-suppress functionStatic val_(std::forward<T>(other.val_))
239 Записывает в other.hasVal_ значение false
```

<a id="sym-633752"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 242 · function

```
optional & util::optional::operator =(const T & val)
```

Границы Ctags · строки 242–246

```
243 Записывает в hasVal_ значение true
244 Записывает в val_ значение val
245 Возвращает *this
```

<a id="sym-633753"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 247 · function

```
optional & util::optional::operator =(T && val)
```

Границы Ctags · строки 247–251

```
248 Записывает в hasVal_ значение true
249 Записывает в val_ значение std::forward<T>(val)
250 Возвращает *this
```

<a id="sym-633754"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 252 · prototype

```
optional & util::optional::operator =(const optional &)
```

Явное объявление · строки 252–252

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-633755"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 253 · function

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

<a id="sym-633756"></a>

## util::optional::operator ->

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 260 · function

```
T * util::optional::operator ->()
```

Применяет унарный оператор & к val_ и возвращает результат.

AST · строки 260–260

```
260 Возвращает &val_
```

<a id="sym-633757"></a>

## util::optional::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 261 · function

```
T & util::optional::operator *()
```

Границы Ctags · строки 261–261

```
261 Возвращает val_
```

<a id="sym-633758"></a>

## util::optional::operator ->

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 266 · function

```
const T * util::optional::operator ->() const
```

Применяет унарный оператор & к val_ и возвращает результат.

AST · строки 266–266

```
266 Возвращает &val_
```

<a id="sym-633759"></a>

## util::optional::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 269 · function

```
const T & util::optional::operator *() const
```

Границы Ctags · строки 269–269

```
269 Возвращает val_
```

<a id="sym-633760"></a>

## util::optional::operator bool

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 272 · function

```
util::optional::operator bool() const
```

Границы Ctags · строки 272–272

```
272 Возвращает hasVal_
```

<a id="sym-633761"></a>

## util::optional::has_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 275 · function

```
bool util::optional::has_value() const
```

AST · строки 275–275

```
275 Возвращает hasVal_
```

<a id="sym-633762"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 295 · function

```
util::BaseObjectNNPtr::BaseObjectNNPtr(const util::nn<std::shared_ptr<T>> & x)
```

AST · строки 295–296

```
296 Инициализирует — : util::nn<BaseObjectPtr>(x)
296 Пустое тело функции.
```

<a id="sym-633763"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 300 · function

```
util::BaseObjectNNPtr::BaseObjectNNPtr(util::nn<std::shared_ptr<T>> && x)
```

AST · строки 300–301

```
301 Инициализирует — : util::nn<BaseObjectPtr>(NN_NO_CHECK(std::move(x.as_nullable())))
301 Пустое тело функции.
```

<a id="sym-633764"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 303 · function

```
util::BaseObjectNNPtr::BaseObjectNNPtr(::dropbox::oxygen::i_promise_i_checked_for_null_t,BaseObjectPtr && arg)
```

AST · строки 303–306

```
305 Инициализирует — : util::nn<BaseObjectPtr>(i_promise_i_checked_for_null, std::move(arg))
306 Пустое тело функции.
```

<a id="sym-633765"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 307 · prototype

```
util::BaseObjectNNPtr::BaseObjectNNPtr(const BaseObjectNNPtr &)
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-633766"></a>

## util::BaseObjectNNPtr::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 308 · prototype

```
BaseObjectNNPtr & util::BaseObjectNNPtr::operator =(const BaseObjectNNPtr &)
```

Явное объявление · строки 308–308

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-633767"></a>

## util::BaseObjectNNPtr::~BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 310 · prototype

```
PROJ_DLL util::BaseObjectNNPtr::~BaseObjectNNPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-633768"></a>

## util::BaseObject::~BaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 322 · prototype

```
PROJ_DLL util::BaseObject::~BaseObject()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633769"></a>

## util::BaseObject::BaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 332 · prototype

```
PROJ_INTERNAL util::BaseObject::BaseObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-633770"></a>

## util::BaseObject::assignSelf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 333 · prototype

```
PROJ_INTERNAL void util::BaseObject::assignSelf(const BaseObjectNNPtr & self)
```

Реализация для этой записи пока не установлена.

<a id="sym-633771"></a>

## util::BaseObject::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 334 · prototype

```
PROJ_INTERNAL BaseObject & util::BaseObject::operator =(BaseObject && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633772"></a>

## util::IComparable::~IComparable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 347 · prototype

```
PROJ_DLL util::IComparable::~IComparable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633773"></a>

## util::IComparable::isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 372 · prototype

```
PROJ_DLL bool util::IComparable::isEquivalentTo(const IComparable * other,Criterion criterion=Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633774"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 405 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(const char * stringValueIn)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-633775"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 408 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(const std::string & stringValueIn)
```

Комментарий исходника

```
constructor to be taken !
cppcheck-suppress noExplicitConstructor
```

<a id="sym-633776"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 410 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(int integerValueIn)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-633777"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 412 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(bool booleanValueIn)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-633778"></a>

## util::BoxedValue::~BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 419 · prototype

```
PROJ_DLL util::BoxedValue::~BoxedValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-633779"></a>

## util::BoxedValue::type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 421 · prototype

```
PROJ_INTERNAL const Type & util::BoxedValue::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633780"></a>

## util::BoxedValue::stringValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 422 · prototype

```
PROJ_INTERNAL const std::string & util::BoxedValue::stringValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633781"></a>

## util::BoxedValue::integerValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 423 · prototype

```
PROJ_INTERNAL int util::BoxedValue::integerValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633782"></a>

## util::BoxedValue::booleanValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 424 · prototype

```
PROJ_INTERNAL bool util::BoxedValue::booleanValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633783"></a>

## util::BoxedValue::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 429 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA BoxedValue & util::BoxedValue::operator =(const BoxedValue &)
```

Явное объявление · строки 429–429

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633784"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 431 · prototype

```
PROJ_INTERNAL util::BoxedValue::BoxedValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-633785"></a>

## util::ArrayOfBaseObject::~ArrayOfBaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 452 · prototype

```
PROJ_DLL util::ArrayOfBaseObject::~ArrayOfBaseObject()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633786"></a>

## util::ArrayOfBaseObject::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 455 · prototype

```
PROJ_DLL void util::ArrayOfBaseObject::add(const BaseObjectNNPtr & obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-633787"></a>

## util::ArrayOfBaseObject::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 457 · prototype

```
PROJ_DLL ArrayOfBaseObjectNNPtr util::ArrayOfBaseObject::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-633788"></a>

## util::ArrayOfBaseObject::end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 463 · prototype

```
std::vector<BaseObjectNNPtr>::const_iterator util::ArrayOfBaseObject::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633789"></a>

## util::ArrayOfBaseObject::empty

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 464 · prototype

```
bool util::ArrayOfBaseObject::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633790"></a>

## util::ArrayOfBaseObject::ArrayOfBaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 468 · prototype

```
util::ArrayOfBaseObject::ArrayOfBaseObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-633791"></a>

## util::ArrayOfBaseObject::ArrayOfBaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 472 · prototype

```
util::ArrayOfBaseObject::ArrayOfBaseObject(const ArrayOfBaseObject & other)
```

Явное объявление · строки 472–472

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-633792"></a>

## util::ArrayOfBaseObject::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 473 · prototype

```
ArrayOfBaseObject & util::ArrayOfBaseObject::operator =(const ArrayOfBaseObject & other)
```

Явное объявление · строки 473–473

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633793"></a>

## util::PropertyMap::PropertyMap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 482 · prototype

```
PROJ_DLL util::PropertyMap::PropertyMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-633794"></a>

## util::PropertyMap::PropertyMap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 484 · prototype

```
PROJ_DLL util::PropertyMap::PropertyMap(const PropertyMap & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633795"></a>

## util::PropertyMap::~PropertyMap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 485 · prototype

```
PROJ_DLL util::PropertyMap::~PropertyMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-633796"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 488 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,const BaseObjectNNPtr & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633797"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 493 · function

```
PropertyMap & util::PropertyMap::set(const std::string & key,const nn_shared_ptr<T> & val)
```

Границы Ctags · строки 493–498

```
495 Возвращает set( key, BaseObjectNNPtr(i_promise_i_checked_for_null, BaseObjectPtr(val.as_nullable(), val.get())))
```

<a id="sym-633798"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 502 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,const char * val)
```

Комментарий исходника

```
needed to avoid the bool constructor to be taken !
```

<a id="sym-633799"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 504 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,const std::string & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633800"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 506 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633801"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 508 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,bool val)
```

Реализация для этой записи пока не установлена.

<a id="sym-633802"></a>

## util::PropertyMap::set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 510 · prototype

```
PROJ_DLL PropertyMap & util::PropertyMap::set(const std::string & key,const std::vector<std::string> & array)
```

Реализация для этой записи пока не установлена.

<a id="sym-633803"></a>

## util::PropertyMap::getStringValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 519 · prototype

```
bool util::PropertyMap::getStringValue(const std::string & key,std::string & outVal) const
```

Комментарий исходника

```
throw(InvalidValueTypeException)
```

<a id="sym-633804"></a>

## util::PropertyMap::getStringValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 520 · prototype

```
bool util::PropertyMap::getStringValue(const std::string & key,optional<std::string> & outVal) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633805"></a>

## util::PropertyMap::unset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 522 · prototype

```
void util::PropertyMap::unset(const std::string & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-633806"></a>

## util::PropertyMap::createAndSetName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 524 · prototype

```
PropertyMap util::PropertyMap::createAndSetName(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-633807"></a>

## util::PropertyMap::createAndSetName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 525 · prototype

```
PropertyMap util::PropertyMap::createAndSetName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-633808"></a>

## util::PropertyMap::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 529 · prototype

```
PropertyMap & util::PropertyMap::operator =(const PropertyMap &)
```

Явное объявление · строки 529–529

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633809"></a>

## util::GenericName::~GenericName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 565 · prototype

```
PROJ_DLL util::GenericName::~GenericName()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633810"></a>

## util::GenericName::scope

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 569 · prototype

```
PROJ_DLL const NameSpacePtr util::GenericName::scope() const
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-633811"></a>

## util::GenericName::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 572 · prototype

```
PROJ_DLL std::string util::GenericName::toString() const
```

Явное объявление · строки 572–572

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-633812"></a>

## util::GenericName::toFullyQualifiedName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 578 · prototype

```
PROJ_DLL GenericNameNNPtr util::GenericName::toFullyQualifiedName() const
```

Явное объявление · строки 578–578

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-633813"></a>

## util::GenericName::GenericName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 581 · prototype

```
util::GenericName::GenericName()
```

Реализация для этой записи пока не установлена.

<a id="sym-633814"></a>

## util::GenericName::GenericName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 582 · prototype

```
util::GenericName::GenericName(const GenericName & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633815"></a>

## util::GenericName::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 586 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GenericName & util::GenericName::operator =(const GenericName & other)
```

Явное объявление · строки 586–586

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633816"></a>

## util::NameSpace::~NameSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 600 · prototype

```
PROJ_DLL util::NameSpace::~NameSpace()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633817"></a>

## util::NameSpace::isGlobal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 603 · prototype

```
PROJ_DLL bool util::NameSpace::isGlobal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633818"></a>

## util::NameSpace::name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 604 · prototype

```
PROJ_DLL const GenericNamePtr & util::NameSpace::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633819"></a>

## util::NameSpace::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 607 · prototype

```
util::NameSpace::PROJ_FRIEND(NameFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-633820"></a>

## util::NameSpace::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 608 · prototype

```
util::NameSpace::PROJ_FRIEND(LocalName)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-633821"></a>

## util::NameSpace::NameSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 609 · prototype

```
util::NameSpace::NameSpace(const GenericNamePtr & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-633822"></a>

## util::NameSpace::NameSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 610 · prototype

```
util::NameSpace::NameSpace(const NameSpace & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633823"></a>

## util::NameSpace::getGlobalFromThis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 611 · prototype

```
NameSpaceNNPtr util::NameSpace::getGlobalFromThis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633824"></a>

## util::NameSpace::separator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 612 · prototype

```
const std::string & util::NameSpace::separator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633825"></a>

## util::NameSpace::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 618 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA NameSpace & util::NameSpace::operator =(const NameSpace & other)
```

Явное объявление · строки 618–618

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633826"></a>

## util::NameSpace::createGLOBAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 620 · prototype

```
NameSpaceNNPtr util::NameSpace::createGLOBAL()
```

Реализация для этой записи пока не установлена.

<a id="sym-633827"></a>

## util::LocalName::~LocalName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 637 · prototype

```
PROJ_DLL util::LocalName::~LocalName()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633828"></a>

## util::LocalName::scope

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 640 · prototype

```
PROJ_DLL const NameSpacePtr util::LocalName::scope() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633829"></a>

## util::LocalName::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 641 · prototype

```
PROJ_DLL std::string util::LocalName::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633830"></a>

## util::LocalName::toFullyQualifiedName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 642 · prototype

```
PROJ_DLL GenericNameNNPtr util::LocalName::toFullyQualifiedName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-633831"></a>

## util::LocalName::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 645 · prototype

```
util::LocalName::PROJ_FRIEND(NameFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-633832"></a>

## util::LocalName::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 646 · prototype

```
util::LocalName::PROJ_FRIEND(NameSpace)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-633833"></a>

## util::LocalName::LocalName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 647 · prototype

```
util::LocalName::LocalName(const std::string & nameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-633834"></a>

## util::LocalName::LocalName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 648 · prototype

```
util::LocalName::LocalName(const LocalName & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633835"></a>

## util::LocalName::LocalName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 649 · prototype

```
util::LocalName::LocalName(const NameSpacePtr & ns,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-633836"></a>

## util::LocalName::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 654 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA LocalName & util::LocalName::operator =(const LocalName & other)
```

Явное объявление · строки 654–654

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-633837"></a>

## util::NameFactory::createNameSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 668 · prototype

```
PROJ_DLL NameSpaceNNPtr util::NameFactory::createNameSpace(const GenericNameNNPtr & name,const PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-633838"></a>

## util::NameFactory::createLocalName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 670 · prototype

```
PROJ_DLL LocalNameNNPtr util::NameFactory::createLocalName(const NameSpacePtr & scope,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-633839"></a>

## util::NameFactory::createGenericName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 673 · prototype

```
PROJ_DLL GenericNameNNPtr util::NameFactory::createGenericName(const NameSpacePtr & scope,const std::vector<std::string> & parsedNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-633840"></a>

## util::CodeList::~CodeList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 684 · prototype

```
PROJ_DLL util::CodeList::~CodeList()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633841"></a>

## util::CodeList::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 689 · function

```
const std::string & util::CodeList::toString()
```

Границы Ctags · строки 689–689

```
689 Возвращает name_
```

<a id="sym-633842"></a>

## util::CodeList::operator std::string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 692 · function

```
util::CodeList::operator std::string()
```

Возвращает результат toString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 692–692

```
692 Возвращает toString()
```

<a id="sym-633843"></a>

## util::CodeList::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 695 · function

```
bool util::CodeList::operator ==(const CodeList & other)
```

Результат определяет оператор == для левого операнда name_ и правого операнда other.name_.

AST · строки 695–697

```
696 Возвращает name_ == other.name_
```

<a id="sym-633844"></a>

## util::CodeList::operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 698 · function

```
bool util::CodeList::operator !=(const CodeList & other)
```

Результат определяет оператор != для левого операнда name_ и правого операнда other.name_.

AST · строки 698–700

```
699 Возвращает name_ != other.name_
```

<a id="sym-633845"></a>

## util::CodeList::CodeList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 703 · function

```
util::CodeList::CodeList(const std::string & nameIn)
```

AST · строки 703–703

```
703 Инициализирует — : name_(nameIn)
703 Пустое тело функции.
```

<a id="sym-633846"></a>

## util::CodeList::CodeList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 704 · prototype

```
util::CodeList::CodeList(const CodeList &)
```

Явное объявление · строки 704–704

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-633847"></a>

## util::CodeList::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 705 · prototype

```
CodeList & util::CodeList::operator =(const CodeList & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633848"></a>

## util::Exception::Exception

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 720 · prototype

```
PROJ_INTERNAL util::Exception::Exception(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633849"></a>

## util::Exception::Exception

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 721 · prototype

```
PROJ_INTERNAL util::Exception::Exception(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-633850"></a>

## util::Exception::Exception

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 722 · prototype

```
PROJ_DLL util::Exception::Exception(const Exception & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633851"></a>

## util::Exception::~Exception

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 723 · prototype

```
PROJ_DLL util::Exception::~Exception()
```

Реализация для этой записи пока не установлена.

<a id="sym-633852"></a>

## util::Exception::what

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 725 · prototype

```
PROJ_DLL const char * util::Exception::what() const
```

Комментарий исходника

```
! @endcond
```

<a id="sym-633853"></a>

## util::InvalidValueTypeException::InvalidValueTypeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 736 · prototype

```
PROJ_INTERNAL util::InvalidValueTypeException::InvalidValueTypeException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633854"></a>

## util::InvalidValueTypeException::InvalidValueTypeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 737 · prototype

```
PROJ_INTERNAL util::InvalidValueTypeException::InvalidValueTypeException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-633855"></a>

## util::InvalidValueTypeException::InvalidValueTypeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 739 · prototype

```
PROJ_DLL util::InvalidValueTypeException::InvalidValueTypeException(const InvalidValueTypeException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633856"></a>

## util::InvalidValueTypeException::~InvalidValueTypeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 740 · prototype

```
PROJ_DLL util::InvalidValueTypeException::~InvalidValueTypeException()
```

Реализация для этой записи пока не установлена.

<a id="sym-633857"></a>

## util::UnsupportedOperationException::UnsupportedOperationException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 752 · prototype

```
PROJ_INTERNAL util::UnsupportedOperationException::UnsupportedOperationException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-633858"></a>

## util::UnsupportedOperationException::UnsupportedOperationException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 753 · prototype

```
PROJ_INTERNAL util::UnsupportedOperationException::UnsupportedOperationException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-633859"></a>

## util::UnsupportedOperationException::UnsupportedOperationException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 756 · prototype

```
PROJ_DLL util::UnsupportedOperationException::UnsupportedOperationException(const UnsupportedOperationException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-633860"></a>

## util::UnsupportedOperationException::~UnsupportedOperationException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/util.hpp, строка 757 · prototype

```
PROJ_DLL util::UnsupportedOperationException::~UnsupportedOperationException()
```

Реализация для этой записи пока не установлена.

<a id="sym-633861"></a>

## proj_create_cs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 93 · prototype

```
PJ PROJ_DLL * proj_create_cs(PJ_CONTEXT * ctx,PJ_COORDINATE_SYSTEM_TYPE type,int axis_count,const PJ_AXIS_DESCRIPTION * axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-633862"></a>

## proj_create_cartesian_2D_cs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 113 · prototype

```
PJ PROJ_DLL * proj_create_cartesian_2D_cs(PJ_CONTEXT * ctx,PJ_CARTESIAN_CS_2D_TYPE type,const char * unit_name,double unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633863"></a>

## proj_create_ellipsoidal_2D_cs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 128 · prototype

```
PJ PROJ_DLL * proj_create_ellipsoidal_2D_cs(PJ_CONTEXT * ctx,PJ_ELLIPSOIDAL_CS_2D_TYPE type,const char * unit_name,double unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633864"></a>

## proj_create_ellipsoidal_3D_cs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 142 · prototype

```
PJ PROJ_DLL * proj_create_ellipsoidal_3D_cs(PJ_CONTEXT * ctx,PJ_ELLIPSOIDAL_CS_3D_TYPE type,const char * horizontal_angular_unit_name,double horizontal_angular_unit_conv_factor,const char * vertical_linear_unit_name,double vertical_linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633865"></a>

## proj_query_geodetic_crs_from_datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 149 · prototype

```
PJ_OBJ_LIST PROJ_DLL * proj_query_geodetic_crs_from_datum(PJ_CONTEXT * ctx,const char * crs_auth_name,const char * datum_auth_name,const char * datum_code,const char * crs_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-633866"></a>

## proj_create_geographic_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 156 · prototype

```
PJ PROJ_DLL * proj_create_geographic_crs(PJ_CONTEXT * ctx,const char * crs_name,const char * datum_name,const char * ellps_name,double semi_major_metre,double inv_flattening,const char * prime_meridian_name,double prime_meridian_offset,const char * pm_angular_units,double pm_units_conv,PJ * ellipsoidal_cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633867"></a>

## proj_create_geographic_crs_from_datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 168 · prototype

```
PJ PROJ_DLL * proj_create_geographic_crs_from_datum(PJ_CONTEXT * ctx,const char * crs_name,PJ * datum_or_datum_ensemble,PJ * ellipsoidal_cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633868"></a>

## proj_create_geocentric_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 174 · prototype

```
PJ PROJ_DLL * proj_create_geocentric_crs(PJ_CONTEXT * ctx,const char * crs_name,const char * datum_name,const char * ellps_name,double semi_major_metre,double inv_flattening,const char * prime_meridian_name,double prime_meridian_offset,const char * angular_units,double angular_units_conv,const char * linear_units,double linear_units_conv)
```

Реализация для этой записи пока не установлена.

<a id="sym-633869"></a>

## proj_create_geocentric_crs_from_datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 187 · prototype

```
PJ PROJ_DLL * proj_create_geocentric_crs_from_datum(PJ_CONTEXT * ctx,const char * crs_name,const PJ * datum_or_datum_ensemble,const char * linear_units,double linear_units_conv)
```

Реализация для этой записи пока не установлена.

<a id="sym-633870"></a>

## proj_create_derived_geographic_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 194 · prototype

```
PJ PROJ_DLL * proj_create_derived_geographic_crs(PJ_CONTEXT * ctx,const char * crs_name,const PJ * base_geographic_crs,const PJ * conversion,const PJ * ellipsoidal_cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633871"></a>

## proj_is_derived_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 201 · prototype

```
int PROJ_DLL proj_is_derived_crs(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633872"></a>

## proj_alter_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 204 · prototype

```
PJ PROJ_DLL * proj_alter_name(PJ_CONTEXT * ctx,const PJ * obj,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-633873"></a>

## proj_alter_id

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 207 · prototype

```
PJ PROJ_DLL * proj_alter_id(PJ_CONTEXT * ctx,const PJ * obj,const char * auth_name,const char * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-633874"></a>

## proj_crs_alter_geodetic_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 212 · prototype

```
PJ PROJ_DLL * proj_crs_alter_geodetic_crs(PJ_CONTEXT * ctx,const PJ * obj,const PJ * new_geod_crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633875"></a>

## proj_crs_alter_cs_angular_unit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 216 · prototype

```
PJ PROJ_DLL * proj_crs_alter_cs_angular_unit(PJ_CONTEXT * ctx,const PJ * obj,const char * angular_units,double angular_units_conv,const char * unit_auth_name,const char * unit_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-633876"></a>

## proj_crs_alter_cs_linear_unit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 223 · prototype

```
PJ PROJ_DLL * proj_crs_alter_cs_linear_unit(PJ_CONTEXT * ctx,const PJ * obj,const char * linear_units,double linear_units_conv,const char * unit_auth_name,const char * unit_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-633877"></a>

## proj_crs_alter_parameters_linear_unit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 230 · prototype

```
PJ PROJ_DLL * proj_crs_alter_parameters_linear_unit(PJ_CONTEXT * ctx,const PJ * obj,const char * linear_units,double linear_units_conv,const char * unit_auth_name,const char * unit_code,int convert_to_new_unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-633878"></a>

## proj_crs_promote_to_3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 239 · prototype

```
PJ PROJ_DLL * proj_crs_promote_to_3D(PJ_CONTEXT * ctx,const char * crs_3D_name,const PJ * crs_2D)
```

Реализация для этой записи пока не установлена.

<a id="sym-633879"></a>

## proj_crs_create_projected_3D_crs_from_2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 243 · prototype

```
PJ PROJ_DLL * proj_crs_create_projected_3D_crs_from_2D(PJ_CONTEXT * ctx,const char * crs_name,const PJ * projected_2D_crs,const PJ * geog_3D_crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633880"></a>

## proj_crs_demote_to_2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 248 · prototype

```
PJ PROJ_DLL * proj_crs_demote_to_2D(PJ_CONTEXT * ctx,const char * crs_2D_name,const PJ * crs_3D)
```

Реализация для этой записи пока не установлена.

<a id="sym-633881"></a>

## proj_create_engineering_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 252 · prototype

```
PJ PROJ_DLL * proj_create_engineering_crs(PJ_CONTEXT * ctx,const char * crsName)
```

Реализация для этой записи пока не установлена.

<a id="sym-633882"></a>

## proj_create_vertical_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 255 · prototype

```
PJ PROJ_DLL * proj_create_vertical_crs(PJ_CONTEXT * ctx,const char * crs_name,const char * datum_name,const char * linear_units,double linear_units_conv)
```

Реализация для этой записи пока не установлена.

<a id="sym-633883"></a>

## proj_create_vertical_crs_ex

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 261 · prototype

```
PJ PROJ_DLL * proj_create_vertical_crs_ex(PJ_CONTEXT * ctx,const char * crs_name,const char * datum_name,const char * datum_auth_name,const char * datum_code,const char * linear_units,double linear_units_conv,const char * geoid_model_name,const char * geoid_model_auth_name,const char * geoid_model_code,const PJ * geoid_geog_crs,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-633884"></a>

## proj_create_compound_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 274 · prototype

```
PJ PROJ_DLL * proj_create_compound_crs(PJ_CONTEXT * ctx,const char * crs_name,PJ * horiz_crs,PJ * vert_crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-633885"></a>

## proj_create_conversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 298 · prototype

```
PJ PROJ_DLL * proj_create_conversion(PJ_CONTEXT * ctx,const char * name,const char * auth_name,const char * code,const char * method_name,const char * method_auth_name,const char * method_code,int param_count,const PJ_PARAM_DESCRIPTION * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-633886"></a>

## proj_create_transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 308 · prototype

```
PJ PROJ_DLL * proj_create_transformation(PJ_CONTEXT * ctx,const char * name,const char * auth_name,const char * code,PJ * source_crs,PJ * target_crs,PJ * interpolation_crs,const char * method_name,const char * method_auth_name,const char * method_code,int param_count,const PJ_PARAM_DESCRIPTION * params,double accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-633887"></a>

## proj_convert_conversion_to_other_method

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 323 · prototype

```
PJ PROJ_DLL * proj_convert_conversion_to_other_method(PJ_CONTEXT * ctx,const PJ * conversion,int new_method_epsg_code,const char * new_method_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-633888"></a>

## proj_create_projected_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 328 · prototype

```
PJ PROJ_DLL * proj_create_projected_crs(PJ_CONTEXT * ctx,const char * crs_name,const PJ * geodetic_crs,const PJ * conversion,const PJ * coordinate_system)
```

Реализация для этой записи пока не установлена.

<a id="sym-633889"></a>

## proj_crs_create_bound_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 334 · prototype

```
PJ PROJ_DLL * proj_crs_create_bound_crs(PJ_CONTEXT * ctx,const PJ * base_crs,const PJ * hub_crs,const PJ * transformation)
```

Реализация для этой записи пока не установлена.

<a id="sym-633890"></a>

## proj_crs_create_bound_crs_to_WGS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 339 · prototype

```
PJ PROJ_DLL * proj_crs_create_bound_crs_to_WGS84(PJ_CONTEXT * ctx,const PJ * crs,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-633891"></a>

## proj_crs_create_bound_vertical_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 343 · prototype

```
PJ PROJ_DLL * proj_crs_create_bound_vertical_crs(PJ_CONTEXT * ctx,const PJ * vert_crs,const PJ * hub_geographic_3D_crs,const char * grid_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-633892"></a>

## proj_create_conversion_utm

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 349 · prototype

```
PJ PROJ_DLL * proj_create_conversion_utm(PJ_CONTEXT * ctx,int zone,int north)
```

Комментарий исходника

```
BEGIN: Generated by scripts/create_c_api_projections.py
```

<a id="sym-633893"></a>

## proj_create_conversion_transverse_mercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 354 · prototype

```
PJ PROJ_DLL * proj_create_conversion_transverse_mercator(PJ_CONTEXT * ctx,double center_lat,double center_long,double scale,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633894"></a>

## proj_create_conversion_gauss_schreiber_transverse_mercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 364 · prototype

```
PJ PROJ_DLL * proj_create_conversion_gauss_schreiber_transverse_mercator(PJ_CONTEXT * ctx,double center_lat,double center_long,double scale,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633895"></a>

## proj_create_conversion_transverse_mercator_south_oriented

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 374 · prototype

```
PJ PROJ_DLL * proj_create_conversion_transverse_mercator_south_oriented(PJ_CONTEXT * ctx,double center_lat,double center_long,double scale,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633896"></a>

## proj_create_conversion_two_point_equidistant

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 384 · prototype

```
PJ PROJ_DLL * proj_create_conversion_two_point_equidistant(PJ_CONTEXT * ctx,double latitude_first_point,double longitude_first_point,double latitude_second_point,double longitude_secon_point,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633897"></a>

## proj_create_conversion_tunisia_mapping_grid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 395 · prototype

```
PJ PROJ_DLL * proj_create_conversion_tunisia_mapping_grid(PJ_CONTEXT * ctx,double center_lat,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633898"></a>

## proj_create_conversion_albers_equal_area

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 404 · prototype

```
PJ PROJ_DLL * proj_create_conversion_albers_equal_area(PJ_CONTEXT * ctx,double latitude_false_origin,double longitude_false_origin,double latitude_first_parallel,double latitude_second_parallel,double easting_false_origin,double northing_false_origin,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633899"></a>

## proj_create_conversion_lambert_conic_conformal_1sp

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 415 · prototype

```
PJ PROJ_DLL * proj_create_conversion_lambert_conic_conformal_1sp(PJ_CONTEXT * ctx,double center_lat,double center_long,double scale,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633900"></a>

## proj_create_conversion_lambert_conic_conformal_2sp

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 425 · prototype

```
PJ PROJ_DLL * proj_create_conversion_lambert_conic_conformal_2sp(PJ_CONTEXT * ctx,double latitude_false_origin,double longitude_false_origin,double latitude_first_parallel,double latitude_second_parallel,double easting_false_origin,double northing_false_origin,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633901"></a>

## proj_create_conversion_lambert_conic_conformal_2sp_michigan

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 436 · prototype

```
PJ PROJ_DLL * proj_create_conversion_lambert_conic_conformal_2sp_michigan(PJ_CONTEXT * ctx,double latitude_false_origin,double longitude_false_origin,double latitude_first_parallel,double latitude_second_parallel,double easting_false_origin,double northing_false_origin,double ellipsoid_scaling_factor,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633902"></a>

## proj_create_conversion_lambert_conic_conformal_2sp_belgium

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 448 · prototype

```
PJ PROJ_DLL * proj_create_conversion_lambert_conic_conformal_2sp_belgium(PJ_CONTEXT * ctx,double latitude_false_origin,double longitude_false_origin,double latitude_first_parallel,double latitude_second_parallel,double easting_false_origin,double northing_false_origin,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633903"></a>

## proj_create_conversion_azimuthal_equidistant

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 459 · prototype

```
PJ PROJ_DLL * proj_create_conversion_azimuthal_equidistant(PJ_CONTEXT * ctx,double latitude_nat_origin,double longitude_nat_origin,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633904"></a>

## proj_create_conversion_guam_projection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 468 · prototype

```
PJ PROJ_DLL * proj_create_conversion_guam_projection(PJ_CONTEXT * ctx,double latitude_nat_origin,double longitude_nat_origin,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633905"></a>

## proj_create_conversion_bonne

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 477 · prototype

```
PJ PROJ_DLL * proj_create_conversion_bonne(PJ_CONTEXT * ctx,double latitude_nat_origin,double longitude_nat_origin,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633906"></a>

## proj_create_conversion_lambert_cylindrical_equal_area_spherical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 486 · prototype

```
PJ PROJ_DLL * proj_create_conversion_lambert_cylindrical_equal_area_spherical(PJ_CONTEXT * ctx,double latitude_first_parallel,double longitude_nat_origin,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633907"></a>

## proj_create_conversion_lambert_cylindrical_equal_area

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 495 · prototype

```
PJ PROJ_DLL * proj_create_conversion_lambert_cylindrical_equal_area(PJ_CONTEXT * ctx,double latitude_first_parallel,double longitude_nat_origin,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633908"></a>

## proj_create_conversion_cassini_soldner

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 504 · prototype

```
PJ PROJ_DLL * proj_create_conversion_cassini_soldner(PJ_CONTEXT * ctx,double center_lat,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633909"></a>

## proj_create_conversion_equidistant_conic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 513 · prototype

```
PJ PROJ_DLL * proj_create_conversion_equidistant_conic(PJ_CONTEXT * ctx,double center_lat,double center_long,double latitude_first_parallel,double latitude_second_parallel,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633910"></a>

## proj_create_conversion_eckert_i

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 524 · prototype

```
PJ PROJ_DLL * proj_create_conversion_eckert_i(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633911"></a>

## proj_create_conversion_eckert_ii

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 532 · prototype

```
PJ PROJ_DLL * proj_create_conversion_eckert_ii(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633912"></a>

## proj_create_conversion_eckert_iii

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 540 · prototype

```
PJ PROJ_DLL * proj_create_conversion_eckert_iii(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633913"></a>

## proj_create_conversion_eckert_iv

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 548 · prototype

```
PJ PROJ_DLL * proj_create_conversion_eckert_iv(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633914"></a>

## proj_create_conversion_eckert_v

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 556 · prototype

```
PJ PROJ_DLL * proj_create_conversion_eckert_v(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633915"></a>

## proj_create_conversion_eckert_vi

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 564 · prototype

```
PJ PROJ_DLL * proj_create_conversion_eckert_vi(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633916"></a>

## proj_create_conversion_equidistant_cylindrical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 572 · prototype

```
PJ PROJ_DLL * proj_create_conversion_equidistant_cylindrical(PJ_CONTEXT * ctx,double latitude_first_parallel,double longitude_nat_origin,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633917"></a>

## proj_create_conversion_equidistant_cylindrical_spherical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 581 · prototype

```
PJ PROJ_DLL * proj_create_conversion_equidistant_cylindrical_spherical(PJ_CONTEXT * ctx,double latitude_first_parallel,double longitude_nat_origin,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633918"></a>

## proj_create_conversion_gall

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 590 · prototype

```
PJ PROJ_DLL * proj_create_conversion_gall(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633919"></a>

## proj_create_conversion_goode_homolosine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 598 · prototype

```
PJ PROJ_DLL * proj_create_conversion_goode_homolosine(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633920"></a>

## proj_create_conversion_interrupted_goode_homolosine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 606 · prototype

```
PJ PROJ_DLL * proj_create_conversion_interrupted_goode_homolosine(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633921"></a>

## proj_create_conversion_geostationary_satellite_sweep_x

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 614 · prototype

```
PJ PROJ_DLL * proj_create_conversion_geostationary_satellite_sweep_x(PJ_CONTEXT * ctx,double center_long,double height,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633922"></a>

## proj_create_conversion_geostationary_satellite_sweep_y

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 623 · prototype

```
PJ PROJ_DLL * proj_create_conversion_geostationary_satellite_sweep_y(PJ_CONTEXT * ctx,double center_long,double height,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633923"></a>

## proj_create_conversion_gnomonic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 632 · prototype

```
PJ PROJ_DLL * proj_create_conversion_gnomonic(PJ_CONTEXT * ctx,double center_lat,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633924"></a>

## proj_create_conversion_hotine_oblique_mercator_variant_a

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 641 · prototype

```
PJ PROJ_DLL * proj_create_conversion_hotine_oblique_mercator_variant_a(PJ_CONTEXT * ctx,double latitude_projection_centre,double longitude_projection_centre,double azimuth_initial_line,double angle_from_rectified_to_skrew_grid,double scale,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633925"></a>

## proj_create_conversion_hotine_oblique_mercator_variant_b

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 653 · prototype

```
PJ PROJ_DLL * proj_create_conversion_hotine_oblique_mercator_variant_b(PJ_CONTEXT * ctx,double latitude_projection_centre,double longitude_projection_centre,double azimuth_initial_line,double angle_from_rectified_to_skrew_grid,double scale,double easting_projection_centre,double northing_projection_centre,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633926"></a>

## proj_create_conversion_hotine_oblique_mercator_two_point_natural_origin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 665 · prototype

```
PJ PROJ_DLL * proj_create_conversion_hotine_oblique_mercator_two_point_natural_origin(PJ_CONTEXT * ctx,double latitude_projection_centre,double latitude_point1,double longitude_point1,double latitude_point2,double longitude_point2,double scale,double easting_projection_centre,double northing_projection_centre,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633927"></a>

## proj_create_conversion_laborde_oblique_mercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 678 · prototype

```
PJ PROJ_DLL * proj_create_conversion_laborde_oblique_mercator(PJ_CONTEXT * ctx,double latitude_projection_centre,double longitude_projection_centre,double azimuth_initial_line,double scale,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633928"></a>

## proj_create_conversion_international_map_world_polyconic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 689 · prototype

```
PJ PROJ_DLL * proj_create_conversion_international_map_world_polyconic(PJ_CONTEXT * ctx,double center_long,double latitude_first_parallel,double latitude_second_parallel,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633929"></a>

## proj_create_conversion_krovak_north_oriented

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 699 · prototype

```
PJ PROJ_DLL * proj_create_conversion_krovak_north_oriented(PJ_CONTEXT * ctx,double latitude_projection_centre,double longitude_of_origin,double colatitude_cone_axis,double latitude_pseudo_standard_parallel,double scale_factor_pseudo_standard_parallel,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633930"></a>

## proj_create_conversion_krovak

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 711 · prototype

```
PJ PROJ_DLL * proj_create_conversion_krovak(PJ_CONTEXT * ctx,double latitude_projection_centre,double longitude_of_origin,double colatitude_cone_axis,double latitude_pseudo_standard_parallel,double scale_factor_pseudo_standard_parallel,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633931"></a>

## proj_create_conversion_lambert_azimuthal_equal_area

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 723 · prototype

```
PJ PROJ_DLL * proj_create_conversion_lambert_azimuthal_equal_area(PJ_CONTEXT * ctx,double latitude_nat_origin,double longitude_nat_origin,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633932"></a>

## proj_create_conversion_miller_cylindrical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 732 · prototype

```
PJ PROJ_DLL * proj_create_conversion_miller_cylindrical(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633933"></a>

## proj_create_conversion_mercator_variant_a

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 740 · prototype

```
PJ PROJ_DLL * proj_create_conversion_mercator_variant_a(PJ_CONTEXT * ctx,double center_lat,double center_long,double scale,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633934"></a>

## proj_create_conversion_mercator_variant_b

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 750 · prototype

```
PJ PROJ_DLL * proj_create_conversion_mercator_variant_b(PJ_CONTEXT * ctx,double latitude_first_parallel,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633935"></a>

## proj_create_conversion_popular_visualisation_pseudo_mercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 759 · prototype

```
PJ PROJ_DLL * proj_create_conversion_popular_visualisation_pseudo_mercator(PJ_CONTEXT * ctx,double center_lat,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633936"></a>

## proj_create_conversion_mollweide

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 768 · prototype

```
PJ PROJ_DLL * proj_create_conversion_mollweide(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633937"></a>

## proj_create_conversion_new_zealand_mapping_grid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 776 · prototype

```
PJ PROJ_DLL * proj_create_conversion_new_zealand_mapping_grid(PJ_CONTEXT * ctx,double center_lat,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633938"></a>

## proj_create_conversion_oblique_stereographic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 785 · prototype

```
PJ PROJ_DLL * proj_create_conversion_oblique_stereographic(PJ_CONTEXT * ctx,double center_lat,double center_long,double scale,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633939"></a>

## proj_create_conversion_orthographic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 795 · prototype

```
PJ PROJ_DLL * proj_create_conversion_orthographic(PJ_CONTEXT * ctx,double center_lat,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633940"></a>

## proj_create_conversion_american_polyconic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 804 · prototype

```
PJ PROJ_DLL * proj_create_conversion_american_polyconic(PJ_CONTEXT * ctx,double center_lat,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633941"></a>

## proj_create_conversion_polar_stereographic_variant_a

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 813 · prototype

```
PJ PROJ_DLL * proj_create_conversion_polar_stereographic_variant_a(PJ_CONTEXT * ctx,double center_lat,double center_long,double scale,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633942"></a>

## proj_create_conversion_polar_stereographic_variant_b

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 823 · prototype

```
PJ PROJ_DLL * proj_create_conversion_polar_stereographic_variant_b(PJ_CONTEXT * ctx,double latitude_standard_parallel,double longitude_of_origin,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633943"></a>

## proj_create_conversion_robinson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 832 · prototype

```
PJ PROJ_DLL * proj_create_conversion_robinson(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633944"></a>

## proj_create_conversion_sinusoidal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 840 · prototype

```
PJ PROJ_DLL * proj_create_conversion_sinusoidal(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633945"></a>

## proj_create_conversion_stereographic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 848 · prototype

```
PJ PROJ_DLL * proj_create_conversion_stereographic(PJ_CONTEXT * ctx,double center_lat,double center_long,double scale,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633946"></a>

## proj_create_conversion_van_der_grinten

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 858 · prototype

```
PJ PROJ_DLL * proj_create_conversion_van_der_grinten(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633947"></a>

## proj_create_conversion_wagner_i

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 866 · prototype

```
PJ PROJ_DLL * proj_create_conversion_wagner_i(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633948"></a>

## proj_create_conversion_wagner_ii

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 874 · prototype

```
PJ PROJ_DLL * proj_create_conversion_wagner_ii(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633949"></a>

## proj_create_conversion_wagner_iii

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 882 · prototype

```
PJ PROJ_DLL * proj_create_conversion_wagner_iii(PJ_CONTEXT * ctx,double latitude_true_scale,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633950"></a>

## proj_create_conversion_wagner_iv

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 891 · prototype

```
PJ PROJ_DLL * proj_create_conversion_wagner_iv(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633951"></a>

## proj_create_conversion_wagner_v

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 899 · prototype

```
PJ PROJ_DLL * proj_create_conversion_wagner_v(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633952"></a>

## proj_create_conversion_wagner_vi

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 907 · prototype

```
PJ PROJ_DLL * proj_create_conversion_wagner_vi(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633953"></a>

## proj_create_conversion_wagner_vii

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 915 · prototype

```
PJ PROJ_DLL * proj_create_conversion_wagner_vii(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633954"></a>

## proj_create_conversion_quadrilateralized_spherical_cube

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 923 · prototype

```
PJ PROJ_DLL * proj_create_conversion_quadrilateralized_spherical_cube(PJ_CONTEXT * ctx,double center_lat,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633955"></a>

## proj_create_conversion_spherical_cross_track_height

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 932 · prototype

```
PJ PROJ_DLL * proj_create_conversion_spherical_cross_track_height(PJ_CONTEXT * ctx,double peg_point_lat,double peg_point_long,double peg_point_heading,double peg_point_height,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633956"></a>

## proj_create_conversion_equal_earth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 941 · prototype

```
PJ PROJ_DLL * proj_create_conversion_equal_earth(PJ_CONTEXT * ctx,double center_long,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633957"></a>

## proj_create_conversion_vertical_perspective

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 949 · prototype

```
PJ PROJ_DLL * proj_create_conversion_vertical_perspective(PJ_CONTEXT * ctx,double topo_origin_lat,double topo_origin_long,double topo_origin_height,double view_point_height,double false_easting,double false_northing,const char * ang_unit_name,double ang_unit_conv_factor,const char * linear_unit_name,double linear_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633958"></a>

## proj_create_conversion_pole_rotation_grib_convention

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 960 · prototype

```
PJ PROJ_DLL * proj_create_conversion_pole_rotation_grib_convention(PJ_CONTEXT * ctx,double south_pole_lat_in_unrotated_crs,double south_pole_long_in_unrotated_crs,double axis_rotation,const char * ang_unit_name,double ang_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633959"></a>

## proj_create_conversion_pole_rotation_netcdf_cf_convention

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj_experimental.h, строка 967 · prototype

```
PJ PROJ_DLL * proj_create_conversion_pole_rotation_netcdf_cf_convention(PJ_CONTEXT * ctx,double grid_north_pole_latitude,double grid_north_pole_longitude,double north_pole_grid_longitude,const char * ang_unit_name,double ang_unit_conv_factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-633960"></a>

## sqlite3_libversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 187 · prototype

```
SQLITE_API const char * sqlite3_libversion(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-633961"></a>

## sqlite3_sourceid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 188 · prototype

```
SQLITE_API const char * sqlite3_sourceid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-633962"></a>

## sqlite3_libversion_number

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 189 · prototype

```
SQLITE_API int sqlite3_libversion_number(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-633963"></a>

## sqlite3_compileoption_used

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 214 · prototype

```
SQLITE_API int sqlite3_compileoption_used(const char * zOptName)
```

[Одноимённые определения макроса](macros.md#macro-2350)

<a id="sym-633964"></a>

## sqlite3_compileoption_get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 215 · prototype

```
SQLITE_API const char * sqlite3_compileoption_get(int N)
```

[Одноимённые определения макроса](macros.md#macro-2349)

<a id="sym-633965"></a>

## sqlite3_threadsafe

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 257 · prototype

```
SQLITE_API int sqlite3_threadsafe(void)
```

Комментарий исходника

```
* CAPI3REF: Test To See If The Library Is Threadsafe
*
* ^The sqlite3_threadsafe() function returns zero if and only if
* SQLite was compiled with mutexing code omitted due to the
* [SQLITE_THREADSAFE] compile-time option being set to 0.
*
* SQLite can be compiled with or without mutexes.  When
* the [SQLITE_THREADSAFE] C preprocessor macro is 1 or 2, mutexes
* are enabled and SQLite is threadsafe.  When the
* [SQLITE_THREADSAFE] macro is 0,
* the mutexes are omitted.  Without the mutexes, it is not safe
* to use SQLite concurrently from more than one thread.
*
* Enabling mutexes incurs a measurable performance penalty.
* So if speed is of utmost importance, it makes sense to disable
* the mutexes.  But for maximum safety, mutexes should be enabled.
* ^The default behavior is for mutexes to be enabled.
*
* This interface can be used by an application to make sure that the
* version of SQLite that it is linking against was compiled with
* the desired setting of the [SQLITE_THREADSAFE] macro.
*
* This interface only reports on the compile-time mutex setting
* of the [SQLITE_THREADSAFE] flag.  If SQLite is compiled with
* SQLITE_THREADSAFE=1 or =2 then mutexes are enabled by default but
* can be fully or partially disabled using a call to [sqlite3_config()]
* with the verbs [SQLITE_CONFIG_SINGLETHREAD], [SQLITE_CONFIG_MULTITHREAD],
* or [SQLITE_CONFIG_SERIALIZED].  ^(The return value of the
* sqlite3_threadsafe() function shows only the compile-time setting of
* thread safety, not any run-time changes to that setting made by
* sqlite3_config(). In other words, the return value from sqlite3_threadsafe()
* is unchanged by calls to sqlite3_config().)^
*
* See the [threading mode] documentation for additional information.
```

<a id="sym-633966"></a>

## sqlite3_close

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 354 · prototype

```
SQLITE_API int sqlite3_close(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Closing A Database Connection
* DESTRUCTOR: sqlite3
*
* ^The sqlite3_close() and sqlite3_close_v2() routines are destructors
* for the [sqlite3] object.
* ^Calls to sqlite3_close() and sqlite3_close_v2() return [SQLITE_OK] if
* the [sqlite3] object is successfully destroyed and all associated
* resources are deallocated.
*
* Ideally, applications should [sqlite3_finalize | finalize] all
* [prepared statements], [sqlite3_blob_close | close] all [BLOB handles], and
* [sqlite3_backup_finish | finish] all [sqlite3_backup] objects associated
* with the [sqlite3] object prior to attempting to close the object.
* ^If the database connection is associated with unfinalized prepared
* statements, BLOB handlers, and/or unfinished sqlite3_backup objects then
* sqlite3_close() will leave the database connection open and return
* [SQLITE_BUSY]. ^If sqlite3_close_v2() is called with unfinalized prepared
* statements, unclosed BLOB handlers, and/or unfinished sqlite3_backups,
* it returns [SQLITE_OK] regardless, but instead of deallocating the database
* connection immediately, it marks the database connection as an unusable
* "zombie" and makes arrangements to automatically deallocate the database
* connection after all prepared statements are finalized, all BLOB handles
* are closed, and all backups have finished. The sqlite3_close_v2() interface
* is intended for use with host languages that are garbage collected, and
* where the order in which destructors are called is arbitrary.
*
* ^If an [sqlite3] object is destroyed while a transaction is open,
* the transaction is automatically rolled back.
*
* The C parameter to [sqlite3_close(C)] and [sqlite3_close_v2(C)]
* must be either a NULL
* pointer or an [sqlite3] object pointer obtained
* from [sqlite3_open()], [sqlite3_open16()], or
* [sqlite3_open_v2()], and not previously closed.
* ^Calling sqlite3_close() or sqlite3_close_v2() with a NULL pointer
* argument is a harmless no-op.
```

<a id="sym-633967"></a>

## sqlite3_close_v2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 355 · prototype

```
SQLITE_API int sqlite3_close_v2(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-633968"></a>

## sqlite3_exec

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 426 · prototype

```
SQLITE_API int sqlite3_exec(sqlite3 *,const char * sql,int (* callback)(void *,int,char **,char **),void *,char ** errmsg)
```

Комментарий исходника

```
* CAPI3REF: One-Step Query Execution Interface
* METHOD: sqlite3
*
* The sqlite3_exec() interface is a convenience wrapper around
* [sqlite3_prepare_v2()], [sqlite3_step()], and [sqlite3_finalize()],
* that allows an application to run multiple statements of SQL
* without having to use a lot of C code.
*
* ^The sqlite3_exec() interface runs zero or more UTF-8 encoded,
* semicolon-separate SQL statements passed into its 2nd argument,
* in the context of the [database connection] passed in as its 1st
* argument.  ^If the callback function of the 3rd argument to
* sqlite3_exec() is not NULL, then it is invoked for each result row
* coming out of the evaluated SQL statements.  ^The 4th argument to
* sqlite3_exec() is relayed through to the 1st argument of each
* callback invocation.  ^If the callback pointer to sqlite3_exec()
* is NULL, then no callback is ever invoked and result rows are
* ignored.
*
* ^If an error occurs while evaluating the SQL statements passed into
* sqlite3_exec(), then execution of the current statement stops and
* subsequent statements are skipped.  ^If the 5th parameter to sqlite3_exec()
* is not NULL then any error message is written into memory obtained
* from [sqlite3_malloc()] and passed back through the 5th parameter.
* To avoid memory leaks, the application should invoke [sqlite3_free()]
* on error message strings returned through the 5th parameter of
* sqlite3_exec() after the error message string is no longer needed.
* ^If the 5th parameter to sqlite3_exec() is not NULL and no errors
* occur, then sqlite3_exec() sets the pointer in its 5th parameter to
* NULL before returning.
*
* ^If an sqlite3_exec() callback returns non-zero, the sqlite3_exec()
* routine returns SQLITE_ABORT without invoking the callback again and
* without running any subsequent SQL statements.
*
* ^The 2nd argument to the sqlite3_exec() callback function is the
* number of columns in the result.  ^The 3rd argument to the sqlite3_exec()
* callback is an array of pointers to strings obtained as if from
* [sqlite3_column_text()], one for each column.  ^If an element of a
* result row is NULL then the corresponding string pointer for the
* sqlite3_exec() callback is a NULL pointer.  ^The 4th argument to the
* sqlite3_exec() callback is an array of pointers to strings where each
* entry represents the name of corresponding result column as obtained
* from [sqlite3_column_name()].
*
* ^If the 2nd parameter to sqlite3_exec() is a NULL pointer, a pointer
* to an empty string, or a pointer that contains only whitespace and/or
* SQL comments, then no SQL statements are evaluated and the database
* is not changed.
*
* Restrictions:
*
* <ul>
* <li> The application must ensure that the 1st parameter to sqlite3_exec()
*      is a valid and open [database connection].
* <li> The application must not close the [database connection] specified by
*      the 1st parameter to sqlite3_exec() while sqlite3_exec() is running.
* <li> The application must not modify the SQL statement text passed into
*      the 2nd parameter of sqlite3_exec() while sqlite3_exec() is running.
* </ul>
```

<a id="sym-633969"></a>

## sqlite3_initialize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 1641 · prototype

```
SQLITE_API int sqlite3_initialize(void)
```

Комментарий исходника

```
* CAPI3REF: Initialize The SQLite Library
*
* ^The sqlite3_initialize() routine initializes the
* SQLite library.  ^The sqlite3_shutdown() routine
* deallocates any resources that were allocated by sqlite3_initialize().
* These routines are designed to aid in process initialization and
* shutdown on embedded systems.  Workstation applications using
* SQLite normally do not need to invoke either of these routines.
*
* A call to sqlite3_initialize() is an "effective" call if it is
* the first time sqlite3_initialize() is invoked during the lifetime of
* the process, or if it is the first time sqlite3_initialize() is invoked
* following a call to sqlite3_shutdown().  ^(Only an effective call
* of sqlite3_initialize() does any initialization.  All other calls
* are harmless no-ops.)^
*
* A call to sqlite3_shutdown() is an "effective" call if it is the first
* call to sqlite3_shutdown() since the last sqlite3_initialize().  ^(Only
* an effective call to sqlite3_shutdown() does any deinitialization.
* All other valid calls to sqlite3_shutdown() are harmless no-ops.)^
*
* The sqlite3_initialize() interface is threadsafe, but sqlite3_shutdown()
* is not.  The sqlite3_shutdown() interface must only be called from a
* single thread.  All open [database connections] must be closed and all
* other SQLite resources must be deallocated prior to invoking
* sqlite3_shutdown().
*
* Among other things, ^sqlite3_initialize() will invoke
* sqlite3_os_init().  Similarly, ^sqlite3_shutdown()
* will invoke sqlite3_os_end().
*
* ^The sqlite3_initialize() routine returns [SQLITE_OK] on success.
* ^If for some reason, sqlite3_initialize() is unable to initialize
* the library (perhaps it is unable to allocate a needed resource such
* as a mutex) it returns an [error code] other than [SQLITE_OK].
*
* ^The sqlite3_initialize() routine is called internally by many other
* SQLite interfaces so that an application usually does not need to
* invoke sqlite3_initialize() directly.  For example, [sqlite3_open()]
* calls sqlite3_initialize() so the SQLite library will be automatically
* initialized when [sqlite3_open()] is called if it has not be initialized
* already.  ^However, if SQLite is compiled with the [SQLITE_OMIT_AUTOINIT]
* compile-time option, then the automatic calls to sqlite3_initialize()
* are omitted and the application must call sqlite3_initialize() directly
* prior to using any other SQLite interface.  For maximum portability,
* it is recommended that applications always invoke sqlite3_initialize()
* directly prior to using any other SQLite interface.  Future releases
* of SQLite may require this.  In other words, the behavior exhibited
* when SQLite is compiled with [SQLITE_OMIT_AUTOINIT] might become the
* default behavior in some future release of SQLite.
*
* The sqlite3_os_init() routine does operating-system specific
* initialization of the SQLite library.  The sqlite3_os_end()
* routine undoes the effect of sqlite3_os_init().  Typical tasks
* performed by these routines include allocation or deallocation
* of static resources, initialization of global variables,
* setting up a default [sqlite3_vfs] module, or setting up
* a default configuration using [sqlite3_config()].
*
* The application should never invoke either sqlite3_os_init()
* or sqlite3_os_end() directly.  The application should only invoke
* sqlite3_initialize() and sqlite3_shutdown().  The sqlite3_os_init()
* interface is called automatically by sqlite3_initialize() and
* sqlite3_os_end() is called by sqlite3_shutdown().  Appropriate
* implementations for sqlite3_os_init() and sqlite3_os_end()
* are built into SQLite when it is compiled for Unix, Windows, or OS/2.
* When [custom builds | built for other platforms]
* (using the [SQLITE_OS_OTHER=1] compile-time
* option) the application must supply a suitable implementation for
* sqlite3_os_init() and sqlite3_os_end().  An application-supplied
* implementation of sqlite3_os_init() or sqlite3_os_end()
* must return [SQLITE_OK] on success and some other [error code] upon
* failure.
```

<a id="sym-633970"></a>

## sqlite3_shutdown

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 1642 · prototype

```
SQLITE_API int sqlite3_shutdown(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-633971"></a>

## sqlite3_os_init

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 1643 · prototype

```
SQLITE_API int sqlite3_os_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-633972"></a>

## sqlite3_os_end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 1644 · prototype

```
SQLITE_API int sqlite3_os_end(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-633973"></a>

## sqlite3_config

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 1677 · prototype

```
SQLITE_API int sqlite3_config(int,...)
```

Комментарий исходника

```
* CAPI3REF: Configuring The SQLite Library
*
* The sqlite3_config() interface is used to make global configuration
* changes to SQLite in order to tune SQLite to the specific needs of
* the application.  The default configuration is recommended for most
* applications and so this routine is usually not necessary.  It is
* provided to support rare applications with unusual needs.
*
* <b>The sqlite3_config() interface is not threadsafe. The application
* must ensure that no other SQLite interfaces are invoked by other
* threads while sqlite3_config() is running.</b>
*
* The sqlite3_config() interface
* may only be invoked prior to library initialization using
* [sqlite3_initialize()] or after shutdown by [sqlite3_shutdown()].
* ^If sqlite3_config() is called after [sqlite3_initialize()] and before
* [sqlite3_shutdown()] then it will return SQLITE_MISUSE.
* Note, however, that ^sqlite3_config() can be called as part of the
* implementation of an application-defined [sqlite3_os_init()].
*
* The first argument to sqlite3_config() is an integer
* [configuration option] that determines
* what property of SQLite is to be configured.  Subsequent arguments
* vary depending on the [configuration option]
* in the first argument.
*
* ^When a configuration option is set, sqlite3_config() returns [SQLITE_OK].
* ^If the option is unknown or SQLite is unable to set the option
* then this routine returns a non-zero [error code].
```

<a id="sym-633974"></a>

## sqlite3_db_config

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 1696 · prototype

```
SQLITE_API int sqlite3_db_config(sqlite3 *,int op,...)
```

Комментарий исходника

```
* CAPI3REF: Configure database connections
* METHOD: sqlite3
*
* The sqlite3_db_config() interface is used to make configuration
* changes to a [database connection].  The interface is similar to
* [sqlite3_config()] except that the changes apply to a single
* [database connection] (specified in the first argument).
*
* The second argument to sqlite3_db_config(D,V,...)  is the
* [SQLITE_DBCONFIG_LOOKASIDE | configuration verb] - an integer code
* that indicates what aspect of the [database connection] is being configured.
* Subsequent arguments vary depending on the configuration verb.
*
* ^Calls to sqlite3_db_config() return SQLITE_OK if and only if
* the call is considered successful.
```

<a id="sym-633975"></a>

## sqlite3_extended_result_codes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2466 · prototype

```
SQLITE_API int sqlite3_extended_result_codes(sqlite3 *,int onoff)
```

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Extended Result Codes
* METHOD: sqlite3
*
* ^The sqlite3_extended_result_codes() routine enables or disables the
* [extended result codes] feature of SQLite. ^The extended result
* codes are disabled by default for historical compatibility.
```

<a id="sym-633976"></a>

## sqlite3_last_insert_rowid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2528 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_last_insert_rowid(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Last Insert Rowid
* METHOD: sqlite3
*
* ^Each entry in most SQLite tables (except for [WITHOUT ROWID] tables)
* has a unique 64-bit signed
* integer key called the [ROWID | "rowid"]. ^The rowid is always available
* as an undeclared column named ROWID, OID, or _ROWID_ as long as those
* names are not also used by explicitly declared columns. ^If
* the table has a column of type [INTEGER PRIMARY KEY] then that column
* is another alias for the rowid.
*
* ^The sqlite3_last_insert_rowid(D) interface usually returns the [rowid] of
* the most recent successful [INSERT] into a rowid table or [virtual table]
* on database connection D. ^Inserts into [WITHOUT ROWID] tables are not
* recorded. ^If no successful [INSERT]s into rowid tables have ever occurred
* on the database connection D, then sqlite3_last_insert_rowid(D) returns
* zero.
*
* As well as being set automatically as rows are inserted into database
* tables, the value returned by this function may be set explicitly by
* [sqlite3_set_last_insert_rowid()]
*
* Some virtual table implementations may INSERT rows into rowid tables as
* part of committing a transaction (e.g. to flush data accumulated in memory
* to disk). In this case subsequent calls to this function return the rowid
* associated with these internal INSERT operations, which leads to
* unintuitive results. Virtual table implementations that do write to rowid
* tables in this way can avoid this problem by restoring the original
* rowid value using [sqlite3_set_last_insert_rowid()] before returning
* control to the user.
*
* ^(If an [INSERT] occurs within a trigger then this routine will
* return the [rowid] of the inserted row as long as the trigger is
* running. Once the trigger program ends, the value returned
* by this routine reverts to what it was before the trigger was fired.)^
*
* ^An [INSERT] that fails due to a constraint violation is not a
* successful [INSERT] and does not change the value returned by this
* routine.  ^Thus INSERT OR FAIL, INSERT OR IGNORE, INSERT OR ROLLBACK,
* and INSERT OR ABORT make no changes to the return value of this
* routine when their insertion fails.  ^(When INSERT OR REPLACE
* encounters a constraint violation, it does not fail.  The
* INSERT continues to completion after deleting rows that caused
* the constraint problem so INSERT OR REPLACE will always change
* the return value of this interface.)^
*
* ^For the purposes of this routine, an [INSERT] is considered to
* be successful even if it is subsequently rolled back.
*
* This function is accessible to SQL statements via the
* [last_insert_rowid() SQL function].
*
* If a separate thread performs a new [INSERT] on the same
* database connection while the [sqlite3_last_insert_rowid()]
* function is running and thus changes the last insert [rowid],
* then the value returned by [sqlite3_last_insert_rowid()] is
* unpredictable and might not equal either the old or the new
* last insert [rowid].
```

<a id="sym-633977"></a>

## sqlite3_set_last_insert_rowid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2538 · prototype

```
SQLITE_API void sqlite3_set_last_insert_rowid(sqlite3 *,sqlite3_int64)
```

Комментарий исходника

```
* CAPI3REF: Set the Last Insert Rowid value.
* METHOD: sqlite3
*
* The sqlite3_set_last_insert_rowid(D, R) method allows the application to
* set the value returned by calling sqlite3_last_insert_rowid(D) to R
* without inserting a row into the database.
```

<a id="sym-633978"></a>

## sqlite3_changes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2599 · prototype

```
SQLITE_API int sqlite3_changes(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Count The Number Of Rows Modified
* METHOD: sqlite3
*
* ^These functions return the number of rows modified, inserted or
* deleted by the most recently completed INSERT, UPDATE or DELETE
* statement on the database connection specified by the only parameter.
* The two functions are identical except for the type of the return value
* and that if the number of rows modified by the most recent INSERT, UPDATE
* or DELETE is greater than the maximum value supported by type "int", then
* the return value of sqlite3_changes() is undefined. ^Executing any other
* type of SQL statement does not modify the value returned by these functions.
*
* ^Only changes made directly by the INSERT, UPDATE or DELETE statement are
* considered - auxiliary changes caused by [CREATE TRIGGER | triggers],
* [foreign key actions] or [REPLACE] constraint resolution are not counted.
*
* Changes to a view that are intercepted by
* [INSTEAD OF trigger | INSTEAD OF triggers] are not counted. ^The value
* returned by sqlite3_changes() immediately after an INSERT, UPDATE or
* DELETE statement run on a view is always zero. Only changes made to real
* tables are counted.
*
* Things are more complicated if the sqlite3_changes() function is
* executed while a trigger program is running. This may happen if the
* program uses the [changes() SQL function], or if some other callback
* function invokes sqlite3_changes() directly. Essentially:
*
* <ul>
*   <li> ^(Before entering a trigger program the value returned by
*        sqlite3_changes() function is saved. After the trigger program
*        has finished, the original value is restored.)^
*
*   <li> ^(Within a trigger program each INSERT, UPDATE and DELETE
*        statement sets the value returned by sqlite3_changes()
*        upon completion as normal. Of course, this value will not include
*        any changes performed by sub-triggers, as the sqlite3_changes()
*        value will be saved and restored after each sub-trigger has run.)^
* </ul>
*
* ^This means that if the changes() SQL function (or similar) is used
* by the first INSERT, UPDATE or DELETE statement within a trigger, it
* returns the value as set when the calling statement began executing.
* ^If it is used by the second or subsequent such statement within a trigger
* program, the value returned reflects the number of rows modified by the
* previous INSERT, UPDATE or DELETE statement within the same trigger.
*
* If a separate thread makes changes on the same database connection
* while [sqlite3_changes()] is running then the value returned
* is unpredictable and not meaningful.
*
* See also:
* <ul>
* <li> the [sqlite3_total_changes()] interface
* <li> the [count_changes pragma]
* <li> the [changes() SQL function]
* <li> the [data_version pragma]
* </ul>
```

<a id="sym-633979"></a>

## sqlite3_changes64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2600 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_changes64(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-633980"></a>

## sqlite3_total_changes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2641 · prototype

```
SQLITE_API int sqlite3_total_changes(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Total Number Of Rows Modified
* METHOD: sqlite3
*
* ^These functions return the total number of rows inserted, modified or
* deleted by all [INSERT], [UPDATE] or [DELETE] statements completed
* since the database connection was opened, including those executed as
* part of trigger programs. The two functions are identical except for the
* type of the return value and that if the number of rows modified by the
* connection exceeds the maximum value supported by type "int", then
* the return value of sqlite3_total_changes() is undefined. ^Executing
* any other type of SQL statement does not affect the value returned by
* sqlite3_total_changes().
*
* ^Changes made as part of [foreign key actions] are included in the
* count, but those made as part of REPLACE constraint resolution are
* not. ^Changes to a view that are intercepted by INSTEAD OF triggers
* are not counted.
*
* The [sqlite3_total_changes(D)] interface only reports the number
* of rows that changed due to SQL statement run against database
* connection D.  Any changes by other database connections are ignored.
* To detect changes against a database file from other database
* connections use the [PRAGMA data_version] command or the
* [SQLITE_FCNTL_DATA_VERSION] [file control].
*
* If a separate thread makes changes on the same database connection
* while [sqlite3_total_changes()] is running then the value
* returned is unpredictable and not meaningful.
*
* See also:
* <ul>
* <li> the [sqlite3_changes()] interface
* <li> the [count_changes pragma]
* <li> the [changes() SQL function]
* <li> the [data_version pragma]
* <li> the [SQLITE_FCNTL_DATA_VERSION] [file control]
* </ul>
```

<a id="sym-633981"></a>

## sqlite3_total_changes64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2642 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_total_changes64(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-633982"></a>

## sqlite3_interrupt

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2679 · prototype

```
SQLITE_API void sqlite3_interrupt(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Interrupt A Long-Running Query
* METHOD: sqlite3
*
* ^This function causes any pending database operation to abort and
* return at its earliest opportunity. This routine is typically
* called in response to a user action such as pressing "Cancel"
* or Ctrl-C where the user wants a long query operation to halt
* immediately.
*
* ^It is safe to call this routine from a thread different from the
* thread that is currently running the database operation.  But it
* is not safe to call this routine with a [database connection] that
* is closed or might close before sqlite3_interrupt() returns.
*
* ^If an SQL operation is very nearly finished at the time when
* sqlite3_interrupt() is called, then it might not have an opportunity
* to be interrupted and might continue to completion.
*
* ^An SQL operation that is interrupted will return [SQLITE_INTERRUPT].
* ^If the interrupted SQL operation is an INSERT, UPDATE, or DELETE
* that is inside an explicit transaction, then the entire transaction
* will be rolled back automatically.
*
* ^The sqlite3_interrupt(D) call is in effect until all currently running
* SQL statements on [database connection] D complete.  ^Any new SQL statements
* that are started after the sqlite3_interrupt() call and before the
* running statement count reaches zero are interrupted as if they had been
* running prior to the sqlite3_interrupt() call.  ^New SQL statements
* that are started after the running statement count reaches zero are
* not effected by the sqlite3_interrupt().
* ^A call to sqlite3_interrupt(D) that occurs when there are no running
* SQL statements is a no-op and has no effect on SQL statements
* that are started after the sqlite3_interrupt() call returns.
```

<a id="sym-633983"></a>

## sqlite3_complete

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2714 · prototype

```
SQLITE_API int sqlite3_complete(const char * sql)
```

Комментарий исходника

```
* CAPI3REF: Determine If An SQL Statement Is Complete
*
* These routines are useful during command-line input to determine if the
* currently entered text seems to form a complete SQL statement or
* if additional input is needed before sending the text into
* SQLite for parsing.  ^These routines return 1 if the input string
* appears to be a complete SQL statement.  ^A statement is judged to be
* complete if it ends with a semicolon token and is not a prefix of a
* well-formed CREATE TRIGGER statement.  ^Semicolons that are embedded within
* string literals or quoted identifier names or comments are not
* independent tokens (they are part of the token in which they are
* embedded) and thus do not count as a statement terminator.  ^Whitespace
* and comments that follow the final semicolon are ignored.
*
* ^These routines return 0 if the statement is incomplete.  ^If a
* memory allocation fails, then SQLITE_NOMEM is returned.
*
* ^These routines do not parse the SQL statements thus
* will not detect syntactically incorrect SQL.
*
* ^(If SQLite has not been initialized using [sqlite3_initialize()] prior
* to invoking sqlite3_complete16() then sqlite3_initialize() is invoked
* automatically by sqlite3_complete16().  If that initialization fails,
* then the return value from sqlite3_complete16() will be non-zero
* regardless of whether or not the input SQL is complete.)^
*
* The input to [sqlite3_complete()] must be a zero-terminated
* UTF-8 string.
*
* The input to [sqlite3_complete16()] must be a zero-terminated
* UTF-16 string in native byte order.
```

<a id="sym-633984"></a>

## sqlite3_complete16

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2715 · prototype

```
SQLITE_API int sqlite3_complete16(const void * sql)
```

Реализация для этой записи пока не установлена.

<a id="sym-633985"></a>

## sqlite3_busy_handler

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2776 · prototype

```
SQLITE_API int sqlite3_busy_handler(sqlite3 *,int (*)(void *,int),void *)
```

Комментарий исходника

```
* CAPI3REF: Register A Callback To Handle SQLITE_BUSY Errors
* KEYWORDS: {busy-handler callback} {busy handler}
* METHOD: sqlite3
*
* ^The sqlite3_busy_handler(D,X,P) routine sets a callback function X
* that might be invoked with argument P whenever
* an attempt is made to access a database table associated with
* [database connection] D when another thread
* or process has the table locked.
* The sqlite3_busy_handler() interface is used to implement
* [sqlite3_busy_timeout()] and [PRAGMA busy_timeout].
*
* ^If the busy callback is NULL, then [SQLITE_BUSY]
* is returned immediately upon encountering the lock.  ^If the busy callback
* is not NULL, then the callback might be invoked with two arguments.
*
* ^The first argument to the busy handler is a copy of the void* pointer which
* is the third argument to sqlite3_busy_handler().  ^The second argument to
* the busy handler callback is the number of times that the busy handler has
* been invoked previously for the same locking event.  ^If the
* busy callback returns 0, then no additional attempts are made to
* access the database and [SQLITE_BUSY] is returned
* to the application.
* ^If the callback returns non-zero, then another attempt
* is made to access the database and the cycle repeats.
*
* The presence of a busy handler does not guarantee that it will be invoked
* when there is lock contention. ^If SQLite determines that invoking the busy
* handler could result in a deadlock, it will go ahead and return [SQLITE_BUSY]
* to the application instead of invoking the
* busy handler.
* Consider a scenario where one process is holding a read lock that
* it is trying to promote to a reserved lock and
* a second process is holding a reserved lock that it is trying
* to promote to an exclusive lock.  The first process cannot proceed
* because it is blocked by the second and the second process cannot
* proceed because it is blocked by the first.  If both processes
* invoke the busy handlers, neither will make any progress.  Therefore,
* SQLite returns [SQLITE_BUSY] for the first process, hoping that this
* will induce the first process to release its read lock and allow
* the second process to proceed.
*
* ^The default busy callback is NULL.
*
* ^(There can only be a single busy handler defined for each
* [database connection].  Setting a new busy handler clears any
* previously set handler.)^  ^Note that calling [sqlite3_busy_timeout()]
* or evaluating [PRAGMA busy_timeout=N] will change the
* busy handler and thus clear any previously set busy handler.
*
* The busy callback should not take any actions which modify the
* database connection that invoked the busy handler.  In other words,
* the busy handler is not reentrant.  Any such actions
* result in undefined behavior.
*
* A busy handler must not close the database connection
* or [prepared statement] that invoked the busy handler.
```

<a id="sym-633986"></a>

## sqlite3_busy_timeout

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2799 · prototype

```
SQLITE_API int sqlite3_busy_timeout(sqlite3 *,int ms)
```

Комментарий исходника

```
* CAPI3REF: Set A Busy Timeout
* METHOD: sqlite3
*
* ^This routine sets a [sqlite3_busy_handler | busy handler] that sleeps
* for a specified amount of time when a table is locked.  ^The handler
* will sleep multiple times until at least "ms" milliseconds of sleeping
* have accumulated.  ^After at least "ms" milliseconds of sleeping,
* the handler returns 0 which causes [sqlite3_step()] to return
* [SQLITE_BUSY].
*
* ^Calling this routine with an argument less than or equal to zero
* turns off all busy handlers.
*
* ^(There can only be a single busy handler for a particular
* [database connection] at any given moment.  If another busy handler
* was defined  (using [sqlite3_busy_handler()]) prior to calling
* this routine, that other busy handler is cleared.)^
*
* See also:  [PRAGMA busy_timeout]
```

<a id="sym-633987"></a>

## sqlite3_get_table

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2874 · prototype

```
SQLITE_API int sqlite3_get_table(sqlite3 * db,const char * zSql,char *** pazResult,int * pnRow,int * pnColumn,char ** pzErrmsg)
```

Комментарий исходника

```
* CAPI3REF: Convenience Routines For Running Queries
* METHOD: sqlite3
*
* This is a legacy interface that is preserved for backwards compatibility.
* Use of this interface is not recommended.
*
* Definition: A <b>result table</b> is memory data structure created by the
* [sqlite3_get_table()] interface.  A result table records the
* complete query results from one or more queries.
*
* The table conceptually has a number of rows and columns.  But
* these numbers are not part of the result table itself.  These
* numbers are obtained separately.  Let N be the number of rows
* and M be the number of columns.
*
* A result table is an array of pointers to zero-terminated UTF-8 strings.
* There are (N+1)*M elements in the array.  The first M pointers point
* to zero-terminated strings that  contain the names of the columns.
* The remaining entries all point to query results.  NULL values result
* in NULL pointers.  All other values are in their UTF-8 zero-terminated
* string representation as returned by [sqlite3_column_text()].
*
* A result table might consist of one or more memory allocations.
* It is not safe to pass a result table directly to [sqlite3_free()].
* A result table should be deallocated using [sqlite3_free_table()].
*
* ^(As an example of the result table format, suppose a query result
* is as follows:
*
* <blockquote><pre>
*        Name        | Age
*        -----------------------
*        Alice       | 43
*        Bob         | 28
*        Cindy       | 21
* </pre></blockquote>
*
* There are two columns (M==2) and three rows (N==3).  Thus the
* result table has 8 entries.  Suppose the result table is stored
* in an array named azResult.  Then azResult holds this content:
*
* <blockquote><pre>
*        azResult&#91;0] = "Name";
*        azResult&#91;1] = "Age";
*        azResult&#91;2] = "Alice";
*        azResult&#91;3] = "43";
*        azResult&#91;4] = "Bob";
*        azResult&#91;5] = "28";
*        azResult&#91;6] = "Cindy";
*        azResult&#91;7] = "21";
* </pre></blockquote>)^
*
* ^The sqlite3_get_table() function evaluates one or more
* semicolon-separated SQL statements in the zero-terminated UTF-8
* string of its 2nd parameter and returns a result table to the
* pointer given in its 3rd parameter.
*
* After the application has finished with the result from sqlite3_get_table(),
* it must pass the result table pointer to sqlite3_free_table() in order to
* release the memory that was malloced.  Because of the way the
* [sqlite3_malloc()] happens within sqlite3_get_table(), the calling
* function must not try to call [sqlite3_free()] directly.  Only
* [sqlite3_free_table()] is able to release the memory properly and safely.
*
* The sqlite3_get_table() interface is implemented as a wrapper around
* [sqlite3_exec()].  The sqlite3_get_table() routine does not have access
* to any internal data structures of SQLite.  It uses only the public
* interface defined here.  As a consequence, errors that occur in the
* wrapper layer outside of the internal [sqlite3_exec()] call are not
* reflected in subsequent calls to [sqlite3_errcode()] or
* [sqlite3_errmsg()].
```

<a id="sym-633988"></a>

## sqlite3_free_table

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2882 · prototype

```
SQLITE_API void sqlite3_free_table(char ** result)
```

Реализация для этой записи пока не установлена.

<a id="sym-633989"></a>

## sqlite3_mprintf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2924 · prototype

```
SQLITE_API char * sqlite3_mprintf(const char *,...)
```

Комментарий исходника

```
* CAPI3REF: Formatted String Printing Functions
*
* These routines are work-alikes of the "printf()" family of functions
* from the standard C library.
* These routines understand most of the common formatting options from
* the standard library printf()
* plus some additional non-standard formats ([%q], [%Q], [%w], and [%z]).
* See the [built-in printf()] documentation for details.
*
* ^The sqlite3_mprintf() and sqlite3_vmprintf() routines write their
* results into memory obtained from [sqlite3_malloc64()].
* The strings returned by these two routines should be
* released by [sqlite3_free()].  ^Both routines return a
* NULL pointer if [sqlite3_malloc64()] is unable to allocate enough
* memory to hold the resulting string.
*
* ^(The sqlite3_snprintf() routine is similar to "snprintf()" from
* the standard C library.  The result is written into the
* buffer supplied as the second parameter whose size is given by
* the first parameter. Note that the order of the
* first two parameters is reversed from snprintf().)^  This is an
* historical accident that cannot be fixed without breaking
* backwards compatibility.  ^(Note also that sqlite3_snprintf()
* returns a pointer to its buffer instead of the number of
* characters actually written into the buffer.)^  We admit that
* the number of characters written would be a more useful return
* value but we cannot change the implementation of sqlite3_snprintf()
* now without breaking compatibility.
*
* ^As long as the buffer size is greater than zero, sqlite3_snprintf()
* guarantees that the buffer is always zero-terminated.  ^The first
* parameter "n" is the total size of the buffer, including space for
* the zero terminator.  So the longest string that can be completely
* written will be n-1 characters.
*
* ^The sqlite3_vsnprintf() routine is a varargs version of sqlite3_snprintf().
*
* See also:  [built-in printf()], [printf() SQL function]
```

<a id="sym-633990"></a>

## sqlite3_vmprintf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2925 · prototype

```
SQLITE_API char * sqlite3_vmprintf(const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-633991"></a>

## sqlite3_snprintf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2926 · prototype

```
SQLITE_API char * sqlite3_snprintf(int,char *,const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-633992"></a>

## sqlite3_vsnprintf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 2927 · prototype

```
SQLITE_API char * sqlite3_vsnprintf(int,char *,const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-633993"></a>

## sqlite3_malloc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3004 · prototype

```
SQLITE_API void * sqlite3_malloc(int)
```

Комментарий исходника

```
* CAPI3REF: Memory Allocation Subsystem
*
* The SQLite core uses these three routines for all of its own
* internal memory allocation needs. "Core" in the previous sentence
* does not include operating-system specific [VFS] implementation.  The
* Windows VFS uses native malloc() and free() for some operations.
*
* ^The sqlite3_malloc() routine returns a pointer to a block
* of memory at least N bytes in length, where N is the parameter.
* ^If sqlite3_malloc() is unable to obtain sufficient free
* memory, it returns a NULL pointer.  ^If the parameter N to
* sqlite3_malloc() is zero or negative then sqlite3_malloc() returns
* a NULL pointer.
*
* ^The sqlite3_malloc64(N) routine works just like
* sqlite3_malloc(N) except that N is an unsigned 64-bit integer instead
* of a signed 32-bit integer.
*
* ^Calling sqlite3_free() with a pointer previously returned
* by sqlite3_malloc() or sqlite3_realloc() releases that memory so
* that it might be reused.  ^The sqlite3_free() routine is
* a no-op if is called with a NULL pointer.  Passing a NULL pointer
* to sqlite3_free() is harmless.  After being freed, memory
* should neither be read nor written.  Even reading previously freed
* memory might result in a segmentation fault or other severe error.
* Memory corruption, a segmentation fault, or other severe error
* might result if sqlite3_free() is called with a non-NULL pointer that
* was not obtained from sqlite3_malloc() or sqlite3_realloc().
*
* ^The sqlite3_realloc(X,N) interface attempts to resize a
* prior memory allocation X to be at least N bytes.
* ^If the X parameter to sqlite3_realloc(X,N)
* is a NULL pointer then its behavior is identical to calling
* sqlite3_malloc(N).
* ^If the N parameter to sqlite3_realloc(X,N) is zero or
* negative then the behavior is exactly the same as calling
* sqlite3_free(X).
* ^sqlite3_realloc(X,N) returns a pointer to a memory allocation
* of at least N bytes in size or NULL if insufficient memory is available.
* ^If M is the size of the prior allocation, then min(N,M) bytes
* of the prior allocation are copied into the beginning of buffer returned
* by sqlite3_realloc(X,N) and the prior allocation is freed.
* ^If sqlite3_realloc(X,N) returns NULL and N is positive, then the
* prior allocation is not freed.
*
* ^The sqlite3_realloc64(X,N) interfaces works the same as
* sqlite3_realloc(X,N) except that N is a 64-bit unsigned integer instead
* of a 32-bit signed integer.
*
* ^If X is a memory allocation previously obtained from sqlite3_malloc(),
* sqlite3_malloc64(), sqlite3_realloc(), or sqlite3_realloc64(), then
* sqlite3_msize(X) returns the size of that memory allocation in bytes.
* ^The value returned by sqlite3_msize(X) might be larger than the number
* of bytes requested when X was allocated.  ^If X is a NULL pointer then
* sqlite3_msize(X) returns zero.  If X points to something that is not
* the beginning of memory allocation, or if it points to a formerly
* valid memory allocation that has now been freed, then the behavior
* of sqlite3_msize(X) is undefined and possibly harmful.
*
* ^The memory returned by sqlite3_malloc(), sqlite3_realloc(),
* sqlite3_malloc64(), and sqlite3_realloc64()
* is always aligned to at least an 8 byte boundary, or to a
* 4 byte boundary if the [SQLITE_4_BYTE_ALIGNED_MALLOC] compile-time
* option is used.
*
* The pointer arguments to [sqlite3_free()] and [sqlite3_realloc()]
* must be either NULL or else pointers obtained from a prior
* invocation of [sqlite3_malloc()] or [sqlite3_realloc()] that have
* not yet been released.
*
* The application must not read or write any part of
* a block of memory after it has been released using
* [sqlite3_free()] or [sqlite3_realloc()].
```

<a id="sym-633994"></a>

## sqlite3_malloc64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3005 · prototype

```
SQLITE_API void * sqlite3_malloc64(sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-633995"></a>

## sqlite3_realloc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3006 · prototype

```
SQLITE_API void * sqlite3_realloc(void *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-633996"></a>

## sqlite3_realloc64

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3007 · prototype

```
SQLITE_API void * sqlite3_realloc64(void *,sqlite3_uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-633997"></a>

## sqlite3_free

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3008 · prototype

```
SQLITE_API void sqlite3_free(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-633998"></a>

## sqlite3_msize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3009 · prototype

```
SQLITE_API sqlite3_uint64 sqlite3_msize(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-633999"></a>

## sqlite3_memory_used

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3034 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_memory_used(void)
```

Комментарий исходника

```
* CAPI3REF: Memory Allocator Statistics
*
* SQLite provides these two interfaces for reporting on the status
* of the [sqlite3_malloc()], [sqlite3_free()], and [sqlite3_realloc()]
* routines, which form the built-in memory allocation subsystem.
*
* ^The [sqlite3_memory_used()] routine returns the number of bytes
* of memory currently outstanding (malloced but not freed).
* ^The [sqlite3_memory_highwater()] routine returns the maximum
* value of [sqlite3_memory_used()] since the high-water mark
* was last reset.  ^The values returned by [sqlite3_memory_used()] and
* [sqlite3_memory_highwater()] include any overhead
* added by SQLite in its implementation of [sqlite3_malloc()],
* but not overhead added by the any underlying system library
* routines that [sqlite3_malloc()] may call.
*
* ^The memory high-water mark is reset to the current value of
* [sqlite3_memory_used()] if and only if the parameter to
* [sqlite3_memory_highwater()] is true.  ^The value returned
* by [sqlite3_memory_highwater(1)] is the high-water mark
* prior to the reset.
```

<a id="sym-634000"></a>

## sqlite3_memory_highwater

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/sqlite3.h, строка 3035 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_memory_highwater(int resetFlag)
```

Реализация для этой записи пока не установлена.

