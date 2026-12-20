# Записи 621001–622000

[По модулям](README.md) · [Предыдущий том](symbols-0621.md) · [Следующий том](symbols-0623.md)

<a id="sym-621001"></a>

## operation::PointMotionOperation::~PointMotionOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1685 · prototype

```
PROJ_DLL operation::PointMotionOperation::~PointMotionOperation()
```

Комментарий исходника

```
TODO
! @cond Doxygen_Suppress
```

<a id="sym-621002"></a>

## operation::PointMotionOperation::PointMotionOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1689 · prototype

```
operation::PointMotionOperation::PointMotionOperation(const PointMotionOperation &)
```

Явное объявление · строки 1689–1689

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621003"></a>

## operation::ConcatenatedOperation::~ConcatenatedOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1713 · prototype

```
PROJ_DLL operation::ConcatenatedOperation::~ConcatenatedOperation()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621004"></a>

## operation::ConcatenatedOperation::operations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1716 · prototype

```
PROJ_DLL const std::vector<CoordinateOperationNNPtr> & operation::ConcatenatedOperation::operations() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621005"></a>

## operation::ConcatenatedOperation::inverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1718 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::ConcatenatedOperation::inverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621006"></a>

## operation::ConcatenatedOperation::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1721 · prototype

```
PROJ_DLL ConcatenatedOperationNNPtr operation::ConcatenatedOperation::create(const util::PropertyMap & properties,const std::vector<CoordinateOperationNNPtr> & operationsIn,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-621007"></a>

## operation::ConcatenatedOperation::createComputeMetadata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1726 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::ConcatenatedOperation::createComputeMetadata(const std::vector<CoordinateOperationNNPtr> & operationsIn,bool checkExtent)
```

Реализация для этой записи пока не установлена.

<a id="sym-621008"></a>

## operation::ConcatenatedOperation::gridsNeeded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1731 · prototype

```
PROJ_DLL std::set<GridDescription> operation::ConcatenatedOperation::gridsNeeded(const io::DatabaseContextPtr & databaseContext,bool considerKnownGridsAsAvailable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621009"></a>

## operation::ConcatenatedOperation::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1741 · prototype

```
PROJ_INTERNAL bool operation::ConcatenatedOperation::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621010"></a>

## operation::ConcatenatedOperation::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1747 · prototype

```
PROJ_INTERNAL void operation::ConcatenatedOperation::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621011"></a>

## operation::ConcatenatedOperation::fixStepsDirection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1751 · prototype

```
PROJ_INTERNAL void operation::ConcatenatedOperation::fixStepsDirection(const crs::CRSNNPtr & concatOpSourceCRS,const crs::CRSNNPtr & concatOpTargetCRS,std::vector<CoordinateOperationNNPtr> & operationsInOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-621012"></a>

## operation::ConcatenatedOperation::ConcatenatedOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1757 · prototype

```
PROJ_INTERNAL operation::ConcatenatedOperation::ConcatenatedOperation(const ConcatenatedOperation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621013"></a>

## operation::ConcatenatedOperation::ConcatenatedOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1758 · prototype

```
PROJ_INTERNAL operation::ConcatenatedOperation::ConcatenatedOperation(const std::vector<CoordinateOperationNNPtr> & operationsIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621014"></a>

## operation::ConcatenatedOperation::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1761 · prototype

```
PROJ_INTERNAL void operation::ConcatenatedOperation::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621015"></a>

## operation::ConcatenatedOperation::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1764 · prototype

```
PROJ_INTERNAL CoordinateOperationNNPtr operation::ConcatenatedOperation::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621016"></a>

## operation::ConcatenatedOperation::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1771 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ConcatenatedOperation & operation::ConcatenatedOperation::operator =(const ConcatenatedOperation & other)
```

Явное объявление · строки 1771–1771

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621017"></a>

## operation::CoordinateOperationContext::~CoordinateOperationContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1794 · prototype

```
PROJ_DLL operation::CoordinateOperationContext::~CoordinateOperationContext()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621018"></a>

## operation::CoordinateOperationContext::getAuthorityFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1797 · prototype

```
PROJ_DLL const io::AuthorityFactoryPtr & operation::CoordinateOperationContext::getAuthorityFactory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621019"></a>

## operation::CoordinateOperationContext::getAreaOfInterest

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1799 · prototype

```
PROJ_DLL const metadata::ExtentPtr & operation::CoordinateOperationContext::getAreaOfInterest() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621020"></a>

## operation::CoordinateOperationContext::setAreaOfInterest

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1801 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setAreaOfInterest(const metadata::ExtentPtr & extent)
```

Реализация для этой записи пока не установлена.

<a id="sym-621021"></a>

## operation::CoordinateOperationContext::getDesiredAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1803 · prototype

```
PROJ_DLL double operation::CoordinateOperationContext::getDesiredAccuracy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621022"></a>

## operation::CoordinateOperationContext::setDesiredAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1805 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setDesiredAccuracy(double accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-621023"></a>

## operation::CoordinateOperationContext::setAllowBallparkTransformations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1807 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setAllowBallparkTransformations(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-621024"></a>

## operation::CoordinateOperationContext::getAllowBallparkTransformations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1809 · prototype

```
PROJ_DLL bool operation::CoordinateOperationContext::getAllowBallparkTransformations() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621025"></a>

## operation::CoordinateOperationContext::setSourceAndTargetCRSExtentUse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1827 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setSourceAndTargetCRSExtentUse(SourceTargetCRSExtentUse use)
```

Реализация для этой записи пока не установлена.

<a id="sym-621026"></a>

## operation::CoordinateOperationContext::getSourceAndTargetCRSExtentUse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1829 · prototype

```
PROJ_DLL SourceTargetCRSExtentUse operation::CoordinateOperationContext::getSourceAndTargetCRSExtentUse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621027"></a>

## operation::CoordinateOperationContext::setSpatialCriterion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1842 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setSpatialCriterion(SpatialCriterion criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-621028"></a>

## operation::CoordinateOperationContext::getSpatialCriterion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1844 · prototype

```
PROJ_DLL SpatialCriterion operation::CoordinateOperationContext::getSpatialCriterion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621029"></a>

## operation::CoordinateOperationContext::setUsePROJAlternativeGridNames

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1846 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setUsePROJAlternativeGridNames(bool usePROJNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-621030"></a>

## operation::CoordinateOperationContext::getUsePROJAlternativeGridNames

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1848 · prototype

```
PROJ_DLL bool operation::CoordinateOperationContext::getUsePROJAlternativeGridNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621031"></a>

## operation::CoordinateOperationContext::setDiscardSuperseded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1850 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setDiscardSuperseded(bool discard)
```

Реализация для этой записи пока не установлена.

<a id="sym-621032"></a>

## operation::CoordinateOperationContext::getDiscardSuperseded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1852 · prototype

```
PROJ_DLL bool operation::CoordinateOperationContext::getDiscardSuperseded() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621033"></a>

## operation::CoordinateOperationContext::setGridAvailabilityUse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1874 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setGridAvailabilityUse(GridAvailabilityUse use)
```

Реализация для этой записи пока не установлена.

<a id="sym-621034"></a>

## operation::CoordinateOperationContext::getGridAvailabilityUse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1876 · prototype

```
PROJ_DLL GridAvailabilityUse operation::CoordinateOperationContext::getGridAvailabilityUse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621035"></a>

## operation::CoordinateOperationContext::setAllowUseIntermediateCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1891 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setAllowUseIntermediateCRS(IntermediateCRSUse use)
```

Реализация для этой записи пока не установлена.

<a id="sym-621036"></a>

## operation::CoordinateOperationContext::getAllowUseIntermediateCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1893 · prototype

```
PROJ_DLL IntermediateCRSUse operation::CoordinateOperationContext::getAllowUseIntermediateCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621037"></a>

## operation::CoordinateOperationContext::setIntermediateCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1896 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setIntermediateCRS(const std::vector<std::pair<std::string,std::string>> & intermediateCRSAuthCodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-621038"></a>

## operation::CoordinateOperationContext::getIntermediateCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1900 · prototype

```
PROJ_DLL const std::vector<std::pair<std::string,std::string>> & operation::CoordinateOperationContext::getIntermediateCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621039"></a>

## operation::CoordinateOperationContext::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1903 · prototype

```
PROJ_DLL CoordinateOperationContextNNPtr operation::CoordinateOperationContext::create(const io::AuthorityFactoryPtr & authorityFactory,const metadata::ExtentPtr & extent,double accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-621040"></a>

## operation::CoordinateOperationContext::CoordinateOperationContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1907 · prototype

```
PROJ_INTERNAL operation::CoordinateOperationContext::CoordinateOperationContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-621041"></a>

## operation::CoordinateOperationFactory::~CoordinateOperationFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1934 · prototype

```
PROJ_DLL operation::CoordinateOperationFactory::~CoordinateOperationFactory()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621042"></a>

## operation::CoordinateOperationFactory::createOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1937 · prototype

```
PROJ_DLL CoordinateOperationPtr operation::CoordinateOperationFactory::createOperation(const crs::CRSNNPtr & sourceCRS,const crs::CRSNNPtr & targetCRS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621043"></a>

## operation::CoordinateOperationFactory::createOperations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1941 · prototype

```
PROJ_DLL std::vector<CoordinateOperationNNPtr> operation::CoordinateOperationFactory::createOperations(const crs::CRSNNPtr & sourceCRS,const crs::CRSNNPtr & targetCRS,const CoordinateOperationContextNNPtr & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621044"></a>

## operation::CoordinateOperationFactory::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1945 · prototype

```
PROJ_DLL CoordinateOperationFactoryNNPtr operation::CoordinateOperationFactory::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-621045"></a>

## operation::CoordinateOperationFactory::CoordinateOperationFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1948 · prototype

```
PROJ_INTERNAL operation::CoordinateOperationFactory::CoordinateOperationFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-621046"></a>

## cs::AxisDirection::valueOf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 60 · prototype

```
PROJ_DLL const AxisDirection * cs::AxisDirection::valueOf(const std::string & nameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621047"></a>

## cs::AxisDirection::AxisDirection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 106 · prototype

```
cs::AxisDirection::AxisDirection(const std::string & nameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621048"></a>

## cs::Meridian::~Meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 130 · prototype

```
PROJ_DLL cs::Meridian::~Meridian()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621049"></a>

## cs::Meridian::longitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 133 · prototype

```
PROJ_DLL const common::Angle & cs::Meridian::longitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-621050"></a>

## cs::Meridian::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 136 · prototype

```
PROJ_DLL MeridianNNPtr cs::Meridian::create(const common::Angle & longitudeIn)
```

Комментарий исходника

```
non-standard
```

<a id="sym-621051"></a>

## cs::Meridian::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 139 · prototype

```
PROJ_INTERNAL void cs::Meridian::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621052"></a>

## cs::Meridian::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 142 · prototype

```
PROJ_INTERNAL void cs::Meridian::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621053"></a>

## cs::Meridian::Meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 151 · prototype

```
PROJ_INTERNAL cs::Meridian::Meridian(const common::Angle & longitudeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621054"></a>

## cs::Meridian::Meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 156 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA cs::Meridian::Meridian(const Meridian & other)
```

Явное объявление · строки 156–156

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621055"></a>

## cs::Meridian::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 157 · prototype

```
Meridian & cs::Meridian::operator =(const Meridian & other)
```

Явное объявление · строки 157–157

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621056"></a>

## cs::CoordinateSystemAxis::~CoordinateSystemAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 176 · prototype

```
PROJ_DLL cs::CoordinateSystemAxis::~CoordinateSystemAxis()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621057"></a>

## cs::CoordinateSystemAxis::abbreviation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 179 · prototype

```
PROJ_DLL const std::string & cs::CoordinateSystemAxis::abbreviation()
```

Реализация для этой записи пока не установлена.

<a id="sym-621058"></a>

## cs::CoordinateSystemAxis::direction

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 180 · prototype

```
PROJ_DLL const AxisDirection & cs::CoordinateSystemAxis::direction()
```

Реализация для этой записи пока не установлена.

<a id="sym-621059"></a>

## cs::CoordinateSystemAxis::unit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 181 · prototype

```
PROJ_DLL const common::UnitOfMeasure & cs::CoordinateSystemAxis::unit()
```

Реализация для этой записи пока не установлена.

<a id="sym-621060"></a>

## cs::CoordinateSystemAxis::minimumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 182 · prototype

```
PROJ_DLL const util::optional<double> & cs::CoordinateSystemAxis::minimumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-621061"></a>

## cs::CoordinateSystemAxis::maximumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 183 · prototype

```
PROJ_DLL const util::optional<double> & cs::CoordinateSystemAxis::maximumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-621062"></a>

## cs::CoordinateSystemAxis::meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 184 · prototype

```
PROJ_DLL const MeridianPtr & cs::CoordinateSystemAxis::meridian()
```

Реализация для этой записи пока не установлена.

<a id="sym-621063"></a>

## cs::CoordinateSystemAxis::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 188 · prototype

```
PROJ_DLL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::create(const util::PropertyMap & properties,const std::string & abbreviationIn,const AxisDirection & directionIn,const common::UnitOfMeasure & unitIn,const MeridianPtr & meridianIn=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-621064"></a>

## cs::CoordinateSystemAxis::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 203 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystemAxis::_exportToWKT(io::WKTFormatter * formatter,int order,bool disableAbbrev) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621065"></a>

## cs::CoordinateSystemAxis::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 206 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystemAxis::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621066"></a>

## cs::CoordinateSystemAxis::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 209 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystemAxis::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621067"></a>

## cs::CoordinateSystemAxis::normalizeAxisName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 212 · prototype

```
PROJ_INTERNAL std::string cs::CoordinateSystemAxis::normalizeAxisName(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-621068"></a>

## cs::CoordinateSystemAxis::createLAT_NORTH

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 215 · prototype

```
PROJ_INTERNAL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::createLAT_NORTH(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621069"></a>

## cs::CoordinateSystemAxis::createLONG_EAST

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 217 · prototype

```
PROJ_INTERNAL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::createLONG_EAST(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621070"></a>

## cs::CoordinateSystemAxis::alterUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 220 · prototype

```
PROJ_INTERNAL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::alterUnit(const common::UnitOfMeasure & newUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621071"></a>

## cs::CoordinateSystemAxis::CoordinateSystemAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 226 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA cs::CoordinateSystemAxis::CoordinateSystemAxis(const CoordinateSystemAxis & other)
```

Явное объявление · строки 226–226

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621072"></a>

## cs::CoordinateSystemAxis::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 227 · prototype

```
CoordinateSystemAxis & cs::CoordinateSystemAxis::operator =(const CoordinateSystemAxis & other)
```

Явное объявление · строки 227–227

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621073"></a>

## cs::CoordinateSystemAxis::CoordinateSystemAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 229 · prototype

```
PROJ_INTERNAL cs::CoordinateSystemAxis::CoordinateSystemAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-621074"></a>

## cs::CoordinateSystem::~CoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 250 · prototype

```
PROJ_DLL cs::CoordinateSystem::~CoordinateSystem()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621075"></a>

## cs::CoordinateSystem::axisList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 254 · prototype

```
PROJ_DLL const std::vector<CoordinateSystemAxisNNPtr> & cs::CoordinateSystem::axisList()
```

Реализация для этой записи пока не установлена.

<a id="sym-621076"></a>

## cs::CoordinateSystem::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 263 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystem::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621077"></a>

## cs::CoordinateSystem::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 266 · prototype

```
PROJ_INTERNAL std::string cs::CoordinateSystem::getWKT2Type(bool) const
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-621078"></a>

## cs::CoordinateSystem::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 268 · prototype

```
PROJ_INTERNAL bool cs::CoordinateSystem::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621079"></a>

## cs::CoordinateSystem::CoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 276 · prototype

```
PROJ_INTERNAL cs::CoordinateSystem::CoordinateSystem(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621080"></a>

## cs::CoordinateSystem::CoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 281 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA cs::CoordinateSystem::CoordinateSystem(const CoordinateSystem & other)
```

Явное объявление · строки 281–281

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621081"></a>

## cs::CoordinateSystem::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 282 · prototype

```
CoordinateSystem & cs::CoordinateSystem::operator =(const CoordinateSystem & other)
```

Явное объявление · строки 282–282

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621082"></a>

## cs::SphericalCS::~SphericalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 310 · prototype

```
PROJ_DLL cs::SphericalCS::~SphericalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621083"></a>

## cs::SphericalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 316 · prototype

```
PROJ_DLL SphericalCSNNPtr cs::SphericalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2,const CoordinateSystemAxisNNPtr & axis3)
```

Реализация для этой записи пока не установлена.

<a id="sym-621084"></a>

## cs::SphericalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 322 · prototype

```
PROJ_DLL SphericalCSNNPtr cs::SphericalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2)
```

Реализация для этой записи пока не установлена.

<a id="sym-621085"></a>

## cs::SphericalCS::SphericalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 327 · prototype

```
PROJ_INTERNAL cs::SphericalCS::SphericalCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621086"></a>

## cs::SphericalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 331 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::SphericalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 331–333

```
332 Возвращает "spherical"
```

<a id="sym-621087"></a>

## cs::SphericalCS::SphericalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 336 · prototype

```
cs::SphericalCS::SphericalCS(const SphericalCS & other)
```

Явное объявление · строки 336–336

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621088"></a>

## cs::EllipsoidalCS::~EllipsoidalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 358 · prototype

```
PROJ_DLL cs::EllipsoidalCS::~EllipsoidalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621089"></a>

## cs::EllipsoidalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 363 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2)
```

Реализация для этой записи пока не установлена.

<a id="sym-621090"></a>

## cs::EllipsoidalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 368 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2,const CoordinateSystemAxisNNPtr & axis3)
```

Реализация для этой записи пока не установлена.

<a id="sym-621091"></a>

## cs::EllipsoidalCS::createLatitudeLongitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 374 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLatitudeLongitude(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621092"></a>

## cs::EllipsoidalCS::createLatitudeLongitudeEllipsoidalHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 376 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLatitudeLongitudeEllipsoidalHeight(const common::UnitOfMeasure & angularUnit,const common::UnitOfMeasure & linearUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621093"></a>

## cs::EllipsoidalCS::createLongitudeLatitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 381 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLongitudeLatitude(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621094"></a>

## cs::EllipsoidalCS::createLongitudeLatitudeEllipsoidalHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 383 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLongitudeLatitudeEllipsoidalHeight(const common::UnitOfMeasure & angularUnit,const common::UnitOfMeasure & linearUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621095"></a>

## cs::EllipsoidalCS::axisOrder

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 403 · prototype

```
PROJ_INTERNAL AxisOrder cs::EllipsoidalCS::axisOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621096"></a>

## cs::EllipsoidalCS::alterAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 406 · prototype

```
PROJ_INTERNAL EllipsoidalCSNNPtr cs::EllipsoidalCS::alterAngularUnit(const common::UnitOfMeasure & angularUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621097"></a>

## cs::EllipsoidalCS::alterLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 409 · prototype

```
PROJ_INTERNAL EllipsoidalCSNNPtr cs::EllipsoidalCS::alterLinearUnit(const common::UnitOfMeasure & linearUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621098"></a>

## cs::EllipsoidalCS::EllipsoidalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 414 · prototype

```
PROJ_INTERNAL cs::EllipsoidalCS::EllipsoidalCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621099"></a>

## cs::EllipsoidalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 418 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::EllipsoidalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 418–420

```
419 Возвращает "ellipsoidal"
```

<a id="sym-621100"></a>

## cs::EllipsoidalCS::EllipsoidalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 423 · prototype

```
cs::EllipsoidalCS::EllipsoidalCS(const EllipsoidalCS & other)
```

Явное объявление · строки 423–423

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621101"></a>

## cs::VerticalCS::~VerticalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 445 · prototype

```
PROJ_DLL cs::VerticalCS::~VerticalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621102"></a>

## cs::VerticalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 449 · prototype

```
PROJ_DLL VerticalCSNNPtr cs::VerticalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-621103"></a>

## cs::VerticalCS::createGravityRelatedHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 453 · prototype

```
PROJ_DLL VerticalCSNNPtr cs::VerticalCS::createGravityRelatedHeight(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621104"></a>

## cs::VerticalCS::VerticalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 463 · prototype

```
PROJ_INTERNAL cs::VerticalCS::VerticalCS(const CoordinateSystemAxisNNPtr & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621105"></a>

## cs::VerticalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 466 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::VerticalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 466–468

```
467 Возвращает "vertical"
```

<a id="sym-621106"></a>

## cs::VerticalCS::VerticalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 471 · prototype

```
cs::VerticalCS::VerticalCS(const VerticalCS & other)
```

Явное объявление · строки 471–471

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621107"></a>

## cs::CartesianCS::~CartesianCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 494 · prototype

```
PROJ_DLL cs::CartesianCS::~CartesianCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621108"></a>

## cs::CartesianCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 498 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2)
```

Реализация для этой записи пока не установлена.

<a id="sym-621109"></a>

## cs::CartesianCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 502 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2,const CoordinateSystemAxisNNPtr & axis3)
```

Реализация для этой записи пока не установлена.

<a id="sym-621110"></a>

## cs::CartesianCS::createEastingNorthing

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 508 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createEastingNorthing(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621111"></a>

## cs::CartesianCS::createNorthingEasting

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 511 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createNorthingEasting(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621112"></a>

## cs::CartesianCS::createNorthPoleEastingSouthNorthingSouth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 514 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createNorthPoleEastingSouthNorthingSouth(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621113"></a>

## cs::CartesianCS::createSouthPoleEastingNorthNorthingNorth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 517 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createSouthPoleEastingNorthNorthingNorth(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621114"></a>

## cs::CartesianCS::createWestingSouthing

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 520 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createWestingSouthing(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621115"></a>

## cs::CartesianCS::createGeocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 523 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createGeocentric(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621116"></a>

## cs::CartesianCS::CartesianCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 533 · prototype

```
PROJ_INTERNAL cs::CartesianCS::CartesianCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621117"></a>

## cs::CartesianCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 537 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::CartesianCS::getWKT2Type(bool) const
```

Границы Ctags · строки 537–539

```
538 Возвращает "Cartesian"
```

<a id="sym-621118"></a>

## cs::CartesianCS::CartesianCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 542 · prototype

```
cs::CartesianCS::CartesianCS(const CartesianCS & other)
```

Явное объявление · строки 542–542

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621119"></a>

## cs::OrdinalCS::~OrdinalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 563 · prototype

```
PROJ_DLL cs::OrdinalCS::~OrdinalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621120"></a>

## cs::OrdinalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 567 · prototype

```
PROJ_DLL OrdinalCSNNPtr cs::OrdinalCS::create(const util::PropertyMap & properties,const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621121"></a>

## cs::OrdinalCS::OrdinalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 571 · prototype

```
PROJ_INTERNAL cs::OrdinalCS::OrdinalCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621122"></a>

## cs::OrdinalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 575 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::OrdinalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 575–577

```
576 Возвращает "ordinal"
```

<a id="sym-621123"></a>

## cs::OrdinalCS::OrdinalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 580 · prototype

```
cs::OrdinalCS::OrdinalCS(const OrdinalCS & other)
```

Явное объявление · строки 580–580

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621124"></a>

## cs::ParametricCS::~ParametricCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 599 · prototype

```
PROJ_DLL cs::ParametricCS::~ParametricCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621125"></a>

## cs::ParametricCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 603 · prototype

```
PROJ_DLL ParametricCSNNPtr cs::ParametricCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621126"></a>

## cs::ParametricCS::ParametricCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 607 · prototype

```
PROJ_INTERNAL cs::ParametricCS::ParametricCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621127"></a>

## cs::ParametricCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 611 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::ParametricCS::getWKT2Type(bool) const
```

Границы Ctags · строки 611–613

```
612 Возвращает "parametric"
```

<a id="sym-621128"></a>

## cs::ParametricCS::ParametricCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 616 · prototype

```
cs::ParametricCS::ParametricCS(const ParametricCS & other)
```

Явное объявление · строки 616–616

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621129"></a>

## cs::TemporalCS::~TemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 637 · prototype

```
PROJ_DLL cs::TemporalCS::~TemporalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621130"></a>

## cs::TemporalCS::TemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 641 · prototype

```
PROJ_INTERNAL cs::TemporalCS::TemporalCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-621131"></a>

## cs::TemporalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 645 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::TemporalCS::getWKT2Type(bool use2019Keywords) const
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-621132"></a>

## cs::TemporalCS::TemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 648 · prototype

```
cs::TemporalCS::TemporalCS(const TemporalCS & other)
```

Явное объявление · строки 648–648

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621133"></a>

## cs::DateTimeTemporalCS::~DateTimeTemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 671 · prototype

```
PROJ_DLL cs::DateTimeTemporalCS::~DateTimeTemporalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621134"></a>

## cs::DateTimeTemporalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 675 · prototype

```
PROJ_DLL DateTimeTemporalCSNNPtr cs::DateTimeTemporalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-621135"></a>

## cs::DateTimeTemporalCS::DateTimeTemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 679 · prototype

```
PROJ_INTERNAL cs::DateTimeTemporalCS::DateTimeTemporalCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-621136"></a>

## cs::DateTimeTemporalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 683 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::DateTimeTemporalCS::getWKT2Type(bool use2019Keywords) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621137"></a>

## cs::DateTimeTemporalCS::DateTimeTemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 686 · prototype

```
cs::DateTimeTemporalCS::DateTimeTemporalCS(const DateTimeTemporalCS & other)
```

Явное объявление · строки 686–686

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621138"></a>

## cs::TemporalCountCS::~TemporalCountCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 707 · prototype

```
PROJ_DLL cs::TemporalCountCS::~TemporalCountCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621139"></a>

## cs::TemporalCountCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 711 · prototype

```
PROJ_DLL TemporalCountCSNNPtr cs::TemporalCountCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-621140"></a>

## cs::TemporalCountCS::TemporalCountCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 715 · prototype

```
PROJ_INTERNAL cs::TemporalCountCS::TemporalCountCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-621141"></a>

## cs::TemporalCountCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 719 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::TemporalCountCS::getWKT2Type(bool use2019Keywords) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621142"></a>

## cs::TemporalCountCS::TemporalCountCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 722 · prototype

```
cs::TemporalCountCS::TemporalCountCS(const TemporalCountCS & other)
```

Явное объявление · строки 722–722

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621143"></a>

## cs::TemporalMeasureCS::~TemporalMeasureCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 743 · prototype

```
PROJ_DLL cs::TemporalMeasureCS::~TemporalMeasureCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621144"></a>

## cs::TemporalMeasureCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 747 · prototype

```
PROJ_DLL TemporalMeasureCSNNPtr cs::TemporalMeasureCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-621145"></a>

## cs::TemporalMeasureCS::TemporalMeasureCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 751 · prototype

```
PROJ_INTERNAL cs::TemporalMeasureCS::TemporalMeasureCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-621146"></a>

## cs::TemporalMeasureCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 755 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::TemporalMeasureCS::getWKT2Type(bool use2019Keywords) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621147"></a>

## cs::TemporalMeasureCS::TemporalMeasureCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinatesystem.hpp, строка 758 · prototype

```
cs::TemporalMeasureCS::TemporalMeasureCS(const TemporalMeasureCS & other)
```

Явное объявление · строки 758–758

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621148"></a>

## crs::CRS::~CRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 94 · prototype

```
PROJ_DLL crs::CRS::~CRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621149"></a>

## crs::CRS::extractGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 99 · prototype

```
PROJ_DLL GeodeticCRSPtr crs::CRS::extractGeodeticCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621150"></a>

## crs::CRS::extractGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 100 · prototype

```
PROJ_DLL GeographicCRSPtr crs::CRS::extractGeographicCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621151"></a>

## crs::CRS::extractVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 101 · prototype

```
PROJ_DLL VerticalCRSPtr crs::CRS::extractVerticalCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621152"></a>

## crs::CRS::createBoundCRSToWGS84IfPossible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 102 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::createBoundCRSToWGS84IfPossible(const io::DatabaseContextPtr & dbContext,operation::CoordinateOperationContext::IntermediateCRSUse allowIntermediateCRSUse) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621153"></a>

## crs::CRS::stripVerticalComponent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 106 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::stripVerticalComponent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621154"></a>

## crs::CRS::canonicalBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 108 · prototype

```
PROJ_DLL const BoundCRSPtr & crs::CRS::canonicalBoundCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-621155"></a>

## crs::CRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 111 · prototype

```
PROJ_DLL std::list<std::pair<CRSNNPtr,int>> crs::CRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Вхождение вызова · строки 111–111

```
111 В теле другой функции вызывается identify(const io::AuthorityFactoryPtr &authorityFactory). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-621156"></a>

## crs::CRS::getNonDeprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 114 · prototype

```
PROJ_DLL std::list<CRSNNPtr> crs::CRS::getNonDeprecated(const io::DatabaseContextNNPtr & dbContext) const
```

Вхождение вызова · строки 114–114

```
114 В теле другой функции вызывается getNonDeprecated(const io::DatabaseContextNNPtr &dbContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-621157"></a>

## crs::CRS::promoteTo3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 117 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::promoteTo3D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Вхождение вызова · строки 117–118

```
117 В теле другой функции вызывается promoteTo3D(const std::string &newName, const io::DatabaseContextPtr &dbContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-621158"></a>

## crs::CRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 120 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621159"></a>

## crs::CRS::shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 128 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621160"></a>

## crs::CRS::alterName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 130 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterName(const std::string & newName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621161"></a>

## crs::CRS::alterId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 132 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterId(const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621162"></a>

## crs::CRS::getExtensionProj4

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 135 · prototype

```
PROJ_INTERNAL const std::string & crs::CRS::getExtensionProj4() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621163"></a>

## crs::CRS::alterGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 138 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterGeodeticCRS(const GeodeticCRSNNPtr & newGeodCRS) const
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается alterGeodeticCRS(const GeodeticCRSNNPtr &newGeodCRS). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-621164"></a>

## crs::CRS::alterCSLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 141 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterCSLinearUnit(const common::UnitOfMeasure & unit) const
```

Вхождение вызова · строки 141–141

```
141 В теле другой функции вызывается alterCSLinearUnit(const common::UnitOfMeasure &unit). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-621165"></a>

## crs::CRS::mustAxisOrderBeSwitchedForVisualization

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 143 · prototype

```
PROJ_INTERNAL bool crs::CRS::mustAxisOrderBeSwitchedForVisualization() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621166"></a>

## crs::CRS::applyAxisOrderReversal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 145 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::applyAxisOrderReversal(const char * nameSuffix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621167"></a>

## crs::CRS::normalizeForVisualization

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 147 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::normalizeForVisualization() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621168"></a>

## crs::CRS::allowNonConformantWKT1Export

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 149 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::allowNonConformantWKT1Export() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621169"></a>

## crs::CRS::attachOriginalCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 152 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::attachOriginalCompoundCRS(const CompoundCRSNNPtr & compoundCRS) const
```

Вхождение вызова · строки 152–152

```
152 В теле другой функции вызывается attachOriginalCompoundCRS(const CompoundCRSNNPtr &compoundCRS). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-621170"></a>

## crs::CRS::promoteTo3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 154 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::promoteTo3D(const std::string & newName,const io::DatabaseContextPtr & dbContext,const cs::CoordinateSystemAxisNNPtr & verticalAxisIfNotAlreadyPresent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621171"></a>

## crs::CRS::hasImplicitCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 159 · prototype

```
PROJ_INTERNAL bool crs::CRS::hasImplicitCS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621172"></a>

## crs::CRS::hasOver

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 161 · prototype

```
PROJ_INTERNAL bool crs::CRS::hasOver() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621173"></a>

## crs::CRS::getResolvedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 164 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::getResolvedCRS(const CRSNNPtr & crs,const io::AuthorityFactoryPtr & authFactory,metadata::ExtentPtr & extentOut)
```

Вхождение вызова · строки 164–166

```
164 В теле другой функции вызывается getResolvedCRS(const CRSNNPtr &crs, const io::AuthorityFactoryPtr &authFactory, metadata::ExtentPtr &extentOut). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-621174"></a>

## crs::CRS::CRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 170 · prototype

```
PROJ_INTERNAL crs::CRS::CRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-621175"></a>

## crs::CRS::CRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 171 · prototype

```
PROJ_INTERNAL crs::CRS::CRS(const CRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621176"></a>

## crs::CRS::setCanonicalBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 173 · prototype

```
PROJ_INTERNAL void crs::CRS::setCanonicalBoundCRS(const BoundCRSNNPtr & boundCRS)
```

Реализация для этой записи пока не установлена.

<a id="sym-621177"></a>

## crs::CRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 175 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::_shallowClone() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-621178"></a>

## crs::CRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 178 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::CRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621179"></a>

## crs::CRS::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 181 · prototype

```
PROJ_INTERNAL void crs::CRS::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-621180"></a>

## crs::SingleCRS::~SingleCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 199 · prototype

```
PROJ_DLL crs::SingleCRS::~SingleCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621181"></a>

## crs::SingleCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 202 · prototype

```
PROJ_DLL const datum::DatumPtr & crs::SingleCRS::datum()
```

Реализация для этой записи пока не установлена.

<a id="sym-621182"></a>

## crs::SingleCRS::datumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 203 · prototype

```
PROJ_DLL const datum::DatumEnsemblePtr & crs::SingleCRS::datumEnsemble()
```

Реализация для этой записи пока не установлена.

<a id="sym-621183"></a>

## crs::SingleCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 204 · prototype

```
PROJ_DLL const cs::CoordinateSystemNNPtr & crs::SingleCRS::coordinateSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-621184"></a>

## crs::SingleCRS::datumNonNull

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 213 · prototype

```
PROJ_INTERNAL const datum::DatumNNPtr crs::SingleCRS::datumNonNull(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621185"></a>

## crs::SingleCRS::SingleCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 217 · prototype

```
PROJ_INTERNAL crs::SingleCRS::SingleCRS(const datum::DatumPtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621186"></a>

## crs::SingleCRS::SingleCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 220 · prototype

```
PROJ_INTERNAL crs::SingleCRS::SingleCRS(const SingleCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621187"></a>

## crs::SingleCRS::baseIsEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 223 · prototype

```
PROJ_INTERNAL bool crs::SingleCRS::baseIsEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621188"></a>

## crs::SingleCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 230 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA SingleCRS & crs::SingleCRS::operator =(const SingleCRS & other)
```

Явное объявление · строки 230–230

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621189"></a>

## crs::GeodeticCRS::~GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 259 · prototype

```
PROJ_DLL crs::GeodeticCRS::~GeodeticCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621190"></a>

## crs::GeodeticCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 262 · prototype

```
PROJ_DLL const datum::GeodeticReferenceFramePtr & crs::GeodeticCRS::datum()
```

Реализация для этой записи пока не установлена.

<a id="sym-621191"></a>

## crs::GeodeticCRS::primeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 264 · prototype

```
PROJ_DLL const datum::PrimeMeridianNNPtr & crs::GeodeticCRS::primeMeridian()
```

Реализация для этой записи пока не установлена.

<a id="sym-621192"></a>

## crs::GeodeticCRS::ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 265 · prototype

```
PROJ_DLL const datum::EllipsoidNNPtr & crs::GeodeticCRS::ellipsoid()
```

Реализация для этой записи пока не установлена.

<a id="sym-621193"></a>

## crs::GeodeticCRS::velocityModel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 271 · prototype

```
PROJ_DLL const std::vector<operation::PointMotionOperationNNPtr> & crs::GeodeticCRS::velocityModel()
```

Вхождение вызова · строки 271–271

```
271 В теле другой функции вызывается velocityModel(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-621194"></a>

## crs::GeodeticCRS::isGeocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 275 · prototype

```
PROJ_DLL bool crs::GeodeticCRS::isGeocentric()
```

Реализация для этой записи пока не установлена.

<a id="sym-621195"></a>

## crs::GeodeticCRS::isSphericalPlanetocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 277 · prototype

```
PROJ_DLL bool crs::GeodeticCRS::isSphericalPlanetocentric()
```

Реализация для этой записи пока не установлена.

<a id="sym-621196"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 280 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFrameNNPtr & datum,const cs::SphericalCSNNPtr & cs)
```

Вхождение вызова · строки 280–282

```
280 В теле другой функции вызывается create(const util::PropertyMap &properties, const datum::GeodeticReferenceFrameNNPtr &datum, const cs::SphericalCSNNPtr &cs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-621197"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 285 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFrameNNPtr & datum,const cs::CartesianCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-621198"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 290 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFramePtr & datum,const datum::DatumEnsemblePtr & datumEnsemble,const cs::SphericalCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-621199"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 296 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFramePtr & datum,const datum::DatumEnsemblePtr & datumEnsemble,const cs::CartesianCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-621200"></a>

## crs::GeodeticCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 304 · prototype

```
PROJ_DLL std::list<std::pair<GeodeticCRSNNPtr,int>> crs::GeodeticCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621201"></a>

## crs::GeodeticCRS::datumNonNull

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 312 · prototype

```
PROJ_INTERNAL const datum::GeodeticReferenceFrameNNPtr crs::GeodeticCRS::datumNonNull(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621202"></a>

## crs::GeodeticCRS::addGeocentricUnitConversionIntoPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 314 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::addGeocentricUnitConversionIntoPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621203"></a>

## crs::GeodeticCRS::addAngularUnitConvertAndAxisSwap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 318 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::addAngularUnitConvertAndAxisSwap(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621204"></a>

## crs::GeodeticCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 320 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621205"></a>

## crs::GeodeticCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 323 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621206"></a>

## crs::GeodeticCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 326 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621207"></a>

## crs::GeodeticCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 329 · prototype

```
PROJ_INTERNAL bool crs::GeodeticCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621208"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 338 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621209"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 341 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::SphericalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621210"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 344 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621211"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 347 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const GeodeticCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621212"></a>

## crs::GeodeticCRS::createEPSG_4978

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 349 · prototype

```
PROJ_INTERNAL GeodeticCRSNNPtr crs::GeodeticCRS::createEPSG_4978()
```

Реализация для этой записи пока не установлена.

<a id="sym-621213"></a>

## crs::GeodeticCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 351 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::GeodeticCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621214"></a>

## crs::GeodeticCRS::_exportToJSONInternal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 353 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToJSONInternal(io::JSONFormatter * formatter,const char * objectName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621215"></a>

## crs::GeodeticCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 358 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::GeodeticCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621216"></a>

## crs::GeodeticCRS::_isEquivalentToNoTypeCheck

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 361 · prototype

```
PROJ_INTERNAL bool crs::GeodeticCRS::_isEquivalentToNoTypeCheck(const util::IComparable * other,util::IComparable::Criterion criterion,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621217"></a>

## crs::GeodeticCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 370 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GeodeticCRS & crs::GeodeticCRS::operator =(const GeodeticCRS & other)
```

Явное объявление · строки 370–370

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621218"></a>

## crs::GeographicCRS::~GeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 387 · prototype

```
PROJ_DLL crs::GeographicCRS::~GeographicCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621219"></a>

## crs::GeographicCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 390 · prototype

```
PROJ_DLL const cs::EllipsoidalCSNNPtr & crs::GeographicCRS::coordinateSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-621220"></a>

## crs::GeographicCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 394 · prototype

```
PROJ_DLL GeographicCRSNNPtr crs::GeographicCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFrameNNPtr & datum,const cs::EllipsoidalCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-621221"></a>

## crs::GeographicCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 398 · prototype

```
PROJ_DLL GeographicCRSNNPtr crs::GeographicCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFramePtr & datum,const datum::DatumEnsemblePtr & datumEnsemble,const cs::EllipsoidalCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-621222"></a>

## crs::GeographicCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 404 · prototype

```
PROJ_DLL GeographicCRSNNPtr crs::GeographicCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621223"></a>

## crs::GeographicCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 421 · prototype

```
PROJ_INTERNAL void crs::GeographicCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621224"></a>

## crs::GeographicCRS::is2DPartOf3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 424 · prototype

```
PROJ_DLL bool crs::GeographicCRS::is2DPartOf3D(util::nn<const GeographicCRS * > other,const io::DatabaseContextPtr & dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-621225"></a>

## crs::GeographicCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 428 · prototype

```
PROJ_INTERNAL bool crs::GeographicCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621226"></a>

## crs::GeographicCRS::GeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 437 · prototype

```
PROJ_INTERNAL crs::GeographicCRS::GeographicCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621227"></a>

## crs::GeographicCRS::GeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 440 · prototype

```
PROJ_INTERNAL crs::GeographicCRS::GeographicCRS(const GeographicCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621228"></a>

## crs::GeographicCRS::createEPSG_4267

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 442 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4267()
```

Реализация для этой записи пока не установлена.

<a id="sym-621229"></a>

## crs::GeographicCRS::createEPSG_4269

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 443 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4269()
```

Реализация для этой записи пока не установлена.

<a id="sym-621230"></a>

## crs::GeographicCRS::createEPSG_4326

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 444 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4326()
```

Реализация для этой записи пока не установлена.

<a id="sym-621231"></a>

## crs::GeographicCRS::createOGC_CRS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 445 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createOGC_CRS84()
```

Реализация для этой записи пока не установлена.

<a id="sym-621232"></a>

## crs::GeographicCRS::createEPSG_4807

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 446 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4807()
```

Реализация для этой записи пока не установлена.

<a id="sym-621233"></a>

## crs::GeographicCRS::createEPSG_4979

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 447 · prototype

```
PROJ_INTERNAL GeographicCRSNNPtr crs::GeographicCRS::createEPSG_4979()
```

Реализация для этой записи пока не установлена.

<a id="sym-621234"></a>

## crs::GeographicCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 449 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::GeographicCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621235"></a>

## crs::GeographicCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 456 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GeographicCRS & crs::GeographicCRS::operator =(const GeographicCRS & other)
```

Явное объявление · строки 456–456

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621236"></a>

## crs::VerticalCRS::~VerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 481 · prototype

```
PROJ_DLL crs::VerticalCRS::~VerticalCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621237"></a>

## crs::VerticalCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 484 · prototype

```
PROJ_DLL const datum::VerticalReferenceFramePtr crs::VerticalCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621238"></a>

## crs::VerticalCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 485 · prototype

```
PROJ_DLL const cs::VerticalCSNNPtr crs::VerticalCRS::coordinateSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621239"></a>

## crs::VerticalCRS::geoidModel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 487 · prototype

```
PROJ_DLL const std::vector<operation::TransformationNNPtr> & crs::VerticalCRS::geoidModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-621240"></a>

## crs::VerticalCRS::velocityModel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 489 · prototype

```
PROJ_DLL const std::vector<operation::PointMotionOperationNNPtr> & crs::VerticalCRS::velocityModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-621241"></a>

## crs::VerticalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 492 · prototype

```
PROJ_DLL VerticalCRSNNPtr crs::VerticalCRS::create(const util::PropertyMap & properties,const datum::VerticalReferenceFrameNNPtr & datumIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621242"></a>

## crs::VerticalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 497 · prototype

```
PROJ_DLL VerticalCRSNNPtr crs::VerticalCRS::create(const util::PropertyMap & properties,const datum::VerticalReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621243"></a>

## crs::VerticalCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 503 · prototype

```
PROJ_DLL std::list<std::pair<VerticalCRSNNPtr,int>> crs::VerticalCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621244"></a>

## crs::VerticalCRS::datumNonNull

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 511 · prototype

```
PROJ_INTERNAL const datum::VerticalReferenceFrameNNPtr crs::VerticalCRS::datumNonNull(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621245"></a>

## crs::VerticalCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 513 · prototype

```
PROJ_INTERNAL void crs::VerticalCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621246"></a>

## crs::VerticalCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 516 · prototype

```
PROJ_INTERNAL void crs::VerticalCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621247"></a>

## crs::VerticalCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 519 · prototype

```
PROJ_INTERNAL void crs::VerticalCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621248"></a>

## crs::VerticalCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 522 · prototype

```
PROJ_INTERNAL bool crs::VerticalCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621249"></a>

## crs::VerticalCRS::VerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 531 · prototype

```
PROJ_INTERNAL crs::VerticalCRS::VerticalCRS(const datum::VerticalReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621250"></a>

## crs::VerticalCRS::VerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 534 · prototype

```
PROJ_INTERNAL crs::VerticalCRS::VerticalCRS(const VerticalCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621251"></a>

## crs::VerticalCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 537 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::VerticalCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621252"></a>

## crs::VerticalCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 541 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL CRSNNPtr crs::VerticalCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621253"></a>

## crs::VerticalCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 545 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA VerticalCRS & crs::VerticalCRS::operator =(const VerticalCRS & other)
```

Явное объявление · строки 545–545

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621254"></a>

## crs::DerivedCRS::~DerivedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 565 · prototype

```
PROJ_DLL crs::DerivedCRS::~DerivedCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621255"></a>

## crs::DerivedCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 568 · prototype

```
PROJ_DLL const SingleCRSNNPtr & crs::DerivedCRS::baseCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-621256"></a>

## crs::DerivedCRS::derivingConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 569 · prototype

```
PROJ_DLL const operation::ConversionNNPtr crs::DerivedCRS::derivingConversion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621257"></a>

## crs::DerivedCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 579 · prototype

```
PROJ_INTERNAL void crs::DerivedCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621258"></a>

## crs::DerivedCRS::DerivedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 586 · prototype

```
PROJ_INTERNAL crs::DerivedCRS::DerivedCRS(const SingleCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CoordinateSystemNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-621259"></a>

## crs::DerivedCRS::DerivedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 589 · prototype

```
PROJ_INTERNAL crs::DerivedCRS::DerivedCRS(const DerivedCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621260"></a>

## crs::DerivedCRS::setDerivingConversionCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 591 · prototype

```
PROJ_INTERNAL void crs::DerivedCRS::setDerivingConversionCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-621261"></a>

## crs::DerivedCRS::baseExportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 593 · prototype

```
PROJ_INTERNAL void crs::DerivedCRS::baseExportToWKT(io::WKTFormatter * formatter,const std::string & keyword,const std::string & baseKeyword) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621262"></a>

## crs::DerivedCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 597 · prototype

```
PROJ_INTERNAL bool crs::DerivedCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621263"></a>

## crs::DerivedCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 603 · prototype

```
PROJ_INTERNAL const char * crs::DerivedCRS::className() const
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-621264"></a>

## crs::DerivedCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 607 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedCRS & crs::DerivedCRS::operator =(const DerivedCRS & other)
```

Явное объявление · строки 607–607

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621265"></a>

## crs::ProjectedCRS::~ProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 639 · prototype

```
PROJ_DLL crs::ProjectedCRS::~ProjectedCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621266"></a>

## crs::ProjectedCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 642 · prototype

```
PROJ_DLL const GeodeticCRSNNPtr & crs::ProjectedCRS::baseCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-621267"></a>

## crs::ProjectedCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 643 · prototype

```
PROJ_DLL const cs::CartesianCSNNPtr & crs::ProjectedCRS::coordinateSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-621268"></a>

## crs::ProjectedCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 646 · prototype

```
PROJ_DLL ProjectedCRSNNPtr crs::ProjectedCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621269"></a>

## crs::ProjectedCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 652 · prototype

```
PROJ_DLL std::list<std::pair<ProjectedCRSNNPtr,int>> crs::ProjectedCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621270"></a>

## crs::ProjectedCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 655 · prototype

```
PROJ_DLL ProjectedCRSNNPtr crs::ProjectedCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621271"></a>

## crs::ProjectedCRS::addUnitConvertAndAxisSwap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 664 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::addUnitConvertAndAxisSwap(const std::vector<cs::CoordinateSystemAxisNNPtr> & axisListIn,io::PROJStringFormatter * formatter,bool axisSpecFound)
```

Реализация для этой записи пока не установлена.

<a id="sym-621272"></a>

## crs::ProjectedCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 668 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621273"></a>

## crs::ProjectedCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 671 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621274"></a>

## crs::ProjectedCRS::alterParametersLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 674 · prototype

```
PROJ_FOR_TEST ProjectedCRSNNPtr crs::ProjectedCRS::alterParametersLinearUnit(const common::UnitOfMeasure & unit,bool convertToNewUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621275"></a>

## crs::ProjectedCRS::ProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 681 · prototype

```
PROJ_INTERNAL crs::ProjectedCRS::ProjectedCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621276"></a>

## crs::ProjectedCRS::ProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 684 · prototype

```
PROJ_INTERNAL crs::ProjectedCRS::ProjectedCRS(const ProjectedCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621277"></a>

## crs::ProjectedCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 686 · prototype

```
PROJ_INTERNAL void crs::ProjectedCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621278"></a>

## crs::ProjectedCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 689 · prototype

```
PROJ_INTERNAL bool crs::ProjectedCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621279"></a>

## crs::ProjectedCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 696 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::ProjectedCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621280"></a>

## crs::ProjectedCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 698 · function

```
PROJ_INTERNAL const char * crs::ProjectedCRS::className() const
```

AST · строки 698–700

```
699 Возвращает "ProjectedCRS"
```

<a id="sym-621281"></a>

## crs::ProjectedCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 704 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL CRSNNPtr crs::ProjectedCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621282"></a>

## crs::ProjectedCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 708 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ProjectedCRS & crs::ProjectedCRS::operator =(const ProjectedCRS & other)
```

Явное объявление · строки 708–708

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621283"></a>

## crs::TemporalCRS::~TemporalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 727 · prototype

```
PROJ_DLL crs::TemporalCRS::~TemporalCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621284"></a>

## crs::TemporalCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 730 · prototype

```
PROJ_DLL const datum::TemporalDatumNNPtr crs::TemporalCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621285"></a>

## crs::TemporalCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 732 · prototype

```
PROJ_DLL const cs::TemporalCSNNPtr crs::TemporalCRS::coordinateSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621286"></a>

## crs::TemporalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 735 · prototype

```
PROJ_DLL TemporalCRSNNPtr crs::TemporalCRS::create(const util::PropertyMap & properties,const datum::TemporalDatumNNPtr & datumIn,const cs::TemporalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621287"></a>

## crs::TemporalCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 740 · prototype

```
PROJ_INTERNAL void crs::TemporalCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621288"></a>

## crs::TemporalCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 743 · prototype

```
PROJ_INTERNAL void crs::TemporalCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621289"></a>

## crs::TemporalCRS::TemporalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 749 · prototype

```
PROJ_INTERNAL crs::TemporalCRS::TemporalCRS(const datum::TemporalDatumNNPtr & datumIn,const cs::TemporalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621290"></a>

## crs::TemporalCRS::TemporalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 751 · prototype

```
PROJ_INTERNAL crs::TemporalCRS::TemporalCRS(const TemporalCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621291"></a>

## crs::TemporalCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 755 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL CRSNNPtr crs::TemporalCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621292"></a>

## crs::TemporalCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 757 · prototype

```
PROJ_INTERNAL bool crs::TemporalCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621293"></a>

## crs::TemporalCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 765 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA TemporalCRS & crs::TemporalCRS::operator =(const TemporalCRS & other)
```

Явное объявление · строки 765–765

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621294"></a>

## crs::EngineeringCRS::~EngineeringCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 791 · prototype

```
PROJ_DLL crs::EngineeringCRS::~EngineeringCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621295"></a>

## crs::EngineeringCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 794 · prototype

```
PROJ_DLL const datum::EngineeringDatumNNPtr crs::EngineeringCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621296"></a>

## crs::EngineeringCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 797 · prototype

```
PROJ_DLL EngineeringCRSNNPtr crs::EngineeringCRS::create(const util::PropertyMap & properties,const datum::EngineeringDatumNNPtr & datumIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621297"></a>

## crs::EngineeringCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 802 · prototype

```
PROJ_INTERNAL void crs::EngineeringCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621298"></a>

## crs::EngineeringCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 805 · prototype

```
PROJ_INTERNAL void crs::EngineeringCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621299"></a>

## crs::EngineeringCRS::EngineeringCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 811 · prototype

```
PROJ_INTERNAL crs::EngineeringCRS::EngineeringCRS(const datum::EngineeringDatumNNPtr & datumIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621300"></a>

## crs::EngineeringCRS::EngineeringCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 813 · prototype

```
PROJ_INTERNAL crs::EngineeringCRS::EngineeringCRS(const EngineeringCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621301"></a>

## crs::EngineeringCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 815 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::EngineeringCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621302"></a>

## crs::EngineeringCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 817 · prototype

```
PROJ_INTERNAL bool crs::EngineeringCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621303"></a>

## crs::EngineeringCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 827 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA EngineeringCRS & crs::EngineeringCRS::operator =(const EngineeringCRS & other)
```

Явное объявление · строки 827–827

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621304"></a>

## crs::ParametricCRS::~ParametricCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 850 · prototype

```
PROJ_DLL crs::ParametricCRS::~ParametricCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621305"></a>

## crs::ParametricCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 853 · prototype

```
PROJ_DLL const datum::ParametricDatumNNPtr crs::ParametricCRS::datum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621306"></a>

## crs::ParametricCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 855 · prototype

```
PROJ_DLL const cs::ParametricCSNNPtr crs::ParametricCRS::coordinateSystem() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621307"></a>

## crs::ParametricCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 858 · prototype

```
PROJ_DLL ParametricCRSNNPtr crs::ParametricCRS::create(const util::PropertyMap & properties,const datum::ParametricDatumNNPtr & datumIn,const cs::ParametricCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621308"></a>

## crs::ParametricCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 863 · prototype

```
PROJ_INTERNAL void crs::ParametricCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621309"></a>

## crs::ParametricCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 866 · prototype

```
PROJ_INTERNAL void crs::ParametricCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621310"></a>

## crs::ParametricCRS::ParametricCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 872 · prototype

```
PROJ_INTERNAL crs::ParametricCRS::ParametricCRS(const datum::ParametricDatumNNPtr & datumIn,const cs::ParametricCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621311"></a>

## crs::ParametricCRS::ParametricCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 874 · prototype

```
PROJ_INTERNAL crs::ParametricCRS::ParametricCRS(const ParametricCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621312"></a>

## crs::ParametricCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 876 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::ParametricCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621313"></a>

## crs::ParametricCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 878 · prototype

```
PROJ_INTERNAL bool crs::ParametricCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621314"></a>

## crs::ParametricCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 888 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ParametricCRS & crs::ParametricCRS::operator =(const ParametricCRS & other)
```

Явное объявление · строки 888–888

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621315"></a>

## crs::InvalidCompoundCRSException::InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 898 · prototype

```
PROJ_INTERNAL crs::InvalidCompoundCRSException::InvalidCompoundCRSException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621316"></a>

## crs::InvalidCompoundCRSException::InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 899 · prototype

```
PROJ_INTERNAL crs::InvalidCompoundCRSException::InvalidCompoundCRSException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-621317"></a>

## crs::InvalidCompoundCRSException::InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 902 · prototype

```
PROJ_DLL crs::InvalidCompoundCRSException::InvalidCompoundCRSException(const InvalidCompoundCRSException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621318"></a>

## crs::InvalidCompoundCRSException::~InvalidCompoundCRSException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 903 · prototype

```
PROJ_DLL crs::InvalidCompoundCRSException::~InvalidCompoundCRSException()
```

Реализация для этой записи пока не установлена.

<a id="sym-621319"></a>

## crs::CompoundCRS::~CompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 926 · prototype

```
PROJ_DLL crs::CompoundCRS::~CompoundCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621320"></a>

## crs::CompoundCRS::componentReferenceSystems

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 930 · prototype

```
PROJ_DLL const std::vector<CRSNNPtr> & crs::CompoundCRS::componentReferenceSystems()
```

Реализация для этой записи пока не установлена.

<a id="sym-621321"></a>

## crs::CompoundCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 933 · prototype

```
PROJ_DLL std::list<std::pair<CompoundCRSNNPtr,int>> crs::CompoundCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621322"></a>

## crs::CompoundCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 936 · prototype

```
PROJ_INTERNAL void crs::CompoundCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621323"></a>

## crs::CompoundCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 941 · prototype

```
PROJ_DLL CompoundCRSNNPtr crs::CompoundCRS::create(const util::PropertyMap & properties,const std::vector<CRSNNPtr> & components)
```

Реализация для этой записи пока не установлена.

<a id="sym-621324"></a>

## crs::CompoundCRS::createLax

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 947 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CompoundCRS::createLax(const util::PropertyMap & properties,const std::vector<CRSNNPtr> & components,const io::DatabaseContextPtr & dbContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-621325"></a>

## crs::CompoundCRS::CompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 955 · prototype

```
PROJ_INTERNAL crs::CompoundCRS::CompoundCRS(const std::vector<CRSNNPtr> & components)
```

Комментарий исходника

```
relaxed: standard say SingleCRSNNPtr
```

<a id="sym-621326"></a>

## crs::CompoundCRS::CompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 956 · prototype

```
PROJ_INTERNAL crs::CompoundCRS::CompoundCRS(const CompoundCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621327"></a>

## crs::CompoundCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 958 · prototype

```
PROJ_INTERNAL void crs::CompoundCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621328"></a>

## crs::CompoundCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 961 · prototype

```
PROJ_INTERNAL void crs::CompoundCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621329"></a>

## crs::CompoundCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 964 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CompoundCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621330"></a>

## crs::CompoundCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 966 · prototype

```
PROJ_INTERNAL bool crs::CompoundCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621331"></a>

## crs::CompoundCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 973 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::CompoundCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621332"></a>

## crs::CompoundCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 979 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA CompoundCRS & crs::CompoundCRS::operator =(const CompoundCRS & other)
```

Явное объявление · строки 979–979

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621333"></a>

## crs::BoundCRS::~BoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1013 · prototype

```
PROJ_DLL crs::BoundCRS::~BoundCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621334"></a>

## crs::BoundCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1016 · prototype

```
PROJ_DLL const CRSNNPtr & crs::BoundCRS::baseCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-621335"></a>

## crs::BoundCRS::baseCRSWithCanonicalBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1017 · prototype

```
PROJ_DLL CRSNNPtr crs::BoundCRS::baseCRSWithCanonicalBoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621336"></a>

## crs::BoundCRS::hubCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1019 · prototype

```
PROJ_DLL const CRSNNPtr & crs::BoundCRS::hubCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-621337"></a>

## crs::BoundCRS::transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1021 · prototype

```
PROJ_DLL const operation::TransformationNNPtr & crs::BoundCRS::transformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-621338"></a>

## crs::BoundCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1024 · prototype

```
PROJ_INTERNAL void crs::BoundCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621339"></a>

## crs::BoundCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1029 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::create(const util::PropertyMap & properties,const CRSNNPtr & baseCRSIn,const CRSNNPtr & hubCRSIn,const operation::TransformationNNPtr & transformationIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621340"></a>

## crs::BoundCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1034 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::create(const CRSNNPtr & baseCRSIn,const CRSNNPtr & hubCRSIn,const operation::TransformationNNPtr & transformationIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621341"></a>

## crs::BoundCRS::createFromTOWGS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1038 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::createFromTOWGS84(const CRSNNPtr & baseCRSIn,const std::vector<double> & TOWGS84Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-621342"></a>

## crs::BoundCRS::createFromNadgrids

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1042 · prototype

```
PROJ_DLL BoundCRSNNPtr crs::BoundCRS::createFromNadgrids(const CRSNNPtr & baseCRSIn,const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-621343"></a>

## crs::BoundCRS::BoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1046 · prototype

```
PROJ_INTERNAL crs::BoundCRS::BoundCRS(const CRSNNPtr & baseCRSIn,const CRSNNPtr & hubCRSIn,const operation::TransformationNNPtr & transformationIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621344"></a>

## crs::BoundCRS::BoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1048 · prototype

```
PROJ_INTERNAL crs::BoundCRS::BoundCRS(const BoundCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621345"></a>

## crs::BoundCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1050 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::BoundCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621346"></a>

## crs::BoundCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1052 · prototype

```
PROJ_INTERNAL void crs::BoundCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621347"></a>

## crs::BoundCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1055 · prototype

```
PROJ_INTERNAL void crs::BoundCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621348"></a>

## crs::BoundCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1058 · prototype

```
PROJ_INTERNAL bool crs::BoundCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621349"></a>

## crs::BoundCRS::shallowCloneAsBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1064 · prototype

```
PROJ_INTERNAL BoundCRSNNPtr crs::BoundCRS::shallowCloneAsBoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621350"></a>

## crs::BoundCRS::isTOWGS84Compatible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1065 · prototype

```
PROJ_INTERNAL bool crs::BoundCRS::isTOWGS84Compatible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621351"></a>

## crs::BoundCRS::getHDatumPROJ4GRIDS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1066 · prototype

```
PROJ_INTERNAL std::string crs::BoundCRS::getHDatumPROJ4GRIDS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621352"></a>

## crs::BoundCRS::getVDatumPROJ4GRIDS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1068 · prototype

```
PROJ_INTERNAL std::string crs::BoundCRS::getVDatumPROJ4GRIDS(const crs::GeographicCRS * geogCRSOfCompoundCRS,const char ** outGeoidCRSValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621353"></a>

## crs::BoundCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1072 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::BoundCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621354"></a>

## crs::BoundCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1078 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA BoundCRS & crs::BoundCRS::operator =(const BoundCRS & other)
```

Явное объявление · строки 1078–1078

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621355"></a>

## crs::DerivedGeodeticCRS::~DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1100 · prototype

```
PROJ_DLL crs::DerivedGeodeticCRS::~DerivedGeodeticCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621356"></a>

## crs::DerivedGeodeticCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1103 · prototype

```
PROJ_DLL const GeodeticCRSNNPtr crs::DerivedGeodeticCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621357"></a>

## crs::DerivedGeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1106 · prototype

```
PROJ_DLL DerivedGeodeticCRSNNPtr crs::DerivedGeodeticCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621358"></a>

## crs::DerivedGeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1112 · prototype

```
PROJ_DLL DerivedGeodeticCRSNNPtr crs::DerivedGeodeticCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::SphericalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621359"></a>

## crs::DerivedGeodeticCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1118 · prototype

```
void crs::DerivedGeodeticCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621360"></a>

## crs::DerivedGeodeticCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1122 · function

```
PROJ_INTERNAL void crs::DerivedGeodeticCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1122–1124

```
1123 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-621361"></a>

## crs::DerivedGeodeticCRS::DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1130 · prototype

```
PROJ_INTERNAL crs::DerivedGeodeticCRS::DerivedGeodeticCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CartesianCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621362"></a>

## crs::DerivedGeodeticCRS::DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1134 · prototype

```
PROJ_INTERNAL crs::DerivedGeodeticCRS::DerivedGeodeticCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::SphericalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621363"></a>

## crs::DerivedGeodeticCRS::DerivedGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1137 · prototype

```
PROJ_INTERNAL crs::DerivedGeodeticCRS::DerivedGeodeticCRS(const DerivedGeodeticCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621364"></a>

## crs::DerivedGeodeticCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1139 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedGeodeticCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621365"></a>

## crs::DerivedGeodeticCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1141 · prototype

```
PROJ_INTERNAL bool crs::DerivedGeodeticCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621366"></a>

## crs::DerivedGeodeticCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1148 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::DerivedGeodeticCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621367"></a>

## crs::DerivedGeodeticCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1151 · prototype

```
PROJ_INTERNAL void crs::DerivedGeodeticCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-621368"></a>

## crs::DerivedGeodeticCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1154 · function

```
PROJ_INTERNAL const char * crs::DerivedGeodeticCRS::className() const
```

AST · строки 1154–1156

```
1155 Возвращает "DerivedGeodeticCRS"
```

<a id="sym-621369"></a>

## crs::DerivedGeodeticCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1162 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedGeodeticCRS & crs::DerivedGeodeticCRS::operator =(const DerivedGeodeticCRS & other)
```

Явное объявление · строки 1162–1162

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621370"></a>

## crs::DerivedGeographicCRS::~DerivedGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1186 · prototype

```
PROJ_DLL crs::DerivedGeographicCRS::~DerivedGeographicCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621371"></a>

## crs::DerivedGeographicCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1189 · prototype

```
PROJ_DLL const GeodeticCRSNNPtr crs::DerivedGeographicCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621372"></a>

## crs::DerivedGeographicCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1192 · prototype

```
PROJ_DLL DerivedGeographicCRSNNPtr crs::DerivedGeographicCRS::create(const util::PropertyMap & properties,const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621373"></a>

## crs::DerivedGeographicCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1198 · prototype

```
PROJ_DLL DerivedGeographicCRSNNPtr crs::DerivedGeographicCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621374"></a>

## crs::DerivedGeographicCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1202 · prototype

```
PROJ_INTERNAL void crs::DerivedGeographicCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621375"></a>

## crs::DerivedGeographicCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1206 · function

```
PROJ_INTERNAL void crs::DerivedGeographicCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1206–1208

```
1207 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-621376"></a>

## crs::DerivedGeographicCRS::DerivedGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1214 · prototype

```
PROJ_INTERNAL crs::DerivedGeographicCRS::DerivedGeographicCRS(const GeodeticCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621377"></a>

## crs::DerivedGeographicCRS::DerivedGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1217 · prototype

```
PROJ_INTERNAL crs::DerivedGeographicCRS::DerivedGeographicCRS(const DerivedGeographicCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621378"></a>

## crs::DerivedGeographicCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1219 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedGeographicCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621379"></a>

## crs::DerivedGeographicCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1221 · prototype

```
PROJ_INTERNAL bool crs::DerivedGeographicCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621380"></a>

## crs::DerivedGeographicCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1228 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::DerivedGeographicCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621381"></a>

## crs::DerivedGeographicCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1230 · function

```
PROJ_INTERNAL const char * crs::DerivedGeographicCRS::className() const
```

AST · строки 1230–1232

```
1231 Возвращает "DerivedGeographicCRS"
```

<a id="sym-621382"></a>

## crs::DerivedGeographicCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1235 · prototype

```
PROJ_INTERNAL void crs::DerivedGeographicCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-621383"></a>

## crs::DerivedGeographicCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1242 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedGeographicCRS & crs::DerivedGeographicCRS::operator =(const DerivedGeographicCRS & other)
```

Явное объявление · строки 1242–1242

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621384"></a>

## crs::DerivedProjectedCRS::~DerivedProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1265 · prototype

```
PROJ_DLL crs::DerivedProjectedCRS::~DerivedProjectedCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621385"></a>

## crs::DerivedProjectedCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1268 · prototype

```
PROJ_DLL const ProjectedCRSNNPtr crs::DerivedProjectedCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621386"></a>

## crs::DerivedProjectedCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1271 · prototype

```
PROJ_DLL DerivedProjectedCRSNNPtr crs::DerivedProjectedCRS::create(const util::PropertyMap & properties,const ProjectedCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621387"></a>

## crs::DerivedProjectedCRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1277 · prototype

```
PROJ_DLL DerivedProjectedCRSNNPtr crs::DerivedProjectedCRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621388"></a>

## crs::DerivedProjectedCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1281 · prototype

```
PROJ_INTERNAL void crs::DerivedProjectedCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621389"></a>

## crs::DerivedProjectedCRS::addUnitConvertAndAxisSwap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1285 · prototype

```
PROJ_INTERNAL void crs::DerivedProjectedCRS::addUnitConvertAndAxisSwap(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621390"></a>

## crs::DerivedProjectedCRS::DerivedProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1290 · prototype

```
PROJ_INTERNAL crs::DerivedProjectedCRS::DerivedProjectedCRS(const ProjectedCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621391"></a>

## crs::DerivedProjectedCRS::DerivedProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1293 · prototype

```
PROJ_INTERNAL crs::DerivedProjectedCRS::DerivedProjectedCRS(const DerivedProjectedCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621392"></a>

## crs::DerivedProjectedCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1295 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedProjectedCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621393"></a>

## crs::DerivedProjectedCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1297 · prototype

```
PROJ_INTERNAL bool crs::DerivedProjectedCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621394"></a>

## crs::DerivedProjectedCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1303 · function

```
PROJ_INTERNAL const char * crs::DerivedProjectedCRS::className() const
```

AST · строки 1303–1305

```
1304 Возвращает "DerivedProjectedCRS"
```

<a id="sym-621395"></a>

## crs::DerivedProjectedCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1311 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedProjectedCRS & crs::DerivedProjectedCRS::operator =(const DerivedProjectedCRS & other)
```

Явное объявление · строки 1311–1311

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621396"></a>

## crs::DerivedVerticalCRS::~DerivedVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1332 · prototype

```
PROJ_DLL crs::DerivedVerticalCRS::~DerivedVerticalCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621397"></a>

## crs::DerivedVerticalCRS::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1335 · prototype

```
PROJ_DLL const VerticalCRSNNPtr crs::DerivedVerticalCRS::baseCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621398"></a>

## crs::DerivedVerticalCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1338 · prototype

```
PROJ_DLL DerivedVerticalCRSNNPtr crs::DerivedVerticalCRS::create(const util::PropertyMap & properties,const VerticalCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621399"></a>

## crs::DerivedVerticalCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1344 · prototype

```
PROJ_INTERNAL void crs::DerivedVerticalCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621400"></a>

## crs::DerivedVerticalCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1348 · function

```
PROJ_INTERNAL void crs::DerivedVerticalCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1348–1350

```
1349 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-621401"></a>

## crs::DerivedVerticalCRS::DerivedVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1356 · prototype

```
PROJ_INTERNAL crs::DerivedVerticalCRS::DerivedVerticalCRS(const VerticalCRSNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const cs::VerticalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621402"></a>

## crs::DerivedVerticalCRS::DerivedVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1359 · prototype

```
PROJ_INTERNAL crs::DerivedVerticalCRS::DerivedVerticalCRS(const DerivedVerticalCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621403"></a>

## crs::DerivedVerticalCRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1361 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedVerticalCRS::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621404"></a>

## crs::DerivedVerticalCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1363 · prototype

```
PROJ_INTERNAL bool crs::DerivedVerticalCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621405"></a>

## crs::DerivedVerticalCRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1370 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::DerivedVerticalCRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621406"></a>

## crs::DerivedVerticalCRS::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1372 · function

```
PROJ_INTERNAL const char * crs::DerivedVerticalCRS::className() const
```

AST · строки 1372–1374

```
1373 Возвращает "DerivedVerticalCRS"
```

<a id="sym-621407"></a>

## crs::DerivedVerticalCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1377 · prototype

```
PROJ_INTERNAL void crs::DerivedVerticalCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-621408"></a>

## crs::DerivedVerticalCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1384 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA DerivedVerticalCRS & crs::DerivedVerticalCRS::operator =(const DerivedVerticalCRS & other)
```

Явное объявление · строки 1384–1384

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621409"></a>

## crs::DerivedCRSTemplate::~DerivedCRSTemplate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1402 · prototype

```
PROJ_DLL crs::DerivedCRSTemplate::~DerivedCRSTemplate()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621410"></a>

## crs::DerivedCRSTemplate::baseCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1416 · prototype

```
PROJ_DLL const BaseNNPtr crs::DerivedCRSTemplate::baseCRS() const
```

Комментарий исходника

```
\brief Return the base CRS of a DerivedCRSTemplate.

@return the base CRS.
```

<a id="sym-621411"></a>

## crs::DerivedCRSTemplate::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1431 · prototype

```
PROJ_DLL NNPtr crs::DerivedCRSTemplate::create(const util::PropertyMap & properties,const BaseNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const CSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621412"></a>

## crs::DerivedCRSTemplate::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1436 · prototype

```
PROJ_INTERNAL void crs::DerivedCRSTemplate::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621413"></a>

## crs::DerivedCRSTemplate::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1440 · function

```
PROJ_INTERNAL void crs::DerivedCRSTemplate::_exportToJSON(io::JSONFormatter * formatter) const
```

Возвращает результат DerivedCRS::_exportToJSON с аргументами formatter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1440–1442

```
1441 Возвращает DerivedCRS::_exportToJSON(formatter)
```

<a id="sym-621414"></a>

## crs::DerivedCRSTemplate::DerivedCRSTemplate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1447 · prototype

```
PROJ_INTERNAL crs::DerivedCRSTemplate::DerivedCRSTemplate(const BaseNNPtr & baseCRSIn,const operation::ConversionNNPtr & derivingConversionIn,const CSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621415"></a>

## crs::DerivedCRSTemplate::DerivedCRSTemplate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1451 · prototype

```
PROJ_INTERNAL crs::DerivedCRSTemplate::DerivedCRSTemplate(const DerivedCRSTemplate & other)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-621416"></a>

## crs::DerivedCRSTemplate::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1453 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::DerivedCRSTemplate::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621417"></a>

## crs::DerivedCRSTemplate::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1455 · prototype

```
PROJ_INTERNAL bool crs::DerivedCRSTemplate::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621418"></a>

## crs::DerivedCRSTemplate::className

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1461 · prototype

```
PROJ_INTERNAL const char * crs::DerivedCRSTemplate::className() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621419"></a>

## crs::DerivedCRSTemplate::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1469 · prototype

```
DerivedCRSTemplate & crs::DerivedCRSTemplate::operator =(const DerivedCRSTemplate & other)
```

Явное объявление · строки 1469–1469

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621420"></a>

## crs::DerivedEngineeringCRSTraits::CRSName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1480 · prototype

```
const std::string & crs::DerivedEngineeringCRSTraits::CRSName()
```

Комментарий исходника

```
old x86_64-w64-mingw32-g++ has issues with static variables. use method
instead
```

<a id="sym-621421"></a>

## crs::DerivedEngineeringCRSTraits::WKTKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1481 · prototype

```
const std::string & crs::DerivedEngineeringCRSTraits::WKTKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-621422"></a>

## crs::DerivedEngineeringCRSTraits::WKTBaseKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1482 · prototype

```
const std::string & crs::DerivedEngineeringCRSTraits::WKTBaseKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-621423"></a>

## crs::DerivedParametricCRSTraits::CRSName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1518 · prototype

```
const std::string & crs::DerivedParametricCRSTraits::CRSName()
```

Комментарий исходника

```
old x86_64-w64-mingw32-g++ has issues with static variables. use method
instead
```

<a id="sym-621424"></a>

## crs::DerivedParametricCRSTraits::WKTKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1519 · prototype

```
const std::string & crs::DerivedParametricCRSTraits::WKTKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-621425"></a>

## crs::DerivedParametricCRSTraits::WKTBaseKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1520 · prototype

```
const std::string & crs::DerivedParametricCRSTraits::WKTBaseKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-621426"></a>

## crs::DerivedTemporalCRSTraits::CRSName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1555 · prototype

```
const std::string & crs::DerivedTemporalCRSTraits::CRSName()
```

Комментарий исходника

```
old x86_64-w64-mingw32-g++ has issues with static variables. use method
instead
```

<a id="sym-621427"></a>

## crs::DerivedTemporalCRSTraits::WKTKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1556 · prototype

```
const std::string & crs::DerivedTemporalCRSTraits::WKTKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-621428"></a>

## crs::DerivedTemporalCRSTraits::WKTBaseKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/crs.hpp, строка 1557 · prototype

```
const std::string & crs::DerivedTemporalCRSTraits::WKTBaseKeyword()
```

Реализация для этой записи пока не установлена.

<a id="sym-621429"></a>

## datum::Datum::~Datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 68 · prototype

```
PROJ_DLL datum::Datum::~Datum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621430"></a>

## datum::Datum::anchorDefinition

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 71 · prototype

```
PROJ_DLL const util::optional<std::string> & datum::Datum::anchorDefinition() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621431"></a>

## datum::Datum::publicationDate

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 72 · prototype

```
PROJ_DLL const util::optional<common::DateTime> & datum::Datum::publicationDate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621432"></a>

## datum::Datum::conventionalRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 73 · prototype

```
PROJ_DLL const common::IdentifiedObjectPtr & datum::Datum::conventionalRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621433"></a>

## datum::Datum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 76 · prototype

```
PROJ_INTERNAL bool datum::Datum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621434"></a>

## datum::Datum::Datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 84 · prototype

```
PROJ_INTERNAL datum::Datum::Datum()
```

Реализация для этой записи пока не установлена.

<a id="sym-621435"></a>

## datum::Datum::setAnchor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 93 · prototype

```
PROJ_INTERNAL void datum::Datum::setAnchor(const util::optional<std::string> & anchor)
```

Реализация для этой записи пока не установлена.

<a id="sym-621436"></a>

## datum::Datum::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 96 · prototype

```
PROJ_INTERNAL void datum::Datum::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-621437"></a>

## datum::Datum::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 101 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Datum & datum::Datum::operator =(const Datum & other)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621438"></a>

## datum::Datum::Datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 102 · prototype

```
datum::Datum::Datum(const Datum & other)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621439"></a>

## datum::DatumEnsemble::~DatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 132 · prototype

```
PROJ_DLL datum::DatumEnsemble::~DatumEnsemble()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621440"></a>

## datum::DatumEnsemble::datums

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 135 · prototype

```
PROJ_DLL const std::vector<DatumNNPtr> & datum::DatumEnsemble::datums() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621441"></a>

## datum::DatumEnsemble::positionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 137 · prototype

```
PROJ_DLL const metadata::PositionalAccuracyNNPtr & datum::DatumEnsemble::positionalAccuracy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621442"></a>

## datum::DatumEnsemble::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 139 · prototype

```
PROJ_DLL DatumEnsembleNNPtr datum::DatumEnsemble::create(const util::PropertyMap & properties,const std::vector<DatumNNPtr> & datumsIn,const metadata::PositionalAccuracyNNPtr & accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-621443"></a>

## datum::DatumEnsemble::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 145 · prototype

```
PROJ_INTERNAL void datum::DatumEnsemble::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621444"></a>

## datum::DatumEnsemble::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 148 · prototype

```
PROJ_INTERNAL void datum::DatumEnsemble::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621445"></a>

## datum::DatumEnsemble::asDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 152 · prototype

```
PROJ_FOR_TEST DatumNNPtr datum::DatumEnsemble::asDatum(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621446"></a>

## datum::DatumEnsemble::DatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 162 · prototype

```
PROJ_INTERNAL datum::DatumEnsemble::DatumEnsemble(const std::vector<DatumNNPtr> & datumsIn,const metadata::PositionalAccuracyNNPtr & accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-621447"></a>

## datum::DatumEnsemble::DatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 169 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::DatumEnsemble::DatumEnsemble(const DatumEnsemble & other)
```

Явное объявление · строки 169–169

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621448"></a>

## datum::DatumEnsemble::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 170 · prototype

```
DatumEnsemble & datum::DatumEnsemble::operator =(const DatumEnsemble & other)
```

Явное объявление · строки 170–170

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621449"></a>

## datum::PrimeMeridian::~PrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 193 · prototype

```
PROJ_DLL datum::PrimeMeridian::~PrimeMeridian()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621450"></a>

## datum::PrimeMeridian::longitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 196 · prototype

```
PROJ_DLL const common::Angle & datum::PrimeMeridian::longitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-621451"></a>

## datum::PrimeMeridian::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 200 · prototype

```
PROJ_DLL PrimeMeridianNNPtr datum::PrimeMeridian::create(const util::PropertyMap & properties,const common::Angle & longitudeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621452"></a>

## datum::PrimeMeridian::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 214 · prototype

```
PROJ_INTERNAL void datum::PrimeMeridian::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621453"></a>

## datum::PrimeMeridian::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 217 · prototype

```
PROJ_INTERNAL void datum::PrimeMeridian::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621454"></a>

## datum::PrimeMeridian::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 220 · prototype

```
PROJ_INTERNAL bool datum::PrimeMeridian::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621455"></a>

## datum::PrimeMeridian::getPROJStringWellKnownName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 227 · prototype

```
PROJ_INTERNAL std::string datum::PrimeMeridian::getPROJStringWellKnownName(const common::Angle & angle)
```

Реализация для этой записи пока не установлена.

<a id="sym-621456"></a>

## datum::PrimeMeridian::PrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 235 · prototype

```
PROJ_INTERNAL datum::PrimeMeridian::PrimeMeridian(const common::Angle & angle=common::Angle ())
```

Реализация для этой записи пока не установлена.

<a id="sym-621457"></a>

## datum::PrimeMeridian::PrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 241 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::PrimeMeridian::PrimeMeridian(const PrimeMeridian & other)
```

Явное объявление · строки 241–241

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621458"></a>

## datum::PrimeMeridian::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 242 · prototype

```
PrimeMeridian & datum::PrimeMeridian::operator =(const PrimeMeridian & other)
```

Явное объявление · строки 242–242

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621459"></a>

## datum::PrimeMeridian::createGREENWICH

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 244 · prototype

```
PROJ_INTERNAL const PrimeMeridianNNPtr datum::PrimeMeridian::createGREENWICH()
```

Реализация для этой записи пока не установлена.

<a id="sym-621460"></a>

## datum::PrimeMeridian::createREFERENCE_MERIDIAN

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 245 · prototype

```
PROJ_INTERNAL const PrimeMeridianNNPtr datum::PrimeMeridian::createREFERENCE_MERIDIAN()
```

Реализация для этой записи пока не установлена.

<a id="sym-621461"></a>

## datum::PrimeMeridian::createPARIS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 246 · prototype

```
PROJ_INTERNAL const PrimeMeridianNNPtr datum::PrimeMeridian::createPARIS()
```

Реализация для этой записи пока не установлена.

<a id="sym-621462"></a>

## datum::Ellipsoid::~Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 270 · prototype

```
PROJ_DLL datum::Ellipsoid::~Ellipsoid()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621463"></a>

## datum::Ellipsoid::semiMajorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 273 · prototype

```
PROJ_DLL const common::Length & datum::Ellipsoid::semiMajorAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-621464"></a>

## datum::Ellipsoid::inverseFlattening

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 277 · prototype

```
PROJ_DLL const util::optional<common::Scale> & datum::Ellipsoid::inverseFlattening()
```

Реализация для этой записи пока не установлена.

<a id="sym-621465"></a>

## datum::Ellipsoid::semiMinorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 279 · prototype

```
PROJ_DLL const util::optional<common::Length> & datum::Ellipsoid::semiMinorAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-621466"></a>

## datum::Ellipsoid::isSphere

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 280 · prototype

```
PROJ_DLL bool datum::Ellipsoid::isSphere()
```

Реализация для этой записи пока не установлена.

<a id="sym-621467"></a>

## datum::Ellipsoid::semiMedianAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 283 · prototype

```
PROJ_DLL const util::optional<common::Length> & datum::Ellipsoid::semiMedianAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-621468"></a>

## datum::Ellipsoid::computedInverseFlattening

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 287 · prototype

```
PROJ_DLL double datum::Ellipsoid::computedInverseFlattening()
```

Реализация для этой записи пока не установлена.

<a id="sym-621469"></a>

## datum::Ellipsoid::squaredEccentricity

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 288 · prototype

```
PROJ_DLL double datum::Ellipsoid::squaredEccentricity()
```

Реализация для этой записи пока не установлена.

<a id="sym-621470"></a>

## datum::Ellipsoid::computeSemiMinorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 289 · prototype

```
PROJ_DLL common::Length datum::Ellipsoid::computeSemiMinorAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621471"></a>

## datum::Ellipsoid::celestialBody

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 291 · prototype

```
PROJ_DLL const std::string & datum::Ellipsoid::celestialBody()
```

Реализация для этой записи пока не установлена.

<a id="sym-621472"></a>

## datum::Ellipsoid::createSphere

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 296 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::createSphere(const util::PropertyMap & properties,const common::Length & radius,const std::string & celestialBody=EARTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-621473"></a>

## datum::Ellipsoid::createFlattenedSphere

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 301 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::createFlattenedSphere(const util::PropertyMap & properties,const common::Length & semiMajorAxisIn,const common::Scale & invFlattening,const std::string & celestialBody=EARTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-621474"></a>

## datum::Ellipsoid::createTwoAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 307 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::createTwoAxis(const util::PropertyMap & properties,const common::Length & semiMajorAxisIn,const common::Length & semiMinorAxisIn,const std::string & celestialBody=EARTH)
```

Реализация для этой записи пока не установлена.

<a id="sym-621475"></a>

## datum::Ellipsoid::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 312 · prototype

```
PROJ_DLL EllipsoidNNPtr datum::Ellipsoid::identify() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621476"></a>

## datum::Ellipsoid::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 324 · prototype

```
PROJ_INTERNAL void datum::Ellipsoid::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621477"></a>

## datum::Ellipsoid::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 327 · prototype

```
PROJ_INTERNAL bool datum::Ellipsoid::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621478"></a>

## datum::Ellipsoid::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 333 · prototype

```
PROJ_INTERNAL void datum::Ellipsoid::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621479"></a>

## datum::Ellipsoid::guessBodyName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 338 · prototype

```
PROJ_INTERNAL std::string datum::Ellipsoid::guessBodyName(const io::DatabaseContextPtr & dbContext,double a)
```

Реализация для этой записи пока не установлена.

<a id="sym-621480"></a>

## datum::Ellipsoid::lookForProjWellKnownEllps

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 340 · prototype

```
PROJ_INTERNAL bool datum::Ellipsoid::lookForProjWellKnownEllps(std::string & projEllpsName,std::string & ellpsName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621481"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 352 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const common::Length & radius,const std::string & celestialBody)
```

Реализация для этой записи пока не установлена.

<a id="sym-621482"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 355 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const common::Length & semiMajorAxisIn,const common::Scale & invFlattening,const std::string & celestialBody)
```

Реализация для этой записи пока не установлена.

<a id="sym-621483"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 359 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const common::Length & semiMajorAxisIn,const common::Length & semiMinorAxisIn,const std::string & celestialBody)
```

Реализация для этой записи пока не установлена.

<a id="sym-621484"></a>

## datum::Ellipsoid::Ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 363 · prototype

```
PROJ_INTERNAL datum::Ellipsoid::Ellipsoid(const Ellipsoid & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621485"></a>

## datum::Ellipsoid::createCLARKE_1866

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 367 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL const EllipsoidNNPtr datum::Ellipsoid::createCLARKE_1866()
```

Реализация для этой записи пока не установлена.

<a id="sym-621486"></a>

## datum::Ellipsoid::createWGS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 368 · prototype

```
PROJ_INTERNAL const EllipsoidNNPtr datum::Ellipsoid::createWGS84()
```

Реализация для этой записи пока не установлена.

<a id="sym-621487"></a>

## datum::Ellipsoid::createGRS1980

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 369 · prototype

```
PROJ_INTERNAL const EllipsoidNNPtr datum::Ellipsoid::createGRS1980()
```

Реализация для этой записи пока не установлена.

<a id="sym-621488"></a>

## datum::Ellipsoid::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 373 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Ellipsoid & datum::Ellipsoid::operator =(const Ellipsoid & other)
```

Явное объявление · строки 373–373

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621489"></a>

## datum::GeodeticReferenceFrame::~GeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 402 · prototype

```
PROJ_DLL datum::GeodeticReferenceFrame::~GeodeticReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621490"></a>

## datum::GeodeticReferenceFrame::primeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 405 · prototype

```
PROJ_DLL const PrimeMeridianNNPtr & datum::GeodeticReferenceFrame::primeMeridian()
```

Реализация для этой записи пока не установлена.

<a id="sym-621491"></a>

## datum::GeodeticReferenceFrame::ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 409 · prototype

```
PROJ_DLL const EllipsoidNNPtr & datum::GeodeticReferenceFrame::ellipsoid()
```

Комментарий исходника

```
We constraint more than the standard into which the ellipsoid might
be omitted for a CRS with a non-ellipsoidal CS
```

<a id="sym-621492"></a>

## datum::GeodeticReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 413 · prototype

```
PROJ_DLL GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::create(const util::PropertyMap & properties,const EllipsoidNNPtr & ellipsoid,const util::optional<std::string> & anchor,const PrimeMeridianNNPtr & primeMeridian)
```

Реализация для этой записи пока не установлена.

<a id="sym-621493"></a>

## datum::GeodeticReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 424 · prototype

```
PROJ_INTERNAL void datum::GeodeticReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621494"></a>

## datum::GeodeticReferenceFrame::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 427 · prototype

```
PROJ_INTERNAL void datum::GeodeticReferenceFrame::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621495"></a>

## datum::GeodeticReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 430 · prototype

```
PROJ_INTERNAL bool datum::GeodeticReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621496"></a>

## datum::GeodeticReferenceFrame::isEquivalentToNoExactTypeCheck

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 436 · prototype

```
PROJ_INTERNAL bool datum::GeodeticReferenceFrame::isEquivalentToNoExactTypeCheck(const util::IComparable * other,util::IComparable::Criterion criterion,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621497"></a>

## datum::GeodeticReferenceFrame::GeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 448 · prototype

```
PROJ_INTERNAL datum::GeodeticReferenceFrame::GeodeticReferenceFrame(const EllipsoidNNPtr & ellipsoidIn,const PrimeMeridianNNPtr & primeMeridianIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621498"></a>

## datum::GeodeticReferenceFrame::createEPSG_6267

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 452 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL const GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::createEPSG_6267()
```

Реализация для этой записи пока не установлена.

<a id="sym-621499"></a>

## datum::GeodeticReferenceFrame::createEPSG_6269

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 453 · prototype

```
PROJ_INTERNAL const GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::createEPSG_6269()
```

Реализация для этой записи пока не установлена.

<a id="sym-621500"></a>

## datum::GeodeticReferenceFrame::createEPSG_6326

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 454 · prototype

```
PROJ_INTERNAL const GeodeticReferenceFrameNNPtr datum::GeodeticReferenceFrame::createEPSG_6326()
```

Реализация для этой записи пока не установлена.

<a id="sym-621501"></a>

## datum::GeodeticReferenceFrame::hasEquivalentNameToUsingAlias

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 456 · prototype

```
bool datum::GeodeticReferenceFrame::hasEquivalentNameToUsingAlias(const IdentifiedObject * other,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621502"></a>

## datum::GeodeticReferenceFrame::GeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 462 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::GeodeticReferenceFrame::GeodeticReferenceFrame(const GeodeticReferenceFrame & other)
```

Явное объявление · строки 462–462

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621503"></a>

## datum::GeodeticReferenceFrame::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 464 · prototype

```
GeodeticReferenceFrame & datum::GeodeticReferenceFrame::operator =(const GeodeticReferenceFrame & other)
```

Явное объявление · строки 464–464

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621504"></a>

## datum::DynamicGeodeticReferenceFrame::~DynamicGeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 489 · prototype

```
PROJ_DLL datum::DynamicGeodeticReferenceFrame::~DynamicGeodeticReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621505"></a>

## datum::DynamicGeodeticReferenceFrame::frameReferenceEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 492 · prototype

```
PROJ_DLL const common::Measure & datum::DynamicGeodeticReferenceFrame::frameReferenceEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621506"></a>

## datum::DynamicGeodeticReferenceFrame::deformationModelName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 493 · prototype

```
PROJ_DLL const util::optional<std::string> & datum::DynamicGeodeticReferenceFrame::deformationModelName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621507"></a>

## datum::DynamicGeodeticReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 497 · prototype

```
PROJ_DLL DynamicGeodeticReferenceFrameNNPtr datum::DynamicGeodeticReferenceFrame::create(const util::PropertyMap & properties,const EllipsoidNNPtr & ellipsoid,const util::optional<std::string> & anchor,const PrimeMeridianNNPtr & primeMeridian,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621508"></a>

## datum::DynamicGeodeticReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 504 · prototype

```
PROJ_INTERNAL bool datum::DynamicGeodeticReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621509"></a>

## datum::DynamicGeodeticReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 510 · prototype

```
PROJ_INTERNAL void datum::DynamicGeodeticReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621510"></a>

## datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 519 · prototype

```
PROJ_INTERNAL datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame(const EllipsoidNNPtr & ellipsoidIn,const PrimeMeridianNNPtr & primeMeridianIn,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621511"></a>

## datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 528 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::DynamicGeodeticReferenceFrame::DynamicGeodeticReferenceFrame(const DynamicGeodeticReferenceFrame & other)
```

Явное объявление · строки 528–528

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621512"></a>

## datum::DynamicGeodeticReferenceFrame::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 531 · prototype

```
DynamicGeodeticReferenceFrame & datum::DynamicGeodeticReferenceFrame::operator =(const DynamicGeodeticReferenceFrame & other)
```

Явное объявление · строки 531–531

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621513"></a>

## datum::RealizationMethod::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 548 · prototype

```
datum::RealizationMethod::PROJ_FRIEND_OPTIONAL(RealizationMethod)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-621514"></a>

## datum::RealizationMethod::RealizationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 549 · prototype

```
PROJ_DLL datum::RealizationMethod::RealizationMethod(const std::string & nameIn=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-621515"></a>

## datum::RealizationMethod::RealizationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 551 · prototype

```
PROJ_DLL datum::RealizationMethod::RealizationMethod(const RealizationMethod & other)
```

Явное объявление · строки 551–551

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-621516"></a>

## datum::RealizationMethod::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 552 · prototype

```
PROJ_DLL RealizationMethod & datum::RealizationMethod::operator =(const RealizationMethod & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621517"></a>

## datum::VerticalReferenceFrame::~VerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 574 · prototype

```
PROJ_DLL datum::VerticalReferenceFrame::~VerticalReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621518"></a>

## datum::VerticalReferenceFrame::realizationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 577 · prototype

```
PROJ_DLL const util::optional<RealizationMethod> & datum::VerticalReferenceFrame::realizationMethod() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621519"></a>

## datum::VerticalReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 581 · prototype

```
PROJ_DLL VerticalReferenceFrameNNPtr datum::VerticalReferenceFrame::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor=util::optional<std::string> (),const util::optional<RealizationMethod> & realizationMethodIn=util::optional<RealizationMethod> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-621520"></a>

## datum::VerticalReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 588 · prototype

```
PROJ_INTERNAL bool datum::VerticalReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621521"></a>

## datum::VerticalReferenceFrame::isEquivalentToNoExactTypeCheck

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 594 · prototype

```
PROJ_INTERNAL bool datum::VerticalReferenceFrame::isEquivalentToNoExactTypeCheck(const util::IComparable * other,util::IComparable::Criterion criterion,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621522"></a>

## datum::VerticalReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 598 · prototype

```
PROJ_INTERNAL void datum::VerticalReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621523"></a>

## datum::VerticalReferenceFrame::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 601 · prototype

```
PROJ_INTERNAL void datum::VerticalReferenceFrame::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621524"></a>

## datum::VerticalReferenceFrame::getWKT1DatumType

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 604 · prototype

```
PROJ_INTERNAL const std::string & datum::VerticalReferenceFrame::getWKT1DatumType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621525"></a>

## datum::VerticalReferenceFrame::VerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 613 · prototype

```
PROJ_INTERNAL datum::VerticalReferenceFrame::VerticalReferenceFrame(const util::optional<RealizationMethod> & realizationMethodIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621526"></a>

## datum::DynamicVerticalReferenceFrame::~DynamicVerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 643 · prototype

```
PROJ_DLL datum::DynamicVerticalReferenceFrame::~DynamicVerticalReferenceFrame()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621527"></a>

## datum::DynamicVerticalReferenceFrame::frameReferenceEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 646 · prototype

```
PROJ_DLL const common::Measure & datum::DynamicVerticalReferenceFrame::frameReferenceEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621528"></a>

## datum::DynamicVerticalReferenceFrame::deformationModelName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 647 · prototype

```
PROJ_DLL const util::optional<std::string> & datum::DynamicVerticalReferenceFrame::deformationModelName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621529"></a>

## datum::DynamicVerticalReferenceFrame::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 651 · prototype

```
PROJ_DLL DynamicVerticalReferenceFrameNNPtr datum::DynamicVerticalReferenceFrame::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor,const util::optional<RealizationMethod> & realizationMethodIn,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621530"></a>

## datum::DynamicVerticalReferenceFrame::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 658 · prototype

```
PROJ_INTERNAL bool datum::DynamicVerticalReferenceFrame::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621531"></a>

## datum::DynamicVerticalReferenceFrame::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 664 · prototype

```
PROJ_INTERNAL void datum::DynamicVerticalReferenceFrame::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621532"></a>

## datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 673 · prototype

```
PROJ_INTERNAL datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame(const util::optional<RealizationMethod> & realizationMethodIn,const common::Measure & frameReferenceEpochIn,const util::optional<std::string> & deformationModelNameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621533"></a>

## datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 681 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA datum::DynamicVerticalReferenceFrame::DynamicVerticalReferenceFrame(const DynamicVerticalReferenceFrame & other)
```

Явное объявление · строки 681–681

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621534"></a>

## datum::DynamicVerticalReferenceFrame::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 684 · prototype

```
DynamicVerticalReferenceFrame & datum::DynamicVerticalReferenceFrame::operator =(const DynamicVerticalReferenceFrame & other)
```

Явное объявление · строки 684–684

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621535"></a>

## datum::TemporalDatum::~TemporalDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 703 · prototype

```
PROJ_DLL datum::TemporalDatum::~TemporalDatum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621536"></a>

## datum::TemporalDatum::temporalOrigin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 706 · prototype

```
PROJ_DLL const common::DateTime & datum::TemporalDatum::temporalOrigin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621537"></a>

## datum::TemporalDatum::calendar

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 707 · prototype

```
PROJ_DLL const std::string & datum::TemporalDatum::calendar() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621538"></a>

## datum::TemporalDatum::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 713 · prototype

```
PROJ_DLL TemporalDatumNNPtr datum::TemporalDatum::create(const util::PropertyMap & properties,const common::DateTime & temporalOriginIn,const std::string & calendarIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621539"></a>

## datum::TemporalDatum::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 718 · prototype

```
PROJ_INTERNAL void datum::TemporalDatum::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621540"></a>

## datum::TemporalDatum::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 721 · prototype

```
PROJ_INTERNAL void datum::TemporalDatum::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621541"></a>

## datum::TemporalDatum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 724 · prototype

```
PROJ_INTERNAL bool datum::TemporalDatum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621542"></a>

## datum::TemporalDatum::TemporalDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 732 · prototype

```
PROJ_INTERNAL datum::TemporalDatum::TemporalDatum(const common::DateTime & temporalOriginIn,const std::string & calendarIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621543"></a>

## datum::EngineeringDatum::~EngineeringDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 760 · prototype

```
PROJ_DLL datum::EngineeringDatum::~EngineeringDatum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621544"></a>

## datum::EngineeringDatum::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 765 · prototype

```
PROJ_DLL EngineeringDatumNNPtr datum::EngineeringDatum::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor=util::optional<std::string> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-621545"></a>

## datum::EngineeringDatum::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 770 · prototype

```
PROJ_INTERNAL void datum::EngineeringDatum::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621546"></a>

## datum::EngineeringDatum::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 773 · prototype

```
PROJ_INTERNAL void datum::EngineeringDatum::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621547"></a>

## datum::EngineeringDatum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 776 · prototype

```
PROJ_INTERNAL bool datum::EngineeringDatum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621548"></a>

## datum::EngineeringDatum::EngineeringDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 784 · prototype

```
PROJ_INTERNAL datum::EngineeringDatum::EngineeringDatum()
```

Реализация для этой записи пока не установлена.

<a id="sym-621549"></a>

## datum::ParametricDatum::~ParametricDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 808 · prototype

```
PROJ_DLL datum::ParametricDatum::~ParametricDatum()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621550"></a>

## datum::ParametricDatum::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 813 · prototype

```
PROJ_DLL ParametricDatumNNPtr datum::ParametricDatum::create(const util::PropertyMap & properties,const util::optional<std::string> & anchor=util::optional<std::string> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-621551"></a>

## datum::ParametricDatum::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 818 · prototype

```
PROJ_INTERNAL void datum::ParametricDatum::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621552"></a>

## datum::ParametricDatum::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 821 · prototype

```
PROJ_INTERNAL void datum::ParametricDatum::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621553"></a>

## datum::ParametricDatum::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 824 · prototype

```
PROJ_INTERNAL bool datum::ParametricDatum::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621554"></a>

## datum::ParametricDatum::ParametricDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/datum.hpp, строка 832 · prototype

```
PROJ_INTERNAL datum::ParametricDatum::ParametricDatum()
```

Реализация для этой записи пока не установлена.

<a id="sym-621555"></a>

## io::WKTFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 221 · prototype

```
PROJ_DLL WKTFormatterNNPtr io::WKTFormatter::create(Convention convention=Convention::WKT2,DatabaseContextPtr dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-621556"></a>

## io::WKTFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 223 · prototype

```
PROJ_DLL WKTFormatterNNPtr io::WKTFormatter::create(const WKTFormatterNNPtr & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621557"></a>

## io::WKTFormatter::~WKTFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 225 · prototype

```
PROJ_DLL io::WKTFormatter::~WKTFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621558"></a>

## io::WKTFormatter::setMultiLine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 228 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setMultiLine(bool multiLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-621559"></a>

## io::WKTFormatter::setIndentationWidth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 229 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setIndentationWidth(int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-621560"></a>

## io::WKTFormatter::setOutputAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 242 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setOutputAxis(OutputAxisRule outputAxis)
```

Реализация для этой записи пока не установлена.

<a id="sym-621561"></a>

## io::WKTFormatter::setStrict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 243 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setStrict(bool strict)
```

Реализация для этой записи пока не установлена.

<a id="sym-621562"></a>

## io::WKTFormatter::isStrict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 244 · prototype

```
PROJ_DLL bool io::WKTFormatter::isStrict() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621563"></a>

## io::WKTFormatter::setAllowEllipsoidalHeightAsVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 247 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setAllowEllipsoidalHeightAsVerticalCRS(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-621564"></a>

## io::WKTFormatter::isAllowedEllipsoidalHeightAsVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 248 · prototype

```
PROJ_DLL bool io::WKTFormatter::isAllowedEllipsoidalHeightAsVerticalCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621565"></a>

## io::WKTFormatter::setAllowLINUNITNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 250 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::setAllowLINUNITNode(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-621566"></a>

## io::WKTFormatter::isAllowedLINUNITNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 251 · prototype

```
PROJ_DLL bool io::WKTFormatter::isAllowedLINUNITNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621567"></a>

## io::WKTFormatter::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 253 · prototype

```
PROJ_DLL const std::string & io::WKTFormatter::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621568"></a>

## io::WKTFormatter::enter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 260 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::enter()
```

Реализация для этой записи пока не установлена.

<a id="sym-621569"></a>

## io::WKTFormatter::leave

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 261 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::leave()
```

Реализация для этой записи пока не установлена.

<a id="sym-621570"></a>

## io::WKTFormatter::startNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 263 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::startNode(const std::string & keyword,bool hasId)
```

Реализация для этой записи пока не установлена.

<a id="sym-621571"></a>

## io::WKTFormatter::endNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 264 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::endNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-621572"></a>

## io::WKTFormatter::isAtTopLevel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 266 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::isAtTopLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621573"></a>

## io::WKTFormatter::simulCurNodeHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 268 · prototype

```
PROJ_DLL WKTFormatter & io::WKTFormatter::simulCurNodeHasId()
```

Реализация для этой записи пока не установлена.

<a id="sym-621574"></a>

## io::WKTFormatter::addQuotedString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 270 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::addQuotedString(const char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-621575"></a>

## io::WKTFormatter::addQuotedString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 271 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::addQuotedString(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-621576"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 272 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-621577"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 273 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(int number)
```

Реализация для этой записи пока не установлена.

<a id="sym-621578"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 274 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(size_t number)
```

Явное объявление · строки 274–274

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621579"></a>

## io::WKTFormatter::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 275 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::add(double number,int precision=15)
```

Реализация для этой записи пока не установлена.

<a id="sym-621580"></a>

## io::WKTFormatter::pushOutputUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 277 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushOutputUnit(bool outputUnitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621581"></a>

## io::WKTFormatter::popOutputUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 278 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popOutputUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-621582"></a>

## io::WKTFormatter::outputUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 279 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621583"></a>

## io::WKTFormatter::pushOutputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 281 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushOutputId(bool outputIdIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621584"></a>

## io::WKTFormatter::popOutputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 282 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popOutputId()
```

Реализация для этой записи пока не установлена.

<a id="sym-621585"></a>

## io::WKTFormatter::outputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 283 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621586"></a>

## io::WKTFormatter::pushHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 285 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushHasId(bool hasId)
```

Реализация для этой записи пока не установлена.

<a id="sym-621587"></a>

## io::WKTFormatter::popHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 286 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popHasId()
```

Реализация для этой записи пока не установлена.

<a id="sym-621588"></a>

## io::WKTFormatter::pushDisableUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 288 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushDisableUsage()
```

Реализация для этой записи пока не установлена.

<a id="sym-621589"></a>

## io::WKTFormatter::popDisableUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 289 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popDisableUsage()
```

Реализация для этой записи пока не установлена.

<a id="sym-621590"></a>

## io::WKTFormatter::outputUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 290 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputUsage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621591"></a>

## io::WKTFormatter::pushAxisLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 293 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushAxisLinearUnit(const common::UnitOfMeasureNNPtr & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621592"></a>

## io::WKTFormatter::popAxisLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 294 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popAxisLinearUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-621593"></a>

## io::WKTFormatter::axisLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 295 · prototype

```
PROJ_INTERNAL const common::UnitOfMeasureNNPtr & io::WKTFormatter::axisLinearUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621594"></a>

## io::WKTFormatter::pushAxisAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 298 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::pushAxisAngularUnit(const common::UnitOfMeasureNNPtr & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621595"></a>

## io::WKTFormatter::popAxisAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 299 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::popAxisAngularUnit()
```

Реализация для этой записи пока не установлена.

<a id="sym-621596"></a>

## io::WKTFormatter::axisAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 300 · prototype

```
PROJ_INTERNAL const common::UnitOfMeasureNNPtr & io::WKTFormatter::axisAngularUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621597"></a>

## io::WKTFormatter::setAbridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 302 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setAbridgedTransformation(bool abriged)
```

Реализация для этой записи пока не установлена.

<a id="sym-621598"></a>

## io::WKTFormatter::abridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 303 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::abridgedTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621599"></a>

## io::WKTFormatter::setUseDerivingConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 305 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setUseDerivingConversion(bool useDerivingConversionIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621600"></a>

## io::WKTFormatter::useDerivingConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 306 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::useDerivingConversion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621601"></a>

## io::WKTFormatter::setTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 308 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setTOWGS84Parameters(const std::vector<double> & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-621602"></a>

## io::WKTFormatter::getTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 309 · prototype

```
PROJ_INTERNAL const std::vector<double> & io::WKTFormatter::getTOWGS84Parameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621603"></a>

## io::WKTFormatter::setVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 311 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setVDatumExtension(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-621604"></a>

## io::WKTFormatter::getVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 312 · prototype

```
PROJ_INTERNAL const std::string & io::WKTFormatter::getVDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621605"></a>

## io::WKTFormatter::setHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 314 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setHDatumExtension(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-621606"></a>

## io::WKTFormatter::getHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 315 · prototype

```
PROJ_INTERNAL const std::string & io::WKTFormatter::getHDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621607"></a>

## io::WKTFormatter::setGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 318 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::setGeogCRSOfCompoundCRS(const crs::GeographicCRSPtr & crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-621608"></a>

## io::WKTFormatter::getGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 319 · prototype

```
PROJ_INTERNAL const crs::GeographicCRSPtr & io::WKTFormatter::getGeogCRSOfCompoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621609"></a>

## io::WKTFormatter::morphNameToESRI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 321 · prototype

```
PROJ_INTERNAL std::string io::WKTFormatter::morphNameToESRI(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-621610"></a>

## io::WKTFormatter::startInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 324 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::startInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-621611"></a>

## io::WKTFormatter::stopInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 325 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::stopInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-621612"></a>

## io::WKTFormatter::isInverted

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 326 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::isInverted() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621613"></a>

## io::WKTFormatter::outputAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 329 · prototype

```
PROJ_INTERNAL OutputAxisRule io::WKTFormatter::outputAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621614"></a>

## io::WKTFormatter::outputAxisOrder

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 330 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputAxisOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621615"></a>

## io::WKTFormatter::primeMeridianOmittedIfGreenwich

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 331 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::primeMeridianOmittedIfGreenwich() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621616"></a>

## io::WKTFormatter::ellipsoidUnitOmittedIfMetre

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 332 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::ellipsoidUnitOmittedIfMetre() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621617"></a>

## io::WKTFormatter::forceUNITKeyword

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 333 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::forceUNITKeyword() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621618"></a>

## io::WKTFormatter::primeMeridianOrParameterUnitOmittedIfSameAsAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 334 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::primeMeridianOrParameterUnitOmittedIfSameAsAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621619"></a>

## io::WKTFormatter::primeMeridianInDegree

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 335 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::primeMeridianInDegree() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621620"></a>

## io::WKTFormatter::outputCSUnitOnlyOnceIfSame

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 336 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::outputCSUnitOnlyOnceIfSame() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621621"></a>

## io::WKTFormatter::idOnTopLevelOnly

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 337 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::idOnTopLevelOnly() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621622"></a>

## io::WKTFormatter::topLevelHasId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 338 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::topLevelHasId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621623"></a>

## io::WKTFormatter::version

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 348 · prototype

```
PROJ_INTERNAL Version io::WKTFormatter::version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621624"></a>

## io::WKTFormatter::use2019Keywords

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 349 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::use2019Keywords() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621625"></a>

## io::WKTFormatter::useESRIDialect

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 350 · prototype

```
PROJ_INTERNAL bool io::WKTFormatter::useESRIDialect() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621626"></a>

## io::WKTFormatter::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 352 · prototype

```
PROJ_INTERNAL const DatabaseContextPtr & io::WKTFormatter::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621627"></a>

## io::WKTFormatter::ingestWKTNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 354 · prototype

```
PROJ_INTERNAL void io::WKTFormatter::ingestWKTNode(const WKTNodeNNPtr & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-621628"></a>

## io::WKTFormatter::WKTFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 360 · prototype

```
PROJ_INTERNAL io::WKTFormatter::WKTFormatter(Convention convention)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621629"></a>

## io::WKTFormatter::WKTFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 361 · prototype

```
io::WKTFormatter::WKTFormatter(const WKTFormatter & other)
```

Явное объявление · строки 361–361

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621630"></a>

## io::PROJStringFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 395 · prototype

```
PROJ_DLL PROJStringFormatterNNPtr io::PROJStringFormatter::create(Convention conventionIn=Convention::PROJ_5,DatabaseContextPtr dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-621631"></a>

## io::PROJStringFormatter::~PROJStringFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 398 · prototype

```
PROJ_DLL io::PROJStringFormatter::~PROJStringFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621632"></a>

## io::PROJStringFormatter::setMultiLine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 401 · prototype

```
PROJ_DLL PROJStringFormatter & io::PROJStringFormatter::setMultiLine(bool multiLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-621633"></a>

## io::PROJStringFormatter::setIndentationWidth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 402 · prototype

```
PROJ_DLL PROJStringFormatter & io::PROJStringFormatter::setIndentationWidth(int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-621634"></a>

## io::PROJStringFormatter::setMaxLineLength

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 403 · prototype

```
PROJ_DLL PROJStringFormatter & io::PROJStringFormatter::setMaxLineLength(int maxLineLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-621635"></a>

## io::PROJStringFormatter::setUseApproxTMerc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 405 · prototype

```
PROJ_DLL void io::PROJStringFormatter::setUseApproxTMerc(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-621636"></a>

## io::PROJStringFormatter::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 407 · prototype

```
PROJ_DLL const std::string & io::PROJStringFormatter::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621637"></a>

## io::PROJStringFormatter::getCRSExport

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 414 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getCRSExport() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621638"></a>

## io::PROJStringFormatter::startInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 415 · prototype

```
PROJ_DLL void io::PROJStringFormatter::startInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-621639"></a>

## io::PROJStringFormatter::stopInversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 416 · prototype

```
PROJ_DLL void io::PROJStringFormatter::stopInversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-621640"></a>

## io::PROJStringFormatter::isInverted

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 417 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::isInverted() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621641"></a>

## io::PROJStringFormatter::getUseApproxTMerc

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 418 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getUseApproxTMerc() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621642"></a>

## io::PROJStringFormatter::setCoordinateOperationOptimizations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 419 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setCoordinateOperationOptimizations(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-621643"></a>

## io::PROJStringFormatter::ingestPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 422 · prototype

```
PROJ_DLL void io::PROJStringFormatter::ingestPROJString(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-621644"></a>

## io::PROJStringFormatter::addStep

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 424 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addStep(const char * step)
```

Реализация для этой записи пока не установлена.

<a id="sym-621645"></a>

## io::PROJStringFormatter::addStep

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 425 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addStep(const std::string & step)
```

Реализация для этой записи пока не установлена.

<a id="sym-621646"></a>

## io::PROJStringFormatter::setCurrentStepInverted

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 426 · prototype

```
PROJ_DLL void io::PROJStringFormatter::setCurrentStepInverted(bool inverted)
```

Реализация для этой записи пока не установлена.

<a id="sym-621647"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 427 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName)
```

Реализация для этой записи пока не установлена.

<a id="sym-621648"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 428 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,double val)
```

Реализация для этой записи пока не установлена.

<a id="sym-621649"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 429 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,double val)
```

Реализация для этой записи пока не установлена.

<a id="sym-621650"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 430 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-621651"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 431 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-621652"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 432 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,const char * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-621653"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 433 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,const std::string & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-621654"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 434 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,const char * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-621655"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 435 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const std::string & paramName,const std::string & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-621656"></a>

## io::PROJStringFormatter::addParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 437 · prototype

```
PROJ_DLL void io::PROJStringFormatter::addParam(const char * paramName,const std::vector<double> & vals)
```

Реализация для этой записи пока не установлена.

<a id="sym-621657"></a>

## io::PROJStringFormatter::hasParam

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 440 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::hasParam(const char * paramName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621658"></a>

## io::PROJStringFormatter::addNoDefs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 442 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::addNoDefs(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-621659"></a>

## io::PROJStringFormatter::getAddNoDefs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 443 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getAddNoDefs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621660"></a>

## io::PROJStringFormatter::getUsedGridNames

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 445 · prototype

```
PROJ_INTERNAL std::set<std::string> io::PROJStringFormatter::getUsedGridNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621661"></a>

## io::PROJStringFormatter::setTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 447 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setTOWGS84Parameters(const std::vector<double> & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-621662"></a>

## io::PROJStringFormatter::getTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 448 · prototype

```
PROJ_INTERNAL const std::vector<double> & io::PROJStringFormatter::getTOWGS84Parameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621663"></a>

## io::PROJStringFormatter::setVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 450 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setVDatumExtension(const std::string & filename,const std::string & geoidCRSValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-621664"></a>

## io::PROJStringFormatter::getVDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 452 · prototype

```
PROJ_INTERNAL const std::string & io::PROJStringFormatter::getVDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621665"></a>

## io::PROJStringFormatter::getGeoidCRSValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 453 · prototype

```
PROJ_INTERNAL const std::string & io::PROJStringFormatter::getGeoidCRSValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621666"></a>

## io::PROJStringFormatter::setHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 455 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setHDatumExtension(const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-621667"></a>

## io::PROJStringFormatter::getHDatumExtension

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 456 · prototype

```
PROJ_INTERNAL const std::string & io::PROJStringFormatter::getHDatumExtension() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621668"></a>

## io::PROJStringFormatter::setGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 459 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setGeogCRSOfCompoundCRS(const crs::GeographicCRSPtr & crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-621669"></a>

## io::PROJStringFormatter::getGeogCRSOfCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 460 · prototype

```
PROJ_INTERNAL const crs::GeographicCRSPtr & io::PROJStringFormatter::getGeogCRSOfCompoundCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621670"></a>

## io::PROJStringFormatter::setOmitProjLongLatIfPossible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 462 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setOmitProjLongLatIfPossible(bool omit)
```

Реализация для этой записи пока не установлена.

<a id="sym-621671"></a>

## io::PROJStringFormatter::omitProjLongLatIfPossible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 463 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::omitProjLongLatIfPossible() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621672"></a>

## io::PROJStringFormatter::pushOmitZUnitConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 465 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::pushOmitZUnitConversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-621673"></a>

## io::PROJStringFormatter::popOmitZUnitConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 466 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::popOmitZUnitConversion()
```

Реализация для этой записи пока не установлена.

<a id="sym-621674"></a>

## io::PROJStringFormatter::omitZUnitConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 467 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::omitZUnitConversion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621675"></a>

## io::PROJStringFormatter::pushOmitHorizontalConversionInVertTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 469 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::pushOmitHorizontalConversionInVertTransformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-621676"></a>

## io::PROJStringFormatter::popOmitHorizontalConversionInVertTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 470 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::popOmitHorizontalConversionInVertTransformation()
```

Реализация для этой записи пока не установлена.

<a id="sym-621677"></a>

## io::PROJStringFormatter::omitHorizontalConversionInVertTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 471 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::omitHorizontalConversionInVertTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621678"></a>

## io::PROJStringFormatter::setLegacyCRSToCRSContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 473 · prototype

```
PROJ_INTERNAL void io::PROJStringFormatter::setLegacyCRSToCRSContext(bool legacyContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-621679"></a>

## io::PROJStringFormatter::getLegacyCRSToCRSContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 474 · prototype

```
PROJ_INTERNAL bool io::PROJStringFormatter::getLegacyCRSToCRSContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621680"></a>

## io::PROJStringFormatter::setNormalizeOutput

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 476 · prototype

```
PROJ_INTERNAL PROJStringFormatter & io::PROJStringFormatter::setNormalizeOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-621681"></a>

## io::PROJStringFormatter::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 478 · prototype

```
PROJ_INTERNAL const DatabaseContextPtr & io::PROJStringFormatter::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621682"></a>

## io::PROJStringFormatter::convention

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 480 · prototype

```
PROJ_INTERNAL Convention io::PROJStringFormatter::convention() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621683"></a>

## io::PROJStringFormatter::getStepCount

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 482 · prototype

```
PROJ_INTERNAL size_t io::PROJStringFormatter::getStepCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621684"></a>

## io::PROJStringFormatter::PROJStringFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 488 · prototype

```
PROJ_INTERNAL io::PROJStringFormatter::PROJStringFormatter(Convention conventionIn,const DatabaseContextPtr & dbContext)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621685"></a>

## io::PROJStringFormatter::PROJStringFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 490 · prototype

```
io::PROJStringFormatter::PROJStringFormatter(const PROJStringFormatter & other)
```

Явное объявление · строки 490–490

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621686"></a>

## io::JSONFormatter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 515 · prototype

```
PROJ_DLL JSONFormatterNNPtr io::JSONFormatter::create(DatabaseContextPtr dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-621687"></a>

## io::JSONFormatter::~JSONFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 517 · prototype

```
PROJ_DLL io::JSONFormatter::~JSONFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621688"></a>

## io::JSONFormatter::setMultiLine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 520 · prototype

```
PROJ_DLL JSONFormatter & io::JSONFormatter::setMultiLine(bool multiLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-621689"></a>

## io::JSONFormatter::setIndentationWidth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 521 · prototype

```
PROJ_DLL JSONFormatter & io::JSONFormatter::setIndentationWidth(int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-621690"></a>

## io::JSONFormatter::setSchema

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 522 · prototype

```
PROJ_DLL JSONFormatter & io::JSONFormatter::setSchema(const std::string & schema)
```

Реализация для этой записи пока не установлена.

<a id="sym-621691"></a>

## io::JSONFormatter::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 524 · prototype

```
PROJ_DLL const std::string & io::JSONFormatter::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621692"></a>

## io::JSONFormatter::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 532 · prototype

```
PROJ_INTERNAL const DatabaseContextPtr & io::JSONFormatter::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621693"></a>

## io::JSONFormatter::ObjectContext::ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 537 · prototype

```
io::JSONFormatter::ObjectContext::ObjectContext(const ObjectContext &)
```

Явное объявление · строки 537–537

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621694"></a>

## io::JSONFormatter::ObjectContext::ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 538 · prototype

```
io::JSONFormatter::ObjectContext::ObjectContext(ObjectContext &&)
```

Явное объявление · строки 538–538

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-621695"></a>

## io::JSONFormatter::ObjectContext::ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 540 · prototype

```
io::JSONFormatter::ObjectContext::ObjectContext(JSONFormatter & formatter,const char * objectType,bool hasId)
```

Реализация для этой записи пока не установлена.

<a id="sym-621696"></a>

## io::JSONFormatter::ObjectContext::~ObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 542 · prototype

```
io::JSONFormatter::ObjectContext::~ObjectContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-621697"></a>

## io::JSONFormatter::MakeObjectContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 544 · function

```
PROJ_INTERNAL ObjectContext io::JSONFormatter::MakeObjectContext(const char * objectType,bool hasId)
```

Возвращает результат ObjectContext с аргументами *this, objectType, hasId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает ObjectContext(*this, objectType, hasId)
```

<a id="sym-621698"></a>

## io::JSONFormatter::setAllowIDInImmediateChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 549 · prototype

```
PROJ_INTERNAL void io::JSONFormatter::setAllowIDInImmediateChild()
```

Реализация для этой записи пока не установлена.

<a id="sym-621699"></a>

## io::JSONFormatter::setOmitTypeInImmediateChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 551 · prototype

```
PROJ_INTERNAL void io::JSONFormatter::setOmitTypeInImmediateChild()
```

Реализация для этой записи пока не установлена.

<a id="sym-621700"></a>

## io::JSONFormatter::setAbridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 553 · prototype

```
PROJ_INTERNAL void io::JSONFormatter::setAbridgedTransformation(bool abriged)
```

Реализация для этой записи пока не установлена.

<a id="sym-621701"></a>

## io::JSONFormatter::abridgedTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 554 · prototype

```
PROJ_INTERNAL bool io::JSONFormatter::abridgedTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621702"></a>

## io::JSONFormatter::outputId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 557 · prototype

```
PROJ_INTERNAL bool io::JSONFormatter::outputId() const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-621703"></a>

## io::JSONFormatter::outputUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 560 · prototype

```
PROJ_INTERNAL bool io::JSONFormatter::outputUsage(bool calledBeforeObjectContext=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621704"></a>

## io::JSONFormatter::JSONFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 568 · prototype

```
PROJ_INTERNAL io::JSONFormatter::JSONFormatter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621705"></a>

## io::JSONFormatter::JSONFormatter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 569 · prototype

```
io::JSONFormatter::JSONFormatter(const JSONFormatter & other)
```

Явное объявление · строки 569–569

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621706"></a>

## io::IJSONExportable::~IJSONExportable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 584 · prototype

```
PROJ_DLL io::IJSONExportable::~IJSONExportable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621707"></a>

## io::IJSONExportable::exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 589 · prototype

```
PROJ_DLL std::string io::IJSONExportable::exportToJSON(JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621708"></a>

## io::FormattingException::FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 607 · prototype

```
PROJ_INTERNAL io::FormattingException::FormattingException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621709"></a>

## io::FormattingException::FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 608 · prototype

```
PROJ_INTERNAL io::FormattingException::FormattingException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-621710"></a>

## io::FormattingException::FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 609 · prototype

```
PROJ_DLL io::FormattingException::FormattingException(const FormattingException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621711"></a>

## io::FormattingException::~FormattingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 610 · prototype

```
PROJ_DLL io::FormattingException::~FormattingException()
```

Реализация для этой записи пока не установлена.

<a id="sym-621712"></a>

## io::FormattingException::Throw

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 612 · prototype

```
PROJ_INTERNAL void io::FormattingException::Throw(const char * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-621713"></a>

## io::FormattingException::Throw

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 613 · prototype

```
PROJ_INTERNAL void io::FormattingException::Throw(const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-621714"></a>

## io::ParsingException::ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 624 · prototype

```
PROJ_INTERNAL io::ParsingException::ParsingException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621715"></a>

## io::ParsingException::ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 625 · prototype

```
PROJ_INTERNAL io::ParsingException::ParsingException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-621716"></a>

## io::ParsingException::ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 626 · prototype

```
PROJ_DLL io::ParsingException::ParsingException(const ParsingException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621717"></a>

## io::ParsingException::~ParsingException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 627 · prototype

```
PROJ_DLL io::ParsingException::~ParsingException()
```

Реализация для этой записи пока не установлена.

<a id="sym-621718"></a>

## io::IWKTExportable::~IWKTExportable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 637 · prototype

```
PROJ_DLL io::IWKTExportable::~IWKTExportable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621719"></a>

## io::IWKTExportable::exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 642 · prototype

```
PROJ_DLL std::string io::IWKTExportable::exportToWKT(WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621720"></a>

## io::IPROJStringExportable::~IPROJStringExportable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 665 · prototype

```
PROJ_DLL io::IPROJStringExportable::~IPROJStringExportable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621721"></a>

## io::IPROJStringExportable::exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 707 · prototype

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

<a id="sym-621722"></a>

## io::WKTNode::WKTNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 725 · prototype

```
PROJ_DLL io::WKTNode::WKTNode(const std::string & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621723"></a>

## io::WKTNode::~WKTNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 727 · prototype

```
PROJ_DLL io::WKTNode::~WKTNode()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621724"></a>

## io::WKTNode::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 730 · prototype

```
PROJ_DLL const std::string & io::WKTNode::value() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621725"></a>

## io::WKTNode::children

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 731 · prototype

```
PROJ_DLL const std::vector<WKTNodeNNPtr> & io::WKTNode::children() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621726"></a>

## io::WKTNode::addChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 733 · prototype

```
PROJ_DLL void io::WKTNode::addChild(WKTNodeNNPtr && child)
```

Реализация для этой записи пока не установлена.

<a id="sym-621727"></a>

## io::WKTNode::lookForChild

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 734 · prototype

```
PROJ_DLL const WKTNodePtr & io::WKTNode::lookForChild(const std::string & childName,int occurrence=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621728"></a>

## io::WKTNode::countChildrenOfName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 737 · prototype

```
PROJ_DLL int io::WKTNode::countChildrenOfName(const std::string & childName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621729"></a>

## io::WKTNode::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 739 · prototype

```
PROJ_DLL std::string io::WKTNode::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621730"></a>

## io::WKTNode::createFrom

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 741 · prototype

```
PROJ_DLL WKTNodeNNPtr io::WKTNode::createFrom(const std::string & wkt,size_t indexStart=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-621731"></a>

## io::WKTNode::createFrom

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 746 · prototype

```
PROJ_INTERNAL WKTNodeNNPtr io::WKTNode::createFrom(const std::string & wkt,size_t indexStart,int recLevel,size_t & indexEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-621732"></a>

## io::createFromUserInput

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 757 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::createFromUserInput(const std::string & text,const DatabaseContextPtr & dbContext,bool usePROJ4InitRules=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-621733"></a>

## io::createFromUserInput

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 761 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::createFromUserInput(const std::string & text,PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-621734"></a>

## io::WKTParser::WKTParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 770 · prototype

```
PROJ_DLL io::WKTParser::WKTParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-621735"></a>

## io::WKTParser::~WKTParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 772 · prototype

```
PROJ_DLL io::WKTParser::~WKTParser()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621736"></a>

## io::WKTParser::attachDatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 776 · prototype

```
PROJ_DLL WKTParser & io::WKTParser::attachDatabaseContext(const DatabaseContextPtr & dbContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-621737"></a>

## io::WKTParser::setStrict

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 778 · prototype

```
PROJ_DLL WKTParser & io::WKTParser::setStrict(bool strict)
```

Реализация для этой записи пока не установлена.

<a id="sym-621738"></a>

## io::WKTParser::warningList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 779 · prototype

```
PROJ_DLL std::list<std::string> io::WKTParser::warningList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621739"></a>

## io::WKTParser::setUnsetIdentifiersIfIncompatibleDef

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 781 · prototype

```
PROJ_DLL WKTParser & io::WKTParser::setUnsetIdentifiersIfIncompatibleDef(bool unset)
```

Реализация для этой записи пока не установлена.

<a id="sym-621740"></a>

## io::WKTParser::createFromWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 784 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::WKTParser::createFromWKT(const std::string & wkt)
```

Реализация для этой записи пока не установлена.

<a id="sym-621741"></a>

## io::WKTParser::guessDialect

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 803 · prototype

```
PROJ_DLL WKTGuessedDialect io::WKTParser::guessDialect(const std::string & wkt)
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-621742"></a>

## io::PROJStringParser::PROJStringParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 816 · prototype

```
PROJ_DLL io::PROJStringParser::PROJStringParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-621743"></a>

## io::PROJStringParser::~PROJStringParser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 818 · prototype

```
PROJ_DLL io::PROJStringParser::~PROJStringParser()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621744"></a>

## io::PROJStringParser::attachDatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 822 · prototype

```
PROJ_DLL PROJStringParser & io::PROJStringParser::attachDatabaseContext(const DatabaseContextPtr & dbContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-621745"></a>

## io::PROJStringParser::setUsePROJ4InitRules

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 824 · prototype

```
PROJ_DLL PROJStringParser & io::PROJStringParser::setUsePROJ4InitRules(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-621746"></a>

## io::PROJStringParser::warningList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 826 · prototype

```
PROJ_DLL std::vector<std::string> io::PROJStringParser::warningList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621747"></a>

## io::PROJStringParser::createFromPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 828 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::PROJStringParser::createFromPROJString(const std::string & projString)
```

Реализация для этой записи пока не установлена.

<a id="sym-621748"></a>

## io::DatabaseContext::~DatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 849 · prototype

```
PROJ_DLL io::DatabaseContext::~DatabaseContext()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621749"></a>

## io::DatabaseContext::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 853 · prototype

```
PROJ_DLL DatabaseContextNNPtr io::DatabaseContext::create(const std::string & databasePath=std::string (),const std::vector<std::string> & auxiliaryDatabasePaths=std::vector<std::string> (),PJ_CONTEXT * ctx=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-621750"></a>

## io::DatabaseContext::getPath

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 858 · prototype

```
PROJ_DLL const std::string & io::DatabaseContext::getPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621751"></a>

## io::DatabaseContext::getMetadata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 860 · prototype

```
PROJ_DLL const char * io::DatabaseContext::getMetadata(const char * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621752"></a>

## io::DatabaseContext::getAuthorities

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 862 · prototype

```
PROJ_DLL std::set<std::string> io::DatabaseContext::getAuthorities() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621753"></a>

## io::DatabaseContext::getDatabaseStructure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 864 · prototype

```
PROJ_DLL std::vector<std::string> io::DatabaseContext::getDatabaseStructure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621754"></a>

## io::DatabaseContext::startInsertStatementsSession

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 866 · prototype

```
PROJ_DLL void io::DatabaseContext::startInsertStatementsSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-621755"></a>

## io::DatabaseContext::suggestsCodeFor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 869 · prototype

```
PROJ_DLL std::string io::DatabaseContext::suggestsCodeFor(const common::IdentifiedObjectNNPtr & object,const std::string & authName,bool numericCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-621756"></a>

## io::DatabaseContext::getInsertStatementsFor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 872 · prototype

```
PROJ_DLL std::vector<std::string> io::DatabaseContext::getInsertStatementsFor(const common::IdentifiedObjectNNPtr & object,const std::string & authName,const std::string & code,bool numericCode,const std::vector<std::string> & allowedAuthorities={"EPSG", "PROJ"})
```

Реализация для этой записи пока не установлена.

<a id="sym-621757"></a>

## io::DatabaseContext::stopInsertStatementsSession

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 877 · prototype

```
PROJ_DLL void io::DatabaseContext::stopInsertStatementsSession()
```

Реализация для этой записи пока не установлена.

<a id="sym-621758"></a>

## io::DatabaseContext::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 884 · prototype

```
PROJ_DLL DatabaseContextNNPtr io::DatabaseContext::create(void * sqlite_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-621759"></a>

## io::DatabaseContext::lookForGridAlternative

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 886 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::lookForGridAlternative(const std::string & officialName,std::string & projFilename,std::string & projFormat,bool & inverse) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621760"></a>

## io::DatabaseContext::lookForGridInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 891 · prototype

```
PROJ_DLL bool io::DatabaseContext::lookForGridInfo(const std::string & projFilename,bool considerKnownGridsAsAvailable,std::string & fullFilename,std::string & packageName,std::string & url,bool & directDownload,bool & openLicense,bool & gridAvailable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621761"></a>

## io::DatabaseContext::getProjGridName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 899 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getProjGridName(const std::string & oldProjGridName)
```

Реализация для этой записи пока не установлена.

<a id="sym-621762"></a>

## io::DatabaseContext::getOldProjGridName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 901 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getOldProjGridName(const std::string & gridName)
```

Реализация для этой записи пока не установлена.

<a id="sym-621763"></a>

## io::DatabaseContext::getAliasFromOfficialName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 904 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getAliasFromOfficialName(const std::string & officialName,const std::string & tableName,const std::string & source) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621764"></a>

## io::DatabaseContext::getAliases

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 909 · prototype

```
PROJ_INTERNAL std::list<std::string> io::DatabaseContext::getAliases(const std::string & authName,const std::string & code,const std::string & officialName,const std::string & tableName,const std::string & source) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621765"></a>

## io::DatabaseContext::isKnownName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 913 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::isKnownName(const std::string & name,const std::string & tableName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621766"></a>

## io::DatabaseContext::getName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 916 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getName(const std::string & tableName,const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621767"></a>

## io::DatabaseContext::getTextDefinition

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 920 · prototype

```
PROJ_INTERNAL std::string io::DatabaseContext::getTextDefinition(const std::string & tableName,const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621768"></a>

## io::DatabaseContext::getAllowedAuthorities

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 925 · prototype

```
PROJ_INTERNAL std::vector<std::string> io::DatabaseContext::getAllowedAuthorities(const std::string & sourceAuthName,const std::string & targetAuthName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621769"></a>

## io::DatabaseContext::getNonDeprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 929 · prototype

```
PROJ_INTERNAL std::list<std::pair<std::string,std::string>> io::DatabaseContext::getNonDeprecated(const std::string & tableName,const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621770"></a>

## io::DatabaseContext::getTransformationsForGridName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 933 · prototype

```
PROJ_INTERNAL std::vector<operation::CoordinateOperationNNPtr> io::DatabaseContext::getTransformationsForGridName(const DatabaseContextNNPtr & databaseContext,const std::string & gridName)
```

Реализация для этой записи пока не установлена.

<a id="sym-621771"></a>

## io::DatabaseContext::getAuthorityAndVersion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 937 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::getAuthorityAndVersion(const std::string & versionedAuthName,std::string & authNameOut,std::string & versionOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-621772"></a>

## io::DatabaseContext::getVersionedAuthority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 940 · prototype

```
PROJ_INTERNAL bool io::DatabaseContext::getVersionedAuthority(const std::string & authName,const std::string & version,std::string & versionedAuthNameOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-621773"></a>

## io::DatabaseContext::getVersionedAuthoritiesFromName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 945 · prototype

```
PROJ_DLL std::vector<std::string> io::DatabaseContext::getVersionedAuthoritiesFromName(const std::string & authName)
```

Реализация для этой записи пока не установлена.

<a id="sym-621774"></a>

## io::DatabaseContext::DatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 950 · prototype

```
PROJ_INTERNAL io::DatabaseContext::DatabaseContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-621775"></a>

## io::DatabaseContext::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 952 · prototype

```
INLINED_MAKE_SHARED io::DatabaseContext::PROJ_FRIEND(AuthorityFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-621776"></a>

## io::DatabaseContext::DatabaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 956 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA io::DatabaseContext::DatabaseContext(const DatabaseContext &)
```

Явное объявление · строки 956–956

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621777"></a>

## io::DatabaseContext::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 957 · prototype

```
DatabaseContext & io::DatabaseContext::operator =(const DatabaseContext & other)
```

Явное объявление · строки 957–957

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621778"></a>

## io::AuthorityFactory::~AuthorityFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 979 · prototype

```
PROJ_DLL io::AuthorityFactory::~AuthorityFactory()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621779"></a>

## io::AuthorityFactory::createObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 982 · prototype

```
PROJ_DLL util::BaseObjectNNPtr io::AuthorityFactory::createObject(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621780"></a>

## io::AuthorityFactory::createUnitOfMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 985 · prototype

```
PROJ_DLL common::UnitOfMeasureNNPtr io::AuthorityFactory::createUnitOfMeasure(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621781"></a>

## io::AuthorityFactory::createExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 987 · prototype

```
PROJ_DLL metadata::ExtentNNPtr io::AuthorityFactory::createExtent(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621782"></a>

## io::AuthorityFactory::createPrimeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 990 · prototype

```
PROJ_DLL datum::PrimeMeridianNNPtr io::AuthorityFactory::createPrimeMeridian(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621783"></a>

## io::AuthorityFactory::identifyBodyFromSemiMajorAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 992 · prototype

```
PROJ_DLL std::string io::AuthorityFactory::identifyBodyFromSemiMajorAxis(double a,double tolerance) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621784"></a>

## io::AuthorityFactory::createEllipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 996 · prototype

```
PROJ_DLL datum::EllipsoidNNPtr io::AuthorityFactory::createEllipsoid(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621785"></a>

## io::AuthorityFactory::createDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 998 · prototype

```
PROJ_DLL datum::DatumNNPtr io::AuthorityFactory::createDatum(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621786"></a>

## io::AuthorityFactory::createDatumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1001 · prototype

```
PROJ_DLL datum::DatumEnsembleNNPtr io::AuthorityFactory::createDatumEnsemble(const std::string & code,const std::string & type=std::string ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621787"></a>

## io::AuthorityFactory::createGeodeticDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1005 · prototype

```
PROJ_DLL datum::GeodeticReferenceFrameNNPtr io::AuthorityFactory::createGeodeticDatum(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621788"></a>

## io::AuthorityFactory::createVerticalDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1008 · prototype

```
PROJ_DLL datum::VerticalReferenceFrameNNPtr io::AuthorityFactory::createVerticalDatum(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621789"></a>

## io::AuthorityFactory::createCoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1011 · prototype

```
PROJ_DLL cs::CoordinateSystemNNPtr io::AuthorityFactory::createCoordinateSystem(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621790"></a>

## io::AuthorityFactory::createGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1014 · prototype

```
PROJ_DLL crs::GeodeticCRSNNPtr io::AuthorityFactory::createGeodeticCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621791"></a>

## io::AuthorityFactory::createGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1017 · prototype

```
PROJ_DLL crs::GeographicCRSNNPtr io::AuthorityFactory::createGeographicCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621792"></a>

## io::AuthorityFactory::createVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1020 · prototype

```
PROJ_DLL crs::VerticalCRSNNPtr io::AuthorityFactory::createVerticalCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621793"></a>

## io::AuthorityFactory::createConversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1023 · prototype

```
PROJ_DLL operation::ConversionNNPtr io::AuthorityFactory::createConversion(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621794"></a>

## io::AuthorityFactory::createProjectedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1026 · prototype

```
PROJ_DLL crs::ProjectedCRSNNPtr io::AuthorityFactory::createProjectedCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621795"></a>

## io::AuthorityFactory::createCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1029 · prototype

```
PROJ_DLL crs::CompoundCRSNNPtr io::AuthorityFactory::createCompoundCRS(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621796"></a>

## io::AuthorityFactory::createCoordinateReferenceSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1032 · prototype

```
PROJ_DLL crs::CRSNNPtr io::AuthorityFactory::createCoordinateReferenceSystem(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621797"></a>

## io::AuthorityFactory::createCoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1035 · prototype

```
PROJ_DLL operation::CoordinateOperationNNPtr io::AuthorityFactory::createCoordinateOperation(const std::string & code,bool usePROJAlternativeGridNames) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621798"></a>

## io::AuthorityFactory::createFromCoordinateReferenceSystemCodes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1039 · prototype

```
PROJ_DLL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createFromCoordinateReferenceSystemCodes(const std::string & sourceCRSCode,const std::string & targetCRSCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621799"></a>

## io::AuthorityFactory::getGeoidModels

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1044 · prototype

```
PROJ_DLL std::list<std::string> io::AuthorityFactory::getGeoidModels(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621800"></a>

## io::AuthorityFactory::getAuthority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1046 · prototype

```
PROJ_DLL const std::string & io::AuthorityFactory::getAuthority()
```

Реализация для этой записи пока не установлена.

<a id="sym-621801"></a>

## io::AuthorityFactory::getAuthorityCodes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1100 · prototype

```
PROJ_DLL std::set<std::string> io::AuthorityFactory::getAuthorityCodes(const ObjectType & type,bool allowDeprecated=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621802"></a>

## io::AuthorityFactory::getDescriptionText

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1103 · prototype

```
PROJ_DLL std::string io::AuthorityFactory::getDescriptionText(const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621803"></a>

## io::AuthorityFactory::CRSInfo::CRSInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1139 · prototype

```
io::AuthorityFactory::CRSInfo::CRSInfo()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621804"></a>

## io::AuthorityFactory::getCRSInfoList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1143 · prototype

```
PROJ_DLL std::list<CRSInfo> io::AuthorityFactory::getCRSInfoList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621805"></a>

## io::AuthorityFactory::UnitInfo::UnitInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1166 · prototype

```
io::AuthorityFactory::UnitInfo::UnitInfo()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621806"></a>

## io::AuthorityFactory::getUnitList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1170 · prototype

```
PROJ_DLL std::list<UnitInfo> io::AuthorityFactory::getUnitList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621807"></a>

## io::AuthorityFactory::CelestialBodyInfo::CelestialBodyInfo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1179 · prototype

```
io::AuthorityFactory::CelestialBodyInfo::CelestialBodyInfo()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621808"></a>

## io::AuthorityFactory::getCelestialBodyList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1183 · prototype

```
PROJ_DLL std::list<CelestialBodyInfo> io::AuthorityFactory::getCelestialBodyList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621809"></a>

## io::AuthorityFactory::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1186 · prototype

```
PROJ_DLL AuthorityFactoryNNPtr io::AuthorityFactory::create(const DatabaseContextNNPtr & context,const std::string & authorityName)
```

Реализация для этой записи пока не установлена.

<a id="sym-621810"></a>

## io::AuthorityFactory::databaseContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1189 · prototype

```
PROJ_DLL const DatabaseContextNNPtr & io::AuthorityFactory::databaseContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621811"></a>

## io::AuthorityFactory::createFromCoordinateReferenceSystemCodes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1192 · prototype

```
PROJ_DLL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createFromCoordinateReferenceSystemCodes(const std::string & sourceCRSAuthName,const std::string & sourceCRSCode,const std::string & targetCRSAuthName,const std::string & targetCRSCode,bool usePROJAlternativeGridNames,bool discardIfMissingGrid,bool considerKnownGridsAsAvailable,bool discardSuperseded,bool tryReverseOrder=false,bool reportOnlyIntersectingTransformations=false,const metadata::ExtentPtr & intersectingExtent1=nullptr,const metadata::ExtentPtr & intersectingExtent2=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621812"></a>

## io::AuthorityFactory::createFromCRSCodesWithIntermediates

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1203 · prototype

```
PROJ_DLL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createFromCRSCodesWithIntermediates(const std::string & sourceCRSAuthName,const std::string & sourceCRSCode,const std::string & targetCRSAuthName,const std::string & targetCRSCode,bool usePROJAlternativeGridNames,bool discardIfMissingGrid,bool considerKnownGridsAsAvailable,bool discardSuperseded,const std::vector<std::pair<std::string,std::string>> & intermediateCRSAuthCodes,ObjectType allowedIntermediateObjectType=ObjectType::CRS,const std::vector<std::string> & allowedAuthorities=std::vector<std::string> (),const metadata::ExtentPtr & intersectingExtent1=nullptr,const metadata::ExtentPtr & intersectingExtent2=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621813"></a>

## io::AuthorityFactory::getOfficialNameFromAlias

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1216 · prototype

```
PROJ_DLL std::string io::AuthorityFactory::getOfficialNameFromAlias(const std::string & aliasedName,const std::string & tableName,const std::string & source,bool tryEquivalentNameSpelling,std::string & outTableName,std::string & outAuthName,std::string & outCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621814"></a>

## io::AuthorityFactory::createObjectsFromName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1223 · prototype

```
PROJ_DLL std::list<common::IdentifiedObjectNNPtr> io::AuthorityFactory::createObjectsFromName(const std::string & name,const std::vector<ObjectType> & allowedObjectTypes=std::vector<ObjectType> (),bool approximateMatch=true,size_t limitResultCount=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621815"></a>

## io::AuthorityFactory::listAreaOfUseFromName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1230 · prototype

```
PROJ_DLL std::list<std::pair<std::string,std::string>> io::AuthorityFactory::listAreaOfUseFromName(const std::string & name,bool approximateMatch) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621816"></a>

## io::AuthorityFactory::createGeodeticCRSFromDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1240 · prototype

```
PROJ_INTERNAL std::list<crs::GeodeticCRSNNPtr> io::AuthorityFactory::createGeodeticCRSFromDatum(const std::string & datum_auth_name,const std::string & datum_code,const std::string & geodetic_crs_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621817"></a>

## io::AuthorityFactory::createVerticalCRSFromDatum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1245 · prototype

```
PROJ_INTERNAL std::list<crs::VerticalCRSNNPtr> io::AuthorityFactory::createVerticalCRSFromDatum(const std::string & datum_auth_name,const std::string & datum_code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621818"></a>

## io::AuthorityFactory::createGeodeticCRSFromEllipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1249 · prototype

```
PROJ_INTERNAL std::list<crs::GeodeticCRSNNPtr> io::AuthorityFactory::createGeodeticCRSFromEllipsoid(const std::string & ellipsoid_auth_name,const std::string & ellipsoid_code,const std::string & geodetic_crs_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621819"></a>

## io::AuthorityFactory::createProjectedCRSFromExisting

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1254 · prototype

```
PROJ_INTERNAL std::list<crs::ProjectedCRSNNPtr> io::AuthorityFactory::createProjectedCRSFromExisting(const crs::ProjectedCRSNNPtr & crs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621820"></a>

## io::AuthorityFactory::createCompoundCRSFromExisting

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1257 · prototype

```
PROJ_INTERNAL std::list<crs::CompoundCRSNNPtr> io::AuthorityFactory::createCompoundCRSFromExisting(const crs::CompoundCRSNNPtr & crs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621821"></a>

## io::AuthorityFactory::createCoordinateReferenceSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1260 · prototype

```
PROJ_INTERNAL crs::CRSNNPtr io::AuthorityFactory::createCoordinateReferenceSystem(const std::string & code,bool allowCompound) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621822"></a>

## io::AuthorityFactory::getTransformationsForGeoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1264 · prototype

```
PROJ_INTERNAL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::getTransformationsForGeoid(const std::string & geoidName,bool usePROJAlternativeGridNames) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621823"></a>

## io::AuthorityFactory::createBetweenGeodeticCRSWithDatumBasedIntermediates

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1268 · prototype

```
PROJ_INTERNAL std::vector<operation::CoordinateOperationNNPtr> io::AuthorityFactory::createBetweenGeodeticCRSWithDatumBasedIntermediates(const crs::CRSNNPtr & sourceCRS,const std::string & sourceCRSAuthName,const std::string & sourceCRSCode,const crs::CRSNNPtr & targetCRS,const std::string & targetCRSAuthName,const std::string & targetCRSCode,bool usePROJAlternativeGridNames,bool discardIfMissingGrid,bool considerKnownGridsAsAvailable,bool discardSuperseded,const std::vector<std::string> & allowedAuthorities,const metadata::ExtentPtr & intersectingExtent1,const metadata::ExtentPtr & intersectingExtent2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621824"></a>

## io::AuthorityFactory::createObjectsFromNameEx

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1281 · prototype

```
PROJ_INTERNAL std::list<PairObjectName> io::AuthorityFactory::createObjectsFromNameEx(const std::string & name,const std::vector<ObjectType> & allowedObjectTypes=std::vector<ObjectType> (),bool approximateMatch=true,size_t limitResultCount=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621825"></a>

## io::AuthorityFactory::AuthorityFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1290 · prototype

```
PROJ_INTERNAL io::AuthorityFactory::AuthorityFactory(const DatabaseContextNNPtr & context,const std::string & authorityName)
```

Реализация для этой записи пока не установлена.

<a id="sym-621826"></a>

## io::AuthorityFactory::createGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1294 · prototype

```
PROJ_INTERNAL crs::GeodeticCRSNNPtr io::AuthorityFactory::createGeodeticCRS(const std::string & code,bool geographicOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621827"></a>

## io::AuthorityFactory::createCoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1297 · prototype

```
PROJ_INTERNAL operation::CoordinateOperationNNPtr io::AuthorityFactory::createCoordinateOperation(const std::string & code,bool allowConcatenated,bool usePROJAlternativeGridNames,const std::string & type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621828"></a>

## io::AuthorityFactory::createGeodeticDatumOrEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1307 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA PROJ_INTERNAL void io::AuthorityFactory::createGeodeticDatumOrEnsemble(const std::string & code,datum::GeodeticReferenceFramePtr & outDatum,datum::DatumEnsemblePtr & outDatumEnsemble,bool turnEnsembleAsDatum) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621829"></a>

## io::AuthorityFactory::createVerticalDatumOrEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1313 · prototype

```
PROJ_INTERNAL void io::AuthorityFactory::createVerticalDatumOrEnsemble(const std::string & code,datum::VerticalReferenceFramePtr & outDatum,datum::DatumEnsemblePtr & outDatumEnsemble,bool turnEnsembleAsDatum) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621830"></a>

## io::FactoryException::FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1327 · prototype

```
PROJ_DLL io::FactoryException::FactoryException(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621831"></a>

## io::FactoryException::FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1328 · prototype

```
PROJ_DLL io::FactoryException::FactoryException(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-621832"></a>

## io::FactoryException::FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1330 · prototype

```
PROJ_DLL io::FactoryException::FactoryException(const FactoryException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621833"></a>

## io::FactoryException::~FactoryException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1331 · prototype

```
PROJ_DLL io::FactoryException::~FactoryException()
```

Реализация для этой записи пока не установлена.

<a id="sym-621834"></a>

## io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1343 · prototype

```
PROJ_DLL io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException(const std::string & message,const std::string & authority,const std::string & code)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621835"></a>

## io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1347 · prototype

```
PROJ_DLL io::NoSuchAuthorityCodeException::NoSuchAuthorityCodeException(const NoSuchAuthorityCodeException & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621836"></a>

## io::NoSuchAuthorityCodeException::~NoSuchAuthorityCodeException

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1348 · prototype

```
PROJ_DLL io::NoSuchAuthorityCodeException::~NoSuchAuthorityCodeException()
```

Реализация для этой записи пока не установлена.

<a id="sym-621837"></a>

## io::NoSuchAuthorityCodeException::getAuthority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1351 · prototype

```
PROJ_DLL const std::string & io::NoSuchAuthorityCodeException::getAuthority() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621838"></a>

## io::NoSuchAuthorityCodeException::getAuthorityCode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/io.hpp, строка 1352 · prototype

```
PROJ_DLL const std::string & io::NoSuchAuthorityCodeException::getAuthorityCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621839"></a>

## metadata::Citation::Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 66 · prototype

```
PROJ_DLL metadata::Citation::Citation(const std::string & titleIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621840"></a>

## metadata::Citation::Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 68 · prototype

```
PROJ_DLL metadata::Citation::Citation()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621841"></a>

## metadata::Citation::Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 69 · prototype

```
PROJ_DLL metadata::Citation::Citation(const Citation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621842"></a>

## metadata::Citation::~Citation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 70 · prototype

```
PROJ_DLL metadata::Citation::~Citation()
```

Реализация для этой записи пока не установлена.

<a id="sym-621843"></a>

## metadata::Citation::title

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 73 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Citation::title()
```

Реализация для этой записи пока не установлена.

<a id="sym-621844"></a>

## metadata::Citation::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 76 · prototype

```
metadata::Citation::PROJ_FRIEND_OPTIONAL(Citation)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-621845"></a>

## metadata::Citation::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 77 · prototype

```
PROJ_INTERNAL Citation & metadata::Citation::operator =(const Citation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621846"></a>

## metadata::GeographicExtent::~GeographicExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 101 · prototype

```
PROJ_DLL metadata::GeographicExtent::~GeographicExtent()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621847"></a>

## metadata::GeographicExtent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 108 · prototype

```
PROJ_INTERNAL bool metadata::GeographicExtent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-621848"></a>

## metadata::GeographicExtent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 117 · prototype

```
PROJ_DLL bool metadata::GeographicExtent::contains(const GeographicExtentNNPtr & other) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-621849"></a>

## metadata::GeographicExtent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 121 · prototype

```
PROJ_DLL bool metadata::GeographicExtent::intersects(const GeographicExtentNNPtr & other) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-621850"></a>

## metadata::GeographicExtent::intersection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 125 · prototype

```
PROJ_DLL GeographicExtentPtr metadata::GeographicExtent::intersection(const GeographicExtentNNPtr & other) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-621851"></a>

## metadata::GeographicExtent::GeographicExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 128 · prototype

```
PROJ_INTERNAL metadata::GeographicExtent::GeographicExtent()
```

Реализация для этой записи пока не установлена.

<a id="sym-621852"></a>

## metadata::GeographicBoundingBox::~GeographicBoundingBox

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 154 · prototype

```
PROJ_DLL metadata::GeographicBoundingBox::~GeographicBoundingBox()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621853"></a>

## metadata::GeographicBoundingBox::westBoundLongitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 157 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::westBoundLongitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-621854"></a>

## metadata::GeographicBoundingBox::southBoundLatitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 158 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::southBoundLatitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-621855"></a>

## metadata::GeographicBoundingBox::eastBoundLongitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 159 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::eastBoundLongitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-621856"></a>

## metadata::GeographicBoundingBox::northBoundLatitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 160 · prototype

```
PROJ_DLL double metadata::GeographicBoundingBox::northBoundLatitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-621857"></a>

## metadata::GeographicBoundingBox::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 163 · prototype

```
PROJ_DLL GeographicBoundingBoxNNPtr metadata::GeographicBoundingBox::create(double west,double south,double east,double north)
```

Реализация для этой записи пока не установлена.

<a id="sym-621858"></a>

## metadata::GeographicBoundingBox::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 166 · prototype

```
PROJ_INTERNAL bool metadata::GeographicBoundingBox::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621859"></a>

## metadata::GeographicBoundingBox::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 174 · prototype

```
PROJ_INTERNAL bool metadata::GeographicBoundingBox::contains(const GeographicExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621860"></a>

## metadata::GeographicBoundingBox::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 177 · prototype

```
PROJ_INTERNAL bool metadata::GeographicBoundingBox::intersects(const GeographicExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621861"></a>

## metadata::GeographicBoundingBox::intersection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 180 · prototype

```
PROJ_INTERNAL GeographicExtentPtr metadata::GeographicBoundingBox::intersection(const GeographicExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621862"></a>

## metadata::GeographicBoundingBox::GeographicBoundingBox

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 183 · prototype

```
PROJ_INTERNAL metadata::GeographicBoundingBox::GeographicBoundingBox(double west,double south,double east,double north)
```

Реализация для этой записи пока не установлена.

<a id="sym-621863"></a>

## metadata::TemporalExtent::~TemporalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 209 · prototype

```
PROJ_DLL metadata::TemporalExtent::~TemporalExtent()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621864"></a>

## metadata::TemporalExtent::start

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 212 · prototype

```
PROJ_DLL const std::string & metadata::TemporalExtent::start()
```

Реализация для этой записи пока не установлена.

<a id="sym-621865"></a>

## metadata::TemporalExtent::stop

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 213 · prototype

```
PROJ_DLL const std::string & metadata::TemporalExtent::stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-621866"></a>

## metadata::TemporalExtent::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 215 · prototype

```
PROJ_DLL TemporalExtentNNPtr metadata::TemporalExtent::create(const std::string & start,const std::string & stop)
```

Реализация для этой записи пока не установлена.

<a id="sym-621867"></a>

## metadata::TemporalExtent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 219 · prototype

```
PROJ_INTERNAL bool metadata::TemporalExtent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621868"></a>

## metadata::TemporalExtent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 226 · prototype

```
PROJ_DLL bool metadata::TemporalExtent::contains(const TemporalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621869"></a>

## metadata::TemporalExtent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 228 · prototype

```
PROJ_DLL bool metadata::TemporalExtent::intersects(const TemporalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621870"></a>

## metadata::TemporalExtent::TemporalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 231 · prototype

```
PROJ_INTERNAL metadata::TemporalExtent::TemporalExtent(const std::string & start,const std::string & stop)
```

Реализация для этой записи пока не установлена.

<a id="sym-621871"></a>

## metadata::VerticalExtent::~VerticalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 257 · prototype

```
PROJ_DLL metadata::VerticalExtent::~VerticalExtent()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621872"></a>

## metadata::VerticalExtent::minimumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 260 · prototype

```
PROJ_DLL double metadata::VerticalExtent::minimumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-621873"></a>

## metadata::VerticalExtent::maximumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 261 · prototype

```
PROJ_DLL double metadata::VerticalExtent::maximumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-621874"></a>

## metadata::VerticalExtent::unit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 262 · prototype

```
PROJ_DLL common::UnitOfMeasureNNPtr & metadata::VerticalExtent::unit()
```

Реализация для этой записи пока не установлена.

<a id="sym-621875"></a>

## metadata::VerticalExtent::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 265 · prototype

```
PROJ_DLL VerticalExtentNNPtr metadata::VerticalExtent::create(double minimumValue,double maximumValue,const common::UnitOfMeasureNNPtr & unitIn)
```

Вхождение вызова · строки 265–266

```
265 В теле другой функции вызывается create(double minimumValue, double maximumValue, const common::UnitOfMeasureNNPtr &unitIn). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-621876"></a>

## metadata::VerticalExtent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 269 · prototype

```
PROJ_INTERNAL bool metadata::VerticalExtent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621877"></a>

## metadata::VerticalExtent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 276 · prototype

```
PROJ_DLL bool metadata::VerticalExtent::contains(const VerticalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621878"></a>

## metadata::VerticalExtent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 278 · prototype

```
PROJ_DLL bool metadata::VerticalExtent::intersects(const VerticalExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621879"></a>

## metadata::VerticalExtent::VerticalExtent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 281 · prototype

```
PROJ_INTERNAL metadata::VerticalExtent::VerticalExtent(double minimumValue,double maximumValue,const common::UnitOfMeasureNNPtr & unitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621880"></a>

## metadata::Extent::Extent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 306 · prototype

```
PROJ_DLL metadata::Extent::Extent(const Extent & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621881"></a>

## metadata::Extent::~Extent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 307 · prototype

```
PROJ_DLL metadata::Extent::~Extent()
```

Реализация для этой записи пока не установлена.

<a id="sym-621882"></a>

## metadata::Extent::description

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 310 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Extent::description()
```

Реализация для этой записи пока не установлена.

<a id="sym-621883"></a>

## metadata::Extent::geographicElements

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 312 · prototype

```
PROJ_DLL const std::vector<GeographicExtentNNPtr> & metadata::Extent::geographicElements()
```

Реализация для этой записи пока не установлена.

<a id="sym-621884"></a>

## metadata::Extent::temporalElements

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 314 · prototype

```
PROJ_DLL const std::vector<TemporalExtentNNPtr> & metadata::Extent::temporalElements()
```

Реализация для этой записи пока не установлена.

<a id="sym-621885"></a>

## metadata::Extent::verticalElements

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 316 · prototype

```
PROJ_DLL const std::vector<VerticalExtentNNPtr> & metadata::Extent::verticalElements()
```

Реализация для этой записи пока не установлена.

<a id="sym-621886"></a>

## metadata::Extent::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 319 · prototype

```
PROJ_DLL ExtentNNPtr metadata::Extent::create(const util::optional<std::string> & descriptionIn,const std::vector<GeographicExtentNNPtr> & geographicElementsIn,const std::vector<VerticalExtentNNPtr> & verticalElementsIn,const std::vector<TemporalExtentNNPtr> & temporalElementsIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621887"></a>

## metadata::Extent::createFromBBOX

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 325 · prototype

```
PROJ_DLL ExtentNNPtr metadata::Extent::createFromBBOX(double west,double south,double east,double north,const util::optional<std::string> & descriptionIn=util::optional<std::string> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-621888"></a>

## metadata::Extent::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 330 · prototype

```
PROJ_INTERNAL bool metadata::Extent::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621889"></a>

## metadata::Extent::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 337 · prototype

```
PROJ_DLL bool metadata::Extent::contains(const ExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621890"></a>

## metadata::Extent::intersects

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 339 · prototype

```
PROJ_DLL bool metadata::Extent::intersects(const ExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621891"></a>

## metadata::Extent::intersection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 341 · prototype

```
PROJ_DLL ExtentPtr metadata::Extent::intersection(const ExtentNNPtr & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621892"></a>

## metadata::Extent::Extent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 346 · prototype

```
PROJ_INTERNAL metadata::Extent::Extent()
```

Реализация для этой записи пока не установлена.

<a id="sym-621893"></a>

## metadata::Extent::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 351 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Extent & metadata::Extent::operator =(const Extent & other)
```

Явное объявление · строки 351–351

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621894"></a>

## metadata::Identifier::Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 372 · prototype

```
PROJ_DLL metadata::Identifier::Identifier(const Identifier & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621895"></a>

## metadata::Identifier::~Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 373 · prototype

```
PROJ_DLL metadata::Identifier::~Identifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-621896"></a>

## metadata::Identifier::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 377 · prototype

```
PROJ_DLL IdentifierNNPtr metadata::Identifier::create(const std::string & codeIn=std::string (),const util::PropertyMap & properties=util::PropertyMap ())
```

Реализация для этой записи пока не установлена.

<a id="sym-621897"></a>

## metadata::Identifier::authority

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 391 · prototype

```
PROJ_DLL const util::optional<Citation> & metadata::Identifier::authority()
```

Реализация для этой записи пока не установлена.

<a id="sym-621898"></a>

## metadata::Identifier::code

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 392 · prototype

```
PROJ_DLL const std::string & metadata::Identifier::code()
```

Реализация для этой записи пока не установлена.

<a id="sym-621899"></a>

## metadata::Identifier::codeSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 393 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::codeSpace()
```

Реализация для этой записи пока не установлена.

<a id="sym-621900"></a>

## metadata::Identifier::version

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 394 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::version()
```

Реализация для этой записи пока не установлена.

<a id="sym-621901"></a>

## metadata::Identifier::description

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 395 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::description()
```

Реализация для этой записи пока не установлена.

<a id="sym-621902"></a>

## metadata::Identifier::uri

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 396 · prototype

```
PROJ_DLL const util::optional<std::string> & metadata::Identifier::uri()
```

Реализация для этой записи пока не установлена.

<a id="sym-621903"></a>

## metadata::Identifier::isEquivalentName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 398 · prototype

```
PROJ_DLL bool metadata::Identifier::isEquivalentName(const char * a,const char * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-621904"></a>

## metadata::Identifier::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 406 · prototype

```
PROJ_INTERNAL void metadata::Identifier::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621905"></a>

## metadata::Identifier::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 409 · prototype

```
PROJ_INTERNAL void metadata::Identifier::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621906"></a>

## metadata::Identifier::Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 415 · prototype

```
PROJ_INTERNAL metadata::Identifier::Identifier(const std::string & codeIn,const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-621907"></a>

## metadata::Identifier::Identifier

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 417 · prototype

```
PROJ_INTERNAL metadata::Identifier::Identifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-621908"></a>

## metadata::Identifier::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 419 · prototype

```
metadata::Identifier::PROJ_FRIEND_OPTIONAL(Identifier)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-621909"></a>

## metadata::Identifier::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 421 · prototype

```
INLINED_MAKE_SHARED Identifier & metadata::Identifier::operator =(const Identifier & other)
```

Явное объявление · строки 421–421

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621910"></a>

## metadata::Identifier::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 423 · prototype

```
metadata::Identifier::PROJ_FRIEND(common::IdentifiedObject)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-621911"></a>

## metadata::Identifier::createFromDescription

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 426 · prototype

```
PROJ_INTERNAL IdentifierNNPtr metadata::Identifier::createFromDescription(const std::string & descriptionIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621912"></a>

## metadata::PositionalAccuracy::~PositionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 449 · prototype

```
PROJ_DLL metadata::PositionalAccuracy::~PositionalAccuracy()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621913"></a>

## metadata::PositionalAccuracy::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 452 · prototype

```
PROJ_DLL const std::string & metadata::PositionalAccuracy::value()
```

Реализация для этой записи пока не установлена.

<a id="sym-621914"></a>

## metadata::PositionalAccuracy::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 454 · prototype

```
PROJ_DLL PositionalAccuracyNNPtr metadata::PositionalAccuracy::create(const std::string & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621915"></a>

## metadata::PositionalAccuracy::PositionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 457 · prototype

```
PROJ_INTERNAL metadata::PositionalAccuracy::PositionalAccuracy(const std::string & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-621916"></a>

## metadata::PositionalAccuracy::PositionalAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 462 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA metadata::PositionalAccuracy::PositionalAccuracy(const PositionalAccuracy & other)
```

Явное объявление · строки 462–462

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621917"></a>

## metadata::PositionalAccuracy::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/metadata.hpp, строка 463 · prototype

```
PositionalAccuracy & metadata::PositionalAccuracy::operator =(const PositionalAccuracy & other)
```

Явное объявление · строки 463–463

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621918"></a>

## dropbox::oxygen::nn::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 96 · function

```
element_type & dropbox::oxygen::nn::operator *() const
```

Границы Ctags · строки 96–96

```
96 Возвращает *ptr
```

<a id="sym-621919"></a>

## dropbox::oxygen::nn::operator ->

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 97 · function

```
element_type * dropbox::oxygen::nn::operator ->() const
```

AST · строки 97–97

```
97 Возвращает &*ptr
```

<a id="sym-621920"></a>

## dropbox::oxygen::nn::operator const PtrType&

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 100 · function

```
dropbox::oxygen::nn::operator const PtrType&() const
```

Границы Ctags · строки 100–100

```
100 Возвращает ptr
```

<a id="sym-621921"></a>

## dropbox::oxygen::nn::operator PtrType&&

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 101 · function

```
dropbox::oxygen::nn::operator PtrType&&()
```

Возвращает результат std::move с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–101

```
101 Возвращает std::move(ptr)
```

<a id="sym-621922"></a>

## dropbox::oxygen::nn::as_nullable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 111 · function

```
const PtrType & dropbox::oxygen::nn::as_nullable() const
```

Границы Ctags · строки 111–111

```
111 Возвращает ptr
```

<a id="sym-621923"></a>

## dropbox::oxygen::nn::as_nullable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 112 · function

```
PtrType && dropbox::oxygen::nn::as_nullable()
```

Возвращает результат std::move с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–112

```
112 Возвращает std::move(ptr)
```

<a id="sym-621924"></a>

## dropbox::oxygen::nn::operator bool

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 118 · prototype

```
dropbox::oxygen::nn::operator bool() const
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621925"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 124 · prototype

```
dropbox::oxygen::nn::nn(std::nullptr_t)
```

Явное объявление · строки 124–124

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621926"></a>

## dropbox::oxygen::nn::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 125 · prototype

```
nn & dropbox::oxygen::nn::operator =(std::nullptr_t)
```

Явное объявление · строки 125–125

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621927"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 126 · prototype

```
dropbox::oxygen::nn::nn(PtrType)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-621928"></a>

## dropbox::oxygen::nn::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 127 · prototype

```
nn & dropbox::oxygen::nn::operator =(PtrType)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621929"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 131 · function

```
dropbox::oxygen::nn::nn(i_promise_i_checked_for_null_t,const PtrType & arg)
```

AST · строки 131–132

```
131 Инициализирует — : ptr(arg)
131 Пустое тело функции.
```

<a id="sym-621930"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 133 · function

```
dropbox::oxygen::nn::nn(i_promise_i_checked_for_null_t,PtrType && arg)
```

AST · строки 133–135

```
134 Инициализирует — : ptr(std::move(arg))
134 Пустое тело функции.
```

<a id="sym-621931"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 145 · function

```
dropbox::oxygen::nn::nn(const nn<OtherType> & other)
```

AST · строки 145–146

```
146 Инициализирует — : ptr(other.operator const OtherType &())
146 Пустое тело функции.
```

<a id="sym-621932"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 154 · function

```
dropbox::oxygen::nn::nn(nn<OtherType> && other)
```

AST · строки 154–155

```
155 Инициализирует — : ptr(std::move(other).operator OtherType &&())
155 Пустое тело функции.
```

<a id="sym-621933"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 160 · function

```
dropbox::oxygen::nn::nn(const nn<OtherType> & other)
```

AST · строки 160–160

```
160 Инициализирует — : ptr(other.operator const OtherType &())
160 Пустое тело функции.
```

<a id="sym-621934"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 167 · function

```
dropbox::oxygen::nn::nn(nn<OtherType> && other)
```

AST · строки 167–167

```
167 Инициализирует — : ptr(std::move(other).operator OtherType &&())
167 Пустое тело функции.
```

<a id="sym-621935"></a>

## dropbox::oxygen::nn::nn

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 184 · function

```
dropbox::oxygen::nn::nn(const nn<OtherType> & ownership_ptr,nn<element_type * > target_ptr)
```

AST · строки 184–185

```
185 Инициализирует — : ptr(ownership_ptr.operator const OtherType &(), target_ptr)
185 Пустое тело функции.
```

<a id="sym-621936"></a>

## dropbox::oxygen::nn::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 206 · function

```
element_type * dropbox::oxygen::nn::get() const
```

Возвращает результат ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает ptr.get()
```

<a id="sym-621937"></a>

## dropbox::oxygen::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 217 · function

```
bool dropbox::oxygen::operator ==(const nn<L> & l,const R & r)
```

Результат определяет оператор == для левого операнда l.ptr и правого операнда r.

AST · строки 217–219

```
218 Возвращает l.ptr == r
```

<a id="sym-621938"></a>

## dropbox::oxygen::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 220 · function

```
bool dropbox::oxygen::operator ==(const L & l,const nn<R> & r)
```

Результат определяет оператор == для левого операнда l и правого операнда r.ptr.

AST · строки 220–222

```
221 Возвращает l == r.ptr
```

<a id="sym-621939"></a>

## dropbox::oxygen::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 224 · function

```
bool dropbox::oxygen::operator ==(const nn<L> & l,const nn<R> & r)
```

Результат определяет оператор == для левого операнда l.ptr и правого операнда r.ptr.

AST · строки 224–226

```
225 Возвращает l.ptr == r.ptr
```

<a id="sym-621940"></a>

## dropbox::oxygen::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 227 · function

```
bool dropbox::oxygen::operator <(const nn<L> & l,const R & r)
```

Результат определяет оператор < для левого операнда l.ptr и правого операнда r.

AST · строки 227–229

```
228 Возвращает l.ptr < r
```

<a id="sym-621941"></a>

## dropbox::oxygen::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 230 · function

```
bool dropbox::oxygen::operator <(const L & l,const nn<R> & r)
```

Результат определяет оператор < для левого операнда l и правого операнда r.ptr.

AST · строки 230–232

```
231 Возвращает l < r.ptr
```

<a id="sym-621942"></a>

## dropbox::oxygen::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 234 · function

```
bool dropbox::oxygen::operator <(const nn<L> & l,const nn<R> & r)
```

Результат определяет оператор < для левого операнда l.ptr и правого операнда r.ptr.

AST · строки 234–236

```
235 Возвращает l.ptr < r.ptr
```

<a id="sym-621943"></a>

## dropbox::oxygen::operator <<

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 238 · function

```
std::ostream & dropbox::oxygen::operator <<(std::ostream & os,const nn<T> & p)
```

Границы Ctags · строки 238–240

```
239 Возвращает os << p.ptr
```

<a id="sym-621944"></a>

## dropbox::oxygen::nn_make_unique

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 268 · function

```
nn_unique_ptr<T> dropbox::oxygen::nn_make_unique(Args &&...args)
```

AST · строки 268–272

```
269 Возвращает nn_unique_ptr<T>( i_promise_i_checked_for_null, std::unique_ptr<T>(new T(std::forward<Args>(args)...)))
```

<a id="sym-621945"></a>

## dropbox::oxygen::nn_make_shared

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 275 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_make_shared(Args &&...args)
```

AST · строки 275–278

```
276 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, std::make_shared<T>(std::forward<Args>(args)...))
```

<a id="sym-621946"></a>

## dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 284 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this()
```

AST · строки 284–287

```
285 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, this->shared_from_this())
```

<a id="sym-621947"></a>

## dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 288 · function

```
nn_shared_ptr<const T> dropbox::oxygen::nn_enable_shared_from_this::nn_shared_from_this() const
```

AST · строки 288–291

```
289 Возвращает nn_shared_ptr<const T>(i_promise_i_checked_for_null, this->shared_from_this())
```

<a id="sym-621948"></a>

## dropbox::oxygen::nn_addr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 294 · function

```
nn<T * > dropbox::oxygen::nn_addr(T & object)
```

AST · строки 294–296

```
295 Возвращает nn<T *>(i_promise_i_checked_for_null, &object)
```

<a id="sym-621949"></a>

## dropbox::oxygen::nn_addr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 298 · function

```
nn<const T * > dropbox::oxygen::nn_addr(const T & object)
```

AST · строки 298–300

```
299 Возвращает nn<const T *>(i_promise_i_checked_for_null, &object)
```

<a id="sym-621950"></a>

## dropbox::oxygen::nn_static_pointer_cast

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 308 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_static_pointer_cast(const nn_shared_ptr<U> & org_ptr)
```

AST · строки 308–314

```
309 Объявляет — auto raw_ptr = static_cast<typename nn_shared_ptr<T>::element_type *>(org_ptr.get());
311 Объявляет — std::shared_ptr<T> nullable_ptr(org_ptr.as_nullable(), raw_ptr);
312 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, std::move(nullable_ptr))
```

<a id="sym-621951"></a>

## dropbox::oxygen::nn_dynamic_pointer_cast

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 317 · function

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

<a id="sym-621952"></a>

## dropbox::oxygen::nn_const_pointer_cast

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 328 · function

```
nn_shared_ptr<T> dropbox::oxygen::nn_const_pointer_cast(const nn_shared_ptr<U> & org_ptr)
```

AST · строки 328–334

```
329 Объявляет — auto raw_ptr = const_cast<typename nn_shared_ptr<T>::element_type *>(org_ptr.get());
331 Объявляет — std::shared_ptr<T> nullable_ptr(org_ptr.as_nullable(), raw_ptr);
332 Возвращает nn_shared_ptr<T>(i_promise_i_checked_for_null, std::move(nullable_ptr))
```

<a id="sym-621953"></a>

## std::hash::operator ()

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/nn.hpp, строка 342 · function

```
result_type std::hash::operator ()(const argument_type & obj) const
```

AST · строки 342–344

```
343 Возвращает std::hash<T>{}(obj.as_nullable())
```

<a id="sym-621954"></a>

## util::isOfExactType

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 219 · function

```
bool util::isOfExactType(const ObjectT & o)
```

AST · строки 219–221

```
220 Возвращает typeid(TemplateT).hash_code() == typeid(o).hash_code()
```

<a id="sym-621955"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 229 · function

```
util::optional::optional()
```

AST · строки 229–229

```
229 Инициализирует — : hasVal_(false)
229 Пустое тело функции.
```

<a id="sym-621956"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 230 · function

```
util::optional::optional(const T & val)
```

AST · строки 230–230

```
230 Инициализирует — : hasVal_(true), val_(val)
230 Пустое тело функции.
```

<a id="sym-621957"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 231 · function

```
util::optional::optional(T && val)
```

AST · строки 231–232

```
232 Инициализирует — : hasVal_(true), val_(std::forward<T>(val))
232 Пустое тело функции.
```

<a id="sym-621958"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 234 · prototype

```
util::optional::optional(const optional &)
```

Явное объявление · строки 234–234

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-621959"></a>

## util::optional::optional

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 235 · function

```
util::optional::optional(optional && other)
```

AST · строки 235–240

```
236 Инициализирует — : hasVal_(other.hasVal_), // cppcheck-suppress functionStatic val_(std::forward<T>(other.val_))
239 Записывает в other.hasVal_ значение false
```

<a id="sym-621960"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 242 · function

```
optional & util::optional::operator =(const T & val)
```

Границы Ctags · строки 242–246

```
243 Записывает в hasVal_ значение true
244 Записывает в val_ значение val
245 Возвращает *this
```

<a id="sym-621961"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 247 · function

```
optional & util::optional::operator =(T && val)
```

Границы Ctags · строки 247–251

```
248 Записывает в hasVal_ значение true
249 Записывает в val_ значение std::forward<T>(val)
250 Возвращает *this
```

<a id="sym-621962"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 252 · prototype

```
optional & util::optional::operator =(const optional &)
```

Явное объявление · строки 252–252

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-621963"></a>

## util::optional::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 253 · function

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

<a id="sym-621964"></a>

## util::optional::operator ->

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 260 · function

```
T * util::optional::operator ->()
```

Применяет унарный оператор & к val_ и возвращает результат.

AST · строки 260–260

```
260 Возвращает &val_
```

<a id="sym-621965"></a>

## util::optional::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 261 · function

```
T & util::optional::operator *()
```

Границы Ctags · строки 261–261

```
261 Возвращает val_
```

<a id="sym-621966"></a>

## util::optional::operator ->

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 266 · function

```
const T * util::optional::operator ->() const
```

Применяет унарный оператор & к val_ и возвращает результат.

AST · строки 266–266

```
266 Возвращает &val_
```

<a id="sym-621967"></a>

## util::optional::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 269 · function

```
const T & util::optional::operator *() const
```

Границы Ctags · строки 269–269

```
269 Возвращает val_
```

<a id="sym-621968"></a>

## util::optional::operator bool

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 272 · function

```
util::optional::operator bool() const
```

Границы Ctags · строки 272–272

```
272 Возвращает hasVal_
```

<a id="sym-621969"></a>

## util::optional::has_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 275 · function

```
bool util::optional::has_value() const
```

AST · строки 275–275

```
275 Возвращает hasVal_
```

<a id="sym-621970"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 295 · function

```
util::BaseObjectNNPtr::BaseObjectNNPtr(const util::nn<std::shared_ptr<T>> & x)
```

AST · строки 295–296

```
296 Инициализирует — : util::nn<BaseObjectPtr>(x)
296 Пустое тело функции.
```

<a id="sym-621971"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 300 · function

```
util::BaseObjectNNPtr::BaseObjectNNPtr(util::nn<std::shared_ptr<T>> && x)
```

AST · строки 300–301

```
301 Инициализирует — : util::nn<BaseObjectPtr>(NN_NO_CHECK(std::move(x.as_nullable())))
301 Пустое тело функции.
```

<a id="sym-621972"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 303 · function

```
util::BaseObjectNNPtr::BaseObjectNNPtr(::dropbox::oxygen::i_promise_i_checked_for_null_t,BaseObjectPtr && arg)
```

AST · строки 303–306

```
305 Инициализирует — : util::nn<BaseObjectPtr>(i_promise_i_checked_for_null, std::move(arg))
306 Пустое тело функции.
```

<a id="sym-621973"></a>

## util::BaseObjectNNPtr::BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 307 · prototype

```
util::BaseObjectNNPtr::BaseObjectNNPtr(const BaseObjectNNPtr &)
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-621974"></a>

## util::BaseObjectNNPtr::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 308 · prototype

```
BaseObjectNNPtr & util::BaseObjectNNPtr::operator =(const BaseObjectNNPtr &)
```

Явное объявление · строки 308–308

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-621975"></a>

## util::BaseObjectNNPtr::~BaseObjectNNPtr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 310 · prototype

```
PROJ_DLL util::BaseObjectNNPtr::~BaseObjectNNPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-621976"></a>

## util::BaseObject::~BaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 322 · prototype

```
PROJ_DLL util::BaseObject::~BaseObject()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621977"></a>

## util::BaseObject::BaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 332 · prototype

```
PROJ_INTERNAL util::BaseObject::BaseObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-621978"></a>

## util::BaseObject::assignSelf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 333 · prototype

```
PROJ_INTERNAL void util::BaseObject::assignSelf(const BaseObjectNNPtr & self)
```

Реализация для этой записи пока не установлена.

<a id="sym-621979"></a>

## util::BaseObject::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 334 · prototype

```
PROJ_INTERNAL BaseObject & util::BaseObject::operator =(BaseObject && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-621980"></a>

## util::IComparable::~IComparable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 347 · prototype

```
PROJ_DLL util::IComparable::~IComparable()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621981"></a>

## util::IComparable::isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 372 · prototype

```
PROJ_DLL bool util::IComparable::isEquivalentTo(const IComparable * other,Criterion criterion=Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-621982"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 405 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(const char * stringValueIn)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-621983"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 408 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(const std::string & stringValueIn)
```

Комментарий исходника

```
constructor to be taken !
cppcheck-suppress noExplicitConstructor
```

<a id="sym-621984"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 410 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(int integerValueIn)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-621985"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 412 · prototype

```
PROJ_DLL util::BoxedValue::BoxedValue(bool booleanValueIn)
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-621986"></a>

## util::BoxedValue::~BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 419 · prototype

```
PROJ_DLL util::BoxedValue::~BoxedValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-621987"></a>

## util::BoxedValue::type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 421 · prototype

```
PROJ_INTERNAL const Type & util::BoxedValue::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621988"></a>

## util::BoxedValue::stringValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 422 · prototype

```
PROJ_INTERNAL const std::string & util::BoxedValue::stringValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621989"></a>

## util::BoxedValue::integerValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 423 · prototype

```
PROJ_INTERNAL int util::BoxedValue::integerValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621990"></a>

## util::BoxedValue::booleanValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 424 · prototype

```
PROJ_INTERNAL bool util::BoxedValue::booleanValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621991"></a>

## util::BoxedValue::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 429 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA BoxedValue & util::BoxedValue::operator =(const BoxedValue &)
```

Явное объявление · строки 429–429

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-621992"></a>

## util::BoxedValue::BoxedValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 431 · prototype

```
PROJ_INTERNAL util::BoxedValue::BoxedValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-621993"></a>

## util::ArrayOfBaseObject::~ArrayOfBaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 452 · prototype

```
PROJ_DLL util::ArrayOfBaseObject::~ArrayOfBaseObject()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-621994"></a>

## util::ArrayOfBaseObject::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 455 · prototype

```
PROJ_DLL void util::ArrayOfBaseObject::add(const BaseObjectNNPtr & obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-621995"></a>

## util::ArrayOfBaseObject::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 457 · prototype

```
PROJ_DLL ArrayOfBaseObjectNNPtr util::ArrayOfBaseObject::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-621996"></a>

## util::ArrayOfBaseObject::end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 463 · prototype

```
std::vector<BaseObjectNNPtr>::const_iterator util::ArrayOfBaseObject::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621997"></a>

## util::ArrayOfBaseObject::empty

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 464 · prototype

```
bool util::ArrayOfBaseObject::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621998"></a>

## util::ArrayOfBaseObject::ArrayOfBaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 468 · prototype

```
util::ArrayOfBaseObject::ArrayOfBaseObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-621999"></a>

## util::ArrayOfBaseObject::ArrayOfBaseObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 472 · prototype

```
util::ArrayOfBaseObject::ArrayOfBaseObject(const ArrayOfBaseObject & other)
```

Явное объявление · строки 472–472

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-622000"></a>

## util::ArrayOfBaseObject::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/util.hpp, строка 473 · prototype

```
ArrayOfBaseObject & util::ArrayOfBaseObject::operator =(const ArrayOfBaseObject & other)
```

Явное объявление · строки 473–473

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

