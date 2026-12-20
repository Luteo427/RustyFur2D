# Записи 715001–716000

[По модулям](README.md) · [Предыдущий том](symbols-0715.md) · [Следующий том](symbols-0717.md)

<a id="sym-715001"></a>

## cv::line_descriptor::BinaryDescriptor::descriptorType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 308 · prototype

```
int cv::line_descriptor::BinaryDescriptor::descriptorType() const
```

Комментарий исходника

```
@brief Return data type
```

<a id="sym-715002"></a>

## cv::line_descriptor::BinaryDescriptor::defaultNorm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 312 · prototype

```
int cv::line_descriptor::BinaryDescriptor::defaultNorm() const
```

Комментарий исходника

```
CV_WRAP
```

<a id="sym-715003"></a>

## cv::line_descriptor::BinaryDescriptor::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 326 · prototype

```
void cv::line_descriptor::BinaryDescriptor::operator ()(InputArray image,InputArray mask,CV_OUT std::vector<KeyLine> & keylines,OutputArray descriptors,bool useProvidedKeyLines=false,bool returnFloatDescr=false) const
```

Комментарий исходника

```
@brief Define operator '()' to perform detection of KeyLines and computation of descriptors in a row.

@param image input image
@param mask mask matrix to select which lines in KeyLines must be accepted among the ones
extracted (used when *keylines* is not empty)
@param keylines vector that contains input lines (when filled, the detection part will be skipped
and input lines will be passed as input to the algorithm computing descriptors)
@param descriptors matrix that will store final descriptors
@param useProvidedKeyLines flag (when set to true, detection phase will be skipped and only
computation of descriptors will be executed, using lines provided in *keylines*)
@param returnFloatDescr flag (when set to true, original non-binary descriptors are returned)
```

<a id="sym-715004"></a>

## cv::line_descriptor::BinaryDescriptor::detectImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 331 · prototype

```
void cv::line_descriptor::BinaryDescriptor::detectImpl(const Mat & imageSrc,std::vector<KeyLine> & keylines,const Mat & mask=Mat ()) const
```

Комментарий исходника

```
implementation of line detection
```

<a id="sym-715005"></a>

## cv::line_descriptor::BinaryDescriptor::computeImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 334 · prototype

```
void cv::line_descriptor::BinaryDescriptor::computeImpl(const Mat & imageSrc,std::vector<KeyLine> & keylines,Mat & descriptors,bool returnFloatDescr,bool useDetectionData) const
```

Комментарий исходника

```
implementation of descriptors' computation
```

<a id="sym-715006"></a>

## cv::line_descriptor::BinaryDescriptor::OctaveSingleLine::OctaveSingleLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 407 · function

```
cv::line_descriptor::BinaryDescriptor::OctaveSingleLine::OctaveSingleLine()
```

AST · строки 407–411

```
407 Инициализирует — : startPointX(0), startPointY(0), endPointX(0), endPointY(0), sPointInOctaveX(0), sPointInOctaveY(0), ePointInOctaveX(0), ePointInOctaveY(0), direction(0), salience(0), lineLength(0), numOfPixels(0), octaveCount(0), descriptor(std::vector<float>())
411 Пустое тело функции.
```

<a id="sym-715007"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::EDLineDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 463 · prototype

```
CV_WRAP cv::line_descriptor::BinaryDescriptor::EDLineDetector::EDLineDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-715008"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::EDLineDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 464 · prototype

```
EDLineDetectorWithParams cv::line_descriptor::BinaryDescriptor::EDLineDetector::EDLineDetector(EDLineParam param)
```

Реализация для этой записи пока не установлена.

<a id="sym-715009"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::~EDLineDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 465 · prototype

```
cv::line_descriptor::BinaryDescriptor::EDLineDetector::~EDLineDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-715010"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::createEDLineDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 469 · prototype

```
CV_WRAP Ptr<EDLineDetector> cv::line_descriptor::BinaryDescriptor::EDLineDetector::createEDLineDetector()
```

Комментарий исходника

```
@brief Creates an EDLineDetector object, using smart pointers.
```

<a id="sym-715011"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 472 · prototype

```
cv::line_descriptor::BinaryDescriptor::EDLineDetector::CV_WRAP_AS(createEDLineDetectorWithParams)
```

[Одноимённые определения макроса](macros.md#macro-215)

<a id="sym-715012"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::EdgeDrawing

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 478 · prototype

```
int cv::line_descriptor::BinaryDescriptor::EDLineDetector::EdgeDrawing(cv::Mat & image,EdgeChains & edgeChains)
```

Комментарий исходника

```
extract edges from image
image:    In, gray image;
edges:    Out, store the edges, each edge is a pixel chain
return -1: error happen
```

<a id="sym-715013"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::EDline

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 485 · prototype

```
int cv::line_descriptor::BinaryDescriptor::EDLineDetector::EDline(cv::Mat & image,LineChains & lines)
```

Комментарий исходника

```
extract lines from image
image:    In, gray image;
lines:    Out, store the extracted lines,
return -1: error happen
```

<a id="sym-715014"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::EDline

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 488 · prototype

```
CV_WRAP int cv::line_descriptor::BinaryDescriptor::EDLineDetector::EDline(cv::Mat & image)
```

Комментарий исходника

```
extract line from image, and store them
```

<a id="sym-715015"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::InitEDLine_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 537 · prototype

```
void cv::line_descriptor::BinaryDescriptor::EDLineDetector::InitEDLine_()
```

Реализация для этой записи пока не установлена.

<a id="sym-715016"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::LeastSquaresLineFit_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 546 · prototype

```
double cv::line_descriptor::BinaryDescriptor::EDLineDetector::LeastSquaresLineFit_(unsigned int * xCors,unsigned int * yCors,unsigned int offsetS,std::vector<double> & lineEquation)
```

Комментарий исходника

```
For an input edge chain, find the best fit line, the default chain length is minLineLen_
xCors:  In, pointer to the X coordinates of pixel chain;
yCors:  In, pointer to the Y coordinates of pixel chain;
offsetS:In, start index of this chain in vector;
lineEquation: Out, [a,b] which are the coefficient of lines y=ax+b(horizontal) or x=ay+b(vertical);
return:  line fit error; -1:error happens;
```

<a id="sym-715017"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::LeastSquaresLineFit_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 560 · prototype

```
double cv::line_descriptor::BinaryDescriptor::EDLineDetector::LeastSquaresLineFit_(unsigned int * xCors,unsigned int * yCors,unsigned int offsetS,unsigned int newOffsetS,unsigned int offsetE,std::vector<double> & lineEquation)
```

Комментарий исходника

```
For an input pixel chain, find the best fit line. Only do the update based on new points.
For A*x=v,  Least square estimation of x = Inv(A^T * A) * (A^T * v);
If some new observations are added, i.e, [A; A'] * x = [v; v'],
then x' = Inv(A^T * A + (A')^T * A') * (A^T * v + (A')^T * v');
xCors:  In, pointer to the X coordinates of pixel chain;
yCors:  In, pointer to the Y coordinates of pixel chain;
offsetS:In, start index of this chain in vector;
newOffsetS: In, start index of extended part;
offsetE:In, end index of this chain in vector;
lineEquation: Out, [a,b] which are the coefficient of lines y=ax+b(horizontal) or x=ay+b(vertical);
return:  line fit error; -1:error happens;
```

<a id="sym-715018"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::LineValidation_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 567 · prototype

```
bool cv::line_descriptor::BinaryDescriptor::EDLineDetector::LineValidation_(unsigned int * xCors,unsigned int * yCors,unsigned int offsetS,unsigned int offsetE,std::vector<double> & lineEquation,float & direction)
```

Комментарий исходника

```
Validate line based on the Helmholtz principle, which basically states that
for a structure to be perceptually meaningful, the expectation of this structure
by chance must be very low.
```

<a id="sym-715019"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::double_equal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 642 · function

```
int cv::line_descriptor::BinaryDescriptor::EDLineDetector::double_equal(double a,double b)
```

AST · строки 642–663

```
644 Объявляет — double abs_diff, aa, bb, abs_max;
646 Если ( a == b )
647   Возвращает true
648 Записывает в abs_diff значение fabs( a - b )
649 Записывает в aa значение fabs( a )
650 Записывает в bb значение fabs( b )
651 Записывает в abs_max значение aa > bb ? aa : bb
658 Если ( abs_max < DBL_MIN )
659   Записывает в abs_max значение DBL_MIN
662 Возвращает ( abs_diff / abs_max ) <= ( RELATIVE_ERROR_FACTOR * DBL_EPSILON )
```

<a id="sym-715020"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::log_gamma_lanczos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 687 · function

```
double cv::line_descriptor::BinaryDescriptor::EDLineDetector::log_gamma_lanczos(double x)
```

AST · строки 687–700

```
689 Объявляет — static double q[7] = { 75122.6331530, 80916.6278952, 36308.2951477, 8687.24529705, 1168.92649479, 83.8676043424, 2.50662827511 };
691 Объявляет — double a = ( x + 0.5 ) * log( x + 5.5 ) - ( x + 5.5 );
692 Объявляет — double b = 0.0;
693 Объявляет — int n;
694 Цикл — for ( n = 0; n < 7; n++ )
696   Обновляет a операцией -= с log( x + (double) n )
697   Обновляет b операцией += с q[n] * pow( x, (double) n )
699 Возвращает a + log( b )
```

<a id="sym-715021"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::log_gamma_windschitl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 717 · function

```
double cv::line_descriptor::BinaryDescriptor::EDLineDetector::log_gamma_windschitl(double x)
```

AST · строки 717–720

```
719 Возвращает 0.918938533204673 + ( x - 0.5 ) * log( x ) - x + 0.5 * x * log( x * std::sinh( 1 / x ) + 1 / ( 810.0 * pow( x, 6.0 ) ) )
```

<a id="sym-715022"></a>

## cv::line_descriptor::BinaryDescriptor::EDLineDetector::nfa

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 756 · function

```
double cv::line_descriptor::BinaryDescriptor::EDLineDetector::nfa(int n,int k,double p,double logNT)
```

AST · строки 756–834

```
758 Объявляет — double tolerance = 0.1;
759 Объявляет — double log1term, term, bin_term, mult_term, bin_tail, err, p_term;
760 Объявляет — int i;
763 Если ( n < 0 || k < 0 || k > n || p <= 0.0 || p >= 1.0 )
764   Вызывает CV_Error(Error::StsBadArg, "nfa: wrong n, k or p values.\n")
766 Если ( n == 0 || k == 0 )
767   Возвращает -logNT
768 Если ( n == k )
769   Возвращает -logNT - (double) n * log10( p )
772 Записывает в p_term значение p / ( 1.0 - p )
782 Записывает в log1term значение log_gamma( (double) n + 1.0 )- log_gamma( (double ) k + 1.0 )- log_gamma( (double ) ( n - k ) + 1.0 ) + (double) k * log( p ) + (double) ( n - k ) * log( 1.0 - p )
785 Записывает в term значение exp( log1term )
788 Если ( double_equal( term, 0.0 ) )
790   Если ( (double) k > (double) n * p )
791     Возвращает -log1term / MLN10 - logNT
792   Иначе
793     Возвращает -logNT
797 Записывает в bin_tail значение term
798 Цикл — for ( i = k + 1; i <= n; i++ )
810   Записывает в bin_term значение (double) ( n - i + 1 ) / (double) i
811   Записывает в mult_term значение bin_term * p_term
812   Обновляет term операцией *= с mult_term
813   Обновляет bin_tail операцией += с term
814   Если ( bin_term < 1.0 )
820     Записывает в err значение term * ( ( 1.0 - pow( mult_term, (double) ( n - i + 1 ) ) ) / ( 1.0 - mult_term ) - 1.0 )
829     Если ( err < tolerance * fabs( -log10( bin_tail ) - logNT ) * bin_tail )
830       Выходит из ближайшего цикла или switch — break;
833 Возвращает -log10( bin_tail ) - logNT
```

<a id="sym-715023"></a>

## cv::line_descriptor::BinaryDescriptor::computeGaussianPyramid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 845 · prototype

```
void cv::line_descriptor::BinaryDescriptor::computeGaussianPyramid(const Mat & image,const int numOctaves)
```

Комментарий исходника

```
compute Gaussian pyramids
```

<a id="sym-715024"></a>

## cv::line_descriptor::BinaryDescriptor::computeSobel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 848 · prototype

```
void cv::line_descriptor::BinaryDescriptor::computeSobel(const Mat & image,const int numOctaves)
```

Комментарий исходника

```
compute Sobel's derivatives
```

<a id="sym-715025"></a>

## cv::line_descriptor::BinaryDescriptor::binaryConversion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 851 · prototype

```
unsigned char cv::line_descriptor::BinaryDescriptor::binaryConversion(float * f1,float * f2)
```

Комментарий исходника

```
conversion of an LBD descriptor to its binary representation
```

<a id="sym-715026"></a>

## cv::line_descriptor::BinaryDescriptor::computeLBD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 854 · prototype

```
int cv::line_descriptor::BinaryDescriptor::computeLBD(ScaleLines & keyLines,bool useDetectionData=false)
```

Комментарий исходника

```
compute LBD descriptors using EDLine extractor
```

<a id="sym-715027"></a>

## cv::line_descriptor::BinaryDescriptor::OctaveKeyLines

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 858 · prototype

```
int cv::line_descriptor::BinaryDescriptor::OctaveKeyLines(cv::Mat & image,ScaleLines & keyLines)
```

Комментарий исходника

```
gathers lines in groups using EDLine extractor.
Each group contains the same line, detected in different octaves
```

<a id="sym-715028"></a>

## cv::line_descriptor::LSDParam::LSDParam

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 914 · function

```
CV_WRAP cv::line_descriptor::LSDParam::LSDParam()
```

Границы Ctags · строки 914–920

```
920 Пустое тело функции.
```

<a id="sym-715029"></a>

## cv::line_descriptor::LSDDetector::LSDDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 929 · function

```
CV_WRAP cv::line_descriptor::LSDDetector::LSDDetector()
```

Границы Ctags · строки 929–931

```
930 Пустое тело функции.
```

<a id="sym-715030"></a>

## cv::line_descriptor::LSDDetector::LSDDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 934 · function

```
LSDDetectorWithParams cv::line_descriptor::LSDDetector::LSDDetector(LSDParam _params)
```

AST · строки 934–936

```
934 Инициализирует — : params(_params)
935 Пустое тело функции.
```

<a id="sym-715031"></a>

## cv::line_descriptor::LSDDetector::createLSDDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 941 · prototype

```
CV_WRAP Ptr<LSDDetector> cv::line_descriptor::LSDDetector::createLSDDetector()
```

Комментарий исходника

```
@brief Creates ad LSDDetector object, using smart pointers.
```

<a id="sym-715032"></a>

## cv::line_descriptor::LSDDetector::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 944 · prototype

```
cv::line_descriptor::LSDDetector::CV_WRAP_AS(createLSDDetectorWithParams)
```

[Одноимённые определения макроса](macros.md#macro-215)

<a id="sym-715033"></a>

## cv::line_descriptor::LSDDetector::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 955 · prototype

```
CV_WRAP void cv::line_descriptor::LSDDetector::detect(const Mat & image,CV_OUT std::vector<KeyLine> & keypoints,int scale,int numOctaves,const Mat & mask=Mat ())
```

Комментарий исходника

```
@brief Detect lines inside an image.

@param image input image
@param keypoints vector that will store extracted lines for one or more images
@param scale scale factor used in pyramids generation
@param numOctaves number of octaves inside pyramid
@param mask mask matrix to detect only KeyLines of interest
```

<a id="sym-715034"></a>

## cv::line_descriptor::LSDDetector::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 964 · prototype

```
CV_WRAP void cv::line_descriptor::LSDDetector::detect(const std::vector<Mat> & images,std::vector<std::vector<KeyLine>> & keylines,int scale,int numOctaves,const std::vector<Mat> & masks=std::vector<Mat> ()) const
```

Комментарий исходника

```
@overload
@param images input images
@param keylines set of vectors that will store extracted lines for one or more images
@param scale scale factor used in pyramids generation
@param numOctaves number of octaves inside pyramid
@param masks vector of mask matrices to detect only KeyLines of interest from each input image
```

<a id="sym-715035"></a>

## cv::line_descriptor::LSDDetector::computeGaussianPyramid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 969 · prototype

```
void cv::line_descriptor::LSDDetector::computeGaussianPyramid(const Mat & image,int numOctaves,int scale)
```

Комментарий исходника

```
compute Gaussian pyramid of input image
```

<a id="sym-715036"></a>

## cv::line_descriptor::LSDDetector::detectImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 972 · prototype

```
void cv::line_descriptor::LSDDetector::detectImpl(const Mat & imageSrc,std::vector<KeyLine> & keylines,int numOctaves,int scale,const Mat & mask) const
```

Комментарий исходника

```
implementation of line detection
```

<a id="sym-715037"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::match

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1031 · prototype

```
CV_WRAP void cv::line_descriptor::BinaryDescriptorMatcher::match(const Mat & queryDescriptors,const Mat & trainDescriptors,CV_OUT std::vector<DMatch> & matches,const Mat & mask=Mat ()) const
```

Комментарий исходника

```
@brief For every input query descriptor, retrieve the best matching one from a dataset provided from user
or from the one internal to class

@param queryDescriptors query descriptors
@param trainDescriptors dataset of descriptors furnished by user
@param matches vector to host retrieved matches
@param mask mask to select which input descriptors must be matched to one in dataset
```

<a id="sym-715038"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1040 · prototype

```
cv::line_descriptor::BinaryDescriptorMatcher::CV_WRAP_AS(matchQuery)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@overload
@param queryDescriptors query descriptors
@param matches vector to host retrieved matches
@param masks vector of masks to select which input descriptors must be matched to one in dataset
(the *i*-th mask in vector indicates whether each input query can be matched with descriptors in
dataset relative to *i*-th image)
```

<a id="sym-715039"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::knnMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1053 · prototype

```
CV_WRAP void cv::line_descriptor::BinaryDescriptorMatcher::knnMatch(const Mat & queryDescriptors,const Mat & trainDescriptors,CV_OUT std::vector<std::vector<DMatch>> & matches,int k,const Mat & mask=Mat (),bool compactResult=false) const
```

Комментарий исходника

```
@brief For every input query descriptor, retrieve the best *k* matching ones from a dataset provided from
user or from the one internal to class

@param queryDescriptors query descriptors
@param trainDescriptors dataset of descriptors furnished by user
@param matches vector to host retrieved matches
@param k number of the closest descriptors to be returned for every input query
@param mask mask to select which input descriptors must be matched to ones in dataset
@param compactResult flag to obtain a compact result (if true, a vector that doesn't contain any
matches for a given query is not inserted in final result)
```

<a id="sym-715040"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1066 · prototype

```
cv::line_descriptor::BinaryDescriptorMatcher::CV_WRAP_AS(knnMatchQuery)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@overload
@param queryDescriptors query descriptors
@param matches vector to host retrieved matches
@param k number of the closest descriptors to be returned for every input query
@param masks vector of masks to select which input descriptors must be matched to ones in dataset
(the *i*-th mask in vector indicates whether each input query can be matched with descriptors in
dataset relative to *i*-th image)
@param compactResult flag to obtain a compact result (if true, a vector that doesn't contain any
matches for a given query is not inserted in final result)
```

<a id="sym-715041"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::radiusMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1080 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::radiusMatch(const Mat & queryDescriptors,const Mat & trainDescriptors,std::vector<std::vector<DMatch>> & matches,float maxDistance,const Mat & mask=Mat (),bool compactResult=false) const
```

Комментарий исходника

```
@brief For every input query descriptor, retrieve, from a dataset provided from user or from the one
internal to class, all the descriptors that are not further than *maxDist* from input query

@param queryDescriptors query descriptors
@param trainDescriptors dataset of descriptors furnished by user
@param matches vector to host retrieved matches
@param maxDistance search radius
@param mask mask to select which input descriptors must be matched to ones in dataset
@param compactResult flag to obtain a compact result (if true, a vector that doesn't contain any
matches for a given query is not inserted in final result)
```

<a id="sym-715042"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::radiusMatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1093 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::radiusMatch(const Mat & queryDescriptors,std::vector<std::vector<DMatch>> & matches,float maxDistance,const std::vector<Mat> & masks=std::vector<Mat> (),bool compactResult=false)
```

Комментарий исходника

```
@overload
@param queryDescriptors query descriptors
@param matches vector to host retrieved matches
@param maxDistance search radius
@param masks vector of masks to select which input descriptors must be matched to ones in dataset
(the *i*-th mask in vector indicates whether each input query can be matched with descriptors in
dataset relative to *i*-th image)
@param compactResult flag to obtain a compact result (if true, a vector that doesn't contain any
matches for a given query is not inserted in final result)
```

<a id="sym-715043"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::add

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1104 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::add(const std::vector<Mat> & descriptors)
```

Комментарий исходника

```
@brief Store locally new descriptors to be inserted in dataset, without updating dataset.

@param descriptors matrices containing descriptors to be inserted into dataset

@note Each matrix *i* in **descriptors** should contain descriptors relative to lines extracted from
i*-th image.
```

<a id="sym-715044"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1111 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::train()
```

Комментарий исходника

```
@brief Update dataset by inserting into it all descriptors that were stored locally by *add* function.

@note Every time this function is invoked, current dataset is deleted and locally stored descriptors
are inserted into dataset. The locally stored copy of just inserted descriptors is then removed.
```

<a id="sym-715045"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::createBinaryDescriptorMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1115 · prototype

```
Ptr<BinaryDescriptorMatcher> cv::line_descriptor::BinaryDescriptorMatcher::createBinaryDescriptorMatcher()
```

Комментарий исходника

```
@brief Create a BinaryDescriptorMatcher object and return a smart pointer to it.
```

<a id="sym-715046"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1119 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::clear()
```

Комментарий исходника

```
@brief Clear dataset and internal data
```

<a id="sym-715047"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::BinaryDescriptorMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1125 · prototype

```
CV_WRAP cv::line_descriptor::BinaryDescriptorMatcher::BinaryDescriptorMatcher()
```

Комментарий исходника

```
@brief Constructor.

The BinaryDescriptorMatcher constructed is able to store and manage 256-bits long entries.
```

<a id="sym-715048"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::~BinaryDescriptorMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1128 · function

```
cv::line_descriptor::BinaryDescriptorMatcher::~BinaryDescriptorMatcher()
```

AST · строки 1128–1130

```
1129 Пустое тело функции.
```

<a id="sym-715049"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::BucketGroup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1138 · prototype

```
cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::BucketGroup(bool needAllocateGroup=true)
```

Комментарий исходника

```
constructor
```

<a id="sym-715050"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::~BucketGroup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1141 · prototype

```
cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::~BucketGroup()
```

Комментарий исходника

```
destructor
```

<a id="sym-715051"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1144 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::insert(int subindex,UINT32 data)
```

Комментарий исходника

```
insert data into the bucket
```

<a id="sym-715052"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::query

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1147 · prototype

```
UINT32 * cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::query(int subindex,int * size)
```

Комментарий исходника

```
perform a query to the bucket
```

<a id="sym-715053"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::insert_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1150 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::insert_value(std::vector<uint32_t> & vec,int index,UINT32 data)
```

Комментарий исходника

```
utility functions
```

<a id="sym-715054"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::push_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1151 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::BucketGroup::push_value(std::vector<uint32_t> & vec,UINT32 Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-715055"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::SparseHashtable::SparseHashtable

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1174 · prototype

```
cv::line_descriptor::BinaryDescriptorMatcher::SparseHashtable::SparseHashtable()
```

Комментарий исходника

```
constructor
```

<a id="sym-715056"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::SparseHashtable::~SparseHashtable

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1177 · prototype

```
cv::line_descriptor::BinaryDescriptorMatcher::SparseHashtable::~SparseHashtable()
```

Комментарий исходника

```
destructor
```

<a id="sym-715057"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::SparseHashtable::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1180 · prototype

```
int cv::line_descriptor::BinaryDescriptorMatcher::SparseHashtable::init(int _b)
```

Комментарий исходника

```
initializer
```

<a id="sym-715058"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::SparseHashtable::insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1183 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::SparseHashtable::insert(UINT64 index,UINT32 data)
```

Комментарий исходника

```
insert data
```

<a id="sym-715059"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::SparseHashtable::query

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1186 · prototype

```
UINT32 * cv::line_descriptor::BinaryDescriptorMatcher::SparseHashtable::query(UINT64 index,int * size)
```

Комментарий исходника

```
query data
```

<a id="sym-715060"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::bitarray::bitarray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1206 · function

```
cv::line_descriptor::BinaryDescriptorMatcher::bitarray::bitarray()
```

AST · строки 1206–1210

```
1208 Записывает в arr значение NULL
1209 Записывает в length значение 0
```

<a id="sym-715061"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::bitarray::bitarray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1213 · function

```
cv::line_descriptor::BinaryDescriptorMatcher::bitarray::bitarray(UINT64 _bits)
```

AST · строки 1213–1217

```
1215 Записывает в arr значение NULL
1216 Вызывает init( _bits )
```

<a id="sym-715062"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::bitarray::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1220 · function

```
void cv::line_descriptor::BinaryDescriptorMatcher::bitarray::init(UINT64 _bits)
```

AST · строки 1220–1227

```
1222 Если ( arr )
1223   Операция — delete[] arr
1224 Записывает в length значение (UINT32) ceil( _bits / 32.00 )
1225 Записывает в arr значение new UINT32[length]
1226 Вызывает erase()
```

<a id="sym-715063"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::bitarray::~bitarray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1230 · function

```
cv::line_descriptor::BinaryDescriptorMatcher::bitarray::~bitarray()
```

AST · строки 1230–1234

```
1232 Если ( arr )
1233   Операция — delete[] arr
```

<a id="sym-715064"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::bitarray::flip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1236 · function

```
void cv::line_descriptor::BinaryDescriptorMatcher::bitarray::flip(UINT64 index)
```

AST · строки 1236–1239

```
1238 Обновляет arr[index >> 5] операцией ^= с ( (UINT32) 0x01 ) << ( index % 32 )
```

<a id="sym-715065"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::bitarray::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1241 · function

```
void cv::line_descriptor::BinaryDescriptorMatcher::bitarray::set(UINT64 index)
```

AST · строки 1241–1244

```
1243 Обновляет arr[index >> 5] операцией |= с ( (UINT32) 0x01 ) << ( index % 32 )
```

<a id="sym-715066"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::bitarray::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1246 · function

```
UINT8 cv::line_descriptor::BinaryDescriptorMatcher::bitarray::get(UINT64 index)
```

AST · строки 1246–1249

```
1248 Возвращает ( arr[index >> 5] & ( ( (UINT32) 0x01 ) << ( index % 32 ) ) ) != 0
```

<a id="sym-715067"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::bitarray::erase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1252 · function

```
void cv::line_descriptor::BinaryDescriptorMatcher::bitarray::erase()
```

AST · строки 1252–1255

```
1254 Вызывает memset( arr, 0, sizeof(UINT32) * length )
```

<a id="sym-715068"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::Mihasher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1306 · prototype

```
cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::Mihasher()
```

Комментарий исходника

```
constructor
```

<a id="sym-715069"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::~Mihasher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1309 · prototype

```
cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::~Mihasher()
```

Комментарий исходника

```
desctructor
```

<a id="sym-715070"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::Mihasher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1312 · prototype

```
cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::Mihasher(int B,int m)
```

Комментарий исходника

```
constructor 2
```

<a id="sym-715071"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::setK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1315 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::setK(int K)
```

Комментарий исходника

```
K setter
```

<a id="sym-715072"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::populate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1318 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::populate(cv::Mat & codes,UINT32 N,int dim1codes)
```

Комментарий исходника

```
populate tables
```

<a id="sym-715073"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::batchquery

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1321 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::batchquery(UINT32 * results,UINT32 * numres,const cv::Mat & q,UINT32 numq,int dim1queries)
```

Комментарий исходника

```
execute a batch query
```

<a id="sym-715074"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::query

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1326 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::Mihasher::query(UINT32 * results,UINT32 * numres,UINT8 * q,UINT64 * chunks,UINT32 * res)
```

Комментарий исходника

```
execute a single query
```

<a id="sym-715075"></a>

## cv::line_descriptor::BinaryDescriptorMatcher::checkKDistances

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1330 · prototype

```
void cv::line_descriptor::BinaryDescriptorMatcher::checkKDistances(UINT32 * numres,int k,std::vector<int> & k_distances,int row,int string_length) const
```

Комментарий исходника

```
retrieve Hamming distances
```

<a id="sym-715076"></a>

## cv::line_descriptor::drawLineMatches

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1388 · prototype

```
CV_EXPORTS_W void cv::line_descriptor::drawLineMatches(const Mat & img1,const std::vector<KeyLine> & keylines1,const Mat & img2,const std::vector<KeyLine> & keylines2,const std::vector<DMatch> & matches1to2,CV_OUT Mat & outImg,const Scalar & matchColor=Scalar::all (-1),const Scalar & singleLineColor=Scalar::all (-1),const std::vector<char> & matchesMask=std::vector<char> (),int flags=DrawLinesMatchesFlags::DEFAULT)
```

Комментарий исходника

```
@brief Draws the found matches of keylines from two images.

@param img1 first image
@param keylines1 keylines extracted from first image
@param img2 second image
@param keylines2 keylines extracted from second image
@param matches1to2 vector of matches
@param outImg output matrix to draw on
@param matchColor drawing color for matches (chosen randomly in case of default value)
@param singleLineColor drawing color for keylines (chosen randomly in case of default value)
@param matchesMask mask to indicate which matches must be drawn
@param flags drawing flags, see DrawLinesMatchesFlags

@note If both *matchColor* and *singleLineColor* are set to their default values, function draws
matched lines and line connecting them with same color
```

<a id="sym-715077"></a>

## cv::line_descriptor::drawKeylines

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 1401 · prototype

```
CV_EXPORTS_W void cv::line_descriptor::drawKeylines(const Mat & image,const std::vector<KeyLine> & keylines,CV_OUT Mat & outImage,const Scalar & color=Scalar::all (-1),int flags=DrawLinesMatchesFlags::DEFAULT)
```

Комментарий исходника

```
@brief Draws keylines.

@param image input image
@param keylines keylines to be drawn
@param outImage output image to draw on
@param color color of lines to be drawn (if set to defaul value, color is chosen randomly)
@param flags drawing flags
```

<a id="sym-715078"></a>

## cv::ccm::ColorCorrectionModel::ColorCorrectionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 374 · prototype

```
CV_WRAP cv::ccm::ColorCorrectionModel::ColorCorrectionModel(const Mat & src,CONST_COLOR constcolor)
```

Комментарий исходника

```
@brief Color Correction Model

Supported list of color cards:
- @ref COLORCHECKER_Macbeth, the Macbeth ColorChecker
- @ref COLORCHECKER_Vinyl, the DKK ColorChecker
- @ref COLORCHECKER_DigitalSG, the DigitalSG ColorChecker with 140 squares

@param src detected colors of ColorChecker patches;\n
the color type is RGB not BGR, and the color values are in [0, 1];
@param constcolor the Built-in color card
```

<a id="sym-715079"></a>

## cv::ccm::ColorCorrectionModel::ColorCorrectionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 383 · prototype

```
CV_WRAP cv::ccm::ColorCorrectionModel::ColorCorrectionModel(const Mat & src,Mat colors,COLOR_SPACE ref_cs)
```

Комментарий исходника

```
@brief Color Correction Model
@param src detected colors of ColorChecker patches;\n
the color type is RGB not BGR, and the color values are in [0, 1];
@param colors the reference color values, the color values are in [0, 1].\n
@param ref_cs the corresponding color space
If the color type is some RGB, the format is RGB not BGR;\n
```

<a id="sym-715080"></a>

## cv::ccm::ColorCorrectionModel::ColorCorrectionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 393 · prototype

```
CV_WRAP cv::ccm::ColorCorrectionModel::ColorCorrectionModel(const Mat & src,Mat colors,COLOR_SPACE ref_cs,Mat colored)
```

Комментарий исходника

```
@brief Color Correction Model
@param src detected colors of ColorChecker patches;\n
the color type is RGB not BGR, and the color values are in [0, 1];
@param colors the reference color values, the color values are in [0, 1].
@param ref_cs the corresponding color space
If the color type is some RGB, the format is RGB not BGR;
@param colored mask of colored color
```

<a id="sym-715081"></a>

## cv::ccm::ColorCorrectionModel::setColorSpace

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 409 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setColorSpace(COLOR_SPACE cs)
```

Комментарий исходника

```
@brief set ColorSpace
@note It should be some RGB color space;
Supported list of color cards:
- @ref COLOR_SPACE_sRGB
- @ref COLOR_SPACE_AdobeRGB
- @ref COLOR_SPACE_WideGamutRGB
- @ref COLOR_SPACE_ProPhotoRGB
- @ref COLOR_SPACE_DCI_P3_RGB
- @ref COLOR_SPACE_AppleRGB
- @ref COLOR_SPACE_REC_709_RGB
- @ref COLOR_SPACE_REC_2020_RGB
@param cs the absolute color space that detected colors convert to;\n
default: @ref COLOR_SPACE_sRGB
```

<a id="sym-715082"></a>

## cv::ccm::ColorCorrectionModel::setCCM_TYPE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 415 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setCCM_TYPE(CCM_TYPE ccm_type)
```

Комментарий исходника

```
@brief set ccm_type
@param ccm_type the shape of color correction matrix(CCM);\n
default: @ref CCM_3x3
```

<a id="sym-715083"></a>

## cv::ccm::ColorCorrectionModel::setDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 421 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setDistance(DISTANCE_TYPE distance)
```

Комментарий исходника

```
@brief set Distance
@param distance the type of color distance;\n
default: @ref DISTANCE_CIE2000
```

<a id="sym-715084"></a>

## cv::ccm::ColorCorrectionModel::setLinear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 427 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setLinear(LINEAR_TYPE linear_type)
```

Комментарий исходника

```
@brief set Linear
@param linear_type the method of linearization;\n
default: @ref LINEARIZATION_GAMMA
```

<a id="sym-715085"></a>

## cv::ccm::ColorCorrectionModel::setLinearGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 436 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setLinearGamma(const double & gamma)
```

Комментарий исходника

```
@brief set Gamma

@note only valid when linear is set to "gamma";\n

@param gamma the gamma value of gamma correction;\n
default: 2.2;
```

<a id="sym-715086"></a>

## cv::ccm::ColorCorrectionModel::setLinearDegree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 449 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setLinearDegree(const int & deg)
```

Комментарий исходника

```
@brief set degree
@note only valid when linear is set to
- @ref LINEARIZATION_COLORPOLYFIT
- @ref LINEARIZATION_GRAYPOLYFIT
- @ref LINEARIZATION_COLORLOGPOLYFIT
- @ref LINEARIZATION_GRAYLOGPOLYFIT

@param deg the degree of linearization polynomial;\n
default: 3
```

<a id="sym-715087"></a>

## cv::ccm::ColorCorrectionModel::setSaturatedThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 459 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setSaturatedThreshold(const double & lower,const double & upper)
```

Комментарий исходника

```
@brief set SaturatedThreshold.
The colors in the closed interval [lower, upper] are reserved to participate
in the calculation of the loss function and initialization parameters
@param lower the lower threshold to determine saturation;\n
default: 0;
@param upper the upper threshold to determine saturation;\n
default: 0
```

<a id="sym-715088"></a>

## cv::ccm::ColorCorrectionModel::setWeightsList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 465 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setWeightsList(const Mat & weights_list)
```

Комментарий исходника

```
@brief set WeightsList
@param weights_list the list of weight of each color;\n
default: empty array
```

<a id="sym-715089"></a>

## cv::ccm::ColorCorrectionModel::setWeightCoeff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 471 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setWeightCoeff(const double & weights_coeff)
```

Комментарий исходника

```
@brief set WeightCoeff
@param weights_coeff the exponent number of L* component of the reference color in CIE Lab color space;\n
default: 0
```

<a id="sym-715090"></a>

## cv::ccm::ColorCorrectionModel::setInitialMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 477 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setInitialMethod(INITIAL_METHOD_TYPE initial_method_type)
```

Комментарий исходника

```
@brief set InitialMethod
@param initial_method_type the method of calculating CCM initial value;\n
default: INITIAL_METHOD_LEAST_SQUARE
```

<a id="sym-715091"></a>

## cv::ccm::ColorCorrectionModel::setMaxCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 484 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setMaxCount(const int & max_count)
```

Комментарий исходника

```
@brief set MaxCount
@param max_count used in MinProblemSolver-DownhillSolver;\n
Terminal criteria to the algorithm;\n
default: 5000;
```

<a id="sym-715092"></a>

## cv::ccm::ColorCorrectionModel::setEpsilon

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 491 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::setEpsilon(const double & epsilon)
```

Комментарий исходника

```
@brief set Epsilon
@param epsilon used in MinProblemSolver-DownhillSolver;\n
Terminal criteria to the algorithm;\n
default: 1e-4;
```

<a id="sym-715093"></a>

## cv::ccm::ColorCorrectionModel::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 494 · prototype

```
CV_WRAP void cv::ccm::ColorCorrectionModel::run()
```

Комментарий исходника

```
@brief make color correction
```

<a id="sym-715094"></a>

## cv::ccm::ColorCorrectionModel::getCCM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 496 · prototype

```
CV_WRAP Mat cv::ccm::ColorCorrectionModel::getCCM() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715095"></a>

## cv::ccm::ColorCorrectionModel::getLoss

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 497 · prototype

```
CV_WRAP double cv::ccm::ColorCorrectionModel::getLoss() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715096"></a>

## cv::ccm::ColorCorrectionModel::get_src_rgbl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 498 · prototype

```
CV_WRAP Mat cv::ccm::ColorCorrectionModel::get_src_rgbl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715097"></a>

## cv::ccm::ColorCorrectionModel::get_dst_rgbl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 499 · prototype

```
CV_WRAP Mat cv::ccm::ColorCorrectionModel::get_dst_rgbl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715098"></a>

## cv::ccm::ColorCorrectionModel::getMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 500 · prototype

```
CV_WRAP Mat cv::ccm::ColorCorrectionModel::getMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715099"></a>

## cv::ccm::ColorCorrectionModel::getWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 501 · prototype

```
CV_WRAP Mat cv::ccm::ColorCorrectionModel::getWeights() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715100"></a>

## cv::ccm::ColorCorrectionModel::infer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/ccm.hpp, строка 508 · prototype

```
CV_WRAP Mat cv::ccm::ColorCorrectionModel::infer(const Mat & img,bool islinear=false)
```

Комментарий исходника

```
@brief Infer using fitting ccm.
@param img the input image.
@param islinear default false.
@return the output array.
```

<a id="sym-715101"></a>

## cv::mcc::DetectorParameters::DetectorParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_detector.hpp, строка 102 · prototype

```
cv::mcc::DetectorParameters::DetectorParameters()
```

Вхождение вызова · строки 102–102

```
102 В теле другой функции вызывается DetectorParameters(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-715102"></a>

## cv::mcc::DetectorParameters::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_detector.hpp, строка 104 · prototype

```
CV_WRAP Ptr<DetectorParameters> cv::mcc::DetectorParameters::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-715103"></a>

## cv::mcc::CCheckerDetector::setNet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_detector.hpp, строка 144 · prototype

```
CV_WRAP bool cv::mcc::CCheckerDetector::setNet(dnn::Net net)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715104"></a>

## cv::mcc::CCheckerDetector::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_detector.hpp, строка 166 · prototype

```
cv::mcc::CCheckerDetector::CV_WRAP_AS(processWithROI)
```

[Одноимённые определения макроса](macros.md#macro-215)

<a id="sym-715105"></a>

## cv::mcc::CCheckerDetector::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_detector.hpp, строка 195 · prototype

```
CV_WRAP bool cv::mcc::CCheckerDetector::process(InputArray image,const TYPECHART chartType,const int nc=1,bool useNet=false,const Ptr<DetectorParameters> & params=DetectorParameters::create ())
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715106"></a>

## cv::mcc::CCheckerDetector::getBestColorChecker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_detector.hpp, строка 204 · prototype

```
CV_WRAP Ptr<mcc::CChecker> cv::mcc::CCheckerDetector::getBestColorChecker()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715107"></a>

## cv::mcc::CCheckerDetector::getListColorChecker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_detector.hpp, строка 209 · prototype

```
CV_WRAP std::vector<Ptr<CChecker>> cv::mcc::CCheckerDetector::getListColorChecker()
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715108"></a>

## cv::mcc::CCheckerDetector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_detector.hpp, строка 214 · prototype

```
CV_WRAP Ptr<CCheckerDetector> cv::mcc::CCheckerDetector::create()
```

Комментарий исходника

```
\brief Returns the implementation of the CCheckerDetector.
```

<a id="sym-715109"></a>

## cv::mcc::CChecker::CChecker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 67 · function

```
cv::mcc::CChecker::CChecker()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-715110"></a>

## cv::mcc::CChecker::~CChecker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 68 · function

```
cv::mcc::CChecker::~CChecker()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-715111"></a>

## cv::mcc::CChecker::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 73 · prototype

```
CV_WRAP Ptr<CChecker> cv::mcc::CChecker::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-715112"></a>

## cv::mcc::CChecker::setTarget

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 83 · prototype

```
CV_WRAP void cv::mcc::CChecker::setTarget(TYPECHART _target)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715113"></a>

## cv::mcc::CChecker::setBox

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 84 · prototype

```
CV_WRAP void cv::mcc::CChecker::setBox(std::vector<Point2f> _box)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715114"></a>

## cv::mcc::CChecker::setChartsRGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 85 · prototype

```
CV_WRAP void cv::mcc::CChecker::setChartsRGB(Mat _chartsRGB)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715115"></a>

## cv::mcc::CChecker::setChartsYCbCr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 86 · prototype

```
CV_WRAP void cv::mcc::CChecker::setChartsYCbCr(Mat _chartsYCbCr)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715116"></a>

## cv::mcc::CChecker::setCost

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 87 · prototype

```
CV_WRAP void cv::mcc::CChecker::setCost(float _cost)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715117"></a>

## cv::mcc::CChecker::setCenter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 88 · prototype

```
CV_WRAP void cv::mcc::CChecker::setCenter(Point2f _center)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715118"></a>

## cv::mcc::CChecker::getTarget

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 90 · prototype

```
CV_WRAP TYPECHART cv::mcc::CChecker::getTarget()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715119"></a>

## cv::mcc::CChecker::getBox

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 91 · prototype

```
CV_WRAP std::vector<Point2f> cv::mcc::CChecker::getBox()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715120"></a>

## cv::mcc::CChecker::getChartsRGB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 92 · prototype

```
CV_WRAP Mat cv::mcc::CChecker::getChartsRGB()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715121"></a>

## cv::mcc::CChecker::getChartsYCbCr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 93 · prototype

```
CV_WRAP Mat cv::mcc::CChecker::getChartsYCbCr()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715122"></a>

## cv::mcc::CChecker::getCost

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 94 · prototype

```
CV_WRAP float cv::mcc::CChecker::getCost()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715123"></a>

## cv::mcc::CChecker::getCenter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 95 · prototype

```
CV_WRAP Point2f cv::mcc::CChecker::getCenter()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715124"></a>

## cv::mcc::CCheckerDraw::~CCheckerDraw

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 116 · function

```
cv::mcc::CCheckerDraw::~CCheckerDraw()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-715125"></a>

## cv::mcc::CCheckerDraw::draw

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 121 · prototype

```
CV_WRAP void cv::mcc::CCheckerDraw::draw(InputOutputArray img)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715126"></a>

## cv::mcc::CCheckerDraw::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/mcc/checker_model.hpp, строка 130 · prototype

```
CV_WRAP Ptr<CCheckerDraw> cv::mcc::CCheckerDraw::create(Ptr<CChecker> pChecker,cv::Scalar color=CV_RGB (0,250,0),int thickness=2)
```

Комментарий исходника

```
\brief Create a new CCheckerDraw object.
\param pChecker The checker which will be drawn by this object.
\param color The color by with which the squares of the checker
             will be drawn
\param thickness The thickness with which the sqaures will be
                 drawn
\return A pointer to the implementation of the CCheckerDraw
```

<a id="sym-715127"></a>

## cv::ml::ParamGrid::ParamGrid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 111 · prototype

```
cv::ml::ParamGrid::ParamGrid()
```

Комментарий исходника

```
@brief Default constructor
```

<a id="sym-715128"></a>

## cv::ml::ParamGrid::ParamGrid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 113 · prototype

```
cv::ml::ParamGrid::ParamGrid(double _minVal,double _maxVal,double _logStep)
```

Комментарий исходника

```
@brief Constructor with parameters
```

<a id="sym-715129"></a>

## cv::ml::ParamGrid::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 133 · prototype

```
CV_WRAP Ptr<ParamGrid> cv::ml::ParamGrid::create(double minVal=0.,double maxVal=0.,double logstep=1.)
```

Комментарий исходника

```
@brief Creates a ParamGrid Ptr that can be given to the %SVM::trainAuto method

@param minVal minimum value of the parameter grid
@param maxVal maximum value of the parameter grid
@param logstep Logarithmic step for iterating the statmodel parameter
```

<a id="sym-715130"></a>

## cv::ml::TrainData::missingValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 148 · function

```
float cv::ml::TrainData::missingValue()
```

AST · строки 148–148

```
148 Возвращает FLT_MAX
```

<a id="sym-715131"></a>

## cv::ml::TrainData::~TrainData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 149 · prototype

```
cv::ml::TrainData::~TrainData()
```

Реализация для этой записи пока не установлена.

<a id="sym-715132"></a>

## cv::ml::TrainData::getLayout

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 151 · prototype

```
CV_WRAP int cv::ml::TrainData::getLayout() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715133"></a>

## cv::ml::TrainData::getNTrainSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 152 · prototype

```
CV_WRAP int cv::ml::TrainData::getNTrainSamples() const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715134"></a>

## cv::ml::TrainData::getNTestSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 153 · prototype

```
CV_WRAP int cv::ml::TrainData::getNTestSamples() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715135"></a>

## cv::ml::TrainData::getNSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 154 · prototype

```
CV_WRAP int cv::ml::TrainData::getNSamples() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715136"></a>

## cv::ml::TrainData::getNVars

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 155 · prototype

```
CV_WRAP int cv::ml::TrainData::getNVars() const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715137"></a>

## cv::ml::TrainData::getNAllVars

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 156 · prototype

```
CV_WRAP int cv::ml::TrainData::getNAllVars() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715138"></a>

## cv::ml::TrainData::getSample

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 158 · prototype

```
CV_WRAP void cv::ml::TrainData::getSample(InputArray varIdx,int sidx,float * buf) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715139"></a>

## cv::ml::TrainData::getSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 159 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getSamples() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715140"></a>

## cv::ml::TrainData::getMissing

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 160 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getMissing() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715141"></a>

## cv::ml::TrainData::getTrainSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 174 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getTrainSamples(int layout=ROW_SAMPLE,bool compressSamples=true,bool compressVars=true) const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715142"></a>

## cv::ml::TrainData::getTrainResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 183 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getTrainResponses() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715143"></a>

## cv::ml::TrainData::getTrainNormCatResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 191 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getTrainNormCatResponses() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715144"></a>

## cv::ml::TrainData::getTestResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 192 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getTestResponses() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715145"></a>

## cv::ml::TrainData::getTestNormCatResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 193 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getTestNormCatResponses() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715146"></a>

## cv::ml::TrainData::getResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 194 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getResponses() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715147"></a>

## cv::ml::TrainData::getNormCatResponses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 195 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getNormCatResponses() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715148"></a>

## cv::ml::TrainData::getSampleWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 196 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getSampleWeights() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715149"></a>

## cv::ml::TrainData::getTrainSampleWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 197 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getTrainSampleWeights() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715150"></a>

## cv::ml::TrainData::getTestSampleWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 198 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getTestSampleWeights() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715151"></a>

## cv::ml::TrainData::getVarIdx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 199 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getVarIdx() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715152"></a>

## cv::ml::TrainData::getVarType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 200 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getVarType() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715153"></a>

## cv::ml::TrainData::getVarSymbolFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 201 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getVarSymbolFlags() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715154"></a>

## cv::ml::TrainData::getResponseType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 202 · prototype

```
CV_WRAP int cv::ml::TrainData::getResponseType() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715155"></a>

## cv::ml::TrainData::getTrainSampleIdx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 203 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getTrainSampleIdx() const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715156"></a>

## cv::ml::TrainData::getTestSampleIdx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 204 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getTestSampleIdx() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715157"></a>

## cv::ml::TrainData::getValues

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 205 · prototype

```
CV_WRAP void cv::ml::TrainData::getValues(int vi,InputArray sidx,float * values) const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715158"></a>

## cv::ml::TrainData::getNormCatValues

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 206 · prototype

```
void cv::ml::TrainData::getNormCatValues(int vi,InputArray sidx,int * values) const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715159"></a>

## cv::ml::TrainData::getDefaultSubstValues

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 207 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getDefaultSubstValues() const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715160"></a>

## cv::ml::TrainData::getCatCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 209 · prototype

```
CV_WRAP int cv::ml::TrainData::getCatCount(int vi) const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715161"></a>

## cv::ml::TrainData::getClassLabels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 215 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getClassLabels() const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715162"></a>

## cv::ml::TrainData::getCatOfs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 217 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getCatOfs() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715163"></a>

## cv::ml::TrainData::getCatMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 218 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getCatMap() const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715164"></a>

## cv::ml::TrainData::setTrainTestSplit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 223 · prototype

```
CV_WRAP void cv::ml::TrainData::setTrainTestSplit(int count,bool shuffle=true)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715165"></a>

## cv::ml::TrainData::setTrainTestSplitRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 233 · prototype

```
CV_WRAP void cv::ml::TrainData::setTrainTestSplitRatio(double ratio,bool shuffle=true)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715166"></a>

## cv::ml::TrainData::shuffleTrainTest

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 234 · prototype

```
CV_WRAP void cv::ml::TrainData::shuffleTrainTest()
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715167"></a>

## cv::ml::TrainData::getTestSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 237 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getTestSamples() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715168"></a>

## cv::ml::TrainData::getNames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 240 · prototype

```
CV_WRAP void cv::ml::TrainData::getNames(std::vector<String> & names) const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715169"></a>

## cv::ml::TrainData::getSubVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 246 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getSubVector(const Mat & vec,const Mat & idx)
```

Комментарий исходника

```
@brief Extract from 1D vector elements specified by passed indexes.
@param vec input vector (supported types: CV_32S, CV_32F, CV_64F)
@param idx 1D index vector
```

<a id="sym-715170"></a>

## cv::ml::TrainData::getSubMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 253 · prototype

```
CV_WRAP Mat cv::ml::TrainData::getSubMatrix(const Mat & matrix,const Mat & idx,int layout)
```

Комментарий исходника

```
@brief Extract from matrix rows/cols specified by passed indexes.
@param matrix input matrix (supported types: CV_32S, CV_32F, CV_64F)
@param idx 1D index vector
@param layout specifies to extract rows (cv::ml::ROW_SAMPLES) or to extract columns (cv::ml::COL_SAMPLES)
```

<a id="sym-715171"></a>

## cv::ml::TrainData::loadFromCSV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 284 · prototype

```
Ptr<TrainData> cv::ml::TrainData::loadFromCSV(const String & filename,int headerLineCount,int responseStartIdx=-1,int responseEndIdx=-1,const String & varTypeSpec=String (),char delimiter=',',char missch='?')
```

Комментарий исходника

```
@brief Reads the dataset from a .csv file and returns the ready-to-use training data.

@param filename The input file name
@param headerLineCount The number of lines in the beginning to skip; besides the header, the
function also skips empty lines and lines staring with `#`
@param responseStartIdx Index of the first output variable. If -1, the function considers the
last variable as the response
@param responseEndIdx Index of the last output variable + 1. If -1, then there is single
response variable at responseStartIdx.
@param varTypeSpec The optional text string that specifies the variables' types. It has the
format `ord[n1-n2,n3,n4-n5,...]cat[n6,n7-n8,...]`. That is, variables from `n1 to n2`
(inclusive range), `n3`, `n4 to n5` ... are considered ordered and `n6`, `n7 to n8` ... are
considered as categorical. The range `[n1..n2] + [n3] + [n4..n5] + ... + [n6] + [n7..n8]`
should cover all the variables. If varTypeSpec is not specified, then algorithm uses the
following rules:
- all input variables are considered ordered by default. If some column contains has non-
numerical values, e.g. 'apple', 'pear', 'apple', 'apple', 'mango', the corresponding
variable is considered categorical.
- if there are several output variables, they are all considered as ordered. Error is
reported when non-numerical values are used.
- if there is a single output variable, then if its values are non-numerical or are all
integers, then it's considered categorical. Otherwise, it's considered ordered.
@param delimiter The character used to separate values in each line.
@param missch The character used to specify missing measurements. It should not be a digit.
Although it's a non-numerical value, it surely does not affect the decision of whether the
variable ordered or categorical.
@note If the dataset only contains input variables and no responses, use responseStartIdx = -2
and responseEndIdx = 0. The output variables vector will just contain zeros.
```

<a id="sym-715172"></a>

## cv::ml::TrainData::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 311 · prototype

```
CV_WRAP Ptr<TrainData> cv::ml::TrainData::create(InputArray samples,int layout,InputArray responses,InputArray varIdx=noArray (),InputArray sampleIdx=noArray (),InputArray sampleWeights=noArray (),InputArray varType=noArray ())
```

Комментарий исходника

```
@brief Creates training data from in-memory arrays.

@param samples matrix of samples. It should have CV_32F type.
@param layout see ml::SampleTypes.
@param responses matrix of responses. If the responses are scalar, they should be stored as a
single row or as a single column. The matrix should have type CV_32F or CV_32S (in the
former case the responses are considered as ordered by default; in the latter case - as
categorical)
@param varIdx vector specifying which variables to use for training. It can be an integer vector
(CV_32S) containing 0-based variable indices or byte vector (CV_8U) containing a mask of
active variables.
@param sampleIdx vector specifying which samples to use for training. It can be an integer
vector (CV_32S) containing 0-based sample indices or byte vector (CV_8U) containing a mask
of training samples.
@param sampleWeights optional vector with weights for each sample. It should have CV_32F type.
@param varType optional vector of type CV_8U and size `<number_of_variables_in_samples> +
<number_of_variables_in_responses>`, containing types of each input and output variable. See
ml::VariableTypes.
```

<a id="sym-715173"></a>

## cv::ml::StatModel::getVarCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 330 · prototype

```
CV_WRAP int cv::ml::StatModel::getVarCount() const
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715174"></a>

## cv::ml::StatModel::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 332 · prototype

```
CV_WRAP bool cv::ml::StatModel::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715175"></a>

## cv::ml::StatModel::isTrained

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 335 · prototype

```
CV_WRAP bool cv::ml::StatModel::isTrained() const
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715176"></a>

## cv::ml::StatModel::isClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 337 · prototype

```
CV_WRAP bool cv::ml::StatModel::isClassifier() const
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715177"></a>

## cv::ml::StatModel::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 346 · prototype

```
CV_WRAP bool cv::ml::StatModel::train(const Ptr<TrainData> & trainData,int flags=0)
```

Комментарий исходника

```
@brief Trains the statistical model

@param trainData training data that can be loaded from file using TrainData::loadFromCSV or
created with TrainData::create.
@param flags optional flags, depending on the model. Some of the models can be updated with the
new training samples, not completely overwritten (such as NormalBayesClassifier or ANN_MLP).
```

<a id="sym-715178"></a>

## cv::ml::StatModel::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 354 · prototype

```
CV_WRAP bool cv::ml::StatModel::train(InputArray samples,int layout,InputArray responses)
```

Комментарий исходника

```
@brief Trains the statistical model

@param samples training samples
@param layout See ml::SampleTypes.
@param responses vector of responses associated with the training samples.
```

<a id="sym-715179"></a>

## cv::ml::StatModel::calcError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 369 · prototype

```
CV_WRAP float cv::ml::StatModel::calcError(const Ptr<TrainData> & data,bool test,OutputArray resp) const
```

Комментарий исходника

```
@brief Computes error on the training or test dataset

@param data the training data
@param test if true, the error is computed over the test subset of the data, otherwise it's
computed over the training subset of the data. Please note that if you loaded a completely
different dataset to evaluate already trained classifier, you will probably want not to set
the test subset at all with TrainData::setTrainTestSplitRatio and specify test=false, so
that the error is computed for the whole new set. Yes, this sounds a bit confusing.
@param resp the optional output responses.

The method uses StatModel::predict to compute the error. For regression models the error is
computed as RMS, for classifiers - as a percent of missclassified samples (0%-100%).
```

<a id="sym-715180"></a>

## cv::ml::StatModel::predict

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 377 · prototype

```
CV_WRAP float cv::ml::StatModel::predict(InputArray samples,OutputArray results=noArray (),int flags=0) const
```

Явное объявление · строки 377–377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715181"></a>

## cv::ml::StatModel::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 383 · function

```
Ptr<_Tp> cv::ml::StatModel::train(const Ptr<TrainData> & data,int flags=0)
```

AST · строки 383–387

```
385 Объявляет — Ptr<_Tp> model = _Tp::create();
386 Возвращает !model.empty() && model->train(data, flags) ? model : Ptr<_Tp>()
```

<a id="sym-715182"></a>

## cv::ml::NormalBayesClassifier::predictProb

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 409 · prototype

```
CV_WRAP float cv::ml::NormalBayesClassifier::predictProb(InputArray inputs,OutputArray outputs,OutputArray outputProbs,int flags=0) const
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715183"></a>

## cv::ml::NormalBayesClassifier::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 414 · prototype

```
CV_WRAP Ptr<NormalBayesClassifier> cv::ml::NormalBayesClassifier::create()
```

Комментарий исходника

```
Creates empty model
Use StatModel::train to train the model after creation.
```

<a id="sym-715184"></a>

## cv::ml::NormalBayesClassifier::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 425 · prototype

```
CV_WRAP Ptr<NormalBayesClassifier> cv::ml::NormalBayesClassifier::load(const String & filepath,const String & nodeName=String ())
```

Комментарий исходника

```
@brief Loads and creates a serialized NormalBayesClassifier from a file

Use NormalBayesClassifier::save to serialize and store an NormalBayesClassifier to disk.
Load the NormalBayesClassifier from this file again, by calling this function with the path to the file.
Optionally specify the node for the file containing the classifier

@param filepath path to serialized NormalBayesClassifier
@param nodeName name of node containing the classifier
```

<a id="sym-715185"></a>

## cv::ml::KNearest::getDefaultK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 442 · prototype

```
CV_WRAP int cv::ml::KNearest::getDefaultK() const
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715186"></a>

## cv::ml::KNearest::setDefaultK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 444 · prototype

```
CV_WRAP void cv::ml::KNearest::setDefaultK(int val)
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715187"></a>

## cv::ml::KNearest::getIsClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 448 · prototype

```
CV_WRAP bool cv::ml::KNearest::getIsClassifier() const
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715188"></a>

## cv::ml::KNearest::setIsClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 450 · prototype

```
CV_WRAP void cv::ml::KNearest::setIsClassifier(bool val)
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715189"></a>

## cv::ml::KNearest::getEmax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 454 · prototype

```
CV_WRAP int cv::ml::KNearest::getEmax() const
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715190"></a>

## cv::ml::KNearest::setEmax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 456 · prototype

```
CV_WRAP void cv::ml::KNearest::setEmax(int val)
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715191"></a>

## cv::ml::KNearest::getAlgorithmType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 460 · prototype

```
CV_WRAP int cv::ml::KNearest::getAlgorithmType() const
```

Явное объявление · строки 460–460

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715192"></a>

## cv::ml::KNearest::setAlgorithmType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 462 · prototype

```
CV_WRAP void cv::ml::KNearest::setAlgorithmType(int val)
```

Явное объявление · строки 462–462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715193"></a>

## cv::ml::KNearest::findNearest

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 490 · prototype

```
CV_WRAP float cv::ml::KNearest::findNearest(InputArray samples,int k,OutputArray results,OutputArray neighborResponses=noArray (),OutputArray dist=noArray ()) const
```

Явное объявление · строки 490–490

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715194"></a>

## cv::ml::KNearest::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 507 · prototype

```
CV_WRAP Ptr<KNearest> cv::ml::KNearest::create()
```

Комментарий исходника

```
@brief Creates the empty model

The static method creates empty %KNearest classifier. It should be then trained using StatModel::train method.
```

<a id="sym-715195"></a>

## cv::ml::KNearest::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 515 · prototype

```
CV_WRAP Ptr<KNearest> cv::ml::KNearest::load(const String & filepath)
```

Комментарий исходника

```
@brief Loads and creates a serialized knearest from a file

Use KNearest::save to serialize and store an KNearest to disk.
Load the KNearest from this file again, by calling this function with the path to the file.

@param filepath path to serialized KNearest
```

<a id="sym-715196"></a>

## cv::ml::SVM::Kernel::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 533 · prototype

```
int cv::ml::SVM::Kernel::getType() const
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715197"></a>

## cv::ml::SVM::Kernel::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 534 · prototype

```
void cv::ml::SVM::Kernel::calc(int vcount,int n,const float * vecs,const float * another,float * results)
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715198"></a>

## cv::ml::SVM::getType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 540 · prototype

```
CV_WRAP int cv::ml::SVM::getType() const
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715199"></a>

## cv::ml::SVM::setType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 542 · prototype

```
CV_WRAP void cv::ml::SVM::setType(int val)
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715200"></a>

## cv::ml::SVM::getGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 547 · prototype

```
CV_WRAP double cv::ml::SVM::getGamma() const
```

Явное объявление · строки 547–547

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715201"></a>

## cv::ml::SVM::setGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 549 · prototype

```
CV_WRAP void cv::ml::SVM::setGamma(double val)
```

Явное объявление · строки 549–549

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715202"></a>

## cv::ml::SVM::getCoef0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 554 · prototype

```
CV_WRAP double cv::ml::SVM::getCoef0() const
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715203"></a>

## cv::ml::SVM::setCoef0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 556 · prototype

```
CV_WRAP void cv::ml::SVM::setCoef0(double val)
```

Явное объявление · строки 556–556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715204"></a>

## cv::ml::SVM::getDegree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 561 · prototype

```
CV_WRAP double cv::ml::SVM::getDegree() const
```

Явное объявление · строки 561–561

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715205"></a>

## cv::ml::SVM::setDegree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 563 · prototype

```
CV_WRAP void cv::ml::SVM::setDegree(double val)
```

Явное объявление · строки 563–563

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715206"></a>

## cv::ml::SVM::getC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 568 · prototype

```
CV_WRAP double cv::ml::SVM::getC() const
```

Явное объявление · строки 568–568

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715207"></a>

## cv::ml::SVM::setC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 570 · prototype

```
CV_WRAP void cv::ml::SVM::setC(double val)
```

Явное объявление · строки 570–570

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715208"></a>

## cv::ml::SVM::getNu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 575 · prototype

```
CV_WRAP double cv::ml::SVM::getNu() const
```

Явное объявление · строки 575–575

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715209"></a>

## cv::ml::SVM::setNu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 577 · prototype

```
CV_WRAP void cv::ml::SVM::setNu(double val)
```

Явное объявление · строки 577–577

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715210"></a>

## cv::ml::SVM::getP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 582 · prototype

```
CV_WRAP double cv::ml::SVM::getP() const
```

Явное объявление · строки 582–582

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715211"></a>

## cv::ml::SVM::setP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 584 · prototype

```
CV_WRAP void cv::ml::SVM::setP(double val)
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715212"></a>

## cv::ml::SVM::getClassWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 592 · prototype

```
CV_WRAP cv::Mat cv::ml::SVM::getClassWeights() const
```

Явное объявление · строки 592–592

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715213"></a>

## cv::ml::SVM::setClassWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 594 · prototype

```
CV_WRAP void cv::ml::SVM::setClassWeights(const cv::Mat & val)
```

Явное объявление · строки 594–594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715214"></a>

## cv::ml::SVM::getTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 601 · prototype

```
CV_WRAP cv::TermCriteria cv::ml::SVM::getTermCriteria() const
```

Явное объявление · строки 601–601

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715215"></a>

## cv::ml::SVM::setTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 603 · prototype

```
CV_WRAP void cv::ml::SVM::setTermCriteria(const cv::TermCriteria & val)
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715216"></a>

## cv::ml::SVM::getKernelType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 607 · prototype

```
CV_WRAP int cv::ml::SVM::getKernelType() const
```

Явное объявление · строки 607–607

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715217"></a>

## cv::ml::SVM::setKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 611 · prototype

```
CV_WRAP void cv::ml::SVM::setKernel(int kernelType)
```

Явное объявление · строки 611–611

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715218"></a>

## cv::ml::SVM::setCustomKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 615 · prototype

```
void cv::ml::SVM::setCustomKernel(const Ptr<Kernel> & _kernel)
```

Явное объявление · строки 615–615

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715219"></a>

## cv::ml::SVM::trainAuto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 712 · prototype

```
bool cv::ml::SVM::trainAuto(const Ptr<TrainData> & data,int kFold=10,ParamGrid Cgrid=getDefaultGrid (C),ParamGrid gammaGrid=getDefaultGrid (GAMMA),ParamGrid pGrid=getDefaultGrid (P),ParamGrid nuGrid=getDefaultGrid (NU),ParamGrid coeffGrid=getDefaultGrid (COEF),ParamGrid degreeGrid=getDefaultGrid (DEGREE),bool balanced=false)
```

Явное объявление · строки 712–712

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715220"></a>

## cv::ml::SVM::trainAuto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 749 · prototype

```
CV_WRAP bool cv::ml::SVM::trainAuto(InputArray samples,int layout,InputArray responses,int kFold=10,Ptr<ParamGrid> Cgrid=SVM::getDefaultGridPtr (SVM::C),Ptr<ParamGrid> gammaGrid=SVM::getDefaultGridPtr (SVM::GAMMA),Ptr<ParamGrid> pGrid=SVM::getDefaultGridPtr (SVM::P),Ptr<ParamGrid> nuGrid=SVM::getDefaultGridPtr (SVM::NU),Ptr<ParamGrid> coeffGrid=SVM::getDefaultGridPtr (SVM::COEF),Ptr<ParamGrid> degreeGrid=SVM::getDefaultGridPtr (SVM::DEGREE),bool balanced=false)
```

Явное объявление · строки 749–749

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715221"></a>

## cv::ml::SVM::getSupportVectors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 766 · prototype

```
CV_WRAP Mat cv::ml::SVM::getSupportVectors() const
```

Явное объявление · строки 766–766

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715222"></a>

## cv::ml::SVM::getUncompressedSupportVectors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 774 · prototype

```
CV_WRAP Mat cv::ml::SVM::getUncompressedSupportVectors() const
```

Явное объявление · строки 774–774

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715223"></a>

## cv::ml::SVM::getDecisionFunction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 791 · prototype

```
CV_WRAP double cv::ml::SVM::getDecisionFunction(int i,OutputArray alpha,OutputArray svidx) const
```

Явное объявление · строки 791–791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715224"></a>

## cv::ml::SVM::getDefaultGrid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 801 · prototype

```
ParamGrid cv::ml::SVM::getDefaultGrid(int param_id)
```

Комментарий исходника

```
@brief Generates a grid for %SVM parameters.

@param param_id %SVM parameters IDs that must be one of the SVM::ParamTypes. The grid is
generated for the parameter with this ID.

The function generates a grid for the specified parameter of the %SVM algorithm. The grid may be
passed to the function SVM::trainAuto.
```

<a id="sym-715225"></a>

## cv::ml::SVM::getDefaultGridPtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 811 · prototype

```
CV_WRAP Ptr<ParamGrid> cv::ml::SVM::getDefaultGridPtr(int param_id)
```

Комментарий исходника

```
@brief Generates a grid for %SVM parameters.

@param param_id %SVM parameters IDs that must be one of the SVM::ParamTypes. The grid is
generated for the parameter with this ID.

The function generates a grid pointer for the specified parameter of the %SVM algorithm.
The grid may be passed to the function SVM::trainAuto.
```

<a id="sym-715226"></a>

## cv::ml::SVM::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 816 · prototype

```
CV_WRAP Ptr<SVM> cv::ml::SVM::create()
```

Комментарий исходника

```
Creates empty model.
Use StatModel::train to train the model. Since %SVM has several parameters, you may want to
find the best parameters for your problem, it can be done with SVM::trainAuto.
```

<a id="sym-715227"></a>

## cv::ml::SVM::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 825 · prototype

```
CV_WRAP Ptr<SVM> cv::ml::SVM::load(const String & filepath)
```

Комментарий исходника

```
@brief Loads and creates a serialized svm from a file

Use SVM::save to serialize and store an SVM to disk.
Load the SVM from this file again, by calling this function with the path to the file.

@param filepath path to serialized svm
```

<a id="sym-715228"></a>

## cv::ml::EM::getClustersNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 871 · prototype

```
CV_WRAP int cv::ml::EM::getClustersNumber() const
```

Явное объявление · строки 871–871

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715229"></a>

## cv::ml::EM::setClustersNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 873 · prototype

```
CV_WRAP void cv::ml::EM::setClustersNumber(int val)
```

Явное объявление · строки 873–873

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715230"></a>

## cv::ml::EM::getCovarianceMatrixType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 878 · prototype

```
CV_WRAP int cv::ml::EM::getCovarianceMatrixType() const
```

Явное объявление · строки 878–878

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715231"></a>

## cv::ml::EM::setCovarianceMatrixType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 880 · prototype

```
CV_WRAP void cv::ml::EM::setCovarianceMatrixType(int val)
```

Явное объявление · строки 880–880

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715232"></a>

## cv::ml::EM::getTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 887 · prototype

```
CV_WRAP TermCriteria cv::ml::EM::getTermCriteria() const
```

Явное объявление · строки 887–887

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715233"></a>

## cv::ml::EM::setTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 889 · prototype

```
CV_WRAP void cv::ml::EM::setTermCriteria(const TermCriteria & val)
```

Явное объявление · строки 889–889

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715234"></a>

## cv::ml::EM::getWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 895 · prototype

```
CV_WRAP Mat cv::ml::EM::getWeights() const
```

Явное объявление · строки 895–895

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715235"></a>

## cv::ml::EM::getMeans

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 901 · prototype

```
CV_WRAP Mat cv::ml::EM::getMeans() const
```

Явное объявление · строки 901–901

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715236"></a>

## cv::ml::EM::getCovs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 907 · prototype

```
CV_WRAP void cv::ml::EM::getCovs(CV_OUT std::vector<Mat> & covs) const
```

Явное объявление · строки 907–907

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715237"></a>

## cv::ml::EM::predict

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 916 · prototype

```
CV_WRAP float cv::ml::EM::predict(InputArray samples,OutputArray results=noArray (),int flags=0) const
```

Комментарий исходника

```
@brief Returns posterior probabilities for the provided samples

@param samples The input samples, floating-point matrix
@param results The optional output \f$ nSamples \times nClusters\f$ matrix of results. It contains
posterior probabilities for each sample from the input
@param flags This parameter will be ignored
```

<a id="sym-715238"></a>

## cv::ml::EM::predict2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 930 · prototype

```
CV_WRAP Vec2d cv::ml::EM::predict2(InputArray sample,OutputArray probs) const
```

Явное объявление · строки 930–930

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715239"></a>

## cv::ml::EM::trainEM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 960 · prototype

```
CV_WRAP bool cv::ml::EM::trainEM(InputArray samples,OutputArray logLikelihoods=noArray (),OutputArray labels=noArray (),OutputArray probs=noArray ())
```

Явное объявление · строки 960–960

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715240"></a>

## cv::ml::EM::trainE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 992 · prototype

```
CV_WRAP bool cv::ml::EM::trainE(InputArray samples,InputArray means0,InputArray covs0=noArray (),InputArray weights0=noArray (),OutputArray logLikelihoods=noArray (),OutputArray labels=noArray (),OutputArray probs=noArray ())
```

Явное объявление · строки 992–992

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715241"></a>

## cv::ml::EM::trainM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1017 · prototype

```
CV_WRAP bool cv::ml::EM::trainM(InputArray samples,InputArray probs0,OutputArray logLikelihoods=noArray (),OutputArray labels=noArray (),OutputArray probs=noArray ())
```

Явное объявление · строки 1017–1017

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715242"></a>

## cv::ml::EM::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1026 · prototype

```
CV_WRAP Ptr<EM> cv::ml::EM::create()
```

Комментарий исходника

```
Creates empty %EM model.
The model should be trained then using StatModel::train(traindata, flags) method. Alternatively, you
can use one of the EM::train\* methods or load it from file using Algorithm::load\<EM\>(filename).
```

<a id="sym-715243"></a>

## cv::ml::EM::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1037 · prototype

```
CV_WRAP Ptr<EM> cv::ml::EM::load(const String & filepath,const String & nodeName=String ())
```

Комментарий исходника

```
@brief Loads and creates a serialized EM from a file

Use EM::save to serialize and store an EM to disk.
Load the EM from this file again, by calling this function with the path to the file.
Optionally specify the node for the file containing the classifier

@param filepath path to serialized EM
@param nodeName name of node containing the classifier
```

<a id="sym-715244"></a>

## cv::ml::DTrees::getMaxCategories

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1071 · prototype

```
CV_WRAP int cv::ml::DTrees::getMaxCategories() const
```

Явное объявление · строки 1071–1071

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715245"></a>

## cv::ml::DTrees::setMaxCategories

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1073 · prototype

```
CV_WRAP void cv::ml::DTrees::setMaxCategories(int val)
```

Явное объявление · строки 1073–1073

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715246"></a>

## cv::ml::DTrees::getMaxDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1081 · prototype

```
CV_WRAP int cv::ml::DTrees::getMaxDepth() const
```

Явное объявление · строки 1081–1081

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715247"></a>

## cv::ml::DTrees::setMaxDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1083 · prototype

```
CV_WRAP void cv::ml::DTrees::setMaxDepth(int val)
```

Явное объявление · строки 1083–1083

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715248"></a>

## cv::ml::DTrees::getMinSampleCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1089 · prototype

```
CV_WRAP int cv::ml::DTrees::getMinSampleCount() const
```

Явное объявление · строки 1089–1089

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715249"></a>

## cv::ml::DTrees::setMinSampleCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1091 · prototype

```
CV_WRAP void cv::ml::DTrees::setMinSampleCount(int val)
```

Явное объявление · строки 1091–1091

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715250"></a>

## cv::ml::DTrees::getCVFolds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1097 · prototype

```
CV_WRAP int cv::ml::DTrees::getCVFolds() const
```

Явное объявление · строки 1097–1097

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715251"></a>

## cv::ml::DTrees::setCVFolds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1099 · prototype

```
CV_WRAP void cv::ml::DTrees::setCVFolds(int val)
```

Явное объявление · строки 1099–1099

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715252"></a>

## cv::ml::DTrees::getUseSurrogates

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1106 · prototype

```
CV_WRAP bool cv::ml::DTrees::getUseSurrogates() const
```

Явное объявление · строки 1106–1106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715253"></a>

## cv::ml::DTrees::setUseSurrogates

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1108 · prototype

```
CV_WRAP void cv::ml::DTrees::setUseSurrogates(bool val)
```

Явное объявление · строки 1108–1108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715254"></a>

## cv::ml::DTrees::getUse1SERule

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1114 · prototype

```
CV_WRAP bool cv::ml::DTrees::getUse1SERule() const
```

Явное объявление · строки 1114–1114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715255"></a>

## cv::ml::DTrees::setUse1SERule

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1116 · prototype

```
CV_WRAP void cv::ml::DTrees::setUse1SERule(bool val)
```

Явное объявление · строки 1116–1116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715256"></a>

## cv::ml::DTrees::getTruncatePrunedTree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1122 · prototype

```
CV_WRAP bool cv::ml::DTrees::getTruncatePrunedTree() const
```

Явное объявление · строки 1122–1122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715257"></a>

## cv::ml::DTrees::setTruncatePrunedTree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1124 · prototype

```
CV_WRAP void cv::ml::DTrees::setTruncatePrunedTree(bool val)
```

Явное объявление · строки 1124–1124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715258"></a>

## cv::ml::DTrees::getRegressionAccuracy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1131 · prototype

```
CV_WRAP float cv::ml::DTrees::getRegressionAccuracy() const
```

Явное объявление · строки 1131–1131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715259"></a>

## cv::ml::DTrees::setRegressionAccuracy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1133 · prototype

```
CV_WRAP void cv::ml::DTrees::setRegressionAccuracy(float val)
```

Явное объявление · строки 1133–1133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715260"></a>

## cv::ml::DTrees::getPriors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1151 · prototype

```
CV_WRAP cv::Mat cv::ml::DTrees::getPriors() const
```

Явное объявление · строки 1151–1151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715261"></a>

## cv::ml::DTrees::setPriors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1153 · prototype

```
CV_WRAP void cv::ml::DTrees::setPriors(const cv::Mat & val)
```

Явное объявление · строки 1153–1153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715262"></a>

## cv::ml::DTrees::Node::Node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1160 · prototype

```
cv::ml::DTrees::Node::Node()
```

Вхождение вызова · строки 1160–1160

```
1160 В теле другой функции вызывается Node(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-715263"></a>

## cv::ml::DTrees::Split::Split

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1178 · prototype

```
cv::ml::DTrees::Split::Split()
```

Вхождение вызова · строки 1178–1178

```
1178 В теле другой функции вызывается Split(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-715264"></a>

## cv::ml::DTrees::getRoots

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1202 · prototype

```
const std::vector<int> & cv::ml::DTrees::getRoots() const
```

Явное объявление · строки 1202–1202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715265"></a>

## cv::ml::DTrees::getNodes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1207 · prototype

```
const std::vector<Node> & cv::ml::DTrees::getNodes() const
```

Явное объявление · строки 1207–1207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715266"></a>

## cv::ml::DTrees::getSplits

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1212 · prototype

```
const std::vector<Split> & cv::ml::DTrees::getSplits() const
```

Явное объявление · строки 1212–1212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715267"></a>

## cv::ml::DTrees::getSubsets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1217 · prototype

```
const std::vector<int> & cv::ml::DTrees::getSubsets() const
```

Явное объявление · строки 1217–1217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715268"></a>

## cv::ml::DTrees::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1225 · prototype

```
CV_WRAP Ptr<DTrees> cv::ml::DTrees::create()
```

Комментарий исходника

```
@brief Creates the empty model

The static method creates empty decision tree with the specified parameters. It should be then
trained using train method (see StatModel::train). Alternatively, you can load the model from
file using Algorithm::load\<DTrees\>(filename).
```

<a id="sym-715269"></a>

## cv::ml::DTrees::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1236 · prototype

```
CV_WRAP Ptr<DTrees> cv::ml::DTrees::load(const String & filepath,const String & nodeName=String ())
```

Комментарий исходника

```
@brief Loads and creates a serialized DTrees from a file

Use DTree::save to serialize and store an DTree to disk.
Load the DTree from this file again, by calling this function with the path to the file.
Optionally specify the node for the file containing the classifier

@param filepath path to serialized DTree
@param nodeName name of node containing the classifier
```

<a id="sym-715270"></a>

## cv::ml::RTrees::getCalculateVarImportance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1254 · prototype

```
CV_WRAP bool cv::ml::RTrees::getCalculateVarImportance() const
```

Явное объявление · строки 1254–1254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715271"></a>

## cv::ml::RTrees::setCalculateVarImportance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1256 · prototype

```
CV_WRAP void cv::ml::RTrees::setCalculateVarImportance(bool val)
```

Явное объявление · строки 1256–1256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715272"></a>

## cv::ml::RTrees::getActiveVarCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1263 · prototype

```
CV_WRAP int cv::ml::RTrees::getActiveVarCount() const
```

Явное объявление · строки 1263–1263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715273"></a>

## cv::ml::RTrees::setActiveVarCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1265 · prototype

```
CV_WRAP void cv::ml::RTrees::setActiveVarCount(int val)
```

Явное объявление · строки 1265–1265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715274"></a>

## cv::ml::RTrees::getTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1275 · prototype

```
CV_WRAP TermCriteria cv::ml::RTrees::getTermCriteria() const
```

Явное объявление · строки 1275–1275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715275"></a>

## cv::ml::RTrees::setTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1277 · prototype

```
CV_WRAP void cv::ml::RTrees::setTermCriteria(const TermCriteria & val)
```

Явное объявление · строки 1277–1277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715276"></a>

## cv::ml::RTrees::getVarImportance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1284 · prototype

```
CV_WRAP Mat cv::ml::RTrees::getVarImportance() const
```

Явное объявление · строки 1284–1284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715277"></a>

## cv::ml::RTrees::getVotes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1295 · prototype

```
CV_WRAP void cv::ml::RTrees::getVotes(InputArray samples,OutputArray results,int flags) const
```

Явное объявление · строки 1295–1295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715278"></a>

## cv::ml::RTrees::getOOBError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1301 · function

```
CV_WRAP double cv::ml::RTrees::getOOBError() const
```

AST · строки 1301–1301

```
1301 Возвращает 0
```

<a id="sym-715279"></a>

## cv::ml::RTrees::getOOBError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1303 · prototype

```
double cv::ml::RTrees::getOOBError() const
```

Явное объявление · строки 1303–1303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715280"></a>

## cv::ml::RTrees::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1310 · prototype

```
CV_WRAP Ptr<RTrees> cv::ml::RTrees::create()
```

Комментарий исходника

```
Creates the empty model.
Use StatModel::train to train the model, StatModel::train to create and train the model,
Algorithm::load to load the pre-trained model.
```

<a id="sym-715281"></a>

## cv::ml::RTrees::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1321 · prototype

```
CV_WRAP Ptr<RTrees> cv::ml::RTrees::load(const String & filepath,const String & nodeName=String ())
```

Комментарий исходника

```
@brief Loads and creates a serialized RTree from a file

Use RTree::save to serialize and store an RTree to disk.
Load the RTree from this file again, by calling this function with the path to the file.
Optionally specify the node for the file containing the classifier

@param filepath path to serialized RTree
@param nodeName name of node containing the classifier
```

<a id="sym-715282"></a>

## cv::ml::Boost::getBoostType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1338 · prototype

```
CV_WRAP int cv::ml::Boost::getBoostType() const
```

Явное объявление · строки 1338–1338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715283"></a>

## cv::ml::Boost::setBoostType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1340 · prototype

```
CV_WRAP void cv::ml::Boost::setBoostType(int val)
```

Явное объявление · строки 1340–1340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715284"></a>

## cv::ml::Boost::getWeakCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1345 · prototype

```
CV_WRAP int cv::ml::Boost::getWeakCount() const
```

Явное объявление · строки 1345–1345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715285"></a>

## cv::ml::Boost::setWeakCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1347 · prototype

```
CV_WRAP void cv::ml::Boost::setWeakCount(int val)
```

Явное объявление · строки 1347–1347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715286"></a>

## cv::ml::Boost::getWeightTrimRate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1353 · prototype

```
CV_WRAP double cv::ml::Boost::getWeightTrimRate() const
```

Явное объявление · строки 1353–1353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715287"></a>

## cv::ml::Boost::setWeightTrimRate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1355 · prototype

```
CV_WRAP void cv::ml::Boost::setWeightTrimRate(double val)
```

Явное объявление · строки 1355–1355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715288"></a>

## cv::ml::Boost::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1370 · prototype

```
CV_WRAP Ptr<Boost> cv::ml::Boost::create()
```

Комментарий исходника

```
Creates the empty model.
Use StatModel::train to train the model, Algorithm::load\<Boost\>(filename) to load the pre-trained model.
```

<a id="sym-715289"></a>

## cv::ml::Boost::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1381 · prototype

```
CV_WRAP Ptr<Boost> cv::ml::Boost::load(const String & filepath,const String & nodeName=String ())
```

Комментарий исходника

```
@brief Loads and creates a serialized Boost from a file

Use Boost::save to serialize and store an RTree to disk.
Load the Boost from this file again, by calling this function with the path to the file.
Optionally specify the node for the file containing the classifier

@param filepath path to serialized Boost
@param nodeName name of node containing the classifier
```

<a id="sym-715290"></a>

## cv::ml::ANN_MLP::setTrainMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1446 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setTrainMethod(int method,double param1=0,double param2=0)
```

Явное объявление · строки 1446–1446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715291"></a>

## cv::ml::ANN_MLP::getTrainMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1449 · prototype

```
CV_WRAP int cv::ml::ANN_MLP::getTrainMethod() const
```

Явное объявление · строки 1449–1449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715292"></a>

## cv::ml::ANN_MLP::setActivationFunction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1457 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setActivationFunction(int type,double param1=0,double param2=0)
```

Явное объявление · строки 1457–1457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715293"></a>

## cv::ml::ANN_MLP::setLayerSizes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1463 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setLayerSizes(InputArray _layer_sizes)
```

Явное объявление · строки 1463–1463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715294"></a>

## cv::ml::ANN_MLP::getLayerSizes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1469 · prototype

```
CV_WRAP cv::Mat cv::ml::ANN_MLP::getLayerSizes() const
```

Явное объявление · строки 1469–1469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715295"></a>

## cv::ml::ANN_MLP::getTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1476 · prototype

```
CV_WRAP TermCriteria cv::ml::ANN_MLP::getTermCriteria() const
```

Явное объявление · строки 1476–1476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715296"></a>

## cv::ml::ANN_MLP::setTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1478 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setTermCriteria(TermCriteria val)
```

Явное объявление · строки 1478–1478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715297"></a>

## cv::ml::ANN_MLP::getBackpropWeightScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1483 · prototype

```
CV_WRAP double cv::ml::ANN_MLP::getBackpropWeightScale() const
```

Явное объявление · строки 1483–1483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715298"></a>

## cv::ml::ANN_MLP::setBackpropWeightScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1485 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setBackpropWeightScale(double val)
```

Явное объявление · строки 1485–1485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715299"></a>

## cv::ml::ANN_MLP::getBackpropMomentumScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1492 · prototype

```
CV_WRAP double cv::ml::ANN_MLP::getBackpropMomentumScale() const
```

Явное объявление · строки 1492–1492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715300"></a>

## cv::ml::ANN_MLP::setBackpropMomentumScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1494 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setBackpropMomentumScale(double val)
```

Явное объявление · строки 1494–1494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715301"></a>

## cv::ml::ANN_MLP::getRpropDW0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1499 · prototype

```
CV_WRAP double cv::ml::ANN_MLP::getRpropDW0() const
```

Явное объявление · строки 1499–1499

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715302"></a>

## cv::ml::ANN_MLP::setRpropDW0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1501 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setRpropDW0(double val)
```

Явное объявление · строки 1501–1501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715303"></a>

## cv::ml::ANN_MLP::getRpropDWPlus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1506 · prototype

```
CV_WRAP double cv::ml::ANN_MLP::getRpropDWPlus() const
```

Явное объявление · строки 1506–1506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715304"></a>

## cv::ml::ANN_MLP::setRpropDWPlus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1508 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setRpropDWPlus(double val)
```

Явное объявление · строки 1508–1508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715305"></a>

## cv::ml::ANN_MLP::getRpropDWMinus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1513 · prototype

```
CV_WRAP double cv::ml::ANN_MLP::getRpropDWMinus() const
```

Явное объявление · строки 1513–1513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715306"></a>

## cv::ml::ANN_MLP::setRpropDWMinus

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1515 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setRpropDWMinus(double val)
```

Явное объявление · строки 1515–1515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715307"></a>

## cv::ml::ANN_MLP::getRpropDWMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1520 · prototype

```
CV_WRAP double cv::ml::ANN_MLP::getRpropDWMin() const
```

Явное объявление · строки 1520–1520

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715308"></a>

## cv::ml::ANN_MLP::setRpropDWMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1522 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setRpropDWMin(double val)
```

Явное объявление · строки 1522–1522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715309"></a>

## cv::ml::ANN_MLP::getRpropDWMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1527 · prototype

```
CV_WRAP double cv::ml::ANN_MLP::getRpropDWMax() const
```

Явное объявление · строки 1527–1527

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715310"></a>

## cv::ml::ANN_MLP::setRpropDWMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1529 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setRpropDWMax(double val)
```

Явное объявление · строки 1529–1529

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715311"></a>

## cv::ml::ANN_MLP::getAnnealInitialT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1534 · prototype

```
CV_WRAP double cv::ml::ANN_MLP::getAnnealInitialT() const
```

Явное объявление · строки 1534–1534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715312"></a>

## cv::ml::ANN_MLP::setAnnealInitialT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1536 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setAnnealInitialT(double val)
```

Явное объявление · строки 1536–1536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715313"></a>

## cv::ml::ANN_MLP::getAnnealFinalT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1541 · prototype

```
CV_WRAP double cv::ml::ANN_MLP::getAnnealFinalT() const
```

Явное объявление · строки 1541–1541

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715314"></a>

## cv::ml::ANN_MLP::setAnnealFinalT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1543 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setAnnealFinalT(double val)
```

Явное объявление · строки 1543–1543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715315"></a>

## cv::ml::ANN_MLP::getAnnealCoolingRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1548 · prototype

```
CV_WRAP double cv::ml::ANN_MLP::getAnnealCoolingRatio() const
```

Явное объявление · строки 1548–1548

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715316"></a>

## cv::ml::ANN_MLP::setAnnealCoolingRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1550 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setAnnealCoolingRatio(double val)
```

Явное объявление · строки 1550–1550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715317"></a>

## cv::ml::ANN_MLP::getAnnealItePerStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1555 · prototype

```
CV_WRAP int cv::ml::ANN_MLP::getAnnealItePerStep() const
```

Явное объявление · строки 1555–1555

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715318"></a>

## cv::ml::ANN_MLP::setAnnealItePerStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1557 · prototype

```
CV_WRAP void cv::ml::ANN_MLP::setAnnealItePerStep(int val)
```

Явное объявление · строки 1557–1557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715319"></a>

## cv::ml::ANN_MLP::setAnnealEnergyRNG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1560 · prototype

```
void cv::ml::ANN_MLP::setAnnealEnergyRNG(const RNG & rng)
```

Явное объявление · строки 1560–1560

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715320"></a>

## cv::ml::ANN_MLP::getWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1597 · prototype

```
CV_WRAP Mat cv::ml::ANN_MLP::getWeights(int layerIdx) const
```

Явное объявление · строки 1597–1597

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715321"></a>

## cv::ml::ANN_MLP::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1604 · prototype

```
CV_WRAP Ptr<ANN_MLP> cv::ml::ANN_MLP::create()
```

Комментарий исходника

```
@brief Creates empty model

Use StatModel::train to train the model, Algorithm::load\<ANN_MLP\>(filename) to load the pre-trained model.
Note that the train method has optional flags: ANN_MLP::TrainFlags.
```

<a id="sym-715322"></a>

## cv::ml::ANN_MLP::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1613 · prototype

```
CV_WRAP Ptr<ANN_MLP> cv::ml::ANN_MLP::load(const String & filepath)
```

Комментарий исходника

```
@brief Loads and creates a serialized ANN from a file

Use ANN::save to serialize and store an ANN to disk.
Load the ANN from this file again, by calling this function with the path to the file.

@param filepath path to serialized ANN
```

<a id="sym-715323"></a>

## cv::ml::LogisticRegression::getLearningRate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1635 · prototype

```
CV_WRAP double cv::ml::LogisticRegression::getLearningRate() const
```

Явное объявление · строки 1635–1635

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715324"></a>

## cv::ml::LogisticRegression::setLearningRate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1637 · prototype

```
CV_WRAP void cv::ml::LogisticRegression::setLearningRate(double val)
```

Явное объявление · строки 1637–1637

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715325"></a>

## cv::ml::LogisticRegression::getIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1641 · prototype

```
CV_WRAP int cv::ml::LogisticRegression::getIterations() const
```

Явное объявление · строки 1641–1641

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715326"></a>

## cv::ml::LogisticRegression::setIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1643 · prototype

```
CV_WRAP void cv::ml::LogisticRegression::setIterations(int val)
```

Явное объявление · строки 1643–1643

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715327"></a>

## cv::ml::LogisticRegression::getRegularization

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1647 · prototype

```
CV_WRAP int cv::ml::LogisticRegression::getRegularization() const
```

Явное объявление · строки 1647–1647

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715328"></a>

## cv::ml::LogisticRegression::setRegularization

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1649 · prototype

```
CV_WRAP void cv::ml::LogisticRegression::setRegularization(int val)
```

Явное объявление · строки 1649–1649

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715329"></a>

## cv::ml::LogisticRegression::getTrainMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1653 · prototype

```
CV_WRAP int cv::ml::LogisticRegression::getTrainMethod() const
```

Явное объявление · строки 1653–1653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715330"></a>

## cv::ml::LogisticRegression::setTrainMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1655 · prototype

```
CV_WRAP void cv::ml::LogisticRegression::setTrainMethod(int val)
```

Явное объявление · строки 1655–1655

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715331"></a>

## cv::ml::LogisticRegression::getMiniBatchSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1661 · prototype

```
CV_WRAP int cv::ml::LogisticRegression::getMiniBatchSize() const
```

Явное объявление · строки 1661–1661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715332"></a>

## cv::ml::LogisticRegression::setMiniBatchSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1663 · prototype

```
CV_WRAP void cv::ml::LogisticRegression::setMiniBatchSize(int val)
```

Явное объявление · строки 1663–1663

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715333"></a>

## cv::ml::LogisticRegression::getTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1667 · prototype

```
CV_WRAP TermCriteria cv::ml::LogisticRegression::getTermCriteria() const
```

Явное объявление · строки 1667–1667

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715334"></a>

## cv::ml::LogisticRegression::setTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1669 · prototype

```
CV_WRAP void cv::ml::LogisticRegression::setTermCriteria(TermCriteria val)
```

Явное объявление · строки 1669–1669

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715335"></a>

## cv::ml::LogisticRegression::predict

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1691 · prototype

```
CV_WRAP float cv::ml::LogisticRegression::predict(InputArray samples,OutputArray results=noArray (),int flags=0) const
```

Комментарий исходника

```
@brief Predicts responses for input samples and returns a float type.

@param samples The input data for the prediction algorithm. Matrix [m x n], where each row
contains variables (features) of one object being classified. Should have data type CV_32F.
@param results Predicted labels as a column matrix of type CV_32S.
@param flags Not used.
```

<a id="sym-715336"></a>

## cv::ml::LogisticRegression::get_learnt_thetas

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1698 · prototype

```
CV_WRAP Mat cv::ml::LogisticRegression::get_learnt_thetas() const
```

Явное объявление · строки 1698–1698

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715337"></a>

## cv::ml::LogisticRegression::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1704 · prototype

```
CV_WRAP Ptr<LogisticRegression> cv::ml::LogisticRegression::create()
```

Комментарий исходника

```
@brief Creates empty model.

Creates Logistic Regression model with parameters given.
```

<a id="sym-715338"></a>

## cv::ml::LogisticRegression::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1715 · prototype

```
CV_WRAP Ptr<LogisticRegression> cv::ml::LogisticRegression::load(const String & filepath,const String & nodeName=String ())
```

Комментарий исходника

```
@brief Loads and creates a serialized LogisticRegression from a file

Use LogisticRegression::save to serialize and store an LogisticRegression to disk.
Load the LogisticRegression from this file again, by calling this function with the path to the file.
Optionally specify the node for the file containing the classifier

@param filepath path to serialized LogisticRegression
@param nodeName name of node containing the classifier
```

<a id="sym-715339"></a>

## cv::ml::SVMSGD::getWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1818 · prototype

```
CV_WRAP Mat cv::ml::SVMSGD::getWeights()
```

Явное объявление · строки 1818–1818

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715340"></a>

## cv::ml::SVMSGD::getShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1823 · prototype

```
CV_WRAP float cv::ml::SVMSGD::getShift()
```

Явное объявление · строки 1823–1823

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715341"></a>

## cv::ml::SVMSGD::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1829 · prototype

```
CV_WRAP Ptr<SVMSGD> cv::ml::SVMSGD::create()
```

Комментарий исходника

```
@brief Creates empty model.
Use StatModel::train to train the model. Since %SVMSGD has several parameters, you may want to
find the best parameters for your problem or use setOptimalParameters() to set some default parameters.
```

<a id="sym-715342"></a>

## cv::ml::SVMSGD::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1840 · prototype

```
CV_WRAP Ptr<SVMSGD> cv::ml::SVMSGD::load(const String & filepath,const String & nodeName=String ())
```

Комментарий исходника

```
@brief Loads and creates a serialized SVMSGD from a file

Use SVMSGD::save to serialize and store an SVMSGD to disk.
Load the SVMSGD from this file again, by calling this function with the path to the file.
Optionally specify the node for the file containing the classifier

@param filepath path to serialized SVMSGD
@param nodeName name of node containing the classifier
```

<a id="sym-715343"></a>

## cv::ml::SVMSGD::setOptimalParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1846 · prototype

```
CV_WRAP void cv::ml::SVMSGD::setOptimalParameters(int svmsgdType=SVMSGD::ASGD,int marginType=SVMSGD::SOFT_MARGIN)
```

Явное объявление · строки 1846–1846

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715344"></a>

## cv::ml::SVMSGD::getSvmsgdType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1850 · prototype

```
CV_WRAP int cv::ml::SVMSGD::getSvmsgdType() const
```

Явное объявление · строки 1850–1850

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715345"></a>

## cv::ml::SVMSGD::setSvmsgdType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1852 · prototype

```
CV_WRAP void cv::ml::SVMSGD::setSvmsgdType(int svmsgdType)
```

Явное объявление · строки 1852–1852

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715346"></a>

## cv::ml::SVMSGD::getMarginType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1856 · prototype

```
CV_WRAP int cv::ml::SVMSGD::getMarginType() const
```

Явное объявление · строки 1856–1856

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715347"></a>

## cv::ml::SVMSGD::setMarginType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1858 · prototype

```
CV_WRAP void cv::ml::SVMSGD::setMarginType(int marginType)
```

Явное объявление · строки 1858–1858

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715348"></a>

## cv::ml::SVMSGD::getMarginRegularization

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1862 · prototype

```
CV_WRAP float cv::ml::SVMSGD::getMarginRegularization() const
```

Явное объявление · строки 1862–1862

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715349"></a>

## cv::ml::SVMSGD::setMarginRegularization

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1864 · prototype

```
CV_WRAP void cv::ml::SVMSGD::setMarginRegularization(float marginRegularization)
```

Явное объявление · строки 1864–1864

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715350"></a>

## cv::ml::SVMSGD::getInitialStepSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1868 · prototype

```
CV_WRAP float cv::ml::SVMSGD::getInitialStepSize() const
```

Явное объявление · строки 1868–1868

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715351"></a>

## cv::ml::SVMSGD::setInitialStepSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1870 · prototype

```
CV_WRAP void cv::ml::SVMSGD::setInitialStepSize(float InitialStepSize)
```

Явное объявление · строки 1870–1870

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715352"></a>

## cv::ml::SVMSGD::getStepDecreasingPower

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1874 · prototype

```
CV_WRAP float cv::ml::SVMSGD::getStepDecreasingPower() const
```

Явное объявление · строки 1874–1874

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715353"></a>

## cv::ml::SVMSGD::setStepDecreasingPower

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1876 · prototype

```
CV_WRAP void cv::ml::SVMSGD::setStepDecreasingPower(float stepDecreasingPower)
```

Явное объявление · строки 1876–1876

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715354"></a>

## cv::ml::SVMSGD::getTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1882 · prototype

```
CV_WRAP TermCriteria cv::ml::SVMSGD::getTermCriteria() const
```

Явное объявление · строки 1882–1882

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715355"></a>

## cv::ml::SVMSGD::setTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1884 · prototype

```
CV_WRAP void cv::ml::SVMSGD::setTermCriteria(const cv::TermCriteria & val)
```

Явное объявление · строки 1884–1884

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715356"></a>

## cv::ml::randMVNormal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1899 · prototype

```
CV_EXPORTS void cv::ml::randMVNormal(InputArray mean,InputArray cov,int nsamples,OutputArray samples)
```

Комментарий исходника

```
@brief Generates _sample_ from multivariate normal distribution

@param mean an average row vector
@param cov symmetric covariation matrix
@param nsamples returned samples count
@param samples returned samples array
```

<a id="sym-715357"></a>

## cv::ml::createConcentricSpheresTestSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1902 · prototype

```
CV_EXPORTS void cv::ml::createConcentricSpheresTestSet(int nsamples,int nfeatures,int nclasses,OutputArray samples,OutputArray responses)
```

Комментарий исходника

```
@brief Creates test set
```

<a id="sym-715358"></a>

## cv::ml::SimulatedAnnealingSolverSystem::energy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1918 · prototype

```
double cv::ml::SimulatedAnnealingSolverSystem::energy() const
```

Комментарий исходника

```
Give energy value for a state of system.
```

<a id="sym-715359"></a>

## cv::ml::SimulatedAnnealingSolverSystem::changeState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1920 · prototype

```
void cv::ml::SimulatedAnnealingSolverSystem::changeState()
```

Комментарий исходника

```
Function which change the state of system (random perturbation).
```

<a id="sym-715360"></a>

## cv::ml::SimulatedAnnealingSolverSystem::reverseState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1922 · prototype

```
void cv::ml::SimulatedAnnealingSolverSystem::reverseState()
```

Комментарий исходника

```
Function to reverse to the previous state. Can be called once only after changeState().
```

<a id="sym-715361"></a>

## cv::ml::simulatedAnnealingSolver

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml.hpp, строка 1939 · prototype

```
int cv::ml::simulatedAnnealingSolver(SimulatedAnnealingSolverSystem & solverSystem,double initialTemperature,double finalTemperature,double coolingRatio,size_t iterationsPerStep,CV_OUT double * lastTemperature=NULL,cv::RNG & rngEnergy=cv::theRNG ())
```

[Разбор связанной реализации](symbols-0716.md#sym-715362)

Комментарий исходника

```
@brief The class implements simulated annealing for optimization.

@cite Kirkpatrick83 for details

@param solverSystem optimization system (see SimulatedAnnealingSolverSystem)
@param initialTemperature initial temperature
@param finalTemperature final temperature
@param coolingRatio temperature step multiplies
@param iterationsPerStep number of iterations per temperature changing step
@param lastTemperature optional output for last used temperature
@param rngEnergy specify custom random numbers generator (cv::theRNG() by default)
```

<a id="sym-715362"></a>

## cv::ml::simulatedAnnealingSolver

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ml/ml.inl.hpp, строка 12 · function

```
int cv::ml::simulatedAnnealingSolver(SimulatedAnnealingSolverSystem & solverSystem,double initialTemperature,double finalTemperature,double coolingRatio,size_t iterationsPerStep,CV_OUT double * lastTemperature,cv::RNG & rngEnergy)
```

AST · строки 12–56

```
19 Вызывает CV_Assert(finalTemperature > 0)
20 Вызывает CV_Assert(initialTemperature > finalTemperature)
21 Вызывает CV_Assert(iterationsPerStep > 0)
22 Вызывает CV_Assert(coolingRatio < 1.0f)
23 Объявляет — double Ti = initialTemperature;
24 Объявляет — double previousEnergy = solverSystem.energy();
25 Объявляет — int exchange = 0;
26 Цикл с условием — while (Ti > finalTemperature)
28   Цикл — for (size_t i = 0; i < iterationsPerStep; i++)
30     Вызывает solverSystem.changeState()
31     Объявляет — double newEnergy = solverSystem.energy();
32     Если (newEnergy < previousEnergy)
34       Записывает в previousEnergy значение newEnergy
35       Операция — exchange++
37     Иначе
39       Объявляет — double r = rngEnergy.uniform(0.0, 1.0);
40       Если (r < std::exp(-(newEnergy - previousEnergy) / Ti))
42         Записывает в previousEnergy значение newEnergy
43         Операция — exchange++
45       Иначе
47         Вызывает solverSystem.reverseState()
51   Обновляет Ti операцией *= с coolingRatio
53 Если (lastTemperature)
54   Записывает в *lastTemperature значение Ti
55 Возвращает exchange
```

<a id="sym-715363"></a>

## cv::SimilarRects::SimilarRects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 124 · function

```
cv::SimilarRects::SimilarRects(double _eps)
```

AST · строки 124–124

```
124 Инициализирует — : eps(_eps)
124 Пустое тело функции.
```

<a id="sym-715364"></a>

## cv::SimilarRects::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 125 · function

```
bool cv::SimilarRects::operator ()(const Rect & r1,const Rect & r2) const
```

AST · строки 125–132

```
127 Объявляет — double delta = eps * ((std::min)(r1.width, r2.width) + (std::min)(r1.height, r2.height)) * 0.5;
128 Возвращает std::abs(r1.x - r2.x) <= delta && std::abs(r1.y - r2.y) <= delta && std::abs(r1.x + r1.width - r2.x - r2.width) <= delta && std::abs(r1.y + r1.height - r2.y - r2.height) <= delta
```

<a id="sym-715365"></a>

## cv::groupRectangles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 151 · prototype

```
CV_EXPORTS void cv::groupRectangles(std::vector<Rect> & rectList,int groupThreshold,double eps=0.2)
```

Комментарий исходника

```
@brief Groups the object candidate rectangles.

@param rectList Input/output vector of rectangles. Output vector includes retained and grouped
rectangles. (The Python list is not modified in place.)
@param groupThreshold Minimum possible number of rectangles minus 1. The threshold is used in a
group of rectangles to retain it.
@param eps Relative difference between sides of the rectangles to merge them into a group.

The function is a wrapper for the generic function partition . It clusters all the input rectangles
using the rectangle equivalence criteria that combines rectangles with similar sizes and similar
locations. The similarity is defined by eps. When eps=0 , no clustering is done at all. If
\f$\texttt{eps}\rightarrow +\inf\f$ , all the rectangles are put in one cluster. Then, the small
clusters containing less than or equal to groupThreshold rectangles are rejected. In each other
cluster, the average rectangle is computed and put into the output rectangle list.
```

<a id="sym-715366"></a>

## cv::groupRectangles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 153 · prototype

```
CV_EXPORTS_W void cv::groupRectangles(CV_IN_OUT std::vector<Rect> & rectList,CV_OUT std::vector<int> & weights,int groupThreshold,double eps=0.2)
```

Комментарий исходника

```
@overload
```

<a id="sym-715367"></a>

## cv::groupRectangles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 156 · prototype

```
CV_EXPORTS void cv::groupRectangles(std::vector<Rect> & rectList,int groupThreshold,double eps,std::vector<int> * weights,std::vector<double> * levelWeights)
```

Комментарий исходника

```
@overload
```

<a id="sym-715368"></a>

## cv::groupRectangles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 159 · prototype

```
CV_EXPORTS void cv::groupRectangles(std::vector<Rect> & rectList,std::vector<int> & rejectLevels,std::vector<double> & levelWeights,int groupThreshold,double eps=0.2)
```

Комментарий исходника

```
@overload
```

<a id="sym-715369"></a>

## cv::groupRectangles_meanshift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 162 · prototype

```
CV_EXPORTS void cv::groupRectangles_meanshift(std::vector<Rect> & rectList,std::vector<double> & foundWeights,std::vector<double> & foundScales,double detectThreshold=0.0,Size winDetSize=Size (64,128))
```

Комментарий исходника

```
@overload
```

<a id="sym-715370"></a>

## cv::DefaultDeleter::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 166 · prototype

```
CV_EXPORTS void cv::DefaultDeleter::operator ()(CvHaarClassifierCascade * obj) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715371"></a>

## cv::BaseCascadeClassifier::~BaseCascadeClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 177 · prototype

```
cv::BaseCascadeClassifier::~BaseCascadeClassifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-715372"></a>

## cv::BaseCascadeClassifier::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 178 · prototype

```
bool cv::BaseCascadeClassifier::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715373"></a>

## cv::BaseCascadeClassifier::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 179 · prototype

```
bool cv::BaseCascadeClassifier::load(const String & filename)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715374"></a>

## cv::BaseCascadeClassifier::detectMultiScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 180 · prototype

```
void cv::BaseCascadeClassifier::detectMultiScale(InputArray image,CV_OUT std::vector<Rect> & objects,double scaleFactor,int minNeighbors,int flags,Size minSize,Size maxSize)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715375"></a>

## cv::BaseCascadeClassifier::detectMultiScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 186 · prototype

```
void cv::BaseCascadeClassifier::detectMultiScale(InputArray image,CV_OUT std::vector<Rect> & objects,CV_OUT std::vector<int> & numDetections,double scaleFactor,int minNeighbors,int flags,Size minSize,Size maxSize)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715376"></a>

## cv::BaseCascadeClassifier::detectMultiScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 193 · prototype

```
void cv::BaseCascadeClassifier::detectMultiScale(InputArray image,CV_OUT std::vector<Rect> & objects,CV_OUT std::vector<int> & rejectLevels,CV_OUT std::vector<double> & levelWeights,double scaleFactor,int minNeighbors,int flags,Size minSize,Size maxSize,bool outputRejectLevels)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715377"></a>

## cv::BaseCascadeClassifier::isOldFormatCascade

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 202 · prototype

```
bool cv::BaseCascadeClassifier::isOldFormatCascade() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715378"></a>

## cv::BaseCascadeClassifier::getOriginalWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 203 · prototype

```
Size cv::BaseCascadeClassifier::getOriginalWindowSize() const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715379"></a>

## cv::BaseCascadeClassifier::getFeatureType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 204 · prototype

```
int cv::BaseCascadeClassifier::getFeatureType() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715380"></a>

## cv::BaseCascadeClassifier::getOldCascade

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 205 · prototype

```
void * cv::BaseCascadeClassifier::getOldCascade()
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715381"></a>

## cv::BaseCascadeClassifier::MaskGenerator::~MaskGenerator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 210 · function

```
cv::BaseCascadeClassifier::MaskGenerator::~MaskGenerator()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-715382"></a>

## cv::BaseCascadeClassifier::MaskGenerator::generateMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 211 · prototype

```
Mat cv::BaseCascadeClassifier::MaskGenerator::generateMask(const Mat & src)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715383"></a>

## cv::BaseCascadeClassifier::MaskGenerator::initializeMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 212 · function

```
void cv::BaseCascadeClassifier::MaskGenerator::initializeMask(const Mat &)
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-715384"></a>

## cv::BaseCascadeClassifier::setMaskGenerator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 214 · prototype

```
void cv::BaseCascadeClassifier::setMaskGenerator(const Ptr<MaskGenerator> & maskGenerator)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715385"></a>

## cv::BaseCascadeClassifier::getMaskGenerator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 215 · prototype

```
Ptr<MaskGenerator> cv::BaseCascadeClassifier::getMaskGenerator()
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715386"></a>

## cv::CascadeClassifier::CascadeClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 227 · prototype

```
CV_WRAP cv::CascadeClassifier::CascadeClassifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-715387"></a>

## cv::CascadeClassifier::CascadeClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 232 · prototype

```
CV_WRAP cv::CascadeClassifier::CascadeClassifier(const String & filename)
```

Комментарий исходника

```
@brief Loads a classifier from a file.

@param filename Name of the file from which the classifier is loaded.
```

<a id="sym-715388"></a>

## cv::CascadeClassifier::~CascadeClassifier

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 233 · prototype

```
cv::CascadeClassifier::~CascadeClassifier()
```

Реализация для этой записи пока не установлена.

<a id="sym-715389"></a>

## cv::CascadeClassifier::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 236 · prototype

```
CV_WRAP bool cv::CascadeClassifier::empty() const
```

Комментарий исходника

```
@brief Checks whether the classifier has been loaded.
```

<a id="sym-715390"></a>

## cv::CascadeClassifier::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 243 · prototype

```
CV_WRAP bool cv::CascadeClassifier::load(const String & filename)
```

Комментарий исходника

```
@brief Loads a classifier from a file.

@param filename Name of the file from which the classifier is loaded. The file may contain an old
HAAR classifier trained by the haartraining application or a new cascade classifier trained by the
traincascade application.
```

<a id="sym-715391"></a>

## cv::CascadeClassifier::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 248 · prototype

```
CV_WRAP bool cv::CascadeClassifier::read(const FileNode & node)
```

Комментарий исходника

```
@brief Reads a classifier from a FileStorage node.

@note The file may contain a new cascade classifier (trained traincascade application) only.
```

<a id="sym-715392"></a>

## cv::CascadeClassifier::detectMultiScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 270 · prototype

```
CV_WRAP void cv::CascadeClassifier::detectMultiScale(InputArray image,CV_OUT std::vector<Rect> & objects,double scaleFactor=1.1,int minNeighbors=3,int flags=0,Size minSize=Size (),Size maxSize=Size ())
```

Комментарий исходника

```
@brief Detects objects of different sizes in the input image. The detected objects are returned as a list
of rectangles.

@param image Matrix of the type CV_8U containing an image where objects are detected.
@param objects Vector of rectangles where each rectangle contains the detected object, the
rectangles may be partially outside the original image.
@param scaleFactor Parameter specifying how much the image size is reduced at each image scale.
@param minNeighbors Parameter specifying how many neighbors each candidate rectangle should have
to retain it.
@param flags Parameter with the same meaning for an old cascade as in the function
cvHaarDetectObjects. It is not used for a new cascade.
@param minSize Minimum possible object size. Objects smaller than that are ignored.
@param maxSize Maximum possible object size. Objects larger than that are ignored. If `maxSize == minSize` model is evaluated on single scale.

The function is parallelized with the TBB library.

@note
-   (Python) A face detection example using cascade classifiers can be found at
opencv_source_code/samples/python/facedetect.py
```

<a id="sym-715393"></a>

## cv::CascadeClassifier::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 292 · prototype

```
cv::CascadeClassifier::CV_WRAP_AS(detectMultiScale2)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@overload
@param image Matrix of the type CV_8U containing an image where objects are detected.
@param objects Vector of rectangles where each rectangle contains the detected object, the
rectangles may be partially outside the original image.
@param numDetections Vector of detection numbers for the corresponding objects. An object's number
of detections is the number of neighboring positively classified rectangles that were joined
together to form the object.
@param scaleFactor Parameter specifying how much the image size is reduced at each image scale.
@param minNeighbors Parameter specifying how many neighbors each candidate rectangle should have
to retain it.
@param flags Parameter with the same meaning for an old cascade as in the function
cvHaarDetectObjects. It is not used for a new cascade.
@param minSize Minimum possible object size. Objects smaller than that are ignored.
@param maxSize Maximum possible object size. Objects larger than that are ignored. If `maxSize == minSize` model is evaluated on single scale.
```

<a id="sym-715394"></a>

## cv::CascadeClassifier::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 317 · prototype

```
cv::CascadeClassifier::CV_WRAP_AS(detectMultiScale3)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@overload
This function allows you to retrieve the final stage decision certainty of classification.
For this, one needs to set `outputRejectLevels` on true and provide the `rejectLevels` and `levelWeights` parameter.
For each resulting detection, `levelWeights` will then contain the certainty of classification at the final stage.
This value can then be used to separate strong from weaker classifications.

A code sample on how to use it efficiently can be found below:
@code
Mat img;
vector<double> weights;
vector<int> levels;
vector<Rect> detections;
CascadeClassifier model("/path/to/your/model.xml");
model.detectMultiScale(img, detections, levels, weights, 1.1, 3, 0, Size(), Size(), true);
cerr << "Detection " << detections[0] << " with weight " << weights[0] << endl;
@endcode
```

<a id="sym-715395"></a>

## cv::CascadeClassifier::isOldFormatCascade

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 327 · prototype

```
CV_WRAP bool cv::CascadeClassifier::isOldFormatCascade() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715396"></a>

## cv::CascadeClassifier::getOriginalWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 328 · prototype

```
CV_WRAP Size cv::CascadeClassifier::getOriginalWindowSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715397"></a>

## cv::CascadeClassifier::getFeatureType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 329 · prototype

```
CV_WRAP int cv::CascadeClassifier::getFeatureType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715398"></a>

## cv::CascadeClassifier::getOldCascade

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 330 · prototype

```
void * cv::CascadeClassifier::getOldCascade()
```

Реализация для этой записи пока не установлена.

<a id="sym-715399"></a>

## cv::CascadeClassifier::convert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 332 · prototype

```
CV_WRAP bool cv::CascadeClassifier::convert(const String & oldcascade,const String & newcascade)
```

Реализация для этой записи пока не установлена.

<a id="sym-715400"></a>

## cv::CascadeClassifier::setMaskGenerator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 334 · prototype

```
void cv::CascadeClassifier::setMaskGenerator(const Ptr<BaseCascadeClassifier::MaskGenerator> & maskGenerator)
```

Реализация для этой записи пока не установлена.

<a id="sym-715401"></a>

## cv::CascadeClassifier::getMaskGenerator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 335 · prototype

```
Ptr<BaseCascadeClassifier::MaskGenerator> cv::CascadeClassifier::getMaskGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-715402"></a>

## cv::createFaceDetectionMaskGenerator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 340 · prototype

```
CV_EXPORTS Ptr<BaseCascadeClassifier::MaskGenerator> cv::createFaceDetectionMaskGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-715403"></a>

## cv::HOGDescriptor::HOGDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 385 · function

```
CV_WRAP cv::HOGDescriptor::HOGDescriptor()
```

Границы Ctags · строки 385–389

```
389 Пустое тело функции.
```

<a id="sym-715404"></a>

## cv::HOGDescriptor::HOGDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 405 · function

```
CV_WRAP cv::HOGDescriptor::HOGDescriptor(Size _winSize,Size _blockSize,Size _blockStride,Size _cellSize,int _nbins,int _derivAperture=1,double _winSigma=-1,HOGDescriptor::HistogramNormType _histogramNormType=HOGDescriptor::L2Hys,double _L2HysThreshold=0.2,bool _gammaCorrection=false,int _nlevels=HOGDescriptor::DEFAULT_NLEVELS,bool _signedGradient=false)
```

Границы Ctags · строки 405–414

```
414 Пустое тело функции.
```

<a id="sym-715405"></a>

## cv::HOGDescriptor::HOGDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 419 · function

```
CV_WRAP cv::HOGDescriptor::HOGDescriptor(const String & filename)
```

Передаёт управление load с аргументами filename. Сам вызов записан как отдельная инструкция.

AST · строки 419–422

```
421 Вызывает load(filename)
```

<a id="sym-715406"></a>

## cv::HOGDescriptor::HOGDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 427 · function

```
cv::HOGDescriptor::HOGDescriptor(const HOGDescriptor & d)
```

Передаёт управление d.copyTo с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает d.copyTo(*this)
```

<a id="sym-715407"></a>

## cv::HOGDescriptor::~HOGDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 434 · function

```
cv::HOGDescriptor::~HOGDescriptor()
```

AST · строки 434–434

```
434 Пустое тело функции.
```

<a id="sym-715408"></a>

## cv::HOGDescriptor::getDescriptorSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 438 · prototype

```
CV_WRAP size_t cv::HOGDescriptor::getDescriptorSize() const
```

Комментарий исходника

```
@brief Returns the number of coefficients required for the classification.
```

<a id="sym-715409"></a>

## cv::HOGDescriptor::checkDetectorSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 442 · prototype

```
CV_WRAP bool cv::HOGDescriptor::checkDetectorSize() const
```

Комментарий исходника

```
@brief Checks if detector size equal to descriptor size.
```

<a id="sym-715410"></a>

## cv::HOGDescriptor::getWinSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 446 · prototype

```
CV_WRAP double cv::HOGDescriptor::getWinSigma() const
```

Комментарий исходника

```
@brief Returns winSigma value
```

<a id="sym-715411"></a>

## cv::HOGDescriptor::setSVMDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 453 · prototype

```
CV_WRAP void cv::HOGDescriptor::setSVMDetector(InputArray svmdetector)
```

Комментарий исходника

```
@brief Sets coefficients for the linear SVM classifier.
@param svmdetector coefficients for the linear SVM classifier.
```

<a id="sym-715412"></a>

## cv::HOGDescriptor::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 458 · prototype

```
bool cv::HOGDescriptor::read(FileNode & fn)
```

Комментарий исходника

```
@brief Reads HOGDescriptor parameters from a cv::FileNode.
@param fn File node
```

<a id="sym-715413"></a>

## cv::HOGDescriptor::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 464 · prototype

```
void cv::HOGDescriptor::write(FileStorage & fs,const String & objname) const
```

Комментарий исходника

```
@brief Stores HOGDescriptor parameters in a cv::FileStorage.
@param fs File storage
@param objname Object name
```

<a id="sym-715414"></a>

## cv::HOGDescriptor::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 470 · prototype

```
CV_WRAP bool cv::HOGDescriptor::load(const String & filename,const String & objname=String ())
```

Комментарий исходника

```
@brief loads HOGDescriptor parameters and coefficients for the linear SVM classifier from a file.
@param filename Path of the file to read.
@param objname The optional name of the node to read (if empty, the first top-level node will be used).
```

<a id="sym-715415"></a>

## cv::HOGDescriptor::save

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 476 · prototype

```
CV_WRAP void cv::HOGDescriptor::save(const String & filename,const String & objname=String ()) const
```

Комментарий исходника

```
@brief saves HOGDescriptor parameters and coefficients for the linear SVM classifier to a file
@param filename File name
@param objname Object name
```

<a id="sym-715416"></a>

## cv::HOGDescriptor::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 481 · prototype

```
void cv::HOGDescriptor::copyTo(HOGDescriptor & c) const
```

Комментарий исходника

```
@brief clones the HOGDescriptor
@param c cloned HOGDescriptor
```

<a id="sym-715417"></a>

## cv::HOGDescriptor::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 492 · prototype

```
CV_WRAP void cv::HOGDescriptor::compute(InputArray img,CV_OUT std::vector<float> & descriptors,Size winStride=Size (),Size padding=Size (),const std::vector<Point> & locations=std::vector<Point> ()) const
```

Комментарий исходника

```
@brief Computes HOG descriptors of given image.
@param img Matrix of the type CV_8U containing an image where HOG features will be calculated.
@param descriptors Matrix of the type CV_32F
@param winStride Window stride. It must be a multiple of block stride.
@param padding Padding
@param locations Vector of Point
```

<a id="sym-715418"></a>

## cv::HOGDescriptor::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 508 · prototype

```
CV_WRAP void cv::HOGDescriptor::detect(InputArray img,CV_OUT std::vector<Point> & foundLocations,CV_OUT std::vector<double> & weights,double hitThreshold=0,Size winStride=Size (),Size padding=Size (),const std::vector<Point> & searchLocations=std::vector<Point> ()) const
```

Комментарий исходника

```
@brief Performs object detection without a multi-scale window.
@param img Matrix of the type CV_8U or CV_8UC3 containing an image where objects are detected.
@param foundLocations Vector of point where each point contains left-top corner point of detected object boundaries.
@param weights Vector that will contain confidence values for each detected object.
@param hitThreshold Threshold for the distance between features and SVM classifying plane.
Usually it is 0 and should be specified in the detector coefficients (as the last free coefficient).
But if the free coefficient is omitted (which is allowed), you can specify it manually here.
@param winStride Window stride. It must be a multiple of block stride.
@param padding Padding
@param searchLocations Vector of Point includes set of requested locations to be evaluated.
```

<a id="sym-715419"></a>

## cv::HOGDescriptor::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 524 · prototype

```
void cv::HOGDescriptor::detect(InputArray img,CV_OUT std::vector<Point> & foundLocations,double hitThreshold=0,Size winStride=Size (),Size padding=Size (),const std::vector<Point> & searchLocations=std::vector<Point> ()) const
```

Комментарий исходника

```
@brief Performs object detection without a multi-scale window.
@param img Matrix of the type CV_8U or CV_8UC3 containing an image where objects are detected.
@param foundLocations Vector of point where each point contains left-top corner point of detected object boundaries.
@param hitThreshold Threshold for the distance between features and SVM classifying plane.
Usually it is 0 and should be specified in the detector coefficients (as the last free coefficient).
But if the free coefficient is omitted (which is allowed), you can specify it manually here.
@param winStride Window stride. It must be a multiple of block stride.
@param padding Padding
@param searchLocations Vector of Point includes locations to search.
```

<a id="sym-715420"></a>

## cv::HOGDescriptor::detectMultiScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 543 · prototype

```
CV_WRAP void cv::HOGDescriptor::detectMultiScale(InputArray img,CV_OUT std::vector<Rect> & foundLocations,CV_OUT std::vector<double> & foundWeights,double hitThreshold=0,Size winStride=Size (),Size padding=Size (),double scale=1.05,double finalThreshold=2.0,bool useMeanshiftGrouping=false) const
```

Комментарий исходника

```
@brief Detects objects of different sizes in the input image. The detected objects are returned as a list
of rectangles.
@param img Matrix of the type CV_8U or CV_8UC3 containing an image where objects are detected.
@param foundLocations Vector of rectangles where each rectangle contains the detected object.
@param foundWeights Vector that will contain confidence values for each detected object.
@param hitThreshold Threshold for the distance between features and SVM classifying plane.
Usually it is 0 and should be specified in the detector coefficients (as the last free coefficient).
But if the free coefficient is omitted (which is allowed), you can specify it manually here.
@param winStride Window stride. It must be a multiple of block stride.
@param padding Padding
@param scale Coefficient of the detection window increase.
@param finalThreshold Final threshold
@param useMeanshiftGrouping indicates grouping algorithm
```

<a id="sym-715421"></a>

## cv::HOGDescriptor::detectMultiScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 561 · prototype

```
void cv::HOGDescriptor::detectMultiScale(InputArray img,CV_OUT std::vector<Rect> & foundLocations,double hitThreshold=0,Size winStride=Size (),Size padding=Size (),double scale=1.05,double finalThreshold=2.0,bool useMeanshiftGrouping=false) const
```

Комментарий исходника

```
@brief Detects objects of different sizes in the input image. The detected objects are returned as a list
of rectangles.
@param img Matrix of the type CV_8U or CV_8UC3 containing an image where objects are detected.
@param foundLocations Vector of rectangles where each rectangle contains the detected object.
@param hitThreshold Threshold for the distance between features and SVM classifying plane.
Usually it is 0 and should be specified in the detector coefficients (as the last free coefficient).
But if the free coefficient is omitted (which is allowed), you can specify it manually here.
@param winStride Window stride. It must be a multiple of block stride.
@param padding Padding
@param scale Coefficient of the detection window increase.
@param finalThreshold Final threshold
@param useMeanshiftGrouping indicates grouping algorithm
```

<a id="sym-715422"></a>

## cv::HOGDescriptor::computeGradient

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 573 · prototype

```
CV_WRAP void cv::HOGDescriptor::computeGradient(InputArray img,InputOutputArray grad,InputOutputArray angleOfs,Size paddingTL=Size (),Size paddingBR=Size ()) const
```

Комментарий исходника

```
@brief  Computes gradients and quantized gradient orientations.
@param img Matrix contains the image to be computed
@param grad Matrix of type CV_32FC2 contains computed gradients
@param angleOfs Matrix of type CV_8UC2 contains quantized gradient orientations
@param paddingTL Padding from top-left
@param paddingBR Padding from bottom-right
```

<a id="sym-715423"></a>

## cv::HOGDescriptor::getDefaultPeopleDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 578 · prototype

```
CV_WRAP std::vector<float> cv::HOGDescriptor::getDefaultPeopleDetector()
```

Комментарий исходника

```
@brief Returns coefficients of the classifier trained for people detection (for 64x128 windows).
```

<a id="sym-715424"></a>

## cv::HOGDescriptor::getDaimlerPeopleDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 584 · prototype

```
CV_WRAP std::vector<float> cv::HOGDescriptor::getDaimlerPeopleDetector()
```

Комментарий исходника

```
@brief Returns coefficients of the classifier trained for people detection (for 48x96 windows).
```

<a id="sym-715425"></a>

## cv::HOGDescriptor::detectROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 642 · prototype

```
void cv::HOGDescriptor::detectROI(InputArray img,const std::vector<cv::Point> & locations,CV_OUT std::vector<cv::Point> & foundLocations,CV_OUT std::vector<double> & confidences,double hitThreshold=0,cv::Size winStride=Size (),cv::Size padding=Size ()) const
```

Комментарий исходника

```
@brief evaluate specified ROI and return confidence value for each location
@param img Matrix of the type CV_8U or CV_8UC3 containing an image where objects are detected.
@param locations Vector of Point
@param foundLocations Vector of Point where each Point is detected object's top-left point.
@param confidences confidences
@param hitThreshold Threshold for the distance between features and SVM classifying plane. Usually
it is 0 and should be specified in the detector coefficients (as the last free coefficient). But if
the free coefficient is omitted (which is allowed), you can specify it manually here
@param winStride winStride
@param padding padding
```

<a id="sym-715426"></a>

## cv::HOGDescriptor::detectMultiScaleROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 655 · prototype

```
void cv::HOGDescriptor::detectMultiScaleROI(InputArray img,CV_OUT std::vector<cv::Rect> & foundLocations,std::vector<DetectionROI> & locations,double hitThreshold=0,int groupThreshold=0) const
```

Комментарий исходника

```
@brief evaluate specified ROI and return confidence value for each location in multiple scales
@param img Matrix of the type CV_8U or CV_8UC3 containing an image where objects are detected.
@param foundLocations Vector of rectangles where each rectangle contains the detected object.
@param locations Vector of DetectionROI
@param hitThreshold Threshold for the distance between features and SVM classifying plane. Usually it is 0 and should be specified
in the detector coefficients (as the last free coefficient). But if the free coefficient is omitted (which is allowed), you can specify it manually here.
@param groupThreshold Minimum possible number of rectangles minus 1. The threshold is used in a group of rectangles to retain it.
```

<a id="sym-715427"></a>

## cv::HOGDescriptor::groupRectangles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 667 · prototype

```
void cv::HOGDescriptor::groupRectangles(std::vector<cv::Rect> & rectList,std::vector<double> & weights,int groupThreshold,double eps) const
```

Комментарий исходника

```
@brief Groups the object candidate rectangles.
@param rectList  Input/output vector of rectangles. Output vector includes retained and grouped rectangles. (The Python list is not modified in place.)
@param weights Input/output vector of weights of rectangles. Output vector includes weights of retained and grouped rectangles. (The Python list is not modified in place.)
@param groupThreshold Minimum possible number of rectangles minus 1. The threshold is used in a group of rectangles to retain it.
@param eps Relative difference between sides of the rectangles to merge them into a group.
```

<a id="sym-715428"></a>

## cv::QRCodeEncoder::QRCodeEncoder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 672 · prototype

```
cv::QRCodeEncoder::QRCodeEncoder()
```

Вхождение вызова · строки 672–672

```
672 В теле другой функции вызывается QRCodeEncoder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-715429"></a>

## cv::QRCodeEncoder::~QRCodeEncoder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 674 · prototype

```
cv::QRCodeEncoder::~QRCodeEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-715430"></a>

## cv::QRCodeEncoder::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 706 · prototype

```
CV_WRAP cv::QRCodeEncoder::Params::Params()
```

Реализация для этой записи пока не установлена.

<a id="sym-715431"></a>

## cv::QRCodeEncoder::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 717 · prototype

```
CV_WRAP Ptr<QRCodeEncoder> cv::QRCodeEncoder::create(const QRCodeEncoder::Params & parameters=QRCodeEncoder::Params ())
```

Реализация для этой записи пока не установлена.

<a id="sym-715432"></a>

## cv::QRCodeEncoder::encode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 723 · prototype

```
CV_WRAP void cv::QRCodeEncoder::encode(const String & encoded_info,OutputArray qrcode)
```

Явное объявление · строки 723–723

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715433"></a>

## cv::QRCodeEncoder::encodeStructuredAppend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 729 · prototype

```
CV_WRAP void cv::QRCodeEncoder::encodeStructuredAppend(const String & encoded_info,OutputArrayOfArrays qrcodes)
```

Явное объявление · строки 729–729

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715434"></a>

## cv::QRCodeDetector::QRCodeDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 736 · prototype

```
CV_WRAP cv::QRCodeDetector::QRCodeDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-715435"></a>

## cv::QRCodeDetector::~QRCodeDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 737 · prototype

```
cv::QRCodeDetector::~QRCodeDetector()
```

Реализация для этой записи пока не установлена.

<a id="sym-715436"></a>

## cv::QRCodeDetector::setEpsX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 743 · prototype

```
CV_WRAP void cv::QRCodeDetector::setEpsX(double epsX)
```

Комментарий исходника

```
@brief sets the epsilon used during the horizontal scan of QR code stop marker detection.
@param epsX Epsilon neighborhood, which allows you to determine the horizontal pattern
of the scheme 1:1:3:1:1 according to QR code standard.
```

<a id="sym-715437"></a>

## cv::QRCodeDetector::setEpsY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 748 · prototype

```
CV_WRAP void cv::QRCodeDetector::setEpsY(double epsY)
```

Комментарий исходника

```
@brief sets the epsilon used during the vertical scan of QR code stop marker detection.
@param epsY Epsilon neighborhood, which allows you to determine the vertical pattern
of the scheme 1:1:3:1:1 according to QR code standard.
```

<a id="sym-715438"></a>

## cv::QRCodeDetector::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 754 · prototype

```
CV_WRAP bool cv::QRCodeDetector::detect(InputArray img,OutputArray points) const
```

Комментарий исходника

```
@brief Detects QR code in image and returns the quadrangle containing the code.
@param img grayscale or color (BGR) image containing (or not) QR code.
@param points Output vector of vertices of the minimum-area quadrangle containing the code.
```

<a id="sym-715439"></a>

## cv::QRCodeDetector::decode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 763 · prototype

```
CV_WRAP std::string cv::QRCodeDetector::decode(InputArray img,InputArray points,OutputArray straight_qrcode=noArray ())
```

Комментарий исходника

```
@brief Decodes QR code in image once it's found by the detect() method.

Returns UTF8-encoded output string or empty string if the code cannot be decoded.
@param img grayscale or color (BGR) image containing QR code.
@param points Quadrangle vertices found by detect() method (or some other algorithm).
@param straight_qrcode The optional output image containing rectified and binarized QR code
```

<a id="sym-715440"></a>

## cv::QRCodeDetector::decodeCurved

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 772 · prototype

```
CV_WRAP cv::String cv::QRCodeDetector::decodeCurved(InputArray img,InputArray points,OutputArray straight_qrcode=noArray ())
```

Комментарий исходника

```
@brief Decodes QR code on a curved surface in image once it's found by the detect() method.

Returns UTF8-encoded output string or empty string if the code cannot be decoded.
@param img grayscale or color (BGR) image containing QR code.
@param points Quadrangle vertices found by detect() method (or some other algorithm).
@param straight_qrcode The optional output image containing rectified and binarized QR code
```

<a id="sym-715441"></a>

## cv::QRCodeDetector::detectAndDecode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 780 · prototype

```
CV_WRAP std::string cv::QRCodeDetector::detectAndDecode(InputArray img,OutputArray points=noArray (),OutputArray straight_qrcode=noArray ())
```

Комментарий исходника

```
@brief Both detects and decodes QR code

@param img grayscale or color (BGR) image containing QR code.
@param points optional output array of vertices of the found QR code quadrangle. Will be empty if not found.
@param straight_qrcode The optional output image containing rectified and binarized QR code
```

<a id="sym-715442"></a>

## cv::QRCodeDetector::detectAndDecodeCurved

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 789 · prototype

```
CV_WRAP std::string cv::QRCodeDetector::detectAndDecodeCurved(InputArray img,OutputArray points=noArray (),OutputArray straight_qrcode=noArray ())
```

Комментарий исходника

```
@brief Both detects and decodes QR code on a curved surface

@param img grayscale or color (BGR) image containing QR code.
@param points optional output array of vertices of the found QR code quadrangle. Will be empty if not found.
@param straight_qrcode The optional output image containing rectified and binarized QR code
```

<a id="sym-715443"></a>

## cv::QRCodeDetector::detectMulti

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 797 · prototype

```
CV_WRAP bool cv::QRCodeDetector::detectMulti(InputArray img,OutputArray points) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715444"></a>

## cv::QRCodeDetector::decodeMulti

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 806 · prototype

```
CV_WRAP bool cv::QRCodeDetector::decodeMulti(InputArray img,InputArray points,CV_OUT std::vector<std::string> & decoded_info,OutputArrayOfArrays straight_qrcode=noArray ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715445"></a>

## cv::QRCodeDetector::detectAndDecodeMulti

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect.hpp, строка 819 · prototype

```
CV_WRAP bool cv::QRCodeDetector::detectAndDecodeMulti(InputArray img,CV_OUT std::vector<std::string> & decoded_info,OutputArray points=noArray (),OutputArrayOfArrays straight_qrcode=noArray ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715446"></a>

## cv::DetectionBasedTracker::Parameters::Parameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 65 · prototype

```
cv::DetectionBasedTracker::Parameters::Parameters()
```

Вхождение вызова · строки 65–65

```
65 В теле другой функции вызывается Parameters(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-715447"></a>

## cv::DetectionBasedTracker::IDetector::IDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 71 · function

```
cv::DetectionBasedTracker::IDetector::IDetector()
```

AST · строки 71–76

```
71 Инициализирует — : minObjSize(96, 96), maxObjSize(INT_MAX, INT_MAX), minNeighbours(2), scaleFactor(1.1f)
76 Пустое тело функции.
```

<a id="sym-715448"></a>

## cv::DetectionBasedTracker::IDetector::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 78 · prototype

```
void cv::DetectionBasedTracker::IDetector::detect(const cv::Mat & image,std::vector<cv::Rect> & objects)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715449"></a>

## cv::DetectionBasedTracker::IDetector::setMinObjectSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 80 · function

```
void cv::DetectionBasedTracker::IDetector::setMinObjectSize(const cv::Size & min)
```

Выполняет присваивание minObjSize из min. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в minObjSize значение min
```

<a id="sym-715450"></a>

## cv::DetectionBasedTracker::IDetector::setMaxObjectSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 84 · function

```
void cv::DetectionBasedTracker::IDetector::setMaxObjectSize(const cv::Size & max)
```

Выполняет присваивание maxObjSize из max. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в maxObjSize значение max
```

<a id="sym-715451"></a>

## cv::DetectionBasedTracker::IDetector::getMinObjectSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 88 · function

```
cv::Size cv::DetectionBasedTracker::IDetector::getMinObjectSize() const
```

AST · строки 88–91

```
90 Возвращает minObjSize
```

<a id="sym-715452"></a>

## cv::DetectionBasedTracker::IDetector::getMaxObjectSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 92 · function

```
cv::Size cv::DetectionBasedTracker::IDetector::getMaxObjectSize() const
```

AST · строки 92–95

```
94 Возвращает maxObjSize
```

<a id="sym-715453"></a>

## cv::DetectionBasedTracker::IDetector::getScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 96 · function

```
float cv::DetectionBasedTracker::IDetector::getScaleFactor()
```

AST · строки 96–99

```
98 Возвращает scaleFactor
```

<a id="sym-715454"></a>

## cv::DetectionBasedTracker::IDetector::setScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 100 · function

```
void cv::DetectionBasedTracker::IDetector::setScaleFactor(float value)
```

Выполняет присваивание scaleFactor из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в scaleFactor значение value
```

<a id="sym-715455"></a>

## cv::DetectionBasedTracker::IDetector::getMinNeighbours

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 104 · function

```
int cv::DetectionBasedTracker::IDetector::getMinNeighbours()
```

AST · строки 104–107

```
106 Возвращает minNeighbours
```

<a id="sym-715456"></a>

## cv::DetectionBasedTracker::IDetector::setMinNeighbours

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 108 · function

```
void cv::DetectionBasedTracker::IDetector::setMinNeighbours(int value)
```

Выполняет присваивание minNeighbours из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в minNeighbours значение value
```

<a id="sym-715457"></a>

## cv::DetectionBasedTracker::IDetector::~IDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 112 · function

```
cv::DetectionBasedTracker::IDetector::~IDetector()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-715458"></a>

## cv::DetectionBasedTracker::DetectionBasedTracker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 121 · prototype

```
cv::DetectionBasedTracker::DetectionBasedTracker(cv::Ptr<IDetector> mainDetector,cv::Ptr<IDetector> trackingDetector,const Parameters & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-715459"></a>

## cv::DetectionBasedTracker::~DetectionBasedTracker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 122 · prototype

```
cv::DetectionBasedTracker::~DetectionBasedTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-715460"></a>

## cv::DetectionBasedTracker::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 124 · prototype

```
bool cv::DetectionBasedTracker::run()
```

Реализация для этой записи пока не установлена.

<a id="sym-715461"></a>

## cv::DetectionBasedTracker::stop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 125 · prototype

```
void cv::DetectionBasedTracker::stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-715462"></a>

## cv::DetectionBasedTracker::resetTracking

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 126 · prototype

```
void cv::DetectionBasedTracker::resetTracking()
```

Реализация для этой записи пока не установлена.

<a id="sym-715463"></a>

## cv::DetectionBasedTracker::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 128 · prototype

```
void cv::DetectionBasedTracker::process(const cv::Mat & imageGray)
```

Реализация для этой записи пока не установлена.

<a id="sym-715464"></a>

## cv::DetectionBasedTracker::setParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 130 · prototype

```
bool cv::DetectionBasedTracker::setParameters(const Parameters & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-715465"></a>

## cv::DetectionBasedTracker::getParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 131 · prototype

```
const Parameters & cv::DetectionBasedTracker::getParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715466"></a>

## cv::DetectionBasedTracker::getObjects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 135 · prototype

```
void cv::DetectionBasedTracker::getObjects(std::vector<cv::Rect> & result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715467"></a>

## cv::DetectionBasedTracker::getObjects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 136 · prototype

```
void cv::DetectionBasedTracker::getObjects(std::vector<Object> & result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715468"></a>

## cv::DetectionBasedTracker::ExtObject::ExtObject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 150 · function

```
cv::DetectionBasedTracker::ExtObject::ExtObject(int _id,cv::Rect _location,ObjectStatus _status)
```

AST · строки 150–153

```
151 Инициализирует — :id(_id), location(_location), status(_status)
152 Пустое тело функции.
```

<a id="sym-715469"></a>

## cv::DetectionBasedTracker::getObjects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 155 · prototype

```
void cv::DetectionBasedTracker::getObjects(std::vector<ExtObject> & result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715470"></a>

## cv::DetectionBasedTracker::addObject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 158 · prototype

```
int cv::DetectionBasedTracker::addObject(const cv::Rect & location)
```

Реализация для этой записи пока не установлена.

<a id="sym-715471"></a>

## cv::DetectionBasedTracker::InnerParameters::InnerParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 176 · prototype

```
cv::DetectionBasedTracker::InnerParameters::InnerParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-715472"></a>

## cv::DetectionBasedTracker::TrackedObject::TrackedObject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 191 · function

```
cv::DetectionBasedTracker::TrackedObject::TrackedObject(const cv::Rect & rect)
```

AST · строки 191–195

```
191 Инициализирует — :numDetectedFrames(1), numFramesNotDetected(0)
193 Вызывает lastPositions.push_back(rect)
194 Записывает в id значение getNextId()
```

<a id="sym-715473"></a>

## cv::DetectionBasedTracker::TrackedObject::getNextId

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 197 · function

```
int cv::DetectionBasedTracker::TrackedObject::getNextId()
```

AST · строки 197–201

```
199 Объявляет — static int _id=0;
200 Возвращает _id++
```

<a id="sym-715474"></a>

## cv::DetectionBasedTracker::updateTrackedObjects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 212 · prototype

```
void cv::DetectionBasedTracker::updateTrackedObjects(const std::vector<cv::Rect> & detectedObjects)
```

Реализация для этой записи пока не установлена.

<a id="sym-715475"></a>

## cv::DetectionBasedTracker::calcTrackedObjectPositionToShow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 213 · prototype

```
cv::Rect cv::DetectionBasedTracker::calcTrackedObjectPositionToShow(int i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715476"></a>

## cv::DetectionBasedTracker::calcTrackedObjectPositionToShow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 214 · prototype

```
cv::Rect cv::DetectionBasedTracker::calcTrackedObjectPositionToShow(int i,ObjectStatus & status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715477"></a>

## cv::DetectionBasedTracker::detectInRegion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/detection_based_tracker.hpp, строка 215 · prototype

```
void cv::DetectionBasedTracker::detectInRegion(const cv::Mat & img,const cv::Rect & r,std::vector<cv::Rect> & detectedObjectsInRegions)
```

Реализация для этой записи пока не установлена.

<a id="sym-715478"></a>

## cv::FaceDetectorYN::~FaceDetectorYN

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 21 · function

```
cv::FaceDetectorYN::~FaceDetectorYN()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-715479"></a>

## cv::FaceDetectorYN::setInputSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 27 · prototype

```
CV_WRAP void cv::FaceDetectorYN::setInputSize(const Size & input_size)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715480"></a>

## cv::FaceDetectorYN::getInputSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 29 · prototype

```
CV_WRAP Size cv::FaceDetectorYN::getInputSize()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715481"></a>

## cv::FaceDetectorYN::setScoreThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 35 · prototype

```
CV_WRAP void cv::FaceDetectorYN::setScoreThreshold(float score_threshold)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715482"></a>

## cv::FaceDetectorYN::getScoreThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 37 · prototype

```
CV_WRAP float cv::FaceDetectorYN::getScoreThreshold()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715483"></a>

## cv::FaceDetectorYN::setNMSThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 43 · prototype

```
CV_WRAP void cv::FaceDetectorYN::setNMSThreshold(float nms_threshold)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715484"></a>

## cv::FaceDetectorYN::getNMSThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 45 · prototype

```
CV_WRAP float cv::FaceDetectorYN::getNMSThreshold()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715485"></a>

## cv::FaceDetectorYN::setTopK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 51 · prototype

```
CV_WRAP void cv::FaceDetectorYN::setTopK(int top_k)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715486"></a>

## cv::FaceDetectorYN::getTopK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 53 · prototype

```
CV_WRAP int cv::FaceDetectorYN::getTopK()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715487"></a>

## cv::FaceDetectorYN::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 60 · prototype

```
CV_WRAP int cv::FaceDetectorYN::detect(InputArray image,OutputArray faces)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715488"></a>

## cv::FaceDetectorYN::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 73 · prototype

```
CV_WRAP Ptr<FaceDetectorYN> cv::FaceDetectorYN::create(const String & model,const String & config,const Size & input_size,float score_threshold=0.9f,float nms_threshold=0.3f,int top_k=5000,int backend_id=0,int target_id=0)
```

Комментарий исходника

```
@brief Creates an instance of this class with given parameters

 @param model the path to the requested model
 @param config the path to the config file for compability, which is not requested for ONNX models
 @param input_size the size of the input image
 @param score_threshold the threshold to filter out bounding boxes of score smaller than the given value
 @param nms_threshold the threshold to suppress bounding boxes of IoU bigger than the given value
 @param top_k keep top K bboxes before NMS
 @param backend_id the id of backend
 @param target_id the id of target device
```

<a id="sym-715489"></a>

## cv::FaceRecognizerSF::~FaceRecognizerSF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 88 · function

```
cv::FaceRecognizerSF::~FaceRecognizerSF()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-715490"></a>

## cv::FaceRecognizerSF::alignCrop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 99 · prototype

```
CV_WRAP void cv::FaceRecognizerSF::alignCrop(InputArray src_img,InputArray face_box,OutputArray aligned_img) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715491"></a>

## cv::FaceRecognizerSF::feature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 105 · prototype

```
CV_WRAP void cv::FaceRecognizerSF::feature(InputArray aligned_img,OutputArray face_feature)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715492"></a>

## cv::FaceRecognizerSF::match

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 112 · prototype

```
CV_WRAP double cv::FaceRecognizerSF::match(InputArray _face_feature1,InputArray _face_feature2,int dis_type=FaceRecognizerSF::FR_COSINE) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715493"></a>

## cv::FaceRecognizerSF::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/face.hpp, строка 120 · prototype

```
CV_WRAP Ptr<FaceRecognizerSF> cv::FaceRecognizerSF::create(const String & model,const String & config,int backend_id=0,int target_id=0)
```

Комментарий исходника

```
@brief Creates an instance of this class with given parameters
 @param model the path of the onnx model used for face recognition
 @param config the path to the config file for compability, which is not requested for ONNX models
 @param backend_id the id of backend
 @param target_id the id of target device
```

<a id="sym-715494"></a>

## cvLoadHaarClassifierCascade

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/objdetect_c.h, строка 126 · prototype

```
CvHaarClassifierCascade * cvLoadHaarClassifierCascade(const char * directory,CvSize orig_window_size)
```

Комментарий исходника

```
Loads haar classifier cascade from a directory.
It is obsolete: convert your cascade to xml and use cvLoad instead
```

<a id="sym-715495"></a>

## cvReleaseHaarClassifierCascade

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/objdetect_c.h, строка 129 · prototype

```
void cvReleaseHaarClassifierCascade(CvHaarClassifierCascade ** cascade)
```

Реализация для этой записи пока не установлена.

<a id="sym-715496"></a>

## cvSetImagesForHaarClassifierCascade

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/objdetect_c.h, строка 143 · prototype

```
void cvSetImagesForHaarClassifierCascade(CvHaarClassifierCascade * cascade,const CvArr * sum,const CvArr * sqsum,const CvArr * tilted_sum,double scale)
```

Комментарий исходника

```
sets images for haar classifier cascade
```

<a id="sym-715497"></a>

## cvHaarDetectObjectsForROC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/objdetect/objdetect_c.h, строка 156 · prototype

```
CV_EXPORTS CvSeq * cvHaarDetectObjectsForROC(const CvArr * image,CvHaarClassifierCascade * cascade,CvMemStorage * storage,std::vector<int> & rejectLevels,std::vector<double> & levelWeightds,double scale_factor=1.1,int min_neighbors=3,int flags=0,CvSize min_size=cvSize (0,0),CvSize max_size=cvSize (0,0),bool outputRejectLevels=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-715498"></a>

## cv::optflow::calcOpticalFlowSF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 81 · prototype

```
CV_EXPORTS_W void cv::optflow::calcOpticalFlowSF(InputArray from,InputArray to,OutputArray flow,int layers,int averaging_block_size,int max_flow)
```

Комментарий исходника

```
@overload
```

<a id="sym-715499"></a>

## cv::optflow::calcOpticalFlowSF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 110 · prototype

```
CV_EXPORTS_W void cv::optflow::calcOpticalFlowSF(InputArray from,InputArray to,OutputArray flow,int layers,int averaging_block_size,int max_flow,double sigma_dist,double sigma_color,int postprocess_window,double sigma_dist_fix,double sigma_color_fix,double occ_thr,int upscale_averaging_radius,double upscale_sigma_dist,double upscale_sigma_color,double speed_up_thr)
```

Комментарий исходника

```
@brief Calculate an optical flow using "SimpleFlow" algorithm.

@param from First 8-bit 3-channel image.
@param to Second 8-bit 3-channel image of the same size as prev
@param flow computed flow image that has the same size as prev and type CV_32FC2
@param layers Number of layers
@param averaging_block_size Size of block through which we sum up when calculate cost function
for pixel
@param max_flow maximal flow that we search at each level
@param sigma_dist vector smooth spatial sigma parameter
@param sigma_color vector smooth color sigma parameter
@param postprocess_window window size for postprocess cross bilateral filter
@param sigma_dist_fix spatial sigma for postprocess cross bilateralf filter
@param sigma_color_fix color sigma for postprocess cross bilateral filter
@param occ_thr threshold for detecting occlusions
@param upscale_averaging_radius window size for bilateral upscale operation
@param upscale_sigma_dist spatial sigma for bilateral upscale operation
@param upscale_sigma_color color sigma for bilateral upscale operation
@param speed_up_thr threshold to detect point with irregular flow - where flow should be
recalculated after upscale

See @cite Tao2012 . And site of project - <http://graphics.berkeley.edu/papers/Tao-SAN-2012-05/>.

@note
-   An example using the simpleFlow algorithm can be found at samples/simpleflow_demo.cpp
```

<a id="sym-715500"></a>

## cv::optflow::calcOpticalFlowSparseToDense

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 135 · prototype

```
CV_EXPORTS_W void cv::optflow::calcOpticalFlowSparseToDense(InputArray from,InputArray to,OutputArray flow,int grid_step=8,int k=128,float sigma=0.05f,bool use_post_proc=true,float fgs_lambda=500.0f,float fgs_sigma=1.5f)
```

Комментарий исходника

```
@brief Fast dense optical flow based on PyrLK sparse matches interpolation.

@param from first 8-bit 3-channel or 1-channel image.
@param to  second 8-bit 3-channel or 1-channel image of the same size as from
@param flow computed flow image that has the same size as from and CV_32FC2 type
@param grid_step stride used in sparse match computation. Lower values usually
result in higher quality but slow down the algorithm.
@param k number of nearest-neighbor matches considered, when fitting a locally affine
model. Lower values can make the algorithm noticeably faster at the cost of
some quality degradation.
@param sigma parameter defining how fast the weights decrease in the locally-weighted affine
fitting. Higher values can help preserve fine details, lower values can help to get rid
of the noise in the output flow.
@param use_post_proc defines whether the ximgproc::fastGlobalSmootherFilter() is used
for post-processing after interpolation
@param fgs_lambda see the respective parameter of the ximgproc::fastGlobalSmootherFilter()
@param fgs_sigma  see the respective parameter of the ximgproc::fastGlobalSmootherFilter()
```

<a id="sym-715501"></a>

## cv::optflow::createOptFlow_DeepFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 165 · prototype

```
CV_EXPORTS_W Ptr<DenseOpticalFlow> cv::optflow::createOptFlow_DeepFlow()
```

Комментарий исходника

```
@brief DeepFlow optical flow algorithm implementation.

The class implements the DeepFlow optical flow algorithm described in @cite Weinzaepfel2013 . See
also <http://lear.inrialpes.fr/src/deepmatching/> .
Parameters - class fields - that may be modified after creating a class instance:
-   member float alpha
Smoothness assumption weight
-   member float delta
Color constancy assumption weight
-   member float gamma
Gradient constancy weight
-   member float sigma
Gaussian smoothing parameter
-   member int minSize
Minimal dimension of an image in the pyramid (next, smaller images in the pyramid are generated
until one of the dimensions reaches this size)
-   member float downscaleFactor
Scaling factor in the image pyramid (must be \< 1)
-   member int fixedPointIterations
How many iterations on each level of the pyramid
-   member int sorIterations
Iterations of Succesive Over-Relaxation (solver)
-   member float omega
Relaxation factor in SOR
```

<a id="sym-715502"></a>

## cv::optflow::createOptFlow_SimpleFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 168 · prototype

```
CV_EXPORTS_W Ptr<DenseOpticalFlow> cv::optflow::createOptFlow_SimpleFlow()
```

Комментарий исходника

```
! Additional interface to the SimpleFlow algorithm - calcOpticalFlowSF()
```

<a id="sym-715503"></a>

## cv::optflow::createOptFlow_Farneback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 171 · prototype

```
CV_EXPORTS_W Ptr<DenseOpticalFlow> cv::optflow::createOptFlow_Farneback()
```

Комментарий исходника

```
! Additional interface to the Farneback's algorithm - calcOpticalFlowFarneback()
```

<a id="sym-715504"></a>

## cv::optflow::createOptFlow_SparseToDense

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 174 · prototype

```
CV_EXPORTS_W Ptr<DenseOpticalFlow> cv::optflow::createOptFlow_SparseToDense()
```

Комментарий исходника

```
! Additional interface to the SparseToDenseFlow algorithm - calcOpticalFlowSparseToDense()
```

<a id="sym-715505"></a>

## cv::optflow::DualTVL1OpticalFlow::getTau

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 223 · prototype

```
CV_WRAP double cv::optflow::DualTVL1OpticalFlow::getTau() const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715506"></a>

## cv::optflow::DualTVL1OpticalFlow::setTau

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 225 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setTau(double val)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715507"></a>

## cv::optflow::DualTVL1OpticalFlow::getLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 228 · prototype

```
CV_WRAP double cv::optflow::DualTVL1OpticalFlow::getLambda() const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715508"></a>

## cv::optflow::DualTVL1OpticalFlow::setLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 230 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setLambda(double val)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715509"></a>

## cv::optflow::DualTVL1OpticalFlow::getTheta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 233 · prototype

```
CV_WRAP double cv::optflow::DualTVL1OpticalFlow::getTheta() const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715510"></a>

## cv::optflow::DualTVL1OpticalFlow::setTheta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 235 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setTheta(double val)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715511"></a>

## cv::optflow::DualTVL1OpticalFlow::getGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 238 · prototype

```
CV_WRAP double cv::optflow::DualTVL1OpticalFlow::getGamma() const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715512"></a>

## cv::optflow::DualTVL1OpticalFlow::setGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 240 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setGamma(double val)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715513"></a>

## cv::optflow::DualTVL1OpticalFlow::getScalesNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 243 · prototype

```
CV_WRAP int cv::optflow::DualTVL1OpticalFlow::getScalesNumber() const
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715514"></a>

## cv::optflow::DualTVL1OpticalFlow::setScalesNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 245 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setScalesNumber(int val)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715515"></a>

## cv::optflow::DualTVL1OpticalFlow::getWarpingsNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 248 · prototype

```
CV_WRAP int cv::optflow::DualTVL1OpticalFlow::getWarpingsNumber() const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715516"></a>

## cv::optflow::DualTVL1OpticalFlow::setWarpingsNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 250 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setWarpingsNumber(int val)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715517"></a>

## cv::optflow::DualTVL1OpticalFlow::getEpsilon

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 253 · prototype

```
CV_WRAP double cv::optflow::DualTVL1OpticalFlow::getEpsilon() const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715518"></a>

## cv::optflow::DualTVL1OpticalFlow::setEpsilon

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 255 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setEpsilon(double val)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715519"></a>

## cv::optflow::DualTVL1OpticalFlow::getInnerIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 258 · prototype

```
CV_WRAP int cv::optflow::DualTVL1OpticalFlow::getInnerIterations() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715520"></a>

## cv::optflow::DualTVL1OpticalFlow::setInnerIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 260 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setInnerIterations(int val)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715521"></a>

## cv::optflow::DualTVL1OpticalFlow::getOuterIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 263 · prototype

```
CV_WRAP int cv::optflow::DualTVL1OpticalFlow::getOuterIterations() const
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715522"></a>

## cv::optflow::DualTVL1OpticalFlow::setOuterIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 265 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setOuterIterations(int val)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715523"></a>

## cv::optflow::DualTVL1OpticalFlow::getUseInitialFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 268 · prototype

```
CV_WRAP bool cv::optflow::DualTVL1OpticalFlow::getUseInitialFlow() const
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715524"></a>

## cv::optflow::DualTVL1OpticalFlow::setUseInitialFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 270 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setUseInitialFlow(bool val)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715525"></a>

## cv::optflow::DualTVL1OpticalFlow::getScaleStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 273 · prototype

```
CV_WRAP double cv::optflow::DualTVL1OpticalFlow::getScaleStep() const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715526"></a>

## cv::optflow::DualTVL1OpticalFlow::setScaleStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 275 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setScaleStep(double val)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715527"></a>

## cv::optflow::DualTVL1OpticalFlow::getMedianFiltering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 278 · prototype

```
CV_WRAP int cv::optflow::DualTVL1OpticalFlow::getMedianFiltering() const
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715528"></a>

## cv::optflow::DualTVL1OpticalFlow::setMedianFiltering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 280 · prototype

```
CV_WRAP void cv::optflow::DualTVL1OpticalFlow::setMedianFiltering(int val)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715529"></a>

## cv::optflow::DualTVL1OpticalFlow::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 283 · prototype

```
CV_WRAP Ptr<DualTVL1OpticalFlow> cv::optflow::DualTVL1OpticalFlow::create(double tau=0.25,double lambda=0.15,double theta=0.3,int nscales=5,int warps=5,double epsilon=0.01,int innnerIterations=30,int outerIterations=10,double scaleStep=0.8,double gamma=0.0,int medianFiltering=5,bool useInitialFlow=false)
```

Комментарий исходника

```
@brief Creates instance of cv::DualTVL1OpticalFlow
```

<a id="sym-715530"></a>

## cv::optflow::createOptFlow_DualTVL1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow.hpp, строка 300 · prototype

```
CV_EXPORTS_W Ptr<DualTVL1OpticalFlow> cv::optflow::createOptFlow_DualTVL1()
```

Комментарий исходника

```
@brief Creates instance of cv::DenseOpticalFlow
```

<a id="sym-715531"></a>

## cv::motempl::updateMotionHistory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/motempl.hpp, строка 71 · prototype

```
CV_EXPORTS_W void cv::motempl::updateMotionHistory(InputArray silhouette,InputOutputArray mhi,double timestamp,double duration)
```

Комментарий исходника

```
@brief Updates the motion history image by a moving silhouette.

@param silhouette Silhouette mask that has non-zero pixels where the motion occurs.
@param mhi Motion history image that is updated by the function (single-channel, 32-bit
floating-point).
@param timestamp Current time in milliseconds or other units.
@param duration Maximal duration of the motion track in the same units as timestamp .

The function updates the motion history image as follows:

\f[\texttt{mhi} (x,y)= \forkthree{\texttt{timestamp}}{if \(\texttt{silhouette}(x,y) \ne 0\)}{0}{if \(\texttt{silhouette}(x,y) = 0\) and \(\texttt{mhi} < (\texttt{timestamp} - \texttt{duration})\)}{\texttt{mhi}(x,y)}{otherwise}\f]

That is, MHI pixels where the motion occurs are set to the current timestamp , while the pixels
where the motion happened last time a long time ago are cleared.

The function, together with calcMotionGradient and calcGlobalOrientation , implements a motion
templates technique described in @cite Davis97 and @cite Bradski00 .
```

<a id="sym-715532"></a>

## cv::motempl::calcMotionGradient

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/motempl.hpp, строка 102 · prototype

```
CV_EXPORTS_W void cv::motempl::calcMotionGradient(InputArray mhi,OutputArray mask,OutputArray orientation,double delta1,double delta2,int apertureSize=3)
```

Комментарий исходника

```
@brief Calculates a gradient orientation of a motion history image.

@param mhi Motion history single-channel floating-point image.
@param mask Output mask image that has the type CV_8UC1 and the same size as mhi . Its non-zero
elements mark pixels where the motion gradient data is correct.
@param orientation Output motion gradient orientation image that has the same type and the same
size as mhi . Each pixel of the image is a motion orientation, from 0 to 360 degrees.
@param delta1 Minimal (or maximal) allowed difference between mhi values within a pixel
neighborhood.
@param delta2 Maximal (or minimal) allowed difference between mhi values within a pixel
neighborhood. That is, the function finds the minimum ( \f$m(x,y)\f$ ) and maximum ( \f$M(x,y)\f$ ) mhi
values over \f$3 \times 3\f$ neighborhood of each pixel and marks the motion orientation at \f$(x, y)\f$
as valid only if
\f[\min ( \texttt{delta1}  ,  \texttt{delta2}  )  \le  M(x,y)-m(x,y)  \le   \max ( \texttt{delta1}  , \texttt{delta2} ).\f]
@param apertureSize Aperture size of the Sobel operator.

The function calculates a gradient orientation at each pixel \f$(x, y)\f$ as:

\f[\texttt{orientation} (x,y)= \arctan{\frac{d\texttt{mhi}/dy}{d\texttt{mhi}/dx}}\f]

In fact, fastAtan2 and phase are used so that the computed angle is measured in degrees and covers
the full range 0..360. Also, the mask is filled to indicate pixels where the computed angle is
valid.

@note
-   (Python) An example on how to perform a motion template technique can be found at
opencv_source_code/samples/python2/motempl.py
```

<a id="sym-715533"></a>

## cv::motempl::calcGlobalOrientation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/motempl.hpp, строка 119 · prototype

```
CV_EXPORTS_W double cv::motempl::calcGlobalOrientation(InputArray orientation,InputArray mask,InputArray mhi,double timestamp,double duration)
```

Комментарий исходника

```
@brief Calculates a global motion orientation in a selected region.

@param orientation Motion gradient orientation image calculated by the function calcMotionGradient
@param mask Mask image. It may be a conjunction of a valid gradient mask, also calculated by
calcMotionGradient , and the mask of a region whose direction needs to be calculated.
@param mhi Motion history image calculated by updateMotionHistory .
@param timestamp Timestamp passed to updateMotionHistory .
@param duration Maximum duration of a motion track in milliseconds, passed to updateMotionHistory

The function calculates an average motion direction in the selected region and returns the angle
between 0 degrees and 360 degrees. The average direction is computed from the weighted orientation
histogram, where a recent motion has a larger weight and the motion occurred in the past has a
smaller weight, as recorded in mhi .
```

<a id="sym-715534"></a>

## cv::motempl::segmentMotion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/motempl.hpp, строка 137 · prototype

```
CV_EXPORTS_W void cv::motempl::segmentMotion(InputArray mhi,OutputArray segmask,CV_OUT std::vector<Rect> & boundingRects,double timestamp,double segThresh)
```

Комментарий исходника

```
@brief Splits a motion history image into a few parts corresponding to separate independent motions (for
example, left hand, right hand).

@param mhi Motion history image.
@param segmask Image where the found mask should be stored, single-channel, 32-bit floating-point.
@param boundingRects Vector containing ROIs of motion connected components.
@param timestamp Current time in milliseconds or other units.
@param segThresh Segmentation threshold that is recommended to be equal to the interval between
motion history "steps" or greater.

The function finds all of the motion segments and marks them in segmask with individual values
(1,2,...). It also computes a vector with ROIs of motion connected components. After that the motion
direction for every component can be calculated with calcGlobalOrientation using the extracted mask
of the particular component.
```

<a id="sym-715535"></a>

## cv::optflow::PCAPrior::PCAPrior

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 83 · prototype

```
cv::optflow::PCAPrior::PCAPrior(const char * pathToPrior)
```

Вхождение вызова · строки 83–83

```
83 В теле другой функции вызывается PCAPrior( const char *pathToPrior ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-715536"></a>

## cv::optflow::PCAPrior::getPadding

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 85 · function

```
int cv::optflow::PCAPrior::getPadding() const
```

AST · строки 85–85

```
85 Возвращает L1.size().height
```

<a id="sym-715537"></a>

## cv::optflow::PCAPrior::getBasisSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 87 · function

```
int cv::optflow::PCAPrior::getBasisSize() const
```

AST · строки 87–87

```
87 Возвращает L1.size().width
```

<a id="sym-715538"></a>

## cv::optflow::PCAPrior::fillConstraints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 89 · prototype

```
void cv::optflow::PCAPrior::fillConstraints(float * A1,float * A2,float * b1,float * b2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715539"></a>

## cv::optflow::OpticalFlowPCAFlow::OpticalFlowPCAFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 116 · prototype

```
cv::optflow::OpticalFlowPCAFlow::OpticalFlowPCAFlow(Ptr<const PCAPrior> _prior=Ptr<const PCAPrior> (),const Size _basisSize=Size (18,14),float _sparseRate=0.024,float _retainedCornersFraction=0.2,float _occlusionsThreshold=0.0003,float _dampingFactor=0.00002,float _claheClip=14)
```

Комментарий исходника

```
@brief Creates an instance of PCAFlow algorithm.
@param _prior Learned prior or no prior (default). @see cv::optflow::PCAPrior
@param _basisSize Number of basis vectors.
@param _sparseRate Controls density of sparse matches.
@param _retainedCornersFraction Retained corners fraction.
@param _occlusionsThreshold Occlusion threshold.
@param _dampingFactor Regularization term for solving least-squares. It is not related to the prior regularization.
@param _claheClip Clip parameter for CLAHE.
```

<a id="sym-715540"></a>

## cv::optflow::OpticalFlowPCAFlow::calc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 120 · prototype

```
void cv::optflow::OpticalFlowPCAFlow::calc(InputArray I0,InputArray I1,InputOutputArray flow)
```

Реализация для этой записи пока не установлена.

<a id="sym-715541"></a>

## cv::optflow::OpticalFlowPCAFlow::collectGarbage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 121 · prototype

```
void cv::optflow::OpticalFlowPCAFlow::collectGarbage()
```

Реализация для этой записи пока не установлена.

<a id="sym-715542"></a>

## cv::optflow::OpticalFlowPCAFlow::findSparseFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 124 · prototype

```
void cv::optflow::OpticalFlowPCAFlow::findSparseFeatures(UMat & from,UMat & to,std::vector<Point2f> & features,std::vector<Point2f> & predictedFeatures) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715543"></a>

## cv::optflow::OpticalFlowPCAFlow::removeOcclusions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 127 · prototype

```
void cv::optflow::OpticalFlowPCAFlow::removeOcclusions(UMat & from,UMat & to,std::vector<Point2f> & features,std::vector<Point2f> & predictedFeatures) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715544"></a>

## cv::optflow::OpticalFlowPCAFlow::getSystem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 130 · prototype

```
void cv::optflow::OpticalFlowPCAFlow::getSystem(OutputArray AOut,OutputArray b1Out,OutputArray b2Out,const std::vector<Point2f> & features,const std::vector<Point2f> & predictedFeatures,const Size size)
```

Реализация для этой записи пока не установлена.

<a id="sym-715545"></a>

## cv::optflow::OpticalFlowPCAFlow::getSystem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 133 · prototype

```
void cv::optflow::OpticalFlowPCAFlow::getSystem(OutputArray A1Out,OutputArray A2Out,OutputArray b1Out,OutputArray b2Out,const std::vector<Point2f> & features,const std::vector<Point2f> & predictedFeatures,const Size size)
```

Реализация для этой записи пока не установлена.

<a id="sym-715546"></a>

## cv::optflow::OpticalFlowPCAFlow::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 137 · prototype

```
OpticalFlowPCAFlow & cv::optflow::OpticalFlowPCAFlow::operator =(const OpticalFlowPCAFlow &)
```

Реализация для этой записи пока не установлена.

<a id="sym-715547"></a>

## cv::optflow::createOptFlow_PCAFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/pcaflow.hpp, строка 142 · prototype

```
CV_EXPORTS_W Ptr<DenseOpticalFlow> cv::optflow::createOptFlow_PCAFlow()
```

Комментарий исходника

```
@brief Creates an instance of PCAFlow
```

<a id="sym-715548"></a>

## cv::optflow::RLOFOpticalFlowParameter::RLOFOpticalFlowParameter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 66 · function

```
cv::optflow::RLOFOpticalFlowParameter::RLOFOpticalFlowParameter()
```

AST · строки 66–81

```
67 Инициализирует — :solverType(ST_BILINEAR) ,supportRegionType(SR_CROSS) ,normSigma0(std::numeric_limits<float>::max()) ,normSigma1(std::numeric_limits<float>::max()) ,smallWinSize(9) ,largeWinSize(21) ,crossSegmentationThreshold(25) ,maxLevel(4) ,useInitialFlow(false) ,useIlluminationModel(true) ,useGlobalMotionPrior(true) ,maxIteration(30) ,minEigenValue(0.0001f) ,globalMotionRansacThreshold(10)
81 Пустое тело функции.
```

<a id="sym-715549"></a>

## cv::optflow::RLOFOpticalFlowParameter::setUseMEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 160 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setUseMEstimator(bool val)
```

Комментарий исходника

```
Enables M-estimator by setting sigma parameters to (3.2, 7.0). Disabling M-estimator can reduce
 runtime, while enabling can improve the accuracy.
 @param val If true M-estimator is used. If false least-square estimator is used.
   @see setNormSigma0, setNormSigma1
```

<a id="sym-715550"></a>

## cv::optflow::RLOFOpticalFlowParameter::setSolverType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 162 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setSolverType(SolverType val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715551"></a>

## cv::optflow::RLOFOpticalFlowParameter::getSolverType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 163 · prototype

```
CV_WRAP SolverType cv::optflow::RLOFOpticalFlowParameter::getSolverType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715552"></a>

## cv::optflow::RLOFOpticalFlowParameter::setSupportRegionType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 165 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setSupportRegionType(SupportRegionType val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715553"></a>

## cv::optflow::RLOFOpticalFlowParameter::getSupportRegionType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 166 · prototype

```
CV_WRAP SupportRegionType cv::optflow::RLOFOpticalFlowParameter::getSupportRegionType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715554"></a>

## cv::optflow::RLOFOpticalFlowParameter::setNormSigma0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 168 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setNormSigma0(float val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715555"></a>

## cv::optflow::RLOFOpticalFlowParameter::getNormSigma0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 169 · prototype

```
CV_WRAP float cv::optflow::RLOFOpticalFlowParameter::getNormSigma0() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715556"></a>

## cv::optflow::RLOFOpticalFlowParameter::setNormSigma1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 171 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setNormSigma1(float val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715557"></a>

## cv::optflow::RLOFOpticalFlowParameter::getNormSigma1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 172 · prototype

```
CV_WRAP float cv::optflow::RLOFOpticalFlowParameter::getNormSigma1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715558"></a>

## cv::optflow::RLOFOpticalFlowParameter::setSmallWinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 174 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setSmallWinSize(int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715559"></a>

## cv::optflow::RLOFOpticalFlowParameter::getSmallWinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 175 · prototype

```
CV_WRAP int cv::optflow::RLOFOpticalFlowParameter::getSmallWinSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715560"></a>

## cv::optflow::RLOFOpticalFlowParameter::setLargeWinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 177 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setLargeWinSize(int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715561"></a>

## cv::optflow::RLOFOpticalFlowParameter::getLargeWinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 178 · prototype

```
CV_WRAP int cv::optflow::RLOFOpticalFlowParameter::getLargeWinSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715562"></a>

## cv::optflow::RLOFOpticalFlowParameter::setCrossSegmentationThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 180 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setCrossSegmentationThreshold(int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715563"></a>

## cv::optflow::RLOFOpticalFlowParameter::getCrossSegmentationThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 181 · prototype

```
CV_WRAP int cv::optflow::RLOFOpticalFlowParameter::getCrossSegmentationThreshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715564"></a>

## cv::optflow::RLOFOpticalFlowParameter::setMaxLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 183 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setMaxLevel(int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715565"></a>

## cv::optflow::RLOFOpticalFlowParameter::getMaxLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 184 · prototype

```
CV_WRAP int cv::optflow::RLOFOpticalFlowParameter::getMaxLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715566"></a>

## cv::optflow::RLOFOpticalFlowParameter::setUseInitialFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 186 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setUseInitialFlow(bool val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715567"></a>

## cv::optflow::RLOFOpticalFlowParameter::getUseInitialFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 187 · prototype

```
CV_WRAP bool cv::optflow::RLOFOpticalFlowParameter::getUseInitialFlow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715568"></a>

## cv::optflow::RLOFOpticalFlowParameter::setUseIlluminationModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 189 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setUseIlluminationModel(bool val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715569"></a>

## cv::optflow::RLOFOpticalFlowParameter::getUseIlluminationModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 190 · prototype

```
CV_WRAP bool cv::optflow::RLOFOpticalFlowParameter::getUseIlluminationModel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715570"></a>

## cv::optflow::RLOFOpticalFlowParameter::setUseGlobalMotionPrior

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 192 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setUseGlobalMotionPrior(bool val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715571"></a>

## cv::optflow::RLOFOpticalFlowParameter::getUseGlobalMotionPrior

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 193 · prototype

```
CV_WRAP bool cv::optflow::RLOFOpticalFlowParameter::getUseGlobalMotionPrior() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715572"></a>

## cv::optflow::RLOFOpticalFlowParameter::setMaxIteration

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 195 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setMaxIteration(int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715573"></a>

## cv::optflow::RLOFOpticalFlowParameter::getMaxIteration

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 196 · prototype

```
CV_WRAP int cv::optflow::RLOFOpticalFlowParameter::getMaxIteration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715574"></a>

## cv::optflow::RLOFOpticalFlowParameter::setMinEigenValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 198 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setMinEigenValue(float val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715575"></a>

## cv::optflow::RLOFOpticalFlowParameter::getMinEigenValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 199 · prototype

```
CV_WRAP float cv::optflow::RLOFOpticalFlowParameter::getMinEigenValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715576"></a>

## cv::optflow::RLOFOpticalFlowParameter::setGlobalMotionRansacThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 201 · prototype

```
CV_WRAP void cv::optflow::RLOFOpticalFlowParameter::setGlobalMotionRansacThreshold(float val)
```

Реализация для этой записи пока не установлена.

<a id="sym-715577"></a>

## cv::optflow::RLOFOpticalFlowParameter::getGlobalMotionRansacThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 202 · prototype

```
CV_WRAP float cv::optflow::RLOFOpticalFlowParameter::getGlobalMotionRansacThreshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715578"></a>

## cv::optflow::RLOFOpticalFlowParameter::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 205 · prototype

```
CV_WRAP Ptr<RLOFOpticalFlowParameter> cv::optflow::RLOFOpticalFlowParameter::create()
```

Комментарий исходника

```
! @brief Creates instance of optflow::RLOFOpticalFlowParameter
```

<a id="sym-715579"></a>

## cv::optflow::DenseRLOFOpticalFlow::setRLOFOpticalFlowParameter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 240 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setRLOFOpticalFlowParameter(Ptr<RLOFOpticalFlowParameter> val)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715580"></a>

## cv::optflow::DenseRLOFOpticalFlow::getRLOFOpticalFlowParameter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 244 · prototype

```
CV_WRAP Ptr<RLOFOpticalFlowParameter> cv::optflow::DenseRLOFOpticalFlow::getRLOFOpticalFlowParameter() const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715581"></a>

## cv::optflow::DenseRLOFOpticalFlow::setForwardBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 253 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setForwardBackward(float val)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715582"></a>

## cv::optflow::DenseRLOFOpticalFlow::getForwardBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 257 · prototype

```
CV_WRAP float cv::optflow::DenseRLOFOpticalFlow::getForwardBackward() const
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715583"></a>

## cv::optflow::DenseRLOFOpticalFlow::getGridStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 263 · prototype

```
CV_WRAP Size cv::optflow::DenseRLOFOpticalFlow::getGridStep() const
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715584"></a>

## cv::optflow::DenseRLOFOpticalFlow::setGridStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 267 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setGridStep(Size val)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715585"></a>

## cv::optflow::DenseRLOFOpticalFlow::setInterpolation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 275 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setInterpolation(InterpolationType val)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715586"></a>

## cv::optflow::DenseRLOFOpticalFlow::getInterpolation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 279 · prototype

```
CV_WRAP InterpolationType cv::optflow::DenseRLOFOpticalFlow::getInterpolation() const
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715587"></a>

## cv::optflow::DenseRLOFOpticalFlow::getEPICK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 285 · prototype

```
CV_WRAP int cv::optflow::DenseRLOFOpticalFlow::getEPICK() const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715588"></a>

## cv::optflow::DenseRLOFOpticalFlow::setEPICK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 289 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setEPICK(int val)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715589"></a>

## cv::optflow::DenseRLOFOpticalFlow::getEPICSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 296 · prototype

```
CV_WRAP float cv::optflow::DenseRLOFOpticalFlow::getEPICSigma() const
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715590"></a>

## cv::optflow::DenseRLOFOpticalFlow::setEPICSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 300 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setEPICSigma(float val)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715591"></a>

## cv::optflow::DenseRLOFOpticalFlow::getEPICLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 306 · prototype

```
CV_WRAP float cv::optflow::DenseRLOFOpticalFlow::getEPICLambda() const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715592"></a>

## cv::optflow::DenseRLOFOpticalFlow::setEPICLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 310 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setEPICLambda(float val)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715593"></a>

## cv::optflow::DenseRLOFOpticalFlow::getFgsLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 315 · prototype

```
CV_WRAP float cv::optflow::DenseRLOFOpticalFlow::getFgsLambda() const
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715594"></a>

## cv::optflow::DenseRLOFOpticalFlow::setFgsLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 319 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setFgsLambda(float val)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715595"></a>

## cv::optflow::DenseRLOFOpticalFlow::getFgsSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 324 · prototype

```
CV_WRAP float cv::optflow::DenseRLOFOpticalFlow::getFgsSigma() const
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715596"></a>

## cv::optflow::DenseRLOFOpticalFlow::setFgsSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 328 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setFgsSigma(float val)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715597"></a>

## cv::optflow::DenseRLOFOpticalFlow::setUsePostProc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 333 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setUsePostProc(bool val)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715598"></a>

## cv::optflow::DenseRLOFOpticalFlow::getUsePostProc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 337 · prototype

```
CV_WRAP bool cv::optflow::DenseRLOFOpticalFlow::getUsePostProc() const
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715599"></a>

## cv::optflow::DenseRLOFOpticalFlow::setUseVariationalRefinement

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 342 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setUseVariationalRefinement(bool val)
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715600"></a>

## cv::optflow::DenseRLOFOpticalFlow::getUseVariationalRefinement

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 346 · prototype

```
CV_WRAP bool cv::optflow::DenseRLOFOpticalFlow::getUseVariationalRefinement() const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715601"></a>

## cv::optflow::DenseRLOFOpticalFlow::setRICSPSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 351 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setRICSPSize(int val)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715602"></a>

## cv::optflow::DenseRLOFOpticalFlow::getRICSPSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 355 · prototype

```
CV_WRAP int cv::optflow::DenseRLOFOpticalFlow::getRICSPSize() const
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715603"></a>

## cv::optflow::DenseRLOFOpticalFlow::setRICSLICType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 362 · prototype

```
CV_WRAP void cv::optflow::DenseRLOFOpticalFlow::setRICSLICType(int val)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715604"></a>

## cv::optflow::DenseRLOFOpticalFlow::getRICSLICType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 366 · prototype

```
CV_WRAP int cv::optflow::DenseRLOFOpticalFlow::getRICSLICType() const
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715605"></a>

## cv::optflow::DenseRLOFOpticalFlow::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 383 · prototype

```
CV_WRAP Ptr<DenseRLOFOpticalFlow> cv::optflow::DenseRLOFOpticalFlow::create(Ptr<RLOFOpticalFlowParameter> rlofParam=Ptr<RLOFOpticalFlowParameter> (),float forwardBackwardThreshold=1.f,Size gridStep=Size (6,6),InterpolationType interp_type=InterpolationType::INTERP_EPIC,int epicK=128,float epicSigma=0.05f,float epicLambda=999.0f,int ricSPSize=15,int ricSLICType=100,bool use_post_proc=true,float fgsLambda=500.0f,float fgsSigma=1.5f,bool use_variational_refinement=false)
```

Комментарий исходника

```
@param rlofParam see optflow::RLOFOpticalFlowParameter
   @param forwardBackwardThreshold see setForwardBackward
   @param gridStep see setGridStep
   @param interp_type see setInterpolation
   @param epicK see setEPICK
   @param epicSigma see setEPICSigma
   @param epicLambda see setEPICLambda
   @param ricSPSize see setRICSPSize
   @param ricSLICType see setRICSLICType
   @param use_post_proc see setUsePostProc
   @param fgsLambda see setFgsLambda
   @param fgsSigma see setFgsSigma
   @param use_variational_refinement see setUseVariationalRefinement
```

<a id="sym-715606"></a>

## cv::optflow::SparseRLOFOpticalFlow::setRLOFOpticalFlowParameter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 417 · prototype

```
CV_WRAP void cv::optflow::SparseRLOFOpticalFlow::setRLOFOpticalFlowParameter(Ptr<RLOFOpticalFlowParameter> val)
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715607"></a>

## cv::optflow::SparseRLOFOpticalFlow::getRLOFOpticalFlowParameter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 421 · prototype

```
CV_WRAP Ptr<RLOFOpticalFlowParameter> cv::optflow::SparseRLOFOpticalFlow::getRLOFOpticalFlowParameter() const
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715608"></a>

## cv::optflow::SparseRLOFOpticalFlow::setForwardBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 430 · prototype

```
CV_WRAP void cv::optflow::SparseRLOFOpticalFlow::setForwardBackward(float val)
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715609"></a>

## cv::optflow::SparseRLOFOpticalFlow::getForwardBackward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 434 · prototype

```
CV_WRAP float cv::optflow::SparseRLOFOpticalFlow::getForwardBackward() const
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715610"></a>

## cv::optflow::SparseRLOFOpticalFlow::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 441 · prototype

```
CV_WRAP Ptr<SparseRLOFOpticalFlow> cv::optflow::SparseRLOFOpticalFlow::create(Ptr<RLOFOpticalFlowParameter> rlofParam=Ptr<RLOFOpticalFlowParameter> (),float forwardBackwardThreshold=1.f)
```

Комментарий исходника

```
@param rlofParam see setRLOFOpticalFlowParameter
   @param forwardBackwardThreshold see setForwardBackward
```

<a id="sym-715611"></a>

## cv::optflow::calcOpticalFlowDenseRLOF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 501 · prototype

```
CV_EXPORTS_W void cv::optflow::calcOpticalFlowDenseRLOF(InputArray I0,InputArray I1,InputOutputArray flow,Ptr<RLOFOpticalFlowParameter> rlofParam=Ptr<RLOFOpticalFlowParameter> (),float forwardBackwardThreshold=0,Size gridStep=Size (6,6),InterpolationType interp_type=InterpolationType::INTERP_EPIC,int epicK=128,float epicSigma=0.05f,float epicLambda=100.f,int ricSPSize=15,int ricSLICType=100,bool use_post_proc=true,float fgsLambda=500.0f,float fgsSigma=1.5f,bool use_variational_refinement=false)
```

Комментарий исходника

```
@brief Fast dense optical flow computation based on robust local optical flow (RLOF) algorithms and sparse-to-dense interpolation scheme.

The RLOF is a fast local optical flow approach described in @cite Senst2012 @cite Senst2013 @cite Senst2014
and @cite Senst2016 similar to the pyramidal iterative Lucas-Kanade method as
proposed by @cite Bouguet00. More details and experiments can be found in the following thesis @cite Senst2019.
The implementation is derived from optflow::calcOpticalFlowPyrLK().

The sparse-to-dense interpolation scheme allows for fast computation of dense optical flow using RLOF (see @cite Geistert2016).
For this scheme the following steps are applied:
-# motion vector seeded at a regular sampled grid are computed. The sparsity of this grid can be configured with setGridStep
-# (optinally) errornous motion vectors are filter based on the forward backward confidence. The threshold can be configured
with setForwardBackward. The filter is only applied if the threshold >0 but than the runtime is doubled due to the estimation
of the backward flow.
-# Vector field interpolation is applied to the motion vector set to obtain a dense vector field.

@param I0 first 8-bit input image. If The cross-based RLOF is used (by selecting optflow::RLOFOpticalFlowParameter::supportRegionType
= SupportRegionType::SR_CROSS) image has to be a 8-bit 3 channel image.
@param I1 second 8-bit input image. If The cross-based RLOF is used (by selecting optflow::RLOFOpticalFlowParameter::supportRegionType
= SupportRegionType::SR_CROSS) image has to be a 8-bit 3 channel image.
@param flow computed flow image that has the same size as I0 and type CV_32FC2.
@param rlofParam see optflow::RLOFOpticalFlowParameter
@param forwardBackwardThreshold Threshold for the forward backward confidence check.
For each grid point \f$ \mathbf{x} \f$ a motion vector \f$ d_{I0,I1}(\mathbf{x}) \f$ is computed.
If the forward backward error \f[ EP_{FB} = || d_{I0,I1} + d_{I1,I0} || \f]
is larger than threshold given by this function then the motion vector will not be used by the following
vector field interpolation. \f$ d_{I1,I0} \f$ denotes the backward flow. Note, the forward backward test
   will only be applied if the threshold > 0. This may results into a doubled runtime for the motion estimation.
@param gridStep Size of the grid to spawn the motion vectors. For each grid point a motion vector is computed.
Some motion vectors will be removed due to the forwatd backward threshold (if set >0). The rest will be the
base of the vector field interpolation.
@param interp_type interpolation method used to compute the dense optical flow. Two interpolation algorithms are
supported:
- **INTERP_GEO** applies the fast geodesic interpolation, see @cite Geistert2016.
- **INTERP_EPIC_RESIDUAL** applies the edge-preserving interpolation, see @cite Revaud2015,Geistert2016.
@param epicK see ximgproc::EdgeAwareInterpolator sets the respective parameter.
@param epicSigma see ximgproc::EdgeAwareInterpolator sets the respective parameter.
@param epicLambda see ximgproc::EdgeAwareInterpolator sets the respective parameter.
@param ricSPSize  see ximgproc::RICInterpolator sets the respective parameter.
@param ricSLICType see ximgproc::RICInterpolator sets the respective parameter.
@param use_post_proc enables ximgproc::fastGlobalSmootherFilter() parameter.
@param fgsLambda sets the respective ximgproc::fastGlobalSmootherFilter() parameter.
@param fgsSigma sets the respective ximgproc::fastGlobalSmootherFilter() parameter.
@param use_variational_refinement enables VariationalRefinement

Parameters have been described in @cite Senst2012, @cite Senst2013, @cite Senst2014, @cite Senst2016.
For the RLOF configuration see optflow::RLOFOpticalFlowParameter for further details.
@note If the grid size is set to (1,1) and the forward backward threshold <= 0 that the dense optical flow field is purely
computed with the RLOF.

@note SIMD parallelization is only available when compiling with SSE4.1.
@note Note that in output, if no correspondences are found between \a I0 and \a I1, the \a flow is set to 0.

@sa optflow::DenseRLOFOpticalFlow, optflow::RLOFOpticalFlowParameter
```

<a id="sym-715612"></a>

## cv::optflow::calcOpticalFlowSparseRLOF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 538 · prototype

```
CV_EXPORTS_W void cv::optflow::calcOpticalFlowSparseRLOF(InputArray prevImg,InputArray nextImg,InputArray prevPts,InputOutputArray nextPts,OutputArray status,OutputArray err,Ptr<RLOFOpticalFlowParameter> rlofParam=Ptr<RLOFOpticalFlowParameter> (),float forwardBackwardThreshold=0)
```

Комментарий исходника

```
@brief Calculates fast optical flow for a sparse feature set using the robust local optical flow (RLOF) similar
to optflow::calcOpticalFlowPyrLK().

The RLOF is a fast local optical flow approach described in @cite Senst2012 @cite Senst2013 @cite Senst2014
and @cite Senst2016 similar to the pyramidal iterative Lucas-Kanade method as
proposed by @cite Bouguet00. More details and experiments can be found in the following thesis @cite Senst2019.
The implementation is derived from optflow::calcOpticalFlowPyrLK().

@param prevImg first 8-bit input image. If The cross-based RLOF is used (by selecting optflow::RLOFOpticalFlowParameter::supportRegionType
= SupportRegionType::SR_CROSS) image has to be a 8-bit 3 channel image.
@param nextImg second 8-bit input image. If The cross-based RLOF is used (by selecting optflow::RLOFOpticalFlowParameter::supportRegionType
= SupportRegionType::SR_CROSS) image has to be a 8-bit 3 channel image.
@param prevPts vector of 2D points for which the flow needs to be found; point coordinates must be single-precision
floating-point numbers.
@param nextPts output vector of 2D points (with single-precision floating-point coordinates) containing the calculated
new positions of input features in the second image; when optflow::RLOFOpticalFlowParameter::useInitialFlow variable is true  the vector must
have the same size as in the input and contain the initialization point correspondences.
@param status output status vector (of unsigned chars); each element of the vector is set to 1 if the flow for the
corresponding features has passed the forward backward check.
@param err output vector of errors; each element of the vector is set to the forward backward error for the corresponding feature.
@param rlofParam see optflow::RLOFOpticalFlowParameter
@param forwardBackwardThreshold Threshold for the forward backward confidence check. If forewardBackwardThreshold <=0 the forward

@note SIMD parallelization is only available when compiling with SSE4.1.

Parameters have been described in @cite Senst2012, @cite Senst2013, @cite Senst2014 and @cite Senst2016.
For the RLOF configuration see optflow::RLOFOpticalFlowParameter for further details.
```

<a id="sym-715613"></a>

## cv::optflow::createOptFlow_DenseRLOF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 545 · prototype

```
CV_EXPORTS_W Ptr<DenseOpticalFlow> cv::optflow::createOptFlow_DenseRLOF()
```

Комментарий исходника

```
! Additional interface to the Dense RLOF algorithm - optflow::calcOpticalFlowDenseRLOF()
```

<a id="sym-715614"></a>

## cv::optflow::createOptFlow_SparseRLOF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/rlofflow.hpp, строка 548 · prototype

```
CV_EXPORTS_W Ptr<SparseOpticalFlow> cv::optflow::createOptFlow_SparseRLOF()
```

Комментарий исходника

```
! Additional interface to the Sparse RLOF algorithm - optflow::calcOpticalFlowSparseRLOF()
```

<a id="sym-715615"></a>

## cv::optflow::GPCPatchDescriptor::dot

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 70 · prototype

```
double cv::optflow::GPCPatchDescriptor::dot(const Vec<double,nFeatures> & coef) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715616"></a>

## cv::optflow::GPCPatchDescriptor::markAsSeparated

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 72 · function

```
void cv::optflow::GPCPatchDescriptor::markAsSeparated()
```

AST · строки 72–72

```
72 Записывает в feature[0] значение std::numeric_limits< double >::quiet_NaN()
```

<a id="sym-715617"></a>

## cv::optflow::GPCPatchDescriptor::isSeparated

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 74 · function

```
bool cv::optflow::GPCPatchDescriptor::isSeparated() const
```

AST · строки 74–74

```
74 Возвращает cvIsNaN( feature[0] ) != 0
```

<a id="sym-715618"></a>

## cv::optflow::GPCPatchSample::getDirections

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 83 · prototype

```
void cv::optflow::GPCPatchSample::getDirections(bool & refdir,bool & posdir,bool & negdir,const Vec<double,GPCPatchDescriptor::nFeatures> & coef,double rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715619"></a>

## cv::optflow::GPCTrainingSamples::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 108 · prototype

```
Ptr<GPCTrainingSamples> cv::optflow::GPCTrainingSamples::create(const std::vector<String> & imagesFrom,const std::vector<String> & imagesTo,const std::vector<String> & gt,int descriptorType)
```

Комментарий исходника

```
@brief This function can be used to extract samples from a pair of images and a ground truth flow.
Sizes of all the provided vectors must be equal.
```

<a id="sym-715620"></a>

## cv::optflow::GPCTrainingSamples::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 111 · prototype

```
Ptr<GPCTrainingSamples> cv::optflow::GPCTrainingSamples::create(InputArrayOfArrays imagesFrom,InputArrayOfArrays imagesTo,InputArrayOfArrays gt,int descriptorType)
```

Реализация для этой записи пока не установлена.

<a id="sym-715621"></a>

## cv::optflow::GPCTrainingSamples::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 114 · function

```
size_t cv::optflow::GPCTrainingSamples::size() const
```

Возвращает результат samples.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает samples.size()
```

<a id="sym-715622"></a>

## cv::optflow::GPCTrainingSamples::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 116 · function

```
int cv::optflow::GPCTrainingSamples::type() const
```

AST · строки 116–116

```
116 Возвращает descriptorType
```

<a id="sym-715623"></a>

## cv::optflow::GPCTrainingSamples::operator GPCSamplesVector&

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 118 · function

```
cv::optflow::GPCTrainingSamples::operator GPCSamplesVector&()
```

Границы Ctags · строки 118–118

```
118 Возвращает samples
```

<a id="sym-715624"></a>

## cv::optflow::GPCTrainingParams::GPCTrainingParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 130 · function

```
cv::optflow::GPCTrainingParams::GPCTrainingParams(unsigned _maxTreeDepth=20,int _minNumberOfSamples=3,GPCDescType _descriptorType=GPC_DESCRIPTOR_DCT,bool _printProgress=true)
```

AST · строки 130–136

```
132 Инициализирует — : maxTreeDepth( _maxTreeDepth ), minNumberOfSamples( _minNumberOfSamples ), descriptorType( _descriptorType ), printProgress( _printProgress )
135 Вызывает CV_Assert( check() )
```

<a id="sym-715625"></a>

## cv::optflow::GPCTrainingParams::check

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 138 · function

```
bool cv::optflow::GPCTrainingParams::check() const
```

AST · строки 138–138

```
138 Возвращает maxTreeDepth > 1 && minNumberOfSamples > 1
```

<a id="sym-715626"></a>

## cv::optflow::GPCMatchingParams::GPCMatchingParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 147 · function

```
cv::optflow::GPCMatchingParams::GPCMatchingParams(bool _useOpenCL=false)
```

AST · строки 147–147

```
147 Инициализирует — : useOpenCL( _useOpenCL )
147 Пустое тело функции.
```

<a id="sym-715627"></a>

## cv::optflow::GPCMatchingParams::GPCMatchingParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 149 · function

```
cv::optflow::GPCMatchingParams::GPCMatchingParams(const GPCMatchingParams & params)
```

AST · строки 149–149

```
149 Инициализирует — : useOpenCL( params.useOpenCL )
149 Пустое тело функции.
```

<a id="sym-715628"></a>

## cv::optflow::GPCTree::Node::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 164 · function

```
bool cv::optflow::GPCTree::Node::operator ==(const Node & n) const
```

AST · строки 164–164

```
164 Возвращает coef == n.coef && rhs == n.rhs && left == n.left && right == n.right
```

<a id="sym-715629"></a>

## cv::optflow::GPCTree::trainNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 173 · prototype

```
bool cv::optflow::GPCTree::trainNode(size_t nodeId,SIter begin,SIter end,unsigned depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-715630"></a>

## cv::optflow::GPCTree::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 176 · prototype

```
void cv::optflow::GPCTree::train(GPCTrainingSamples & samples,const GPCTrainingParams params=GPCTrainingParams ())
```

Реализация для этой записи пока не установлена.

<a id="sym-715631"></a>

## cv::optflow::GPCTree::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 178 · prototype

```
void cv::optflow::GPCTree::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715632"></a>

## cv::optflow::GPCTree::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 180 · prototype

```
void cv::optflow::GPCTree::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-715633"></a>

## cv::optflow::GPCTree::findLeafForPatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 182 · prototype

```
unsigned cv::optflow::GPCTree::findLeafForPatch(const GPCPatchDescriptor & descr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715634"></a>

## cv::optflow::GPCTree::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 184 · function

```
Ptr<GPCTree> cv::optflow::GPCTree::create()
```

AST · строки 184–184

```
184 Возвращает makePtr< GPCTree >()
```

<a id="sym-715635"></a>

## cv::optflow::GPCTree::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 186 · function

```
bool cv::optflow::GPCTree::operator ==(const GPCTree & t) const
```

Результат определяет оператор == для левого операнда nodes и правого операнда t.nodes.

AST · строки 186–186

```
186 Возвращает nodes == t.nodes
```

<a id="sym-715636"></a>

## cv::optflow::GPCTree::getDescriptorType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 188 · function

```
int cv::optflow::GPCTree::getDescriptorType() const
```

AST · строки 188–188

```
188 Возвращает params.descriptorType
```

<a id="sym-715637"></a>

## cv::optflow::GPCForest::Trail::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 199 · function

```
bool cv::optflow::GPCForest::Trail::operator ==(const Trail & trail) const
```

AST · строки 199–199

```
199 Возвращает memcmp( leaf, trail.leaf, sizeof( leaf ) ) == 0
```

<a id="sym-715638"></a>

## cv::optflow::GPCForest::Trail::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 201 · function

```
bool cv::optflow::GPCForest::Trail::operator <(const Trail & trail) const
```

AST · строки 201–207

```
203 Цикл — for ( int i = 0; i < T - 1; ++i )
204   Если ( leaf[i] != trail.leaf[i] )
205     Возвращает leaf[i] < trail.leaf[i]
206 Возвращает leaf[T - 1] < trail.leaf[T - 1]
```

<a id="sym-715639"></a>

## cv::optflow::GPCForest::ParallelTrailsFilling::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 217 · prototype

```
ParallelTrailsFilling & cv::optflow::GPCForest::ParallelTrailsFilling::operator =(const ParallelTrailsFilling &)
```

Реализация для этой записи пока не установлена.

<a id="sym-715640"></a>

## cv::optflow::GPCForest::ParallelTrailsFilling::ParallelTrailsFilling

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 220 · function

```
cv::optflow::GPCForest::ParallelTrailsFilling::ParallelTrailsFilling(const GPCForest * _forest,const std::vector<GPCPatchDescriptor> * _descr,std::vector<Trail> * _trails)
```

AST · строки 220–221

```
221 Инициализирует — : forest( _forest ), descr( _descr ), trails( _trails )
221 Пустое тело функции.
```

<a id="sym-715641"></a>

## cv::optflow::GPCForest::ParallelTrailsFilling::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 223 · function

```
void cv::optflow::GPCForest::ParallelTrailsFilling::operator ()(const Range & range) const
```

AST · строки 223–228

```
225 Цикл — for ( int t = range.start; t < range.end; ++t )
226   Цикл — for ( size_t i = 0; i < descr->size(); ++i )
227     Записывает в trails->at( i ).leaf[t] значение forest->tree[t].findLeafForPatch( descr->at( i ) )
```

<a id="sym-715642"></a>

## cv::optflow::GPCForest::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 237 · function

```
void cv::optflow::GPCForest::train(GPCTrainingSamples & samples,const GPCTrainingParams params=GPCTrainingParams ())
```

AST · строки 237–241

```
239 Цикл — for ( int i = 0; i < T; ++i )
240   Вызывает tree[i].train( samples, params )
```

<a id="sym-715643"></a>

## cv::optflow::GPCForest::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 246 · function

```
void cv::optflow::GPCForest::train(const std::vector<String> & imagesFrom,const std::vector<String> & imagesTo,const std::vector<String> & gt,const GPCTrainingParams params=GPCTrainingParams ())
```

AST · строки 246–255

```
249 Цикл — for ( int i = 0; i < T; ++i )
251   Объявляет — Ptr< GPCTrainingSamples > samples = GPCTrainingSamples::create( imagesFrom, imagesTo, gt, params.descriptorType );
253   Вызывает tree[i].train( *samples, params )
```

<a id="sym-715644"></a>

## cv::optflow::GPCForest::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 257 · function

```
void cv::optflow::GPCForest::train(InputArrayOfArrays imagesFrom,InputArrayOfArrays imagesTo,InputArrayOfArrays gt,const GPCTrainingParams params=GPCTrainingParams ())
```

AST · строки 257–266

```
260 Цикл — for ( int i = 0; i < T; ++i )
262   Объявляет — Ptr< GPCTrainingSamples > samples = GPCTrainingSamples::create( imagesFrom, imagesTo, gt, params.descriptorType );
264   Вызывает tree[i].train( *samples, params )
```

<a id="sym-715645"></a>

## cv::optflow::GPCForest::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 268 · function

```
void cv::optflow::GPCForest::write(FileStorage & fs) const
```

AST · строки 268–279

```
270 Операция — fs << "ntrees" << T << "trees" << "["
272 Цикл — for ( int i = 0; i < T; ++i )
274   Операция — fs << "{"
275   Вызывает tree[i].write( fs )
276   Операция — fs << "}"
278 Операция — fs << "]"
```

<a id="sym-715646"></a>

## cv::optflow::GPCForest::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 281 · function

```
void cv::optflow::GPCForest::read(const FileNode & fn)
```

AST · строки 281–287

```
283 Вызывает CV_Assert( T <= (int)fn["ntrees"] )
284 Объявляет — FileNodeIterator it = fn["trees"].begin();
285 Цикл — for ( int i = 0; i < T; ++i, ++it )
286   Вызывает tree[i].read( *it )
```

<a id="sym-715647"></a>

## cv::optflow::GPCForest::findCorrespondences

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 295 · prototype

```
void cv::optflow::GPCForest::findCorrespondences(InputArray imgFrom,InputArray imgTo,std::vector<std::pair<Point2i,Point2i>> & corr,const GPCMatchingParams params=GPCMatchingParams ()) const
```

[Разбор связанной реализации](symbols-0716.md#sym-715652)

Комментарий исходника

```
@brief Find correspondences between two images.
@param[in] imgFrom First image in a sequence.
@param[in] imgTo Second image in a sequence.
@param[out] corr Output vector with pairs of corresponding points.
@param[in] params Additional matching parameters for fine-tuning.
```

<a id="sym-715648"></a>

## cv::optflow::GPCForest::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 298 · function

```
Ptr<GPCForest> cv::optflow::GPCForest::create()
```

AST · строки 298–298

```
298 Возвращает makePtr< GPCForest >()
```

<a id="sym-715649"></a>

## cv::optflow::GPCDetails::dropOutliers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 304 · prototype

```
void cv::optflow::GPCDetails::dropOutliers(std::vector<std::pair<Point2i,Point2i>> & corr)
```

Реализация для этой записи пока не установлена.

<a id="sym-715650"></a>

## cv::optflow::GPCDetails::getAllDescriptorsForImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 306 · prototype

```
void cv::optflow::GPCDetails::getAllDescriptorsForImage(const Mat * imgCh,std::vector<GPCPatchDescriptor> & descr,const GPCMatchingParams & mp,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-715651"></a>

## cv::optflow::GPCDetails::getCoordinatesFromIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 309 · prototype

```
void cv::optflow::GPCDetails::getCoordinatesFromIndex(size_t index,Size sz,int & x,int & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-715652"></a>

## cv::optflow::GPCForest::findCorrespondences

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 313 · function

```
void cv::optflow::GPCForest::findCorrespondences(InputArray imgFrom,InputArray imgTo,std::vector<std::pair<Point2i,Point2i>> & corr,const GPCMatchingParams params) const
```

AST · строки 313–361

```
316 Вызывает CV_Assert( imgFrom.channels() == 3 )
317 Вызывает CV_Assert( imgTo.channels() == 3 )
319 Объявляет — Mat from, to;
320 Вызывает imgFrom.getMat().convertTo( from, CV_32FC3 )
321 Вызывает imgTo.getMat().convertTo( to, CV_32FC3 )
322 Вызывает cvtColor( from, from, COLOR_BGR2YCrCb )
323 Вызывает cvtColor( to, to, COLOR_BGR2YCrCb )
325 Объявляет — Mat fromCh[3], toCh[3];
326 Вызывает split( from, fromCh )
327 Вызывает split( to, toCh )
329 Объявляет — std::vector< GPCPatchDescriptor > descr;
330 Вызывает GPCDetails::getAllDescriptorsForImage( fromCh, descr, params, tree[0].getDescriptorType() )
331 Объявляет — std::vector< Trail > trailsFrom( descr.size() ), trailsTo( descr.size() );
333 Цикл — for ( size_t i = 0; i < descr.size(); ++i )
334   Вызывает GPCDetails::getCoordinatesFromIndex( i, from.size(), trailsFrom[i].coord.x, trailsFrom[i].coord.y )
335 Вызывает parallel_for_( Range( 0, T ), ParallelTrailsFilling( this, &descr, &trailsFrom ) )
337 Вызывает descr.clear()
338 Вызывает GPCDetails::getAllDescriptorsForImage( toCh, descr, params, tree[0].getDescriptorType() )
340 Цикл — for ( size_t i = 0; i < descr.size(); ++i )
341   Вызывает GPCDetails::getCoordinatesFromIndex( i, to.size(), trailsTo[i].coord.x, trailsTo[i].coord.y )
342 Вызывает parallel_for_( Range( 0, T ), ParallelTrailsFilling( this, &descr, &trailsTo ) )
344 Вызывает std::sort( trailsFrom.begin(), trailsFrom.end() )
345 Вызывает std::sort( trailsTo.begin(), trailsTo.end() )
347 Цикл — for ( size_t i = 0; i < trailsFrom.size(); ++i )
349   Объявляет — bool uniq = true;
350   Цикл с условием — while ( i + 1 < trailsFrom.size() && trailsFrom[i] == trailsFrom[i + 1] )
351     Операция — ++i, uniq = false
352   Если ( uniq )
354     Объявляет — typename std::vector< Trail >::const_iterator lb = std::lower_bound( trailsTo.begin(), trailsTo.end(), trailsFrom[i] );
355     Если ( lb != trailsTo.end() && *lb == trailsFrom[i] && ( ( lb + 1 ) == trailsTo.end() || !( *lb == *( lb + 1 ) ) ) )
356       Вызывает corr.push_back( std::make_pair( trailsFrom[i].coord, lb->coord ) )
360 Вызывает GPCDetails::dropOutliers( corr )
```

<a id="sym-715653"></a>

## cv::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 367 · prototype

```
CV_EXPORTS void cv::write(FileStorage & fs,const String & name,const optflow::GPCTree::Node & node)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1225](symbols-0711.md#sym-710219)

<a id="sym-715654"></a>

## cv::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/optflow/sparse_matching_gpc.hpp, строка 369 · prototype

```
CV_EXPORTS void cv::read(const FileNode & fn,optflow::GPCTree::Node & node,optflow::GPCTree::Node)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1257](symbols-0711.md#sym-710222) · [строка 1281](symbols-0711.md#sym-710224) · [строка 1307](symbols-0711.md#sym-710227) · [строка 1312](symbols-0711.md#sym-710228)

<a id="sym-715655"></a>

## cv::phase_unwrapping::HistogramPhaseUnwrapping::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/phase_unwrapping/histogramphaseunwrapping.hpp, строка 80 · prototype

```
CV_WRAP cv::phase_unwrapping::HistogramPhaseUnwrapping::Params::Params()
```

Реализация для этой записи пока не установлена.

<a id="sym-715656"></a>

## cv::phase_unwrapping::HistogramPhaseUnwrapping::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/phase_unwrapping/histogramphaseunwrapping.hpp, строка 93 · prototype

```
CV_WRAP Ptr<HistogramPhaseUnwrapping> cv::phase_unwrapping::HistogramPhaseUnwrapping::create(const HistogramPhaseUnwrapping::Params & parameters=HistogramPhaseUnwrapping::Params ())
```

Реализация для этой записи пока не установлена.

<a id="sym-715657"></a>

## cv::phase_unwrapping::HistogramPhaseUnwrapping::getInverseReliabilityMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/phase_unwrapping/histogramphaseunwrapping.hpp, строка 102 · prototype

```
CV_WRAP void cv::phase_unwrapping::HistogramPhaseUnwrapping::getInverseReliabilityMap(OutputArray reliabilityMap)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715658"></a>

## cv::phase_unwrapping::PhaseUnwrapping::unwrapPhaseMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/phase_unwrapping/phase_unwrapping.hpp, строка 66 · prototype

```
CV_WRAP void cv::phase_unwrapping::PhaseUnwrapping::unwrapPhaseMap(InputArray wrappedPhaseMap,OutputArray unwrappedPhaseMap,InputArray shadowMask=noArray ())
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715659"></a>

## cv::inpaint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 120 · prototype

```
CV_EXPORTS_W void cv::inpaint(InputArray src,InputArray inpaintMask,OutputArray dst,double inpaintRadius,int flags)
```

Комментарий исходника

```
@brief Restores the selected region in an image using the region neighborhood.

@param src Input 8-bit, 16-bit unsigned or 32-bit float 1-channel or 8-bit 3-channel image.
@param inpaintMask Inpainting mask, 8-bit 1-channel image. Non-zero pixels indicate the area that
needs to be inpainted.
@param dst Output image with the same size and type as src .
@param inpaintRadius Radius of a circular neighborhood of each point inpainted that is considered
by the algorithm.
@param flags Inpainting method that could be cv::INPAINT_NS or cv::INPAINT_TELEA

The function reconstructs the selected image area from the pixel near the area boundary. The
function may be used to remove dust and scratches from a scanned photo, or to remove undesirable
objects from still images or video. See <http://en.wikipedia.org/wiki/Inpainting> for more details.

@note
-   An example using the inpainting technique can be found at
opencv_source_code/samples/cpp/inpaint.cpp
-   (Python) An example using the inpainting technique can be found at
opencv_source_code/samples/python/inpaint.py
```

<a id="sym-715660"></a>

## cv::fastNlMeansDenoising

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 148 · prototype

```
CV_EXPORTS_W void cv::fastNlMeansDenoising(InputArray src,OutputArray dst,float h=3,int templateWindowSize=7,int searchWindowSize=21)
```

Комментарий исходника

```
@brief Perform image denoising using Non-local Means Denoising algorithm
<http://www.ipol.im/pub/algo/bcm_non_local_means_denoising/> with several computational
optimizations. Noise expected to be a gaussian white noise

@param src Input 8-bit 1-channel, 2-channel, 3-channel or 4-channel image.
@param dst Output image with the same size and type as src .
@param templateWindowSize Size in pixels of the template patch that is used to compute weights.
Should be odd. Recommended value 7 pixels
@param searchWindowSize Size in pixels of the window that is used to compute weighted average for
given pixel. Should be odd. Affect performance linearly: greater searchWindowsSize - greater
denoising time. Recommended value 21 pixels
@param h Parameter regulating filter strength. Big h value perfectly removes noise but also
removes image details, smaller h value preserves details but also preserves some noise

This function expected to be applied to grayscale images. For colored images look at
fastNlMeansDenoisingColored. Advanced usage of this functions can be manual denoising of colored
image in different colorspaces. Such approach is used in fastNlMeansDenoisingColored by converting
image to CIELAB colorspace and then separately denoise L and AB components with different h
parameter.
```

<a id="sym-715661"></a>

## cv::fastNlMeansDenoising

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 175 · prototype

```
CV_EXPORTS_W void cv::fastNlMeansDenoising(InputArray src,OutputArray dst,const std::vector<float> & h,int templateWindowSize=7,int searchWindowSize=21,int normType=NORM_L2)
```

Комментарий исходника

```
@brief Perform image denoising using Non-local Means Denoising algorithm
<http://www.ipol.im/pub/algo/bcm_non_local_means_denoising/> with several computational
optimizations. Noise expected to be a gaussian white noise

@param src Input 8-bit or 16-bit (only with NORM_L1) 1-channel,
2-channel, 3-channel or 4-channel image.
@param dst Output image with the same size and type as src .
@param templateWindowSize Size in pixels of the template patch that is used to compute weights.
Should be odd. Recommended value 7 pixels
@param searchWindowSize Size in pixels of the window that is used to compute weighted average for
given pixel. Should be odd. Affect performance linearly: greater searchWindowsSize - greater
denoising time. Recommended value 21 pixels
@param h Array of parameters regulating filter strength, either one
parameter applied to all channels or one per channel in dst. Big h value
perfectly removes noise but also removes image details, smaller h
value preserves details but also preserves some noise
@param normType Type of norm used for weight calculation. Can be either NORM_L2 or NORM_L1

This function expected to be applied to grayscale images. For colored images look at
fastNlMeansDenoisingColored. Advanced usage of this functions can be manual denoising of colored
image in different colorspaces. Such approach is used in fastNlMeansDenoisingColored by converting
image to CIELAB colorspace and then separately denoise L and AB components with different h
parameter.
```

<a id="sym-715662"></a>

## cv::fastNlMeansDenoisingColored

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 198 · prototype

```
CV_EXPORTS_W void cv::fastNlMeansDenoisingColored(InputArray src,OutputArray dst,float h=3,float hColor=3,int templateWindowSize=7,int searchWindowSize=21)
```

Комментарий исходника

```
@brief Modification of fastNlMeansDenoising function for colored images

@param src Input 8-bit 3-channel image.
@param dst Output image with the same size and type as src .
@param templateWindowSize Size in pixels of the template patch that is used to compute weights.
Should be odd. Recommended value 7 pixels
@param searchWindowSize Size in pixels of the window that is used to compute weighted average for
given pixel. Should be odd. Affect performance linearly: greater searchWindowsSize - greater
denoising time. Recommended value 21 pixels
@param h Parameter regulating filter strength for luminance component. Bigger h value perfectly
removes noise but also removes image details, smaller h value preserves details but also preserves
some noise
@param hColor The same as h but for color components. For most images value equals 10
will be enough to remove colored noise and do not distort colors

The function converts image to CIELAB colorspace and then separately denoise L and AB components
with given h parameters using fastNlMeansDenoising function.
```

<a id="sym-715663"></a>

## cv::fastNlMeansDenoisingMulti

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 225 · prototype

```
CV_EXPORTS_W void cv::fastNlMeansDenoisingMulti(InputArrayOfArrays srcImgs,OutputArray dst,int imgToDenoiseIndex,int temporalWindowSize,float h=3,int templateWindowSize=7,int searchWindowSize=21)
```

Комментарий исходника

```
@brief Modification of fastNlMeansDenoising function for images sequence where consecutive images have been
captured in small period of time. For example video. This version of the function is for grayscale
images or for manual manipulation with colorspaces. For more details see
<http://citeseerx.ist.psu.edu/viewdoc/summary?doi=10.1.1.131.6394>

@param srcImgs Input 8-bit 1-channel, 2-channel, 3-channel or
4-channel images sequence. All images should have the same type and
size.
@param imgToDenoiseIndex Target image to denoise index in srcImgs sequence
@param temporalWindowSize Number of surrounding images to use for target image denoising. Should
be odd. Images from imgToDenoiseIndex - temporalWindowSize / 2 to
imgToDenoiseIndex - temporalWindowSize / 2 from srcImgs will be used to denoise
srcImgs[imgToDenoiseIndex] image.
@param dst Output image with the same size and type as srcImgs images.
@param templateWindowSize Size in pixels of the template patch that is used to compute weights.
Should be odd. Recommended value 7 pixels
@param searchWindowSize Size in pixels of the window that is used to compute weighted average for
given pixel. Should be odd. Affect performance linearly: greater searchWindowsSize - greater
denoising time. Recommended value 21 pixels
@param h Parameter regulating filter strength. Bigger h value
perfectly removes noise but also removes image details, smaller h
value preserves details but also preserves some noise
```

<a id="sym-715664"></a>

## cv::fastNlMeansDenoisingMulti

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 254 · prototype

```
CV_EXPORTS_W void cv::fastNlMeansDenoisingMulti(InputArrayOfArrays srcImgs,OutputArray dst,int imgToDenoiseIndex,int temporalWindowSize,const std::vector<float> & h,int templateWindowSize=7,int searchWindowSize=21,int normType=NORM_L2)
```

Комментарий исходника

```
@brief Modification of fastNlMeansDenoising function for images sequence where consecutive images have been
captured in small period of time. For example video. This version of the function is for grayscale
images or for manual manipulation with colorspaces. For more details see
<http://citeseerx.ist.psu.edu/viewdoc/summary?doi=10.1.1.131.6394>

@param srcImgs Input 8-bit or 16-bit (only with NORM_L1) 1-channel,
2-channel, 3-channel or 4-channel images sequence. All images should
have the same type and size.
@param imgToDenoiseIndex Target image to denoise index in srcImgs sequence
@param temporalWindowSize Number of surrounding images to use for target image denoising. Should
be odd. Images from imgToDenoiseIndex - temporalWindowSize / 2 to
imgToDenoiseIndex - temporalWindowSize / 2 from srcImgs will be used to denoise
srcImgs[imgToDenoiseIndex] image.
@param dst Output image with the same size and type as srcImgs images.
@param templateWindowSize Size in pixels of the template patch that is used to compute weights.
Should be odd. Recommended value 7 pixels
@param searchWindowSize Size in pixels of the window that is used to compute weighted average for
given pixel. Should be odd. Affect performance linearly: greater searchWindowsSize - greater
denoising time. Recommended value 21 pixels
@param h Array of parameters regulating filter strength, either one
parameter applied to all channels or one per channel in dst. Big h value
perfectly removes noise but also removes image details, smaller h
value preserves details but also preserves some noise
@param normType Type of norm used for weight calculation. Can be either NORM_L2 or NORM_L1
```

<a id="sym-715665"></a>

## cv::fastNlMeansDenoisingColoredMulti

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 283 · prototype

```
CV_EXPORTS_W void cv::fastNlMeansDenoisingColoredMulti(InputArrayOfArrays srcImgs,OutputArray dst,int imgToDenoiseIndex,int temporalWindowSize,float h=3,float hColor=3,int templateWindowSize=7,int searchWindowSize=21)
```

Комментарий исходника

```
@brief Modification of fastNlMeansDenoisingMulti function for colored images sequences

@param srcImgs Input 8-bit 3-channel images sequence. All images should have the same type and
size.
@param imgToDenoiseIndex Target image to denoise index in srcImgs sequence
@param temporalWindowSize Number of surrounding images to use for target image denoising. Should
be odd. Images from imgToDenoiseIndex - temporalWindowSize / 2 to
imgToDenoiseIndex - temporalWindowSize / 2 from srcImgs will be used to denoise
srcImgs[imgToDenoiseIndex] image.
@param dst Output image with the same size and type as srcImgs images.
@param templateWindowSize Size in pixels of the template patch that is used to compute weights.
Should be odd. Recommended value 7 pixels
@param searchWindowSize Size in pixels of the window that is used to compute weighted average for
given pixel. Should be odd. Affect performance linearly: greater searchWindowsSize - greater
denoising time. Recommended value 21 pixels
@param h Parameter regulating filter strength for luminance component. Bigger h value perfectly
removes noise but also removes image details, smaller h value preserves details but also preserves
some noise.
@param hColor The same as h but for color components.

The function converts images to CIELAB colorspace and then separately denoise L and AB components
with given h parameters using fastNlMeansDenoisingMulti function.
```

<a id="sym-715666"></a>

## cv::denoise_TVL1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 325 · prototype

```
CV_EXPORTS_W void cv::denoise_TVL1(const std::vector<Mat> & observations,Mat & result,double lambda=1.0,int niters=30)
```

Комментарий исходника

```
@brief Primal-dual algorithm is an algorithm for solving special types of variational problems (that is,
finding a function to minimize some functional). As the image denoising, in particular, may be seen
as the variational problem, primal-dual algorithm then can be used to perform denoising and this is
exactly what is implemented.

It should be noted, that this implementation was taken from the July 2013 blog entry
@cite MA13 , which also contained (slightly more general) ready-to-use source code on Python.
Subsequently, that code was rewritten on C++ with the usage of openCV by Vadim Pisarevsky at the end
of July 2013 and finally it was slightly adapted by later authors.

Although the thorough discussion and justification of the algorithm involved may be found in
@cite ChambolleEtAl, it might make sense to skim over it here, following @cite MA13 . To begin
with, we consider the 1-byte gray-level images as the functions from the rectangular domain of
pixels (it may be seen as set
\f$\left\{(x,y)\in\mathbb{N}\times\mathbb{N}\mid 1\leq x\leq n,\;1\leq y\leq m\right\}\f$ for some
\f$m,\;n\in\mathbb{N}\f$) into \f$\{0,1,\dots,255\}\f$. We shall denote the noised images as \f$f_i\f$ and with
this view, given some image \f$x\f$ of the same size, we may measure how bad it is by the formula

\f[\left\|\left\|\nabla x\right\|\right\| + \lambda\sum_i\left\|\left\|x-f_i\right\|\right\|\f]

\f$\|\|\cdot\|\|\f$ here denotes \f$L_2\f$-norm and as you see, the first addend states that we want our
image to be smooth (ideally, having zero gradient, thus being constant) and the second states that
we want our result to be close to the observations we've got. If we treat \f$x\f$ as a function, this is
exactly the functional what we seek to minimize and here the Primal-Dual algorithm comes into play.

@param observations This array should contain one or more noised versions of the image that is to
be restored.
@param result Here the denoised image will be stored. There is no need to do pre-allocation of
storage space, as it will be automatically allocated, if necessary.
@param lambda Corresponds to \f$\lambda\f$ in the formulas above. As it is enlarged, the smooth
(blurred) images are treated more favorably than detailed (but maybe more noised) ones. Roughly
speaking, as it becomes smaller, the result will be more blur but more sever outliers will be
removed.
@param niters Number of iterations that the algorithm will run. Of course, as more iterations as
better, but it is hard to quantitatively refine this statement, so just use the default and
increase it if the results are poor.
```

<a id="sym-715667"></a>

## cv::Tonemap::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 344 · prototype

```
CV_WRAP void cv::Tonemap::process(InputArray src,OutputArray dst)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715668"></a>

## cv::Tonemap::getGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 346 · prototype

```
CV_WRAP float cv::Tonemap::getGamma() const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715669"></a>

## cv::Tonemap::setGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 347 · prototype

```
CV_WRAP void cv::Tonemap::setGamma(float gamma)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715670"></a>

## cv::createTonemap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 356 · prototype

```
CV_EXPORTS_W Ptr<Tonemap> cv::createTonemap(float gamma=1.0f)
```

Комментарий исходника

```
@brief Creates simple linear mapper with gamma correction

@param gamma positive value for gamma correction. Gamma value of 1.0 implies no correction, gamma
equal to 2.2f is suitable for most displays.
Generally gamma \> 1 brightens the image and gamma \< 1 darkens it.
```

<a id="sym-715671"></a>

## cv::TonemapDrago::getSaturation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 372 · prototype

```
CV_WRAP float cv::TonemapDrago::getSaturation() const
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715672"></a>

## cv::TonemapDrago::setSaturation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 373 · prototype

```
CV_WRAP void cv::TonemapDrago::setSaturation(float saturation)
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715673"></a>

## cv::TonemapDrago::getBias

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 375 · prototype

```
CV_WRAP float cv::TonemapDrago::getBias() const
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715674"></a>

## cv::TonemapDrago::setBias

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 376 · prototype

```
CV_WRAP void cv::TonemapDrago::setBias(float bias)
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715675"></a>

## cv::createTonemapDrago

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 387 · prototype

```
CV_EXPORTS_W Ptr<TonemapDrago> cv::createTonemapDrago(float gamma=1.0f,float saturation=1.0f,float bias=0.85f)
```

Комментарий исходника

```
@brief Creates TonemapDrago object

@param gamma gamma value for gamma correction. See createTonemap
@param saturation positive saturation enhancement value. 1.0 preserves saturation, values greater
than 1 increase saturation and values less than 1 decrease it.
@param bias value for bias function in [0, 1] range. Values from 0.7 to 0.9 usually give best
results, default value is 0.85.
```

<a id="sym-715676"></a>

## cv::TonemapReinhard::getIntensity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 400 · prototype

```
CV_WRAP float cv::TonemapReinhard::getIntensity() const
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715677"></a>

## cv::TonemapReinhard::setIntensity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 401 · prototype

```
CV_WRAP void cv::TonemapReinhard::setIntensity(float intensity)
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715678"></a>

## cv::TonemapReinhard::getLightAdaptation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 403 · prototype

```
CV_WRAP float cv::TonemapReinhard::getLightAdaptation() const
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715679"></a>

## cv::TonemapReinhard::setLightAdaptation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 404 · prototype

```
CV_WRAP void cv::TonemapReinhard::setLightAdaptation(float light_adapt)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715680"></a>

## cv::TonemapReinhard::getColorAdaptation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 406 · prototype

```
CV_WRAP float cv::TonemapReinhard::getColorAdaptation() const
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715681"></a>

## cv::TonemapReinhard::setColorAdaptation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 407 · prototype

```
CV_WRAP void cv::TonemapReinhard::setColorAdaptation(float color_adapt)
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715682"></a>

## cv::createTonemapReinhard

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 420 · prototype

```
CV_EXPORTS_W Ptr<TonemapReinhard> cv::createTonemapReinhard(float gamma=1.0f,float intensity=0.0f,float light_adapt=1.0f,float color_adapt=0.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-715683"></a>

## cv::TonemapMantiuk::getScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 431 · prototype

```
CV_WRAP float cv::TonemapMantiuk::getScale() const
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715684"></a>

## cv::TonemapMantiuk::setScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 432 · prototype

```
CV_WRAP void cv::TonemapMantiuk::setScale(float scale)
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715685"></a>

## cv::TonemapMantiuk::getSaturation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 434 · prototype

```
CV_WRAP float cv::TonemapMantiuk::getSaturation() const
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715686"></a>

## cv::TonemapMantiuk::setSaturation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 435 · prototype

```
CV_WRAP void cv::TonemapMantiuk::setSaturation(float saturation)
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715687"></a>

## cv::createTonemapMantiuk

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 446 · prototype

```
CV_EXPORTS_W Ptr<TonemapMantiuk> cv::createTonemapMantiuk(float gamma=1.0f,float scale=0.7f,float saturation=1.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-715688"></a>

## cv::AlignExposures::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 461 · prototype

```
CV_WRAP void cv::AlignExposures::process(InputArrayOfArrays src,std::vector<Mat> & dst,InputArray times,InputArray response)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715689"></a>

## cv::AlignMTB::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 477 · prototype

```
CV_WRAP void cv::AlignMTB::process(InputArrayOfArrays src,std::vector<Mat> & dst,InputArray times,InputArray response)
```

Реализация для этой записи пока не установлена.

<a id="sym-715690"></a>

## cv::AlignMTB::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 485 · prototype

```
CV_WRAP void cv::AlignMTB::process(InputArrayOfArrays src,std::vector<Mat> & dst)
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715691"></a>

## cv::AlignMTB::calculateShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 493 · prototype

```
CV_WRAP Point cv::AlignMTB::calculateShift(InputArray img0,InputArray img1)
```

Явное объявление · строки 493–493

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715692"></a>

## cv::AlignMTB::shiftMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 500 · prototype

```
CV_WRAP void cv::AlignMTB::shiftMat(InputArray src,OutputArray dst,const Point shift)
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715693"></a>

## cv::AlignMTB::computeBitmaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 507 · prototype

```
CV_WRAP void cv::AlignMTB::computeBitmaps(InputArray img,OutputArray tb,OutputArray eb)
```

Явное объявление · строки 507–507

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715694"></a>

## cv::AlignMTB::getMaxBits

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 509 · prototype

```
CV_WRAP int cv::AlignMTB::getMaxBits() const
```

Явное объявление · строки 509–509

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715695"></a>

## cv::AlignMTB::setMaxBits

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 510 · prototype

```
CV_WRAP void cv::AlignMTB::setMaxBits(int max_bits)
```

Явное объявление · строки 510–510

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715696"></a>

## cv::AlignMTB::getExcludeRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 512 · prototype

```
CV_WRAP int cv::AlignMTB::getExcludeRange() const
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715697"></a>

## cv::AlignMTB::setExcludeRange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 513 · prototype

```
CV_WRAP void cv::AlignMTB::setExcludeRange(int exclude_range)
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715698"></a>

## cv::AlignMTB::getCut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 515 · prototype

```
CV_WRAP bool cv::AlignMTB::getCut() const
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715699"></a>

## cv::AlignMTB::setCut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 516 · prototype

```
CV_WRAP void cv::AlignMTB::setCut(bool value)
```

Явное объявление · строки 516–516

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715700"></a>

## cv::createAlignMTB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 527 · prototype

```
CV_EXPORTS_W Ptr<AlignMTB> cv::createAlignMTB(int max_bits=6,int exclude_range=4,bool cut=true)
```

Комментарий исходника

```
@brief Creates AlignMTB object

@param max_bits logarithm to the base 2 of maximal shift in each dimension. Values of 5 and 6 are
usually good enough (31 and 63 pixels shift respectively).
@param exclude_range range for exclusion bitmap that is constructed to suppress noise around the
median value.
@param cut if true cuts images, otherwise fills the new regions with zeros.
```

<a id="sym-715701"></a>

## cv::CalibrateCRF::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 540 · prototype

```
CV_WRAP void cv::CalibrateCRF::process(InputArrayOfArrays src,OutputArray dst,InputArray times)
```

Явное объявление · строки 540–540

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715702"></a>

## cv::CalibrateDebevec::getLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 552 · prototype

```
CV_WRAP float cv::CalibrateDebevec::getLambda() const
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715703"></a>

## cv::CalibrateDebevec::setLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 553 · prototype

```
CV_WRAP void cv::CalibrateDebevec::setLambda(float lambda)
```

Явное объявление · строки 553–553

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715704"></a>

## cv::CalibrateDebevec::getSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 555 · prototype

```
CV_WRAP int cv::CalibrateDebevec::getSamples() const
```

Явное объявление · строки 555–555

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715705"></a>

## cv::CalibrateDebevec::setSamples

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 556 · prototype

```
CV_WRAP void cv::CalibrateDebevec::setSamples(int samples)
```

Явное объявление · строки 556–556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715706"></a>

## cv::CalibrateDebevec::getRandom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 558 · prototype

```
CV_WRAP bool cv::CalibrateDebevec::getRandom() const
```

Явное объявление · строки 558–558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715707"></a>

## cv::CalibrateDebevec::setRandom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 559 · prototype

```
CV_WRAP void cv::CalibrateDebevec::setRandom(bool random)
```

Явное объявление · строки 559–559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715708"></a>

## cv::createCalibrateDebevec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 570 · prototype

```
CV_EXPORTS_W Ptr<CalibrateDebevec> cv::createCalibrateDebevec(int samples=70,float lambda=10.0f,bool random=false)
```

Комментарий исходника

```
@brief Creates CalibrateDebevec object

@param samples number of pixel locations to use
@param lambda smoothness term weight. Greater values produce smoother results, but can alter the
response.
@param random if true sample pixel locations are chosen at random, otherwise they form a
rectangular grid.
```

<a id="sym-715709"></a>

## cv::CalibrateRobertson::getMaxIter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 580 · prototype

```
CV_WRAP int cv::CalibrateRobertson::getMaxIter() const
```

Явное объявление · строки 580–580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715710"></a>

## cv::CalibrateRobertson::setMaxIter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 581 · prototype

```
CV_WRAP void cv::CalibrateRobertson::setMaxIter(int max_iter)
```

Явное объявление · строки 581–581

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715711"></a>

## cv::CalibrateRobertson::getThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 583 · prototype

```
CV_WRAP float cv::CalibrateRobertson::getThreshold() const
```

Явное объявление · строки 583–583

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715712"></a>

## cv::CalibrateRobertson::setThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 584 · prototype

```
CV_WRAP void cv::CalibrateRobertson::setThreshold(float threshold)
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715713"></a>

## cv::CalibrateRobertson::getRadiance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 586 · prototype

```
CV_WRAP Mat cv::CalibrateRobertson::getRadiance() const
```

Явное объявление · строки 586–586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715714"></a>

## cv::createCalibrateRobertson

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 594 · prototype

```
CV_EXPORTS_W Ptr<CalibrateRobertson> cv::createCalibrateRobertson(int max_iter=30,float threshold=0.01f)
```

Комментарий исходника

```
@brief Creates CalibrateRobertson object

@param max_iter maximal number of Gauss-Seidel solver iterations.
@param threshold target difference between results of two successive steps of the minimization.
```

<a id="sym-715715"></a>

## cv::MergeExposures::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 609 · prototype

```
CV_WRAP void cv::MergeExposures::process(InputArrayOfArrays src,OutputArray dst,InputArray times,InputArray response)
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715716"></a>

## cv::MergeDebevec::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 621 · prototype

```
CV_WRAP void cv::MergeDebevec::process(InputArrayOfArrays src,OutputArray dst,InputArray times,InputArray response)
```

Реализация для этой записи пока не установлена.

<a id="sym-715717"></a>

## cv::MergeDebevec::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 623 · prototype

```
CV_WRAP void cv::MergeDebevec::process(InputArrayOfArrays src,OutputArray dst,InputArray times)
```

Явное объявление · строки 623–623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715718"></a>

## cv::createMergeDebevec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 628 · prototype

```
CV_EXPORTS_W Ptr<MergeDebevec> cv::createMergeDebevec()
```

Комментарий исходника

```
@brief Creates MergeDebevec object
```

<a id="sym-715719"></a>

## cv::MergeMertens::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 644 · prototype

```
CV_WRAP void cv::MergeMertens::process(InputArrayOfArrays src,OutputArray dst,InputArray times,InputArray response)
```

Реализация для этой записи пока не установлена.

<a id="sym-715720"></a>

## cv::MergeMertens::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 651 · prototype

```
CV_WRAP void cv::MergeMertens::process(InputArrayOfArrays src,OutputArray dst)
```

Явное объявление · строки 651–651

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715721"></a>

## cv::MergeMertens::getContrastWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 653 · prototype

```
CV_WRAP float cv::MergeMertens::getContrastWeight() const
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715722"></a>

## cv::MergeMertens::setContrastWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 654 · prototype

```
CV_WRAP void cv::MergeMertens::setContrastWeight(float contrast_weiht)
```

Явное объявление · строки 654–654

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715723"></a>

## cv::MergeMertens::getSaturationWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 656 · prototype

```
CV_WRAP float cv::MergeMertens::getSaturationWeight() const
```

Явное объявление · строки 656–656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715724"></a>

## cv::MergeMertens::setSaturationWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 657 · prototype

```
CV_WRAP void cv::MergeMertens::setSaturationWeight(float saturation_weight)
```

Явное объявление · строки 657–657

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715725"></a>

## cv::MergeMertens::getExposureWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 659 · prototype

```
CV_WRAP float cv::MergeMertens::getExposureWeight() const
```

Явное объявление · строки 659–659

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715726"></a>

## cv::MergeMertens::setExposureWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 660 · prototype

```
CV_WRAP void cv::MergeMertens::setExposureWeight(float exposure_weight)
```

Явное объявление · строки 660–660

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715727"></a>

## cv::createMergeMertens

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 670 · prototype

```
CV_EXPORTS_W Ptr<MergeMertens> cv::createMergeMertens(float contrast_weight=1.0f,float saturation_weight=1.0f,float exposure_weight=0.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-715728"></a>

## cv::MergeRobertson::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 680 · prototype

```
CV_WRAP void cv::MergeRobertson::process(InputArrayOfArrays src,OutputArray dst,InputArray times,InputArray response)
```

Реализация для этой записи пока не установлена.

<a id="sym-715729"></a>

## cv::MergeRobertson::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 682 · prototype

```
CV_WRAP void cv::MergeRobertson::process(InputArrayOfArrays src,OutputArray dst,InputArray times)
```

Явное объявление · строки 682–682

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715730"></a>

## cv::createMergeRobertson

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 687 · prototype

```
CV_EXPORTS_W Ptr<MergeRobertson> cv::createMergeRobertson()
```

Комментарий исходника

```
@brief Creates MergeRobertson object
```

<a id="sym-715731"></a>

## cv::decolor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 704 · prototype

```
CV_EXPORTS_W void cv::decolor(InputArray src,OutputArray grayscale,OutputArray color_boost)
```

Комментарий исходника

```
@brief Transforms a color image to a grayscale image. It is a basic tool in digital printing, stylized
black-and-white photograph rendering, and in many single channel image processing applications
@cite CL12 .

@param src Input 8-bit 3-channel image.
@param grayscale Output 8-bit 1-channel image.
@param color_boost Output 8-bit 3-channel image.

This function is to be applied on color images.
```

<a id="sym-715732"></a>

## cv::seamlessClone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 740 · prototype

```
CV_EXPORTS_W void cv::seamlessClone(InputArray src,InputArray dst,InputArray mask,Point p,OutputArray blend,int flags)
```

Комментарий исходника

```
@brief Image editing tasks concern either global changes (color/intensity corrections, filters,
deformations) or local changes concerned to a selection. Here we are interested in achieving local
changes, ones that are restricted to a region manually selected (ROI), in a seamless and effortless
manner. The extent of the changes ranges from slight distortions to complete replacement by novel
content @cite PM03 .

@param src Input 8-bit 3-channel image.
@param dst Input 8-bit 3-channel image.
@param mask Input 8-bit 1 or 3-channel image.
@param p Point in dst image where object is placed.
@param blend Output image with the same size and type as dst.
@param flags Cloning method that could be cv::NORMAL_CLONE, cv::MIXED_CLONE or cv::MONOCHROME_TRANSFER
```

<a id="sym-715733"></a>

## cv::colorChange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 755 · prototype

```
CV_EXPORTS_W void cv::colorChange(InputArray src,InputArray mask,OutputArray dst,float red_mul=1.0f,float green_mul=1.0f,float blue_mul=1.0f)
```

Комментарий исходника

```
@brief Given an original color image, two differently colored versions of this image can be mixed
seamlessly.

@param src Input 8-bit 3-channel image.
@param mask Input 8-bit 1 or 3-channel image.
@param dst Output image with the same size and type as src .
@param red_mul R-channel multiply factor.
@param green_mul G-channel multiply factor.
@param blue_mul B-channel multiply factor.

Multiplication factor is between .5 to 2.5.
```

<a id="sym-715734"></a>

## cv::illuminationChange

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 769 · prototype

```
CV_EXPORTS_W void cv::illuminationChange(InputArray src,InputArray mask,OutputArray dst,float alpha=0.2f,float beta=0.4f)
```

Комментарий исходника

```
@brief Applying an appropriate non-linear transformation to the gradient field inside the selection and
then integrating back with a Poisson solver, modifies locally the apparent illumination of an image.

@param src Input 8-bit 3-channel image.
@param mask Input 8-bit 1 or 3-channel image.
@param dst Output image with the same size and type as src.
@param alpha Value ranges between 0-2.
@param beta Value ranges between 0-2.

This is useful to highlight under-exposed foreground objects or to reduce specular reflections.
```

<a id="sym-715735"></a>

## cv::textureFlattening

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 787 · prototype

```
CV_EXPORTS_W void cv::textureFlattening(InputArray src,InputArray mask,OutputArray dst,float low_threshold=30,float high_threshold=45,int kernel_size=3)
```

Комментарий исходника

```
@brief By retaining only the gradients at edge locations, before integrating with the Poisson solver, one
washes out the texture of the selected region, giving its contents a flat aspect. Here Canny Edge %Detector is used.

@param src Input 8-bit 3-channel image.
@param mask Input 8-bit 1 or 3-channel image.
@param dst Output image with the same size and type as src.
@param low_threshold %Range from 0 to 100.
@param high_threshold Value \> 100.
@param kernel_size The size of the Sobel kernel to be used.

@note
The algorithm assumes that the color of the source image is close to that of the destination. This
assumption means that when the colors don't match, the source image color gets tinted toward the
color of the destination image.
```

<a id="sym-715736"></a>

## cv::edgePreservingFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 812 · prototype

```
CV_EXPORTS_W void cv::edgePreservingFilter(InputArray src,OutputArray dst,int flags=1,float sigma_s=60,float sigma_r=0.4f)
```

Комментарий исходника

```
@brief Filtering is the fundamental operation in image and video processing. Edge-preserving smoothing
filters are used in many different applications @cite EM11 .

@param src Input 8-bit 3-channel image.
@param dst Output 8-bit 3-channel image.
@param flags Edge preserving filters: cv::RECURS_FILTER or cv::NORMCONV_FILTER
@param sigma_s %Range between 0 to 200.
@param sigma_r %Range between 0 to 1.
```

<a id="sym-715737"></a>

## cv::detailEnhance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 822 · prototype

```
CV_EXPORTS_W void cv::detailEnhance(InputArray src,OutputArray dst,float sigma_s=10,float sigma_r=0.15f)
```

Комментарий исходника

```
@brief This filter enhances the details of a particular image.

@param src Input 8-bit 3-channel image.
@param dst Output image with the same size and type as src.
@param sigma_s %Range between 0 to 200.
@param sigma_r %Range between 0 to 1.
```

<a id="sym-715738"></a>

## cv::pencilSketch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 837 · prototype

```
CV_EXPORTS_W void cv::pencilSketch(InputArray src,OutputArray dst1,OutputArray dst2,float sigma_s=60,float sigma_r=0.07f,float shade_factor=0.02f)
```

Комментарий исходника

```
@brief Pencil-like non-photorealistic line drawing

@param src Input 8-bit 3-channel image.
@param dst1 Output 8-bit 1-channel image.
@param dst2 Output image with the same size and type as src.
@param sigma_s %Range between 0 to 200.
@param sigma_r %Range between 0 to 1.
@param shade_factor %Range between 0 to 0.1.
```

<a id="sym-715739"></a>

## cv::stylization

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo.hpp, строка 849 · prototype

```
CV_EXPORTS_W void cv::stylization(InputArray src,OutputArray dst,float sigma_s=60,float sigma_r=0.45f)
```

Комментарий исходника

```
@brief Stylization aims to produce digital imagery with a wide variety of effects not focused on
photorealism. Edge-aware filters are ideal for stylization, as they can abstract regions of low
contrast while preserving, or enhancing, high-contrast features.

@param src Input 8-bit 3-channel image.
@param dst Output image with the same size and type as src.
@param sigma_s %Range between 0 to 200.
@param sigma_r %Range between 0 to 1.
```

<a id="sym-715740"></a>

## cv::cuda::nonLocalMeans

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo/cuda.hpp, строка 67 · prototype

```
CV_EXPORTS void cv::cuda::nonLocalMeans(InputArray src,OutputArray dst,float h,int search_window=21,int block_size=7,int borderMode=BORDER_DEFAULT,Stream & stream=Stream::Null ())
```

Комментарий исходника

```
@brief Performs pure non local means denoising without any simplification, and thus it is not fast.

@param src Source image. Supports only CV_8UC1, CV_8UC2 and CV_8UC3.
@param dst Destination image.
@param h Filter sigma regulating filter strength for color.
@param search_window Size of search window.
@param block_size Size of block used for computing weights.
@param borderMode Border type. See borderInterpolate for details. BORDER_REFLECT101 ,
BORDER_REPLICATE , BORDER_CONSTANT , BORDER_REFLECT and BORDER_WRAP are supported for now.
@param stream Stream for the asynchronous version.

@sa
fastNlMeansDenoising
```

<a id="sym-715741"></a>

## cv::cuda::fastNlMeansDenoising

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo/cuda.hpp, строка 95 · prototype

```
CV_EXPORTS void cv::cuda::fastNlMeansDenoising(InputArray src,OutputArray dst,float h,int search_window=21,int block_size=7,Stream & stream=Stream::Null ())
```

Комментарий исходника

```
@brief Perform image denoising using Non-local Means Denoising algorithm
<http://www.ipol.im/pub/algo/bcm_non_local_means_denoising> with several computational
optimizations. Noise expected to be a gaussian white noise

@param src Input 8-bit 1-channel, 2-channel or 3-channel image.
@param dst Output image with the same size and type as src .
@param h Parameter regulating filter strength. Big h value perfectly removes noise but also
removes image details, smaller h value preserves details but also preserves some noise
@param search_window Size in pixels of the window that is used to compute weighted average for
given pixel. Should be odd. Affect performance linearly: greater search_window - greater
denoising time. Recommended value 21 pixels
@param block_size Size in pixels of the template patch that is used to compute weights. Should be
odd. Recommended value 7 pixels
@param stream Stream for the asynchronous invocations.

This function expected to be applied to grayscale images. For colored images look at
FastNonLocalMeansDenoising::labMethod.

@sa
fastNlMeansDenoising
```

<a id="sym-715742"></a>

## cv::cuda::fastNlMeansDenoisingColored

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo/cuda.hpp, строка 122 · prototype

```
CV_EXPORTS void cv::cuda::fastNlMeansDenoisingColored(InputArray src,OutputArray dst,float h_luminance,float photo_render,int search_window=21,int block_size=7,Stream & stream=Stream::Null ())
```

Комментарий исходника

```
@brief Modification of fastNlMeansDenoising function for colored images

@param src Input 8-bit 3-channel image.
@param dst Output image with the same size and type as src .
@param h_luminance Parameter regulating filter strength. Big h value perfectly removes noise but
also removes image details, smaller h value preserves details but also preserves some noise
@param photo_render float The same as h but for color components. For most images value equals 10 will be
enough to remove colored noise and do not distort colors
@param search_window Size in pixels of the window that is used to compute weighted average for
given pixel. Should be odd. Affect performance linearly: greater search_window - greater
denoising time. Recommended value 21 pixels
@param block_size Size in pixels of the template patch that is used to compute weights. Should be
odd. Recommended value 7 pixels
@param stream Stream for the asynchronous invocations.

The function converts image to CIELAB colorspace and then separately denoise L and AB components
with given h parameters using FastNonLocalMeansDenoising::simpleMethod function.

@sa
fastNlMeansDenoisingColored
```

<a id="sym-715743"></a>

## cvInpaint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/photo/photo_c.h, строка 65 · prototype

```
void cvInpaint(const CvArr * src,const CvArr * inpaint_mask,CvArr * dst,double inpaintRange,int flags)
```

Комментарий исходника

```
Inpaints the selected region in the image
```

<a id="sym-715744"></a>

## cv::plot::Plot2d::setMinX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 69 · prototype

```
CV_WRAP void cv::plot::Plot2d::setMinX(double _plotMinX)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715745"></a>

## cv::plot::Plot2d::setMinY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 70 · prototype

```
CV_WRAP void cv::plot::Plot2d::setMinY(double _plotMinY)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715746"></a>

## cv::plot::Plot2d::setMaxX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 71 · prototype

```
CV_WRAP void cv::plot::Plot2d::setMaxX(double _plotMaxX)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715747"></a>

## cv::plot::Plot2d::setMaxY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 72 · prototype

```
CV_WRAP void cv::plot::Plot2d::setMaxY(double _plotMaxY)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715748"></a>

## cv::plot::Plot2d::setPlotLineWidth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 73 · prototype

```
CV_WRAP void cv::plot::Plot2d::setPlotLineWidth(int _plotLineWidth)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715749"></a>

## cv::plot::Plot2d::setNeedPlotLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 80 · prototype

```
CV_WRAP void cv::plot::Plot2d::setNeedPlotLine(bool _needPlotLine)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715750"></a>

## cv::plot::Plot2d::setPlotLineColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 81 · prototype

```
CV_WRAP void cv::plot::Plot2d::setPlotLineColor(Scalar _plotLineColor)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715751"></a>

## cv::plot::Plot2d::setPlotBackgroundColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 82 · prototype

```
CV_WRAP void cv::plot::Plot2d::setPlotBackgroundColor(Scalar _plotBackgroundColor)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715752"></a>

## cv::plot::Plot2d::setPlotAxisColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 83 · prototype

```
CV_WRAP void cv::plot::Plot2d::setPlotAxisColor(Scalar _plotAxisColor)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715753"></a>

## cv::plot::Plot2d::setPlotGridColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 84 · prototype

```
CV_WRAP void cv::plot::Plot2d::setPlotGridColor(Scalar _plotGridColor)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715754"></a>

## cv::plot::Plot2d::setPlotTextColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 85 · prototype

```
CV_WRAP void cv::plot::Plot2d::setPlotTextColor(Scalar _plotTextColor)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715755"></a>

## cv::plot::Plot2d::setPlotSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 86 · prototype

```
CV_WRAP void cv::plot::Plot2d::setPlotSize(int _plotSizeWidth,int _plotSizeHeight)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715756"></a>

## cv::plot::Plot2d::setShowGrid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 87 · prototype

```
CV_WRAP void cv::plot::Plot2d::setShowGrid(bool needShowGrid)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715757"></a>

## cv::plot::Plot2d::setShowText

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 88 · prototype

```
CV_WRAP void cv::plot::Plot2d::setShowText(bool needShowText)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715758"></a>

## cv::plot::Plot2d::setGridLinesNumber

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 89 · prototype

```
CV_WRAP void cv::plot::Plot2d::setGridLinesNumber(int gridLinesNumber)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715759"></a>

## cv::plot::Plot2d::setInvertOrientation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 90 · prototype

```
CV_WRAP void cv::plot::Plot2d::setInvertOrientation(bool _invertOrientation)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715760"></a>

## cv::plot::Plot2d::setPointIdxToPrint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 96 · prototype

```
CV_WRAP void cv::plot::Plot2d::setPointIdxToPrint(int pointIdx)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715761"></a>

## cv::plot::Plot2d::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 97 · prototype

```
CV_WRAP void cv::plot::Plot2d::render(OutputArray _plotResult)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715762"></a>

## cv::plot::Plot2d::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 105 · prototype

```
CV_WRAP Ptr<Plot2d> cv::plot::Plot2d::create(InputArray data)
```

Комментарий исходника

```
@brief Creates Plot2d object

@param data \f$1xN\f$ or \f$Nx1\f$ matrix containing \f$Y\f$ values of points to plot. \f$X\f$ values
will be equal to indexes of correspondind elements in data matrix.
```

<a id="sym-715763"></a>

## cv::plot::Plot2d::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/plot.hpp, строка 113 · prototype

```
CV_WRAP Ptr<Plot2d> cv::plot::Plot2d::create(InputArray dataX,InputArray dataY)
```

Комментарий исходника

```
@brief Creates Plot2d object

@param dataX \f$1xN\f$ or \f$Nx1\f$ matrix \f$X\f$ values of points to plot.
@param dataY \f$1xN\f$ or \f$Nx1\f$ matrix containing \f$Y\f$ values of points to plot.
```

<a id="sym-715764"></a>

## cv::quality::quality_utils::extract_mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/quality_utils.hpp, строка 22 · function

```
R cv::quality::quality_utils::extract_mat(InputArray in,const int type=-1)
```

AST · строки 22–33

```
24 Объявляет — R result = {};
25 Если ( in.isMat() )
26   Вызывает in.getMat().convertTo( result, (type != -1) ? type : in.getMat().type())
27 Иначе
27   Если ( in.isUMat() )
28     Вызывает in.getUMat().convertTo( result, (type != -1) ? type : in.getUMat().type())
29   Иначе
30     Вызывает CV_Error(Error::StsNotImplemented, "Unsupported input type")
32 Возвращает result
```

<a id="sym-715765"></a>

## cv::quality::quality_utils::expand_mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/quality_utils.hpp, строка 37 · function

```
R cv::quality::quality_utils::expand_mat(InputArray src,int TYPE_DEFAULT=EXPANDED_MAT_DEFAULT_TYPE)
```

AST · строки 37–56

```
39 Объявляет — auto result = extract_mat<R>(src, -1);
44 Объявляет — int type = TYPE_DEFAULT;
46 Выбор ветви — switch (result.depth())
48   Ветка CV_32F
49   Ветка CV_32S
50   Ветка CV_64F
51     Записывает в type значение CV_64F
52 Операция — ;
54 Вызывает result.convertTo(result, type)
55 Возвращает result
```

<a id="sym-715766"></a>

## cv::quality::quality_utils::get_column_range

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/quality_utils.hpp, строка 62 · function

```
cv::Mat cv::quality::quality_utils::get_column_range(const cv::Mat & data)
```

AST · строки 62–85

```
64 Вызывает CV_Assert(data.channels() == 1)
65 Вызывает CV_Assert(data.rows > 0)
67 Объявляет — cv::Mat result( cv::Size( data.cols, 2 ), data.type() );
69 Объявляет — auto row_min = result.row(0) , row_max = result.row(1) ;
75 Вызывает data.row(0).copyTo(row_min)
76 Вызывает data.row(0).copyTo(row_max)
78 Цикл — for (int y = 1; y < data.rows; ++y)
80   Объявляет — auto row = data.row(y);
81   Вызывает cv::min(row,row_min, row_min)
82   Вызывает cv::max(row, row_max, row_max)
84 Возвращает result
```

<a id="sym-715767"></a>

## cv::quality::quality_utils::scale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/quality_utils.hpp, строка 90 · function

```
void cv::quality::quality_utils::scale(cv::Mat & mat,const cv::Mat & range,const T min,const T max)
```

AST · строки 90–104

```
95 Цикл — for (int y = 0; y < mat.rows; ++y)
97   Объявляет — auto row = mat.row(y);
98   Объявляет — auto row_min = range.row(0);
99   Объявляет — auto row_max = range.row(1);
101   Цикл — for (int x = 0; x < mat.cols; ++x)
102     Записывает в row.at<T>(x) значение min + (max - min) * (row.at<T>(x) - row_min.at<T>(x) ) / (row_max.at<T>(x) - row_min.at<T>(x))
```

<a id="sym-715768"></a>

## cv::quality::QualityBase::~QualityBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybase.hpp, строка 29 · prototype

```
cv::quality::QualityBase::~QualityBase()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-715769"></a>

## cv::quality::QualityBase::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybase.hpp, строка 35 · prototype

```
CV_WRAP cv::Scalar cv::quality::QualityBase::compute(InputArray img)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715770"></a>

## cv::quality::QualityBase::getQualityMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybase.hpp, строка 38 · function

```
CV_WRAP void cv::quality::QualityBase::getQualityMap(OutputArray dst) const
```

AST · строки 38–43

```
40 Если (!dst.needed() || _qualityMap.empty() )
41   Завершает вызов без значения
42 Вызывает dst.assign(_qualityMap)
```

<a id="sym-715771"></a>

## cv::quality::QualityBase::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybase.hpp, строка 46 · function

```
CV_WRAP void cv::quality::QualityBase::clear()
```

Границы Ctags · строки 46–46

```
46 Записывает в _qualityMap значение _mat_type()
46 Вызывает Algorithm::clear()
```

<a id="sym-715772"></a>

## cv::quality::QualityBase::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybase.hpp, строка 49 · function

```
CV_WRAP bool cv::quality::QualityBase::empty() const
```

Возвращает результат _qualityMap.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–49

```
49 Возвращает _qualityMap.empty()
```

<a id="sym-715773"></a>

## cv::quality::QualityBRISQUE::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybrisque.hpp, строка 33 · prototype

```
CV_WRAP cv::Scalar cv::quality::QualityBRISQUE::compute(InputArray img)
```

Комментарий исходника

```
@brief Computes BRISQUE quality score for input image
@param img Image for which to compute quality
@returns cv::Scalar with the score in the first element.  The score ranges from 0 (best quality) to 100 (worst quality)
```

<a id="sym-715774"></a>

## cv::quality::QualityBRISQUE::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybrisque.hpp, строка 40 · prototype

```
CV_WRAP Ptr<QualityBRISQUE> cv::quality::QualityBRISQUE::create(const cv::String & model_file_path,const cv::String & range_file_path)
```

Комментарий исходника

```
@brief Create an object which calculates quality
@param model_file_path cv::String which contains a path to the BRISQUE model data, eg. /path/to/brisque_model_live.yml
@param range_file_path cv::String which contains a path to the BRISQUE range data, eg. /path/to/brisque_range_live.yml
```

<a id="sym-715775"></a>

## cv::quality::QualityBRISQUE::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybrisque.hpp, строка 47 · prototype

```
CV_WRAP Ptr<QualityBRISQUE> cv::quality::QualityBRISQUE::create(const cv::Ptr<cv::ml::SVM> & model,const cv::Mat & range)
```

Комментарий исходника

```
@brief Create an object which calculates quality
@param model cv::Ptr<cv::ml::SVM> which contains a loaded BRISQUE model
@param range cv::Mat which contains BRISQUE range data
```

<a id="sym-715776"></a>

## cv::quality::QualityBRISQUE::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybrisque.hpp, строка 56 · prototype

```
CV_WRAP cv::Scalar cv::quality::QualityBRISQUE::compute(InputArray img,const cv::String & model_file_path,const cv::String & range_file_path)
```

Комментарий исходника

```
@brief static method for computing quality
@param img image for which to compute quality
@param model_file_path cv::String which contains a path to the BRISQUE model data, eg. /path/to/brisque_model_live.yml
@param range_file_path cv::String which contains a path to the BRISQUE range data, eg. /path/to/brisque_range_live.yml
@returns cv::Scalar with the score in the first element.  The score ranges from 0 (best quality) to 100 (worst quality)
```

<a id="sym-715777"></a>

## cv::quality::QualityBRISQUE::computeFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybrisque.hpp, строка 63 · prototype

```
CV_WRAP void cv::quality::QualityBRISQUE::computeFeatures(InputArray img,OutputArray features)
```

Комментарий исходника

```
@brief static method for computing image features used by the BRISQUE algorithm
@param img image (BGR(A) or grayscale) for which to compute features
@param features output row vector of features to cv::Mat or cv::UMat
```

<a id="sym-715778"></a>

## cv::quality::QualityBRISQUE::QualityBRISQUE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybrisque.hpp, строка 71 · prototype

```
cv::quality::QualityBRISQUE::QualityBRISQUE(const cv::String & model_file_path,const cv::String & range_file_path)
```

Комментарий исходника

```
@brief Internal constructor
```

<a id="sym-715779"></a>

## cv::quality::QualityBRISQUE::QualityBRISQUE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitybrisque.hpp, строка 74 · function

```
cv::quality::QualityBRISQUE::QualityBRISQUE(const cv::Ptr<cv::ml::SVM> & model,const cv::Mat & range)
```

AST · строки 74–77

```
75 Инициализирует — : _model{ model } , _range{ range }
77 Пустое тело функции.
```

<a id="sym-715780"></a>

## cv::quality::QualityGMSD::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitygmsd.hpp, строка 28 · prototype

```
CV_WRAP cv::Scalar cv::quality::QualityGMSD::compute(InputArray cmp)
```

Комментарий исходника

```
@brief Compute GMSD
@param cmp comparison image
@returns cv::Scalar with per-channel quality value.  Values range from 0 (worst) to 1 (best)
```

<a id="sym-715781"></a>

## cv::quality::QualityGMSD::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitygmsd.hpp, строка 31 · function

```
CV_WRAP bool cv::quality::QualityGMSD::empty() const
```

Границы Ctags · строки 31–31

```
31 Возвращает _refImgData.empty() && QualityBase::empty()
```

<a id="sym-715782"></a>

## cv::quality::QualityGMSD::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitygmsd.hpp, строка 34 · function

```
CV_WRAP void cv::quality::QualityGMSD::clear()
```

Границы Ctags · строки 34–34

```
34 Записывает в _refImgData значение _mat_data()
34 Вызывает QualityBase::clear()
```

<a id="sym-715783"></a>

## cv::quality::QualityGMSD::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitygmsd.hpp, строка 40 · prototype

```
CV_WRAP Ptr<QualityGMSD> cv::quality::QualityGMSD::create(InputArray ref)
```

Комментарий исходника

```
@brief Create an object which calculates image quality
@param ref reference image
```

<a id="sym-715784"></a>

## cv::quality::QualityGMSD::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitygmsd.hpp, строка 49 · prototype

```
CV_WRAP cv::Scalar cv::quality::QualityGMSD::compute(InputArray ref,InputArray cmp,OutputArray qualityMap)
```

Комментарий исходника

```
@brief static method for computing quality
@param ref reference image
@param cmp comparison image
@param qualityMap output quality map, or cv::noArray()
@returns cv::Scalar with per-channel quality value.  Values range from 0 (worst) to 1 (best)
```

<a id="sym-715785"></a>

## cv::quality::QualityGMSD::_mat_data::_mat_data

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitygmsd.hpp, строка 65 · prototype

```
cv::quality::QualityGMSD::_mat_data::_mat_data()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-715786"></a>

## cv::quality::QualityGMSD::_mat_data::_mat_data

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitygmsd.hpp, строка 68 · prototype

```
cv::quality::QualityGMSD::_mat_data::_mat_data(const mat_type &)
```

Комментарий исходника

```
construct from mat_type
```

<a id="sym-715787"></a>

## cv::quality::QualityGMSD::_mat_data::_mat_data

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitygmsd.hpp, строка 71 · prototype

```
cv::quality::QualityGMSD::_mat_data::_mat_data(InputArray)
```

Комментарий исходника

```
construct from inputarray
```

<a id="sym-715788"></a>

## cv::quality::QualityGMSD::_mat_data::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitygmsd.hpp, строка 74 · function

```
bool cv::quality::QualityGMSD::_mat_data::empty() const
```

AST · строки 74–74

```
74 Возвращает this->gradient_map.empty() && this->gradient_map_squared.empty()
```

<a id="sym-715789"></a>

## cv::quality::QualityGMSD::_mat_data::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitygmsd.hpp, строка 77 · prototype

```
std::pair<cv::Scalar,mat_type> cv::quality::QualityGMSD::_mat_data::compute(const _mat_data & lhs,const _mat_data & rhs)
```

Комментарий исходника

```
compute for a single frame
```

<a id="sym-715790"></a>

## cv::quality::QualityGMSD::QualityGMSD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitygmsd.hpp, строка 85 · function

```
cv::quality::QualityGMSD::QualityGMSD(_mat_data refImgData)
```

AST · строки 85–87

```
86 Инициализирует — : _refImgData(std::move(refImgData))
87 Пустое тело функции.
```

<a id="sym-715791"></a>

## cv::quality::QualityMSE::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitymse.hpp, строка 25 · prototype

```
CV_WRAP cv::Scalar cv::quality::QualityMSE::compute(InputArrayOfArrays cmpImgs)
```

Комментарий исходника

```
@brief Computes MSE for reference images supplied in class constructor and provided comparison images
@param cmpImgs Comparison image(s)
@returns cv::Scalar with per-channel quality values.  Values range from 0 (best) to potentially max float (worst)
```

<a id="sym-715792"></a>

## cv::quality::QualityMSE::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitymse.hpp, строка 28 · function

```
CV_WRAP bool cv::quality::QualityMSE::empty() const
```

Границы Ctags · строки 28–28

```
28 Возвращает _ref.empty() && QualityBase::empty()
```

<a id="sym-715793"></a>

## cv::quality::QualityMSE::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitymse.hpp, строка 31 · function

```
CV_WRAP void cv::quality::QualityMSE::clear()
```

Границы Ctags · строки 31–31

```
31 Записывает в _ref значение _mat_type()
31 Вызывает QualityBase::clear()
```

<a id="sym-715794"></a>

## cv::quality::QualityMSE::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitymse.hpp, строка 37 · prototype

```
CV_WRAP Ptr<QualityMSE> cv::quality::QualityMSE::create(InputArray ref)
```

Комментарий исходника

```
@brief Create an object which calculates quality
@param ref input image to use as the reference for comparison
```

<a id="sym-715795"></a>

## cv::quality::QualityMSE::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitymse.hpp, строка 46 · prototype

```
CV_WRAP cv::Scalar cv::quality::QualityMSE::compute(InputArray ref,InputArray cmp,OutputArray qualityMap)
```

Комментарий исходника

```
@brief static method for computing quality
@param ref reference image
@param cmp comparison image=
@param qualityMap output quality map, or cv::noArray()
@returns cv::Scalar with per-channel quality values.  Values range from 0 (best) to max float (worst)
```

<a id="sym-715796"></a>

## cv::quality::QualityMSE::QualityMSE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitymse.hpp, строка 57 · function

```
cv::quality::QualityMSE::QualityMSE(QualityBase::_mat_type ref)
```

AST · строки 57–59

```
58 Инициализирует — : _ref(std::move(ref))
59 Пустое тело функции.
```

<a id="sym-715797"></a>

## cv::quality::QualityPSNR::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitypsnr.hpp, строка 38 · function

```
CV_WRAP Ptr<QualityPSNR> cv::quality::QualityPSNR::create(InputArray ref,double maxPixelValue=QualityPSNR::MAX_PIXEL_VALUE_DEFAULT)
```

AST · строки 38–41

```
40 Возвращает Ptr<QualityPSNR>(new QualityPSNR(QualityMSE::create(ref), maxPixelValue))
```

<a id="sym-715798"></a>

## cv::quality::QualityPSNR::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitypsnr.hpp, строка 48 · function

```
CV_WRAP cv::Scalar cv::quality::QualityPSNR::compute(InputArray cmp)
```

Границы Ctags · строки 48–56

```
50 Объявляет — auto result = _qualityMSE->compute( cmp );
51 Вызывает _qualityMSE->getQualityMap(_qualityMap)
52 Возвращает _mse_to_psnr( result , _maxPixelValue )
```

<a id="sym-715799"></a>

## cv::quality::QualityPSNR::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitypsnr.hpp, строка 59 · function

```
CV_WRAP bool cv::quality::QualityPSNR::empty() const
```

Границы Ctags · строки 59–59

```
59 Возвращает _qualityMSE->empty() && QualityBase::empty()
```

<a id="sym-715800"></a>

## cv::quality::QualityPSNR::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitypsnr.hpp, строка 62 · function

```
CV_WRAP void cv::quality::QualityPSNR::clear()
```

Границы Ctags · строки 62–62

```
62 Вызывает _qualityMSE->clear()
62 Вызывает QualityBase::clear()
```

<a id="sym-715801"></a>

## cv::quality::QualityPSNR::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitypsnr.hpp, строка 72 · function

```
CV_WRAP cv::Scalar cv::quality::QualityPSNR::compute(InputArray ref,InputArray cmp,OutputArray qualityMap,double maxPixelValue=QualityPSNR::MAX_PIXEL_VALUE_DEFAULT)
```

AST · строки 72–78

```
74 Возвращает _mse_to_psnr( QualityMSE::compute(ref, cmp, qualityMap) , maxPixelValue )
```

<a id="sym-715802"></a>

## cv::quality::QualityPSNR::getMaxPixelValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitypsnr.hpp, строка 81 · function

```
CV_WRAP double cv::quality::QualityPSNR::getMaxPixelValue() const
```

AST · строки 81–81

```
81 Возвращает _maxPixelValue
```

<a id="sym-715803"></a>

## cv::quality::QualityPSNR::setMaxPixelValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitypsnr.hpp, строка 87 · function

```
CV_WRAP void cv::quality::QualityPSNR::setMaxPixelValue(double val)
```

Выполняет присваивание this->_maxPixelValue из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в this->_maxPixelValue значение val
```

<a id="sym-715804"></a>

## cv::quality::QualityPSNR::QualityPSNR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitypsnr.hpp, строка 95 · function

```
cv::quality::QualityPSNR::QualityPSNR(Ptr<QualityMSE> qualityMSE,double maxPixelValue)
```

AST · строки 95–98

```
96 Инициализирует — : _qualityMSE(std::move(qualityMSE)) , _maxPixelValue(maxPixelValue)
98 Пустое тело функции.
```

<a id="sym-715805"></a>

## cv::quality::QualityPSNR::_mse_to_psnr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitypsnr.hpp, строка 101 · function

```
double cv::quality::QualityPSNR::_mse_to_psnr(double mse,double max_pixel_value)
```

AST · строки 101–107

```
103 Возвращает (mse == 0.) ? std::numeric_limits<double>::infinity() : 10. * std::log10((max_pixel_value * max_pixel_value) / mse)
```

<a id="sym-715806"></a>

## cv::quality::QualityPSNR::_mse_to_psnr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualitypsnr.hpp, строка 110 · function

```
cv::Scalar cv::quality::QualityPSNR::_mse_to_psnr(cv::Scalar mse,double max_pixel_value)
```

AST · строки 110–115

```
112 Цикл — for (int i = 0; i < mse.rows; ++i)
113   Записывает в mse(i) значение _mse_to_psnr(mse(i), max_pixel_value)
114 Возвращает mse
```

<a id="sym-715807"></a>

## cv::quality::QualitySSIM::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualityssim.hpp, строка 27 · prototype

```
CV_WRAP cv::Scalar cv::quality::QualitySSIM::compute(InputArray cmp)
```

Комментарий исходника

```
@brief Computes SSIM
@param cmp Comparison image
@returns cv::Scalar with per-channel quality values.  Values range from 0 (worst) to 1 (best)
```

<a id="sym-715808"></a>

## cv::quality::QualitySSIM::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualityssim.hpp, строка 30 · function

```
CV_WRAP bool cv::quality::QualitySSIM::empty() const
```

Границы Ctags · строки 30–30

```
30 Возвращает _refImgData.empty() && QualityBase::empty()
```

<a id="sym-715809"></a>

## cv::quality::QualitySSIM::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualityssim.hpp, строка 33 · function

```
CV_WRAP void cv::quality::QualitySSIM::clear()
```

Границы Ctags · строки 33–33

```
33 Записывает в _refImgData значение _mat_data()
33 Вызывает QualityBase::clear()
```

<a id="sym-715810"></a>

## cv::quality::QualitySSIM::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualityssim.hpp, строка 39 · prototype

```
CV_WRAP Ptr<QualitySSIM> cv::quality::QualitySSIM::create(InputArray ref)
```

Комментарий исходника

```
@brief Create an object which calculates quality
@param ref input image to use as the reference image for comparison
```

<a id="sym-715811"></a>

## cv::quality::QualitySSIM::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualityssim.hpp, строка 48 · prototype

```
CV_WRAP cv::Scalar cv::quality::QualitySSIM::compute(InputArray ref,InputArray cmp,OutputArray qualityMap)
```

Комментарий исходника

```
@brief static method for computing quality
@param ref reference image
@param cmp comparison image
@param qualityMap output quality map, or cv::noArray()
@returns cv::Scalar with per-channel quality values.  Values range from 0 (worst) to 1 (best)
```

<a id="sym-715812"></a>

## cv::quality::QualitySSIM::_mat_data::_mat_data

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualityssim.hpp, строка 67 · prototype

```
cv::quality::QualitySSIM::_mat_data::_mat_data()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-715813"></a>

## cv::quality::QualitySSIM::_mat_data::_mat_data

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualityssim.hpp, строка 70 · prototype

```
cv::quality::QualitySSIM::_mat_data::_mat_data(const mat_type &)
```

Комментарий исходника

```
construct from mat_type
```

<a id="sym-715814"></a>

## cv::quality::QualitySSIM::_mat_data::_mat_data

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualityssim.hpp, строка 73 · prototype

```
cv::quality::QualitySSIM::_mat_data::_mat_data(InputArray)
```

Комментарий исходника

```
construct from inputarray
```

<a id="sym-715815"></a>

## cv::quality::QualitySSIM::_mat_data::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualityssim.hpp, строка 76 · function

```
bool cv::quality::QualitySSIM::_mat_data::empty() const
```

AST · строки 76–76

```
76 Возвращает I.empty() && I_2.empty() && mu.empty() && mu_2.empty() && sigma_2.empty()
```

<a id="sym-715816"></a>

## cv::quality::QualitySSIM::_mat_data::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualityssim.hpp, строка 79 · prototype

```
std::pair<cv::Scalar,mat_type> cv::quality::QualitySSIM::_mat_data::compute(const _mat_data & lhs,const _mat_data & rhs)
```

Комментарий исходника

```
computes ssim and quality map for single frame
```

<a id="sym-715817"></a>

## cv::quality::QualitySSIM::QualitySSIM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/quality/qualityssim.hpp, строка 90 · function

```
cv::quality::QualitySSIM::QualitySSIM(_mat_data refImgData)
```

AST · строки 90–92

```
91 Инициализирует — : _refImgData( std::move(refImgData) )
92 Пустое тело функции.
```

<a id="sym-715818"></a>

## cv::rapid::drawCorrespondencies

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 30 · prototype

```
CV_EXPORTS_W void cv::rapid::drawCorrespondencies(InputOutputArray bundle,InputArray cols,InputArray colors=noArray ())
```

Комментарий исходника

```
Debug draw markers of matched correspondences onto a lineBundle
@param bundle the lineBundle
@param cols column coordinates in the line bundle
@param colors colors for the markers. Defaults to white.
```

<a id="sym-715819"></a>

## cv::rapid::drawSearchLines

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 39 · prototype

```
CV_EXPORTS_W void cv::rapid::drawSearchLines(InputOutputArray img,InputArray locations,const Scalar & color)
```

Комментарий исходника

```
Debug draw search lines onto an image
@param img the output image
@param locations the source locations of a line bundle
@param color the line color
```

<a id="sym-715820"></a>

## cv::rapid::drawWireframe

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 50 · prototype

```
CV_EXPORTS_W void cv::rapid::drawWireframe(InputOutputArray img,InputArray pts2d,InputArray tris,const Scalar & color,int type=LINE_8,bool cullBackface=false)
```

Комментарий исходника

```
Draw a wireframe of a triangle mesh
@param img the output image
@param pts2d the 2d points obtained by @ref projectPoints
@param tris triangle face connectivity
@param color line color
@param type line type. See @ref LineTypes.
@param cullBackface enable back-face culling based on CCW order
```

<a id="sym-715821"></a>

## cv::rapid::extractControlPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 67 · prototype

```
CV_EXPORTS_W void cv::rapid::extractControlPoints(int num,int len,InputArray pts3d,InputArray rvec,InputArray tvec,InputArray K,const Size & imsize,InputArray tris,OutputArray ctl2d,OutputArray ctl3d)
```

Комментарий исходника

```
Extract control points from the projected silhouette of a mesh

see @cite drummond2002real Sec 2.1, Step b
@param num number of control points
@param len search radius (used to restrict the ROI)
@param pts3d the 3D points of the mesh
@param rvec rotation between mesh and camera
@param tvec translation between mesh and camera
@param K camera intrinsic
@param imsize size of the video frame
@param tris triangle face connectivity
@param ctl2d the 2D locations of the control points
@param ctl3d matching 3D points of the mesh
```

<a id="sym-715822"></a>

## cv::rapid::extractLineBundle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 79 · prototype

```
CV_EXPORTS_W void cv::rapid::extractLineBundle(int len,InputArray ctl2d,InputArray img,OutputArray bundle,OutputArray srcLocations)
```

Комментарий исходника

```
Extract the line bundle from an image
@param len the search radius. The bundle will have `2*len + 1` columns.
@param ctl2d the search lines will be centered at this points and orthogonal to the contour defined by
them. The bundle will have as many rows.
@param img the image to read the pixel intensities values from
@param bundle line bundle image with size `ctl2d.rows() x (2 * len + 1)` and the same type as @p img
@param srcLocations the source pixel locations of @p bundle in @p img as CV_16SC2
```

<a id="sym-715823"></a>

## cv::rapid::findCorrespondencies

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 89 · prototype

```
CV_EXPORTS_W void cv::rapid::findCorrespondencies(InputArray bundle,OutputArray cols,OutputArray response=noArray ())
```

Комментарий исходника

```
Find corresponding image locations by searching for a maximal sobel edge along the search line (a single
row in the bundle)
@param bundle the line bundle
@param cols correspondence-position per line in line-bundle-space
@param response the sobel response for the selected point
```

<a id="sym-715824"></a>

## cv::rapid::convertCorrespondencies

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 100 · prototype

```
CV_EXPORTS_W void cv::rapid::convertCorrespondencies(InputArray cols,InputArray srcLocations,OutputArray pts2d,InputOutputArray pts3d=noArray (),InputArray mask=noArray ())
```

Комментарий исходника

```
Collect corresponding 2d and 3d points based on correspondencies and mask
@param cols correspondence-position per line in line-bundle-space
@param srcLocations the source image location
@param pts2d 2d points
@param pts3d 3d points
@param mask mask containing non-zero values for the elements to be retained
```

<a id="sym-715825"></a>

## cv::rapid::rapid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 123 · prototype

```
CV_EXPORTS_W float cv::rapid::rapid(InputArray img,int num,int len,InputArray pts3d,InputArray tris,InputArray K,InputOutputArray rvec,InputOutputArray tvec,CV_OUT double * rmsd=0)
```

Комментарий исходника

```
High level function to execute a single rapid @cite harris1990rapid iteration

1. @ref extractControlPoints
2. @ref extractLineBundle
3. @ref findCorrespondencies
4. @ref convertCorrespondencies
5. @ref solvePnPRefineLM

@param img the video frame
@param num number of search lines
@param len search line radius
@param pts3d the 3D points of the mesh
@param tris triangle face connectivity
@param K camera matrix
@param rvec rotation between mesh and camera. Input values are used as an initial solution.
@param tvec translation between mesh and camera. Input values are used as an initial solution.
@param rmsd the 2d reprojection difference
@return ratio of search lines that could be extracted and matched
```

<a id="sym-715826"></a>

## cv::rapid::Tracker::~Tracker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 130 · prototype

```
cv::rapid::Tracker::~Tracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-715827"></a>

## cv::rapid::Tracker::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 132 · prototype

```
CV_WRAP float cv::rapid::Tracker::compute(InputArray img,int num,int len,InputArray K,InputOutputArray rvec,InputOutputArray tvec,const TermCriteria & termcrit=TermCriteria (TermCriteria::MAX_ITER|TermCriteria::EPS,5,1.5))
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715828"></a>

## cv::rapid::Tracker::clearState

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 134 · prototype

```
CV_WRAP void cv::rapid::Tracker::clearState()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715829"></a>

## cv::rapid::Rapid::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 141 · prototype

```
CV_WRAP Ptr<Rapid> cv::rapid::Rapid::create(InputArray pts3d,InputArray tris)
```

Реализация для этой записи пока не установлена.

<a id="sym-715830"></a>

## cv::rapid::OLSTracker::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 150 · prototype

```
CV_WRAP Ptr<OLSTracker> cv::rapid::OLSTracker::create(InputArray pts3d,InputArray tris,int histBins=8,uchar sobelThesh=10)
```

Реализация для этой записи пока не установлена.

<a id="sym-715831"></a>

## cv::rapid::GOSTracker::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rapid.hpp, строка 158 · prototype

```
CV_WRAP Ptr<OLSTracker> cv::rapid::GOSTracker::create(InputArray pts3d,InputArray tris,int histBins=4,uchar sobelThesh=10)
```

Реализация для этой записи пока не установлена.

<a id="sym-715832"></a>

## cv::reg::Map::~Map

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/map.hpp, строка 130 · prototype

```
cv::reg::Map::~Map()
```

Комментарий исходника

```
!
Virtual destructor
```

<a id="sym-715833"></a>

## cv::reg::Map::warp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/map.hpp, строка 139 · prototype

```
CV_WRAP void cv::reg::Map::warp(InputArray img1,OutputArray img2) const
```

Комментарий исходника

```
!
Warps image to a new coordinate frame. The calculation is img2(x)=img1(T^{-1}(x)), as we
have to apply the inverse transformation to the points to move them to were the values
of img2 are.
\param[in] img1 Original image
\param[out] img2 Warped image
```

<a id="sym-715834"></a>

## cv::reg::Map::inverseWarp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/map.hpp, строка 148 · prototype

```
CV_WRAP void cv::reg::Map::inverseWarp(InputArray img1,OutputArray img2) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715835"></a>

## cv::reg::Map::inverseMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/map.hpp, строка 154 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::Map::inverseMap() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715836"></a>

## cv::reg::Map::compose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/map.hpp, строка 161 · prototype

```
CV_WRAP void cv::reg::Map::compose(cv::Ptr<Map> map)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715837"></a>

## cv::reg::Map::scale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/map.hpp, строка 168 · prototype

```
CV_WRAP void cv::reg::Map::scale(double factor)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715838"></a>

## cv::reg::MapAffine::MapAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapaffine.hpp, строка 58 · prototype

```
CV_WRAP cv::reg::MapAffine::MapAffine()
```

Комментарий исходника

```
!
Default constructor builds an identity map
```

<a id="sym-715839"></a>

## cv::reg::MapAffine::MapAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapaffine.hpp, строка 65 · prototype

```
CV_WRAP cv::reg::MapAffine::MapAffine(InputArray linTr,InputArray shift)
```

Комментарий исходника

```
!
Constructor providing explicit values
\param[in] linTr Linear part of the affine transformation
\param[in] shift Displacement part of the affine transformation
```

<a id="sym-715840"></a>

## cv::reg::MapAffine::~MapAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapaffine.hpp, строка 70 · prototype

```
cv::reg::MapAffine::~MapAffine()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-715841"></a>

## cv::reg::MapAffine::inverseWarp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapaffine.hpp, строка 72 · prototype

```
CV_WRAP void cv::reg::MapAffine::inverseWarp(InputArray img1,OutputArray img2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715842"></a>

## cv::reg::MapAffine::inverseMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapaffine.hpp, строка 74 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapAffine::inverseMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715843"></a>

## cv::reg::MapAffine::compose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapaffine.hpp, строка 76 · prototype

```
CV_WRAP void cv::reg::MapAffine::compose(cv::Ptr<Map> map)
```

Реализация для этой записи пока не установлена.

<a id="sym-715844"></a>

## cv::reg::MapAffine::scale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapaffine.hpp, строка 78 · prototype

```
CV_WRAP void cv::reg::MapAffine::scale(double factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-715845"></a>

## cv::reg::MapAffine::getLinTr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapaffine.hpp, строка 84 · function

```
const cv::Matx<double,2,2> & cv::reg::MapAffine::getLinTr() const
```

Границы Ctags · строки 84–86

```
85 Возвращает linTr_
```

<a id="sym-715846"></a>

## cv::reg::MapAffine::getLinTr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapaffine.hpp, строка 88 · function

```
CV_WRAP void cv::reg::MapAffine::getLinTr(OutputArray linTr) const
```

AST · строки 88–90

```
89 Вызывает Mat(linTr_).copyTo(linTr)
```

<a id="sym-715847"></a>

## cv::reg::MapAffine::getShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapaffine.hpp, строка 96 · function

```
const cv::Vec<double,2> & cv::reg::MapAffine::getShift() const
```

Границы Ctags · строки 96–98

```
97 Возвращает shift_
```

<a id="sym-715848"></a>

## cv::reg::MapAffine::getShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapaffine.hpp, строка 100 · function

```
CV_WRAP void cv::reg::MapAffine::getShift(OutputArray shift) const
```

AST · строки 100–102

```
101 Вызывает Mat(shift_).copyTo(shift)
```

<a id="sym-715849"></a>

## cv::reg::Mapper::~Mapper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapper.hpp, строка 57 · function

```
cv::reg::Mapper::~Mapper(void)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-715850"></a>

## cv::reg::Mapper::calculate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapper.hpp, строка 66 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::Mapper::calculate(InputArray img1,InputArray img2,cv::Ptr<Map> init=cv::Ptr<Map> ()) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715851"></a>

## cv::reg::Mapper::getMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapper.hpp, строка 72 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::Mapper::getMap() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715852"></a>

## cv::reg::Mapper::gradient

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapper.hpp, строка 83 · prototype

```
void cv::reg::Mapper::gradient(const cv::Mat & img1,const cv::Mat & img2,cv::Mat & Ix,cv::Mat & Iy,cv::Mat & It) const
```

Комментарий исходника

```
Calculates gradient and difference between images
\param[in] img1 Image one
\param[in] img2 Image two
\param[out] Ix Gradient x-coordinate
\param[out] Iy Gradient y-coordinate
\param[out] It Difference of images
```

<a id="sym-715853"></a>

## cv::reg::Mapper::grid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapper.hpp, строка 92 · prototype

```
void cv::reg::Mapper::grid(const Mat & img,Mat & grid_r,Mat & grid_c) const
```

Комментарий исходника

```
Fills matrices with pixel coordinates of an image
\param[in] img Image
\param[out] grid_r Row (y-coordinate)
\param[out] grid_c Column (x-coordinate)
```

<a id="sym-715854"></a>

## cv::reg::Mapper::sqr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapper.hpp, строка 99 · function

```
cv::Mat cv::reg::Mapper::sqr(const cv::Mat & mat1) const
```

AST · строки 99–105

```
101 Объявляет — cv::Mat res;
102 Вызывает res.create(mat1.size(), mat1.type())
103 Записывает в res значение mat1.mul(mat1)
104 Возвращает res
```

<a id="sym-715855"></a>

## cv::reg::MapperGradAffine::MapperGradAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradaffine.hpp, строка 55 · prototype

```
CV_WRAP cv::reg::MapperGradAffine::MapperGradAffine()
```

Реализация для этой записи пока не установлена.

<a id="sym-715856"></a>

## cv::reg::MapperGradAffine::~MapperGradAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradaffine.hpp, строка 56 · prototype

```
cv::reg::MapperGradAffine::~MapperGradAffine(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-715857"></a>

## cv::reg::MapperGradAffine::calculate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradaffine.hpp, строка 58 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperGradAffine::calculate(InputArray img1,InputArray img2,cv::Ptr<Map> init=cv::Ptr<Map> ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715858"></a>

## cv::reg::MapperGradAffine::getMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradaffine.hpp, строка 60 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperGradAffine::getMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715859"></a>

## cv::reg::MapperGradEuclid::MapperGradEuclid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradeuclid.hpp, строка 55 · prototype

```
CV_WRAP cv::reg::MapperGradEuclid::MapperGradEuclid()
```

Реализация для этой записи пока не установлена.

<a id="sym-715860"></a>

## cv::reg::MapperGradEuclid::~MapperGradEuclid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradeuclid.hpp, строка 56 · prototype

```
cv::reg::MapperGradEuclid::~MapperGradEuclid()
```

Реализация для этой записи пока не установлена.

<a id="sym-715861"></a>

## cv::reg::MapperGradEuclid::calculate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradeuclid.hpp, строка 58 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperGradEuclid::calculate(InputArray img1,InputArray img2,cv::Ptr<Map> init=cv::Ptr<Map> ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715862"></a>

## cv::reg::MapperGradEuclid::getMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradeuclid.hpp, строка 60 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperGradEuclid::getMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715863"></a>

## cv::reg::MapperGradProj::MapperGradProj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradproj.hpp, строка 55 · prototype

```
CV_WRAP cv::reg::MapperGradProj::MapperGradProj()
```

Реализация для этой записи пока не установлена.

<a id="sym-715864"></a>

## cv::reg::MapperGradProj::~MapperGradProj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradproj.hpp, строка 56 · prototype

```
cv::reg::MapperGradProj::~MapperGradProj()
```

Реализация для этой записи пока не установлена.

<a id="sym-715865"></a>

## cv::reg::MapperGradProj::calculate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradproj.hpp, строка 58 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperGradProj::calculate(InputArray img1,InputArray img2,cv::Ptr<Map> init=cv::Ptr<Map> ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715866"></a>

## cv::reg::MapperGradProj::getMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradproj.hpp, строка 60 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperGradProj::getMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715867"></a>

## cv::reg::MapperGradShift::MapperGradShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradshift.hpp, строка 55 · prototype

```
CV_WRAP cv::reg::MapperGradShift::MapperGradShift()
```

Реализация для этой записи пока не установлена.

<a id="sym-715868"></a>

## cv::reg::MapperGradShift::~MapperGradShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradshift.hpp, строка 56 · prototype

```
cv::reg::MapperGradShift::~MapperGradShift()
```

Реализация для этой записи пока не установлена.

<a id="sym-715869"></a>

## cv::reg::MapperGradShift::calculate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradshift.hpp, строка 58 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperGradShift::calculate(InputArray img1,InputArray img2,cv::Ptr<Map> init=cv::Ptr<Map> ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715870"></a>

## cv::reg::MapperGradShift::getMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradshift.hpp, строка 60 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperGradShift::getMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715871"></a>

## cv::reg::MapperGradSimilar::MapperGradSimilar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradsimilar.hpp, строка 55 · prototype

```
CV_WRAP cv::reg::MapperGradSimilar::MapperGradSimilar()
```

Реализация для этой записи пока не установлена.

<a id="sym-715872"></a>

## cv::reg::MapperGradSimilar::~MapperGradSimilar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradsimilar.hpp, строка 56 · prototype

```
cv::reg::MapperGradSimilar::~MapperGradSimilar()
```

Реализация для этой записи пока не установлена.

<a id="sym-715873"></a>

## cv::reg::MapperGradSimilar::calculate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradsimilar.hpp, строка 58 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperGradSimilar::calculate(InputArray img1,InputArray img2,cv::Ptr<Map> init=cv::Ptr<Map> ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715874"></a>

## cv::reg::MapperGradSimilar::getMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mappergradsimilar.hpp, строка 60 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperGradSimilar::getMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715875"></a>

## cv::reg::MapperPyramid::MapperPyramid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapperpyramid.hpp, строка 62 · prototype

```
CV_WRAP cv::reg::MapperPyramid::MapperPyramid(Ptr<Mapper> baseMapper)
```

Комментарий исходника

```
Constructor
\param[in] baseMapper Base mapper used for the refinements
```

<a id="sym-715876"></a>

## cv::reg::MapperPyramid::calculate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapperpyramid.hpp, строка 64 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperPyramid::calculate(InputArray img1,InputArray img2,cv::Ptr<Map> init=cv::Ptr<Map> ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715877"></a>

## cv::reg::MapperPyramid::getMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapperpyramid.hpp, строка 66 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapperPyramid::getMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715878"></a>

## cv::reg::MapperPyramid::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapperpyramid.hpp, строка 72 · prototype

```
MapperPyramid & cv::reg::MapperPyramid::operator =(const MapperPyramid &)
```

Реализация для этой записи пока не установлена.

<a id="sym-715879"></a>

## cv::reg::MapTypeCaster::toAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapperpyramid.hpp, строка 82 · function

```
CV_WRAP Ptr<MapAffine> cv::reg::MapTypeCaster::toAffine(Ptr<Map> sourceMap)
```

AST · строки 82–86

```
84 Объявляет — MapAffine& affineMap = dynamic_cast<MapAffine&>(*sourceMap);
85 Возвращает Ptr<MapAffine>(new MapAffine(affineMap))
```

<a id="sym-715880"></a>

## cv::reg::MapTypeCaster::toShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapperpyramid.hpp, строка 88 · function

```
CV_WRAP Ptr<MapShift> cv::reg::MapTypeCaster::toShift(Ptr<Map> sourceMap)
```

AST · строки 88–92

```
90 Объявляет — MapShift& shiftMap = dynamic_cast<MapShift&>(*sourceMap);
91 Возвращает Ptr<MapShift>(new MapShift(shiftMap))
```

<a id="sym-715881"></a>

## cv::reg::MapTypeCaster::toProjec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapperpyramid.hpp, строка 94 · function

```
CV_WRAP Ptr<MapProjec> cv::reg::MapTypeCaster::toProjec(Ptr<Map> sourceMap)
```

AST · строки 94–98

```
96 Объявляет — MapProjec& projecMap = dynamic_cast<MapProjec&>(*sourceMap);
97 Возвращает Ptr<MapProjec>(new MapProjec(projecMap))
```

<a id="sym-715882"></a>

## cv::reg::MapProjec::MapProjec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapprojec.hpp, строка 59 · prototype

```
CV_WRAP cv::reg::MapProjec::MapProjec()
```

Комментарий исходника

```
!
Default constructor builds an identity map
```

<a id="sym-715883"></a>

## cv::reg::MapProjec::MapProjec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapprojec.hpp, строка 65 · prototype

```
CV_WRAP cv::reg::MapProjec::MapProjec(InputArray projTr)
```

Комментарий исходника

```
!
Constructor providing explicit values
\param[in] projTr Projective transformation
```

<a id="sym-715884"></a>

## cv::reg::MapProjec::~MapProjec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapprojec.hpp, строка 70 · prototype

```
cv::reg::MapProjec::~MapProjec()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-715885"></a>

## cv::reg::MapProjec::inverseWarp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapprojec.hpp, строка 72 · prototype

```
CV_WRAP void cv::reg::MapProjec::inverseWarp(InputArray img1,OutputArray img2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715886"></a>

## cv::reg::MapProjec::inverseMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapprojec.hpp, строка 74 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapProjec::inverseMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715887"></a>

## cv::reg::MapProjec::compose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapprojec.hpp, строка 76 · prototype

```
CV_WRAP void cv::reg::MapProjec::compose(cv::Ptr<Map> map)
```

Реализация для этой записи пока не установлена.

<a id="sym-715888"></a>

## cv::reg::MapProjec::scale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapprojec.hpp, строка 78 · prototype

```
CV_WRAP void cv::reg::MapProjec::scale(double factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-715889"></a>

## cv::reg::MapProjec::getProjTr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapprojec.hpp, строка 84 · function

```
const cv::Matx<double,3,3> & cv::reg::MapProjec::getProjTr() const
```

Границы Ctags · строки 84–86

```
85 Возвращает projTr_
```

<a id="sym-715890"></a>

## cv::reg::MapProjec::getProjTr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapprojec.hpp, строка 88 · function

```
CV_WRAP void cv::reg::MapProjec::getProjTr(OutputArray projTr) const
```

AST · строки 88–90

```
89 Вызывает Mat(projTr_).copyTo(projTr)
```

<a id="sym-715891"></a>

## cv::reg::MapProjec::normalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapprojec.hpp, строка 95 · function

```
CV_WRAP void cv::reg::MapProjec::normalize()
```

AST · строки 95–99

```
96 Объявляет — double z = 1./projTr_(2, 2);
97 Цикл — for(size_t v_i = 0; v_i < sizeof(projTr_.val)/sizeof(projTr_.val[0]); ++v_i)
98   Обновляет projTr_.val[v_i] операцией *= с z
```

<a id="sym-715892"></a>

## cv::reg::MapShift::MapShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapshift.hpp, строка 59 · prototype

```
CV_WRAP cv::reg::MapShift::MapShift()
```

Комментарий исходника

```
!
Default constructor builds an identity map
```

<a id="sym-715893"></a>

## cv::reg::MapShift::MapShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapshift.hpp, строка 66 · prototype

```
CV_WRAP cv::reg::MapShift::MapShift(InputArray shift)
```

Реализация для этой записи пока не установлена.

<a id="sym-715894"></a>

## cv::reg::MapShift::~MapShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapshift.hpp, строка 71 · prototype

```
cv::reg::MapShift::~MapShift()
```

Комментарий исходника

```
!
Destructor
```

<a id="sym-715895"></a>

## cv::reg::MapShift::inverseWarp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapshift.hpp, строка 73 · prototype

```
CV_WRAP void cv::reg::MapShift::inverseWarp(InputArray img1,OutputArray img2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715896"></a>

## cv::reg::MapShift::inverseMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapshift.hpp, строка 75 · prototype

```
CV_WRAP cv::Ptr<Map> cv::reg::MapShift::inverseMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715897"></a>

## cv::reg::MapShift::compose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapshift.hpp, строка 77 · prototype

```
CV_WRAP void cv::reg::MapShift::compose(cv::Ptr<Map> map)
```

Реализация для этой записи пока не установлена.

<a id="sym-715898"></a>

## cv::reg::MapShift::scale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapshift.hpp, строка 79 · prototype

```
CV_WRAP void cv::reg::MapShift::scale(double factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-715899"></a>

## cv::reg::MapShift::getShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapshift.hpp, строка 85 · function

```
const cv::Vec<double,2> & cv::reg::MapShift::getShift() const
```

Границы Ctags · строки 85–87

```
86 Возвращает shift_
```

<a id="sym-715900"></a>

## cv::reg::MapShift::getShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/reg/mapshift.hpp, строка 89 · function

```
CV_WRAP void cv::reg::MapShift::getShift(OutputArray shift) const
```

AST · строки 89–91

```
90 Вызывает Mat(shift_).copyTo(shift)
```

<a id="sym-715901"></a>

## cv::colored_kinfu::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 22 · function

```
CV_WRAP cv::colored_kinfu::Params::Params()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-715902"></a>

## cv::colored_kinfu::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 30 · function

```
CV_WRAP cv::colored_kinfu::Params::Params(Matx33f volumeInitialPoseRot,Vec3f volumeInitialPoseTransl)
```

Передаёт управление setInitialVolumePose с аргументами volumeInitialPoseRot,volumeInitialPoseTransl. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает setInitialVolumePose(volumeInitialPoseRot,volumeInitialPoseTransl)
```

<a id="sym-715903"></a>

## cv::colored_kinfu::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 40 · function

```
CV_WRAP cv::colored_kinfu::Params::Params(Matx44f volumeInitialPose)
```

Передаёт управление setInitialVolumePose с аргументами volumeInitialPose. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает setInitialVolumePose(volumeInitialPose)
```

<a id="sym-715904"></a>

## cv::colored_kinfu::Params::setInitialVolumePose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 51 · prototype

```
CV_WRAP void cv::colored_kinfu::Params::setInitialVolumePose(Matx33f R,Vec3f t)
```

Комментарий исходника

```
@brief Set Initial Volume Pose
Sets the initial pose of the TSDF volume.
@param R rotation matrix
@param t translation vector
```

<a id="sym-715905"></a>

## cv::colored_kinfu::Params::setInitialVolumePose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 58 · prototype

```
CV_WRAP void cv::colored_kinfu::Params::setInitialVolumePose(Matx44f homogen_tf)
```

Комментарий исходника

```
@brief Set Initial Volume Pose
Sets the initial pose of the TSDF volume.
@param homogen_tf 4 by 4 Homogeneous Transform matrix to set the intial pose of TSDF volume
```

<a id="sym-715906"></a>

## cv::colored_kinfu::Params::defaultParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 64 · prototype

```
CV_WRAP Ptr<Params> cv::colored_kinfu::Params::defaultParams()
```

Комментарий исходника

```
@brief Default parameters
A set of parameters which provides better model quality, can be very slow.
```

<a id="sym-715907"></a>

## cv::colored_kinfu::Params::coarseParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 70 · prototype

```
CV_WRAP Ptr<Params> cv::colored_kinfu::Params::coarseParams()
```

Комментарий исходника

```
@brief Coarse parameters
A set of parameters which provides better speed, can fail to match frames
in case of rapid sensor motion.
```

<a id="sym-715908"></a>

## cv::colored_kinfu::Params::hashTSDFParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 75 · prototype

```
CV_WRAP Ptr<Params> cv::colored_kinfu::Params::hashTSDFParams(bool isCoarse)
```

Комментарий исходника

```
@brief HashTSDF parameters
A set of parameters suitable for use with HashTSDFVolume
```

<a id="sym-715909"></a>

## cv::colored_kinfu::Params::coloredTSDFParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 80 · prototype

```
CV_WRAP Ptr<Params> cv::colored_kinfu::Params::coloredTSDFParams(bool isCoarse)
```

Комментарий исходника

```
@brief ColoredTSDF parameters
A set of parameters suitable for use with HashTSDFVolume
```

<a id="sym-715910"></a>

## cv::colored_kinfu::ColoredKinFu::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 198 · prototype

```
CV_WRAP Ptr<ColoredKinFu> cv::colored_kinfu::ColoredKinFu::create(const Ptr<Params> & _params)
```

Реализация для этой записи пока не установлена.

<a id="sym-715911"></a>

## cv::colored_kinfu::ColoredKinFu::~ColoredKinFu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 199 · prototype

```
cv::colored_kinfu::ColoredKinFu::~ColoredKinFu()
```

Реализация для этой записи пока не установлена.

<a id="sym-715912"></a>

## cv::colored_kinfu::ColoredKinFu::getParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 202 · prototype

```
const Params & cv::colored_kinfu::ColoredKinFu::getParams() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715913"></a>

## cv::colored_kinfu::ColoredKinFu::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 212 · prototype

```
CV_WRAP void cv::colored_kinfu::ColoredKinFu::render(OutputArray image) const
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715914"></a>

## cv::colored_kinfu::ColoredKinFu::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 224 · prototype

```
CV_WRAP void cv::colored_kinfu::ColoredKinFu::render(OutputArray image,const Matx44f & cameraPose) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715915"></a>

## cv::colored_kinfu::ColoredKinFu::getCloud

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 235 · prototype

```
CV_WRAP void cv::colored_kinfu::ColoredKinFu::getCloud(OutputArray points,OutputArray normals,OutputArray colors=noArray ()) const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715916"></a>

## cv::colored_kinfu::ColoredKinFu::getPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 243 · prototype

```
CV_WRAP void cv::colored_kinfu::ColoredKinFu::getPoints(OutputArray points) const
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715917"></a>

## cv::colored_kinfu::ColoredKinFu::getNormals

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 249 · prototype

```
CV_WRAP void cv::colored_kinfu::ColoredKinFu::getNormals(InputArray points,OutputArray normals) const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715918"></a>

## cv::colored_kinfu::ColoredKinFu::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 255 · prototype

```
CV_WRAP void cv::colored_kinfu::ColoredKinFu::reset()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715919"></a>

## cv::colored_kinfu::ColoredKinFu::getPose

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 258 · prototype

```
const Affine3f cv::colored_kinfu::ColoredKinFu::getPose() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715920"></a>

## cv::colored_kinfu::ColoredKinFu::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/colored_kinfu.hpp, строка 266 · prototype

```
CV_WRAP bool cv::colored_kinfu::ColoredKinFu::update(InputArray depth,InputArray rgb)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-715921"></a>

## cv::rgbd::isValidDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 27 · function

```
CV_EXPORTS bool cv::rgbd::isValidDepth(const float & depth)
```

AST · строки 27–30

```
29 Возвращает !cvIsNaN(depth)
```

<a id="sym-715922"></a>

## cv::rgbd::isValidDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 33 · function

```
CV_EXPORTS bool cv::rgbd::isValidDepth(const double & depth)
```

AST · строки 33–36

```
35 Возвращает !cvIsNaN(depth)
```

<a id="sym-715923"></a>

## cv::rgbd::isValidDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 39 · function

```
CV_EXPORTS bool cv::rgbd::isValidDepth(const short int & depth)
```

AST · строки 39–42

```
41 Возвращает (depth != std::numeric_limits<short int>::min()) && (depth != std::numeric_limits<short int>::max())
```

<a id="sym-715924"></a>

## cv::rgbd::isValidDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 45 · function

```
CV_EXPORTS bool cv::rgbd::isValidDepth(const unsigned short int & depth)
```

AST · строки 45–49

```
47 Возвращает (depth != std::numeric_limits<unsigned short int>::min()) && (depth != std::numeric_limits<unsigned short int>::max())
```

<a id="sym-715925"></a>

## cv::rgbd::isValidDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 52 · function

```
CV_EXPORTS bool cv::rgbd::isValidDepth(const int & depth)
```

AST · строки 52–55

```
54 Возвращает (depth != std::numeric_limits<int>::min()) && (depth != std::numeric_limits<int>::max())
```

<a id="sym-715926"></a>

## cv::rgbd::isValidDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 58 · function

```
CV_EXPORTS bool cv::rgbd::isValidDepth(const unsigned int & depth)
```

AST · строки 58–61

```
60 Возвращает (depth != std::numeric_limits<unsigned int>::min()) && (depth != std::numeric_limits<unsigned int>::max())
```

<a id="sym-715927"></a>

## cv::rgbd::RgbdNormals::RgbdNormals

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 83 · function

```
cv::rgbd::RgbdNormals::RgbdNormals()
```

AST · строки 83–93

```
84 Инициализирует — : rows_(0), cols_(0), depth_(0), K_(Mat()), window_size_(0), method_(RGBD_NORMALS_METHOD_FALS), rgbd_normals_impl_(0)
92 Пустое тело функции.
```

<a id="sym-715928"></a>

## cv::rgbd::RgbdNormals::RgbdNormals

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 103 · prototype

```
cv::rgbd::RgbdNormals::RgbdNormals(int rows,int cols,int depth,InputArray K,int window_size=5,int method=RgbdNormals::RGBD_NORMALS_METHOD_FALS)
```

Комментарий исходника

```
Constructor
@param rows the number of rows of the depth image normals will be computed on
@param cols the number of cols of the depth image normals will be computed on
@param depth the depth of the normals (only CV_32F or CV_64F)
@param K the calibration matrix to use
@param window_size the window size to compute the normals: can only be 1,3,5 or 7
@param method one of the methods to use: RGBD_NORMALS_METHOD_SRI, RGBD_NORMALS_METHOD_FALS
```

<a id="sym-715929"></a>

## cv::rgbd::RgbdNormals::~RgbdNormals

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 106 · prototype

```
cv::rgbd::RgbdNormals::~RgbdNormals()
```

Реализация для этой записи пока не установлена.

<a id="sym-715930"></a>

## cv::rgbd::RgbdNormals::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 108 · prototype

```
CV_WRAP Ptr<RgbdNormals> cv::rgbd::RgbdNormals::create(int rows,int cols,int depth,InputArray K,int window_size=5,int method=RgbdNormals::RGBD_NORMALS_METHOD_FALS)
```

Реализация для этой записи пока не установлена.

<a id="sym-715931"></a>

## cv::rgbd::RgbdNormals::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 115 · prototype

```
cv::rgbd::RgbdNormals::CV_WRAP_AS(apply)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
Given a set of 3d points in a depth image, compute the normals at each point.
@param points a rows x cols x 3 matrix of CV_32F/CV64F or a rows x cols x 1 CV_U16S
@param normals a rows x cols x 3 matrix
```

<a id="sym-715932"></a>

## cv::rgbd::RgbdNormals::initialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 122 · prototype

```
CV_WRAP void cv::rgbd::RgbdNormals::initialize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715933"></a>

## cv::rgbd::RgbdNormals::getRows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 124 · function

```
CV_WRAP int cv::rgbd::RgbdNormals::getRows() const
```

AST · строки 124–127

```
126 Возвращает rows_
```

<a id="sym-715934"></a>

## cv::rgbd::RgbdNormals::setRows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 128 · function

```
CV_WRAP void cv::rgbd::RgbdNormals::setRows(int val)
```

Выполняет присваивание rows_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в rows_ значение val
```

<a id="sym-715935"></a>

## cv::rgbd::RgbdNormals::getCols

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 132 · function

```
CV_WRAP int cv::rgbd::RgbdNormals::getCols() const
```

AST · строки 132–135

```
134 Возвращает cols_
```

<a id="sym-715936"></a>

## cv::rgbd::RgbdNormals::setCols

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 136 · function

```
CV_WRAP void cv::rgbd::RgbdNormals::setCols(int val)
```

Выполняет присваивание cols_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в cols_ значение val
```

<a id="sym-715937"></a>

## cv::rgbd::RgbdNormals::getWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 140 · function

```
CV_WRAP int cv::rgbd::RgbdNormals::getWindowSize() const
```

AST · строки 140–143

```
142 Возвращает window_size_
```

<a id="sym-715938"></a>

## cv::rgbd::RgbdNormals::setWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 144 · function

```
CV_WRAP void cv::rgbd::RgbdNormals::setWindowSize(int val)
```

Выполняет присваивание window_size_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в window_size_ значение val
```

<a id="sym-715939"></a>

## cv::rgbd::RgbdNormals::getDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 148 · function

```
CV_WRAP int cv::rgbd::RgbdNormals::getDepth() const
```

AST · строки 148–151

```
150 Возвращает depth_
```

<a id="sym-715940"></a>

## cv::rgbd::RgbdNormals::setDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 152 · function

```
CV_WRAP void cv::rgbd::RgbdNormals::setDepth(int val)
```

Выполняет присваивание depth_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в depth_ значение val
```

<a id="sym-715941"></a>

## cv::rgbd::RgbdNormals::getK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 156 · function

```
CV_WRAP cv::Mat cv::rgbd::RgbdNormals::getK() const
```

AST · строки 156–159

```
158 Возвращает K_
```

<a id="sym-715942"></a>

## cv::rgbd::RgbdNormals::setK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 160 · function

```
CV_WRAP void cv::rgbd::RgbdNormals::setK(const cv::Mat & val)
```

Выполняет присваивание K_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в K_ значение val
```

<a id="sym-715943"></a>

## cv::rgbd::RgbdNormals::getMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 164 · function

```
CV_WRAP int cv::rgbd::RgbdNormals::getMethod() const
```

AST · строки 164–167

```
166 Возвращает method_
```

<a id="sym-715944"></a>

## cv::rgbd::RgbdNormals::setMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 168 · function

```
CV_WRAP void cv::rgbd::RgbdNormals::setMethod(int val)
```

Выполняет присваивание method_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в method_ значение val
```

<a id="sym-715945"></a>

## cv::rgbd::RgbdNormals::initialize_normals_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 175 · prototype

```
void cv::rgbd::RgbdNormals::initialize_normals_impl(int rows,int cols,int depth,const Mat & K,int window_size,int method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-715946"></a>

## cv::rgbd::DepthCleaner::DepthCleaner

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 198 · function

```
cv::rgbd::DepthCleaner::DepthCleaner()
```

AST · строки 198–205

```
199 Инициализирует — : depth_(0), window_size_(0), method_(DEPTH_CLEANER_NIL), depth_cleaner_impl_(0)
204 Пустое тело функции.
```

<a id="sym-715947"></a>

## cv::rgbd::DepthCleaner::DepthCleaner

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 212 · prototype

```
cv::rgbd::DepthCleaner::DepthCleaner(int depth,int window_size=5,int method=DepthCleaner::DEPTH_CLEANER_NIL)
```

Комментарий исходника

```
Constructor
@param depth the depth of the normals (only CV_32F or CV_64F)
@param window_size the window size to compute the normals: can only be 1,3,5 or 7
@param method one of the methods to use: RGBD_NORMALS_METHOD_SRI, RGBD_NORMALS_METHOD_FALS
```

<a id="sym-715948"></a>

## cv::rgbd::DepthCleaner::~DepthCleaner

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 214 · prototype

```
cv::rgbd::DepthCleaner::~DepthCleaner()
```

Реализация для этой записи пока не установлена.

<a id="sym-715949"></a>

## cv::rgbd::DepthCleaner::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 216 · prototype

```
CV_WRAP Ptr<DepthCleaner> cv::rgbd::DepthCleaner::create(int depth,int window_size=5,int method=DepthCleaner::DEPTH_CLEANER_NIL)
```

Реализация для этой записи пока не установлена.

<a id="sym-715950"></a>

## cv::rgbd::DepthCleaner::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 222 · prototype

```
cv::rgbd::DepthCleaner::CV_WRAP_AS(apply)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
Given a set of 3d points in a depth image, compute the normals at each point.
@param points a rows x cols x 3 matrix of CV_32F/CV64F or a rows x cols x 1 CV_U16S
@param depth a rows x cols matrix of the cleaned up depth
```

<a id="sym-715951"></a>

## cv::rgbd::DepthCleaner::initialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 229 · prototype

```
CV_WRAP void cv::rgbd::DepthCleaner::initialize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715952"></a>

## cv::rgbd::DepthCleaner::getWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 231 · function

```
CV_WRAP int cv::rgbd::DepthCleaner::getWindowSize() const
```

AST · строки 231–234

```
233 Возвращает window_size_
```

<a id="sym-715953"></a>

## cv::rgbd::DepthCleaner::setWindowSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 235 · function

```
CV_WRAP void cv::rgbd::DepthCleaner::setWindowSize(int val)
```

Выполняет присваивание window_size_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–238

```
237 Записывает в window_size_ значение val
```

<a id="sym-715954"></a>

## cv::rgbd::DepthCleaner::getDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 239 · function

```
CV_WRAP int cv::rgbd::DepthCleaner::getDepth() const
```

AST · строки 239–242

```
241 Возвращает depth_
```

<a id="sym-715955"></a>

## cv::rgbd::DepthCleaner::setDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 243 · function

```
CV_WRAP void cv::rgbd::DepthCleaner::setDepth(int val)
```

Выполняет присваивание depth_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в depth_ значение val
```

<a id="sym-715956"></a>

## cv::rgbd::DepthCleaner::getMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 247 · function

```
CV_WRAP int cv::rgbd::DepthCleaner::getMethod() const
```

AST · строки 247–250

```
249 Возвращает method_
```

<a id="sym-715957"></a>

## cv::rgbd::DepthCleaner::setMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 251 · function

```
CV_WRAP void cv::rgbd::DepthCleaner::setMethod(int val)
```

Выполняет присваивание method_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–254

```
253 Записывает в method_ значение val
```

<a id="sym-715958"></a>

## cv::rgbd::DepthCleaner::initialize_cleaner_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 258 · prototype

```
void cv::rgbd::DepthCleaner::initialize_cleaner_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-715959"></a>

## cv::rgbd::registerDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 287 · prototype

```
CV_EXPORTS_W void cv::rgbd::registerDepth(InputArray unregisteredCameraMatrix,InputArray registeredCameraMatrix,InputArray registeredDistCoeffs,InputArray Rt,InputArray unregisteredDepth,const Size & outputImagePlaneSize,OutputArray registeredDepth,bool depthDilation=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-715960"></a>

## cv::rgbd::depthTo3dSparse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 299 · prototype

```
CV_EXPORTS_W void cv::rgbd::depthTo3dSparse(InputArray depth,InputArray in_K,InputArray in_points,OutputArray points3d)
```

Реализация для этой записи пока не установлена.

<a id="sym-715961"></a>

## cv::rgbd::depthTo3d

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 312 · prototype

```
CV_EXPORTS_W void cv::rgbd::depthTo3d(InputArray depth,InputArray K,OutputArray points3d,InputArray mask=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-715962"></a>

## cv::rgbd::rescaleDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 325 · prototype

```
CV_EXPORTS_W void cv::rgbd::rescaleDepth(InputArray in,int depth,OutputArray out,double depth_factor=1000.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-715963"></a>

## cv::rgbd::RgbdPlane::RgbdPlane

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 337 · function

```
cv::rgbd::RgbdPlane::RgbdPlane(int method=RgbdPlane::RGBD_PLANE_METHOD_DEFAULT)
```

AST · строки 337–347

```
338 Инициализирует — : method_(method), block_size_(40), min_size_(block_size_*block_size_), threshold_(0.01), sensor_error_a_(0), sensor_error_b_(0), sensor_error_c_(0)
346 Пустое тело функции.
```

<a id="sym-715964"></a>

## cv::rgbd::RgbdPlane::RgbdPlane

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 358 · prototype

```
cv::rgbd::RgbdPlane::RgbdPlane(int method,int block_size,int min_size,double threshold,double sensor_error_a=0,double sensor_error_b=0,double sensor_error_c=0)
```

Комментарий исходника

```
Constructor
@param block_size The size of the blocks to look at for a stable MSE
@param min_size The minimum size of a cluster to be considered a plane
@param threshold The maximum distance of a point from a plane to belong to it (in meters)
@param sensor_error_a coefficient of the sensor error. 0 by default, 0.0075 for a Kinect
@param sensor_error_b coefficient of the sensor error. 0 by default
@param sensor_error_c coefficient of the sensor error. 0 by default
@param method The method to use to compute the planes.
```

<a id="sym-715965"></a>

## cv::rgbd::RgbdPlane::~RgbdPlane

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 362 · prototype

```
cv::rgbd::RgbdPlane::~RgbdPlane()
```

Реализация для этой записи пока не установлена.

<a id="sym-715966"></a>

## cv::rgbd::RgbdPlane::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 364 · prototype

```
CV_WRAP Ptr<RgbdPlane> cv::rgbd::RgbdPlane::create(int method,int block_size,int min_size,double threshold,double sensor_error_a=0,double sensor_error_b=0,double sensor_error_c=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-715967"></a>

## cv::rgbd::RgbdPlane::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 376 · prototype

```
cv::rgbd::RgbdPlane::CV_WRAP_AS(apply)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
Find The planes in a depth image
@param points3d the 3d points organized like the depth image: rows x cols with 3 channels
@param normals the normals for every point in the depth image
@param mask An image where each pixel is labeled with the plane it belongs to
       and 255 if it does not belong to any plane
@param plane_coefficients the coefficients of the corresponding planes (a,b,c,d) such that ax+by+cz+d=0, norm(a,b,c)=1
       and c < 0 (so that the normal points towards the camera)
```

<a id="sym-715968"></a>

## cv::rgbd::RgbdPlane::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 386 · prototype

```
cv::rgbd::RgbdPlane::CV_WRAP_AS(apply)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
Find The planes in a depth image but without doing a normal check, which is faster but less accurate
@param points3d the 3d points organized like the depth image: rows x cols with 3 channels
@param mask An image where each pixel is labeled with the plane it belongs to
       and 255 if it does not belong to any plane
@param plane_coefficients the coefficients of the corresponding planes (a,b,c,d) such that ax+by+cz+d=0
```

<a id="sym-715969"></a>

## cv::rgbd::RgbdPlane::getBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 389 · function

```
CV_WRAP int cv::rgbd::RgbdPlane::getBlockSize() const
```

AST · строки 389–392

```
391 Возвращает block_size_
```

<a id="sym-715970"></a>

## cv::rgbd::RgbdPlane::setBlockSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 393 · function

```
CV_WRAP void cv::rgbd::RgbdPlane::setBlockSize(int val)
```

Выполняет присваивание block_size_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 393–396

```
395 Записывает в block_size_ значение val
```

<a id="sym-715971"></a>

## cv::rgbd::RgbdPlane::getMinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 397 · function

```
CV_WRAP int cv::rgbd::RgbdPlane::getMinSize() const
```

AST · строки 397–400

```
399 Возвращает min_size_
```

<a id="sym-715972"></a>

## cv::rgbd::RgbdPlane::setMinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 401 · function

```
CV_WRAP void cv::rgbd::RgbdPlane::setMinSize(int val)
```

Выполняет присваивание min_size_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 401–404

```
403 Записывает в min_size_ значение val
```

<a id="sym-715973"></a>

## cv::rgbd::RgbdPlane::getMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 405 · function

```
CV_WRAP int cv::rgbd::RgbdPlane::getMethod() const
```

AST · строки 405–408

```
407 Возвращает method_
```

<a id="sym-715974"></a>

## cv::rgbd::RgbdPlane::setMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 409 · function

```
CV_WRAP void cv::rgbd::RgbdPlane::setMethod(int val)
```

Выполняет присваивание method_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 409–412

```
411 Записывает в method_ значение val
```

<a id="sym-715975"></a>

## cv::rgbd::RgbdPlane::getThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 413 · function

```
CV_WRAP double cv::rgbd::RgbdPlane::getThreshold() const
```

AST · строки 413–416

```
415 Возвращает threshold_
```

<a id="sym-715976"></a>

## cv::rgbd::RgbdPlane::setThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 417 · function

```
CV_WRAP void cv::rgbd::RgbdPlane::setThreshold(double val)
```

Выполняет присваивание threshold_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 417–420

```
419 Записывает в threshold_ значение val
```

<a id="sym-715977"></a>

## cv::rgbd::RgbdPlane::getSensorErrorA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 421 · function

```
CV_WRAP double cv::rgbd::RgbdPlane::getSensorErrorA() const
```

AST · строки 421–424

```
423 Возвращает sensor_error_a_
```

<a id="sym-715978"></a>

## cv::rgbd::RgbdPlane::setSensorErrorA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 425 · function

```
CV_WRAP void cv::rgbd::RgbdPlane::setSensorErrorA(double val)
```

Выполняет присваивание sensor_error_a_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 425–428

```
427 Записывает в sensor_error_a_ значение val
```

<a id="sym-715979"></a>

## cv::rgbd::RgbdPlane::getSensorErrorB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 429 · function

```
CV_WRAP double cv::rgbd::RgbdPlane::getSensorErrorB() const
```

AST · строки 429–432

```
431 Возвращает sensor_error_b_
```

<a id="sym-715980"></a>

## cv::rgbd::RgbdPlane::setSensorErrorB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 433 · function

```
CV_WRAP void cv::rgbd::RgbdPlane::setSensorErrorB(double val)
```

Выполняет присваивание sensor_error_b_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 433–436

```
435 Записывает в sensor_error_b_ значение val
```

<a id="sym-715981"></a>

## cv::rgbd::RgbdPlane::getSensorErrorC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 437 · function

```
CV_WRAP double cv::rgbd::RgbdPlane::getSensorErrorC() const
```

AST · строки 437–440

```
439 Возвращает sensor_error_c_
```

<a id="sym-715982"></a>

## cv::rgbd::RgbdPlane::setSensorErrorC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 441 · function

```
CV_WRAP void cv::rgbd::RgbdPlane::setSensorErrorC(double val)
```

Выполняет присваивание sensor_error_c_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 441–444

```
443 Записывает в sensor_error_c_ значение val
```

<a id="sym-715983"></a>

## cv::rgbd::RgbdFrame::RgbdFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 463 · prototype

```
cv::rgbd::RgbdFrame::RgbdFrame()
```

Вхождение вызова · строки 463–463

```
463 В теле другой функции вызывается RgbdFrame(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-715984"></a>

## cv::rgbd::RgbdFrame::RgbdFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 464 · prototype

```
cv::rgbd::RgbdFrame::RgbdFrame(const Mat & image,const Mat & depth,const Mat & mask=Mat (),const Mat & normals=Mat (),int ID=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-715985"></a>

## cv::rgbd::RgbdFrame::~RgbdFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 465 · prototype

```
cv::rgbd::RgbdFrame::~RgbdFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-715986"></a>

## cv::rgbd::RgbdFrame::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 467 · prototype

```
CV_WRAP Ptr<RgbdFrame> cv::rgbd::RgbdFrame::create(const Mat & image=Mat (),const Mat & depth=Mat (),const Mat & mask=Mat (),const Mat & normals=Mat (),int ID=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-715987"></a>

## cv::rgbd::RgbdFrame::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 470 · prototype

```
CV_WRAP void cv::rgbd::RgbdFrame::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-715988"></a>

## cv::rgbd::OdometryFrame::OdometryFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 497 · prototype

```
cv::rgbd::OdometryFrame::OdometryFrame()
```

Вхождение вызова · строки 497–497

```
497 В теле другой функции вызывается OdometryFrame(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-715989"></a>

## cv::rgbd::OdometryFrame::OdometryFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 498 · prototype

```
cv::rgbd::OdometryFrame::OdometryFrame(const Mat & image,const Mat & depth,const Mat & mask=Mat (),const Mat & normals=Mat (),int ID=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-715990"></a>

## cv::rgbd::OdometryFrame::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 500 · prototype

```
CV_WRAP Ptr<OdometryFrame> cv::rgbd::OdometryFrame::create(const Mat & image=Mat (),const Mat & depth=Mat (),const Mat & mask=Mat (),const Mat & normals=Mat (),int ID=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-715991"></a>

## cv::rgbd::OdometryFrame::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 503 · prototype

```
CV_WRAP void cv::rgbd::OdometryFrame::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-715992"></a>

## cv::rgbd::OdometryFrame::releasePyramids

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 506 · prototype

```
CV_WRAP void cv::rgbd::OdometryFrame::releasePyramids()
```

Реализация для этой записи пока не установлена.

<a id="sym-715993"></a>

## cv::rgbd::Odometry::DEFAULT_MIN_DEPTH

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 535 · function

```
CV_WRAP float cv::rgbd::Odometry::DEFAULT_MIN_DEPTH()
```

AST · строки 535–538

```
537 Возвращает 0.f
```

<a id="sym-715994"></a>

## cv::rgbd::Odometry::DEFAULT_MAX_DEPTH

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 540 · function

```
CV_WRAP float cv::rgbd::Odometry::DEFAULT_MAX_DEPTH()
```

AST · строки 540–543

```
542 Возвращает 4.f
```

<a id="sym-715995"></a>

## cv::rgbd::Odometry::DEFAULT_MAX_DEPTH_DIFF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 545 · function

```
CV_WRAP float cv::rgbd::Odometry::DEFAULT_MAX_DEPTH_DIFF()
```

AST · строки 545–548

```
547 Возвращает 0.07f
```

<a id="sym-715996"></a>

## cv::rgbd::Odometry::DEFAULT_MAX_POINTS_PART

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 550 · function

```
CV_WRAP float cv::rgbd::Odometry::DEFAULT_MAX_POINTS_PART()
```

AST · строки 550–553

```
552 Возвращает 0.07f
```

<a id="sym-715997"></a>

## cv::rgbd::Odometry::DEFAULT_MAX_TRANSLATION

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 555 · function

```
CV_WRAP float cv::rgbd::Odometry::DEFAULT_MAX_TRANSLATION()
```

AST · строки 555–558

```
557 Возвращает 0.15f
```

<a id="sym-715998"></a>

## cv::rgbd::Odometry::DEFAULT_MAX_ROTATION

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 560 · function

```
CV_WRAP float cv::rgbd::Odometry::DEFAULT_MAX_ROTATION()
```

AST · строки 560–563

```
562 Возвращает 15
```

<a id="sym-715999"></a>

## cv::rgbd::Odometry::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 584 · prototype

```
CV_WRAP bool cv::rgbd::Odometry::compute(const Mat & srcImage,const Mat & srcDepth,const Mat & srcMask,const Mat & dstImage,const Mat & dstDepth,const Mat & dstMask,OutputArray Rt,const Mat & initRt=Mat ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-716000"></a>

## cv::rgbd::Odometry::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/rgbd/depth.hpp, строка 590 · prototype

```
cv::rgbd::Odometry::CV_WRAP_AS(compute2)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
One more method to compute a transformation from the source frame to the destination one.
It is designed to save on computing the frame data (image pyramids, normals, etc.).
```

