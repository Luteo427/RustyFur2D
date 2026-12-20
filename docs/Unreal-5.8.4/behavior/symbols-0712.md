# Записи 711001–712000

[По модулям](README.md) · [Предыдущий том](symbols-0711.md) · [Следующий том](symbols-0713.md)

<a id="sym-711001"></a>

## cvIplImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 315 · prototype

```
CV_EXPORTS _IplImage cvIplImage(const cv::Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-711002"></a>

## _IplImage::_IplImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 361 · function

```
_IplImage::_IplImage()
```

AST · строки 361–365

```
363 Вызывает memset(this, 0, sizeof(*this))
364 Записывает в nSize значение sizeof(IplImage)
```

<a id="sym-711003"></a>

## _IplImage::_IplImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 366 · function

```
_IplImage::_IplImage(const cv::Mat & m)
```

AST · строки 366–366

```
366 Записывает в *this значение cvIplImage(m)
```

<a id="sym-711004"></a>

## cvIplImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 371 · function

```
CV_INLINE IplImage cvIplImage()
```

AST · строки 371–378

```
373 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
374   Объявляет — IplImage self = CV_STRUCT_INITIALIZER;
374   Записывает в self.nSize значение sizeof(IplImage)
374   Возвращает self
375   Ветка препроцессора — #else
376     Возвращает _IplImage()
```

<a id="sym-711005"></a>

## cvMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 454 · prototype

```
CV_INLINE CvMat cvMat(const cv::Mat & m)
```

[Разбор связанной реализации](symbols-0712.md#sym-711009)

<a id="sym-711006"></a>

## CvMat::CvMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 504 · function

```
CvMat::CvMat()
```

AST · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-711007"></a>

## CvMat::CvMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 505 · function

```
CvMat::CvMat(const cv::Mat & m)
```

AST · строки 505–505

```
505 Записывает в *this значение cvMat(m)
```

<a id="sym-711008"></a>

## cvMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 551 · function

```
CV_INLINE CvMat cvMat(int rows,int cols,int type,void * data CV_DEFAULT (NULL))
```

AST · строки 551–566

```
553 Объявляет — CvMat m;
555 Вызывает assert( (unsigned)CV_MAT_DEPTH(type) <= CV_64F )
556 Записывает в type значение CV_MAT_TYPE(type)
557 Записывает в m.type значение CV_MAT_MAGIC_VAL | CV_MAT_CONT_FLAG | type
558 Записывает в m.cols значение cols
559 Записывает в m.rows значение rows
560 Записывает в m.step значение m.cols*CV_ELEM_SIZE(type)
561 Записывает в m.data.ptr значение (uchar*)data
562 Записывает в m.refcount значение NULL
563 Записывает в m.hdr_refcount значение 0
565 Возвращает m
```

<a id="sym-711009"></a>

## cvMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 570 · function

```
CV_INLINE CvMat cvMat(const cv::Mat & m)
```

AST · строки 570–578

```
572 Объявляет — CvMat self;
573 Вызывает CV_DbgAssert(m.dims <= 2)
574 Записывает в self значение cvMat(m.rows, m.dims == 1 ? 1 : m.cols, m.type(), m.data)
575 Записывает в self.step значение (int)m.step[0]
576 Записывает в self.type значение (self.type & ~cv::Mat::CONTINUOUS_FLAG) | (m.flags & cv::Mat::CONTINUOUS_FLAG)
577 Возвращает self
```

<a id="sym-711010"></a>

## cvMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 579 · function

```
CV_INLINE CvMat cvMat()
```

AST · строки 579–586

```
581 Ветка препроцессора — #if !defined(CV__ENABLE_C_API_CTORS)
582   Объявляет — CvMat self = CV_STRUCT_INITIALIZER;
582   Возвращает self
583   Ветка препроцессора — #else
584     Возвращает CvMat()
```

<a id="sym-711011"></a>

## cvMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 587 · function

```
CV_INLINE CvMat cvMat(const CvMat & m)
```

AST · строки 587–594

```
589 Ветка препроцессора — #if !defined(CV__ENABLE_C_API_CTORS)
590   Объявляет — CvMat self = CV_STRUCT_INITIALIZER;
590   Вызывает memcpy(&self, &m, sizeof(self))
590   Возвращает self
591   Ветка препроцессора — #else
592     Возвращает CvMat(m)
```

<a id="sym-711012"></a>

## cvmGet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 619 · function

```
CV_INLINE double cvmGet(const CvMat * mat,int row,int col)
```

AST · строки 619–634

```
621 Объявляет — int type;
623 Записывает в type значение CV_MAT_TYPE(mat->type)
624 Вызывает assert( (unsigned)row < (unsigned)mat->rows && (unsigned)col < (unsigned)mat->cols )
627 Если ( type == CV_32FC1 )
628   Возвращает ((float*)(void*)(mat->data.ptr + (size_t)mat->step*row))[col]
629 Иначе
631   Вызывает assert( type == CV_64FC1 )
632   Возвращает ((double*)(void*)(mat->data.ptr + (size_t)mat->step*row))[col]
```

<a id="sym-711013"></a>

## cvmSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 646 · function

```
CV_INLINE void cvmSet(CvMat * mat,int row,int col,double value)
```

AST · строки 646–660

```
648 Объявляет — int type;
649 Записывает в type значение CV_MAT_TYPE(mat->type)
650 Вызывает assert( (unsigned)row < (unsigned)mat->rows && (unsigned)col < (unsigned)mat->cols )
653 Если ( type == CV_32FC1 )
654   Записывает в ((float*)(void*)(mat->data.ptr + (size_t)mat->step*row))[col] значение (float)value
655 Иначе
657   Вызывает assert( type == CV_64FC1 )
658   Записывает в ((double*)(void*)(mat->data.ptr + (size_t)mat->step*row))[col] значение value
```

<a id="sym-711014"></a>

## cvIplDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 663 · function

```
CV_INLINE int cvIplDepth(int type)
```

AST · строки 663–668

```
665 Объявляет — int depth = CV_MAT_DEPTH(type);
666 Возвращает CV_ELEM_SIZE1(depth)*8 | (depth == CV_8S || depth == CV_16S || depth == CV_32S ? IPL_DEPTH_SIGN : 0)
```

<a id="sym-711015"></a>

## cvMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 682 · prototype

```
CV_EXPORTS CvMatND cvMatND(const cv::Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-711016"></a>

## CvMatND::CvMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 714 · function

```
CvMatND::CvMatND()
```

AST · строки 714–714

```
714 Пустое тело функции.
```

<a id="sym-711017"></a>

## CvMatND::CvMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 715 · function

```
CvMatND::CvMatND(const cv::Mat & m)
```

AST · строки 715–715

```
715 Записывает в *this значение cvMatND(m)
```

<a id="sym-711018"></a>

## cvMatND

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 721 · function

```
CV_INLINE CvMatND cvMatND()
```

AST · строки 721–728

```
723 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
724   Объявляет — CvMatND self = CV_STRUCT_INITIALIZER;
724   Возвращает self
725   Ветка препроцессора — #else
726     Возвращает CvMatND()
```

<a id="sym-711019"></a>

## CvSparseMat::copyToSparseMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 761 · prototype

```
CV_EXPORTS void CvSparseMat::copyToSparseMat(cv::SparseMat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711020"></a>

## cvCreateSparseMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 767 · prototype

```
CV_EXPORTS CvSparseMat * cvCreateSparseMat(const cv::SparseMat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-711021"></a>

## CvRect::CvRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 855 · function

```
CvRect::CvRect()
```

AST · строки 855–855

```
855 Пустое тело функции.
```

<a id="sym-711022"></a>

## CvRect::CvRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 856 · function

```
CvRect::CvRect(const std::initializer_list<_Tp> list)
```

AST · строки 856–864

```
858 Вызывает CV_Assert(list.size() == 0 || list.size() == 4)
859 Записывает в x значение y = width = height = 0
860 Если (list.size() == 4)
862   Записывает в x значение list.begin()[0]
862   Записывает в y значение list.begin()[1]
862   Записывает в width значение list.begin()[2]
862   Записывает в height значение list.begin()[3]
```

<a id="sym-711023"></a>

## CvRect::CvRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 866 · function

```
CvRect::CvRect(int _x=0,int _y=0,int w=0,int h=0)
```

AST · строки 866–866

```
866 Инициализирует — : x(_x), y(_y), width(w), height(h)
866 Пустое тело функции.
```

<a id="sym-711024"></a>

## CvRect::CvRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 868 · function

```
CvRect::CvRect(const cv::Rect_<_Tp> & r)
```

AST · строки 868–868

```
868 Инициализирует — : x(cv::saturate_cast<int>(r.x)), y(cv::saturate_cast<int>(r.y)), width(cv::saturate_cast<int>(r.width)), height(cv::saturate_cast<int>(r.height))
868 Пустое тело функции.
```

<a id="sym-711025"></a>

## CvRect::operator cv::Rect_<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 872 · function

```
CvRect::operator cv::Rect_<_Tp>() const
```

Границы Ctags · строки 872–872

```
872 Возвращает cv::Rect_<_Tp>((_Tp)x, (_Tp)y, (_Tp)width, (_Tp)height)
```

<a id="sym-711026"></a>

## cvRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 878 · function

```
CV_INLINE CvRect cvRect(int x,int y,int width,int height)
```

AST · строки 878–886

```
880 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
881   Объявляет — CvRect r = {x, y, width, height};
882   Ветка препроцессора — #else
883     Объявляет — CvRect r(x, y , width, height);
885 Возвращает r
```

<a id="sym-711027"></a>

## cvRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 888 · function

```
CV_INLINE CvRect cvRect(const cv::Rect & rc)
```

Возвращает результат cvRect с аргументами rc.x, rc.y, rc.width, rc.height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–888

```
888 Возвращает cvRect(rc.x, rc.y, rc.width, rc.height)
```

<a id="sym-711028"></a>

## cvRectToROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 891 · function

```
CV_INLINE IplROI cvRectToROI(CvRect rect,int coi)
```

AST · строки 891–901

```
893 Объявляет — IplROI roi;
894 Записывает в roi.xOffset значение rect.x
895 Записывает в roi.yOffset значение rect.y
896 Записывает в roi.width значение rect.width
897 Записывает в roi.height значение rect.height
898 Записывает в roi.coi значение coi
900 Возвращает roi
```

<a id="sym-711029"></a>

## cvROIToRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 904 · function

```
CV_INLINE CvRect cvROIToRect(IplROI roi)
```

Возвращает результат cvRect с аргументами  roi.xOffset, roi.yOffset, roi.width, roi.height . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–907

```
906 Возвращает cvRect( roi.xOffset, roi.yOffset, roi.width, roi.height )
```

<a id="sym-711030"></a>

## CvTermCriteria::CvTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 925 · function

```
CvTermCriteria::CvTermCriteria(int _type=0,int _iter=0,double _eps=0)
```

AST · строки 925–925

```
925 Инициализирует — : type(_type), max_iter(_iter), epsilon(_eps)
925 Пустое тело функции.
```

<a id="sym-711031"></a>

## CvTermCriteria::CvTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 926 · function

```
CvTermCriteria::CvTermCriteria(const cv::TermCriteria & t)
```

AST · строки 926–926

```
926 Инициализирует — : type(t.type), max_iter(t.maxCount), epsilon(t.epsilon)
926 Пустое тело функции.
```

<a id="sym-711032"></a>

## CvTermCriteria::operator cv::TermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 929 · function

```
CvTermCriteria::operator cv::TermCriteria() const
```

Возвращает результат cv::TermCriteria с аргументами type, max_iter, epsilon. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 929–929

```
929 Возвращает cv::TermCriteria(type, max_iter, epsilon)
```

<a id="sym-711033"></a>

## cvTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 934 · function

```
CV_INLINE CvTermCriteria cvTermCriteria(int type,int max_iter,double epsilon)
```

AST · строки 934–942

```
936 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
937   Объявляет — CvTermCriteria t = { type, max_iter, (float)epsilon};
938   Ветка препроцессора — #else
939     Объявляет — CvTermCriteria t(type, max_iter, epsilon);
941 Возвращает t
```

<a id="sym-711034"></a>

## cvTermCriteria

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 944 · function

```
CV_INLINE CvTermCriteria cvTermCriteria(const cv::TermCriteria & t)
```

Возвращает результат cvTermCriteria с аргументами t.type, t.maxCount, t.epsilon. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 944–944

```
944 Возвращает cvTermCriteria(t.type, t.maxCount, t.epsilon)
```

<a id="sym-711035"></a>

## CvPoint::CvPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 956 · function

```
CvPoint::CvPoint()
```

AST · строки 956–956

```
956 Пустое тело функции.
```

<a id="sym-711036"></a>

## CvPoint::CvPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 957 · function

```
CvPoint::CvPoint(const std::initializer_list<_Tp> list)
```

AST · строки 957–965

```
959 Вызывает CV_Assert(list.size() == 0 || list.size() == 2)
960 Записывает в x значение y = 0
961 Если (list.size() == 2)
963   Записывает в x значение list.begin()[0]
963   Записывает в y значение list.begin()[1]
```

<a id="sym-711037"></a>

## CvPoint::CvPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 967 · function

```
CvPoint::CvPoint(int _x=0,int _y=0)
```

AST · строки 967–967

```
967 Инициализирует — : x(_x), y(_y)
967 Пустое тело функции.
```

<a id="sym-711038"></a>

## CvPoint::CvPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 969 · function

```
CvPoint::CvPoint(const cv::Point_<_Tp> & pt)
```

AST · строки 969–969

```
969 Инициализирует — : x((int)pt.x), y((int)pt.y)
969 Пустое тело функции.
```

<a id="sym-711039"></a>

## CvPoint::operator cv::Point_<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 973 · function

```
CvPoint::operator cv::Point_<_Tp>() const
```

Границы Ctags · строки 973–973

```
973 Возвращает cv::Point_<_Tp>(cv::saturate_cast<_Tp>(x), cv::saturate_cast<_Tp>(y))
```

<a id="sym-711040"></a>

## cvPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 979 · function

```
CV_INLINE CvPoint cvPoint(int x,int y)
```

AST · строки 979–987

```
981 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
982   Объявляет — CvPoint p = {x, y};
983   Ветка препроцессора — #else
984     Объявляет — CvPoint p(x, y);
986 Возвращает p
```

<a id="sym-711041"></a>

## cvPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 989 · function

```
CV_INLINE CvPoint cvPoint(const cv::Point & pt)
```

Возвращает результат cvPoint с аргументами pt.x, pt.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 989–989

```
989 Возвращает cvPoint(pt.x, pt.y)
```

<a id="sym-711042"></a>

## CvPoint2D32f::CvPoint2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 998 · function

```
CvPoint2D32f::CvPoint2D32f()
```

AST · строки 998–998

```
998 Пустое тело функции.
```

<a id="sym-711043"></a>

## CvPoint2D32f::CvPoint2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 999 · function

```
CvPoint2D32f::CvPoint2D32f(const std::initializer_list<_Tp> list)
```

AST · строки 999–1007

```
1001 Вызывает CV_Assert(list.size() == 0 || list.size() == 2)
1002 Записывает в x значение y = 0
1003 Если (list.size() == 2)
1005   Записывает в x значение list.begin()[0]
1005   Записывает в y значение list.begin()[1]
```

<a id="sym-711044"></a>

## CvPoint2D32f::CvPoint2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1009 · function

```
CvPoint2D32f::CvPoint2D32f(float _x=0,float _y=0)
```

AST · строки 1009–1009

```
1009 Инициализирует — : x(_x), y(_y)
1009 Пустое тело функции.
```

<a id="sym-711045"></a>

## CvPoint2D32f::CvPoint2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1011 · function

```
CvPoint2D32f::CvPoint2D32f(const cv::Point_<_Tp> & pt)
```

AST · строки 1011–1011

```
1011 Инициализирует — : x((float)pt.x), y((float)pt.y)
1011 Пустое тело функции.
```

<a id="sym-711046"></a>

## CvPoint2D32f::operator cv::Point_<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1015 · function

```
CvPoint2D32f::operator cv::Point_<_Tp>() const
```

Границы Ctags · строки 1015–1015

```
1015 Возвращает cv::Point_<_Tp>(cv::saturate_cast<_Tp>(x), cv::saturate_cast<_Tp>(y))
```

<a id="sym-711047"></a>

## cvPoint2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1021 · function

```
CV_INLINE CvPoint2D32f cvPoint2D32f(double x,double y)
```

AST · строки 1021–1029

```
1023 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1024   Объявляет — CvPoint2D32f p = { (float)x, (float)y };
1025   Ветка препроцессора — #else
1026     Объявляет — CvPoint2D32f p((float)x, (float)y);
1028 Возвращает p
```

<a id="sym-711048"></a>

## cvPoint2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1033 · function

```
CvPoint2D32f cvPoint2D32f(const cv::Point_<_Tp> & pt)
```

AST · строки 1033–1041

```
1035 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1036   Объявляет — CvPoint2D32f p = { (float)pt.x, (float)pt.y };
1037   Ветка препроцессора — #else
1038     Объявляет — CvPoint2D32f p((float)pt.x, (float)pt.y);
1040 Возвращает p
```

<a id="sym-711049"></a>

## cvPointTo32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1045 · function

```
CV_INLINE CvPoint2D32f cvPointTo32f(CvPoint point)
```

AST · строки 1045–1048

```
1047 Возвращает cvPoint2D32f( (float)point.x, (float)point.y )
```

<a id="sym-711050"></a>

## cvPointFrom32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1051 · function

```
CV_INLINE CvPoint cvPointFrom32f(CvPoint2D32f point)
```

AST · строки 1051–1059

```
1053 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1054   Объявляет — CvPoint ipt = { cvRound(point.x), cvRound(point.y) };
1055   Ветка препроцессора — #else
1056     Объявляет — CvPoint ipt(cvRound(point.x), cvRound(point.y));
1058 Возвращает ipt
```

<a id="sym-711051"></a>

## CvPoint3D32f::CvPoint3D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1069 · function

```
CvPoint3D32f::CvPoint3D32f()
```

AST · строки 1069–1069

```
1069 Пустое тело функции.
```

<a id="sym-711052"></a>

## CvPoint3D32f::CvPoint3D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1070 · function

```
CvPoint3D32f::CvPoint3D32f(const std::initializer_list<_Tp> list)
```

AST · строки 1070–1078

```
1072 Вызывает CV_Assert(list.size() == 0 || list.size() == 3)
1073 Записывает в x значение y = z = 0
1074 Если (list.size() == 3)
1076   Записывает в x значение list.begin()[0]
1076   Записывает в y значение list.begin()[1]
1076   Записывает в z значение list.begin()[2]
```

<a id="sym-711053"></a>

## CvPoint3D32f::CvPoint3D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1080 · function

```
CvPoint3D32f::CvPoint3D32f(float _x=0,float _y=0,float _z=0)
```

AST · строки 1080–1080

```
1080 Инициализирует — : x(_x), y(_y), z(_z)
1080 Пустое тело функции.
```

<a id="sym-711054"></a>

## CvPoint3D32f::CvPoint3D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1082 · function

```
CvPoint3D32f::CvPoint3D32f(const cv::Point3_<_Tp> & pt)
```

AST · строки 1082–1082

```
1082 Инициализирует — : x((float)pt.x), y((float)pt.y), z((float)pt.z)
1082 Пустое тело функции.
```

<a id="sym-711055"></a>

## CvPoint3D32f::operator cv::Point3_<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1086 · function

```
CvPoint3D32f::operator cv::Point3_<_Tp>() const
```

Границы Ctags · строки 1086–1086

```
1086 Возвращает cv::Point3_<_Tp>(cv::saturate_cast<_Tp>(x), cv::saturate_cast<_Tp>(y), cv::saturate_cast<_Tp>(z))
```

<a id="sym-711056"></a>

## cvPoint3D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1092 · function

```
CV_INLINE CvPoint3D32f cvPoint3D32f(double x,double y,double z)
```

AST · строки 1092–1100

```
1094 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1095   Объявляет — CvPoint3D32f p = { (float)x, (float)y, (float)z };
1096   Ветка препроцессора — #else
1097     Объявляет — CvPoint3D32f p((float)x, (float)y, (float)z);
1099 Возвращает p
```

<a id="sym-711057"></a>

## cvPoint3D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1104 · function

```
CvPoint3D32f cvPoint3D32f(const cv::Point3_<_Tp> & pt)
```

AST · строки 1104–1112

```
1106 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1107   Объявляет — CvPoint3D32f p = { (float)pt.x, (float)pt.y, (float)pt.z };
1108   Ветка препроцессора — #else
1109     Объявляет — CvPoint3D32f p((float)pt.x, (float)pt.y, (float)pt.z);
1111 Возвращает p
```

<a id="sym-711058"></a>

## CvPoint2D64f::CvPoint2D64f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1121 · function

```
CvPoint2D64f::CvPoint2D64f()
```

AST · строки 1121–1121

```
1121 Пустое тело функции.
```

<a id="sym-711059"></a>

## CvPoint2D64f::CvPoint2D64f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1122 · function

```
CvPoint2D64f::CvPoint2D64f(const std::initializer_list<_Tp> list)
```

AST · строки 1122–1130

```
1124 Вызывает CV_Assert(list.size() == 0 || list.size() == 2)
1125 Записывает в x значение y = 0
1126 Если (list.size() == 2)
1128   Записывает в x значение list.begin()[0]
1128   Записывает в y значение list.begin()[1]
```

<a id="sym-711060"></a>

## cvPoint2D64f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1136 · function

```
CV_INLINE CvPoint2D64f cvPoint2D64f(double x,double y)
```

AST · строки 1136–1140

```
1138 Объявляет — CvPoint2D64f p = { x, y };
1139 Возвращает p
```

<a id="sym-711061"></a>

## CvPoint3D64f::CvPoint3D64f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1149 · function

```
CvPoint3D64f::CvPoint3D64f()
```

AST · строки 1149–1149

```
1149 Пустое тело функции.
```

<a id="sym-711062"></a>

## CvPoint3D64f::CvPoint3D64f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1150 · function

```
CvPoint3D64f::CvPoint3D64f(const std::initializer_list<_Tp> list)
```

AST · строки 1150–1158

```
1152 Вызывает CV_Assert(list.size() == 0 || list.size() == 3)
1153 Записывает в x значение y = z = 0
1154 Если (list.size() == 3)
1156   Записывает в x значение list.begin()[0]
1156   Записывает в y значение list.begin()[1]
1156   Записывает в z значение list.begin()[2]
```

<a id="sym-711063"></a>

## cvPoint3D64f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1164 · function

```
CV_INLINE CvPoint3D64f cvPoint3D64f(double x,double y,double z)
```

AST · строки 1164–1168

```
1166 Объявляет — CvPoint3D64f p = { x, y, z };
1167 Возвращает p
```

<a id="sym-711064"></a>

## CvSize::CvSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1179 · function

```
CvSize::CvSize()
```

AST · строки 1179–1179

```
1179 Пустое тело функции.
```

<a id="sym-711065"></a>

## CvSize::CvSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1180 · function

```
CvSize::CvSize(const std::initializer_list<_Tp> list)
```

AST · строки 1180–1188

```
1182 Вызывает CV_Assert(list.size() == 0 || list.size() == 2)
1183 Записывает в width значение 0
1183 Записывает в height значение 0
1184 Если (list.size() == 2)
1186   Записывает в width значение list.begin()[0]
1186   Записывает в height значение list.begin()[1]
```

<a id="sym-711066"></a>

## CvSize::CvSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1190 · function

```
CvSize::CvSize(int w=0,int h=0)
```

AST · строки 1190–1190

```
1190 Инициализирует — : width(w), height(h)
1190 Пустое тело функции.
```

<a id="sym-711067"></a>

## CvSize::CvSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1192 · function

```
CvSize::CvSize(const cv::Size_<_Tp> & sz)
```

AST · строки 1192–1192

```
1192 Инициализирует — : width(cv::saturate_cast<int>(sz.width)), height(cv::saturate_cast<int>(sz.height))
1192 Пустое тело функции.
```

<a id="sym-711068"></a>

## CvSize::operator cv::Size_<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1196 · function

```
CvSize::operator cv::Size_<_Tp>() const
```

Границы Ctags · строки 1196–1196

```
1196 Возвращает cv::Size_<_Tp>(cv::saturate_cast<_Tp>(width), cv::saturate_cast<_Tp>(height))
```

<a id="sym-711069"></a>

## cvSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1202 · function

```
CV_INLINE CvSize cvSize(int width,int height)
```

AST · строки 1202–1210

```
1204 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1205   Объявляет — CvSize s = { width, height };
1206   Ветка препроцессора — #else
1207     Объявляет — CvSize s(width, height);
1209 Возвращает s
```

<a id="sym-711070"></a>

## cvSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1213 · function

```
CV_INLINE CvSize cvSize(const cv::Size & sz)
```

AST · строки 1213–1221

```
1215 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1216   Объявляет — CvSize s = { sz.width, sz.height };
1217   Ветка препроцессора — #else
1218     Объявляет — CvSize s(sz.width, sz.height);
1220 Возвращает s
```

<a id="sym-711071"></a>

## CvSize2D32f::CvSize2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1230 · function

```
CvSize2D32f::CvSize2D32f()
```

AST · строки 1230–1230

```
1230 Пустое тело функции.
```

<a id="sym-711072"></a>

## CvSize2D32f::CvSize2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1231 · function

```
CvSize2D32f::CvSize2D32f(const std::initializer_list<_Tp> list)
```

AST · строки 1231–1239

```
1233 Вызывает CV_Assert(list.size() == 0 || list.size() == 2)
1234 Записывает в width значение 0
1234 Записывает в height значение 0
1235 Если (list.size() == 2)
1237   Записывает в width значение list.begin()[0]
1237   Записывает в height значение list.begin()[1]
```

<a id="sym-711073"></a>

## CvSize2D32f::CvSize2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1241 · function

```
CvSize2D32f::CvSize2D32f(float w=0,float h=0)
```

AST · строки 1241–1241

```
1241 Инициализирует — : width(w), height(h)
1241 Пустое тело функции.
```

<a id="sym-711074"></a>

## CvSize2D32f::CvSize2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1243 · function

```
CvSize2D32f::CvSize2D32f(const cv::Size_<_Tp> & sz)
```

AST · строки 1243–1243

```
1243 Инициализирует — : width(cv::saturate_cast<float>(sz.width)), height(cv::saturate_cast<float>(sz.height))
1243 Пустое тело функции.
```

<a id="sym-711075"></a>

## CvSize2D32f::operator cv::Size_<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1247 · function

```
CvSize2D32f::operator cv::Size_<_Tp>() const
```

Границы Ctags · строки 1247–1247

```
1247 Возвращает cv::Size_<_Tp>(cv::saturate_cast<_Tp>(width), cv::saturate_cast<_Tp>(height))
```

<a id="sym-711076"></a>

## cvSize2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1253 · function

```
CV_INLINE CvSize2D32f cvSize2D32f(double width,double height)
```

AST · строки 1253–1261

```
1255 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1256   Объявляет — CvSize2D32f s = { (float)width, (float)height };
1257   Ветка препроцессора — #else
1258     Объявляет — CvSize2D32f s((float)width, (float)height);
1260 Возвращает s
```

<a id="sym-711077"></a>

## cvSize2D32f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1264 · function

```
CvSize2D32f cvSize2D32f(const cv::Size_<_Tp> & sz)
```

AST · строки 1264–1272

```
1266 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1267   Объявляет — CvSize2D32f s = { (float)sz.width, (float)sz.height };
1268   Ветка препроцессора — #else
1269     Объявляет — CvSize2D32f s((float)sz.width, (float)sz.height);
1271 Возвращает s
```

<a id="sym-711078"></a>

## CvBox2D::CvBox2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1285 · function

```
CvBox2D::CvBox2D(CvPoint2D32f c=CvPoint2D32f (),CvSize2D32f s=CvSize2D32f (),float a=0)
```

AST · строки 1285–1285

```
1285 Инициализирует — : center(c), size(s), angle(a)
1285 Пустое тело функции.
```

<a id="sym-711079"></a>

## CvBox2D::CvBox2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1286 · function

```
CvBox2D::CvBox2D(const cv::RotatedRect & rr)
```

AST · строки 1286–1286

```
1286 Инициализирует — : center(rr.center), size(rr.size), angle(rr.angle)
1286 Пустое тело функции.
```

<a id="sym-711080"></a>

## CvBox2D::operator cv::RotatedRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1289 · function

```
CvBox2D::operator cv::RotatedRect() const
```

Возвращает результат cv::RotatedRect с аргументами center, size, angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1289–1289

```
1289 Возвращает cv::RotatedRect(center, size, angle)
```

<a id="sym-711081"></a>

## cvBox2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1296 · function

```
CV_INLINE CvBox2D cvBox2D(CvPoint2D32f c=CvPoint2D32f (),CvSize2D32f s=CvSize2D32f (),float a=0)
```

AST · строки 1296–1303

```
1298 Объявляет — CvBox2D self;
1299 Записывает в self.center значение c
1300 Записывает в self.size значение s
1301 Записывает в self.angle значение a
1302 Возвращает self
```

<a id="sym-711082"></a>

## cvBox2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1304 · function

```
CV_INLINE CvBox2D cvBox2D(const cv::RotatedRect & rr)
```

AST · строки 1304–1311

```
1306 Объявляет — CvBox2D self;
1307 Записывает в self.center значение cvPoint2D32f(rr.center)
1308 Записывает в self.size значение cvSize2D32f(rr.size)
1309 Записывает в self.angle значение rr.angle
1310 Возвращает self
```

<a id="sym-711083"></a>

## CvSlice::CvSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1341 · function

```
CvSlice::CvSlice()
```

AST · строки 1341–1341

```
1341 Пустое тело функции.
```

<a id="sym-711084"></a>

## CvSlice::CvSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1342 · function

```
CvSlice::CvSlice(const std::initializer_list<_Tp> list)
```

AST · строки 1342–1350

```
1344 Вызывает CV_Assert(list.size() == 0 || list.size() == 2)
1345 Записывает в start_index значение end_index = 0
1346 Если (list.size() == 2)
1348   Записывает в start_index значение list.begin()[0]
1348   Записывает в end_index значение list.begin()[1]
```

<a id="sym-711085"></a>

## CvSlice::CvSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1353 · function

```
CvSlice::CvSlice(int start=0,int end=0)
```

AST · строки 1353–1353

```
1353 Инициализирует — : start_index(start), end_index(end)
1353 Пустое тело функции.
```

<a id="sym-711086"></a>

## CvSlice::CvSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1354 · function

```
CvSlice::CvSlice(const cv::Range & r)
```

AST · строки 1354–1354

```
1354 Записывает в *this значение (r.start != INT_MIN && r.end != INT_MAX) ? CvSlice(r.start, r.end) : CvSlice(0, CV_WHOLE_SEQ_END_INDEX)
```

<a id="sym-711087"></a>

## CvSlice::operator cv::Range

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1355 · function

```
CvSlice::operator cv::Range() const
```

Границы Ctags · строки 1355–1355

```
1355 Возвращает (start_index == 0 && end_index == CV_WHOLE_SEQ_END_INDEX ) ? cv::Range::all() : cv::Range(start_index, end_index)
```

<a id="sym-711088"></a>

## cvSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1360 · function

```
CV_INLINE CvSlice cvSlice(int start,int end)
```

AST · строки 1360–1368

```
1362 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus) && !defined(__CUDACC__))
1363   Объявляет — CvSlice slice = { start, end };
1364   Ветка препроцессора — #else
1365     Объявляет — CvSlice slice(start, end);
1367 Возвращает slice
```

<a id="sym-711089"></a>

## cvSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1371 · function

```
CV_INLINE CvSlice cvSlice(const cv::Range & r)
```

AST · строки 1371–1375

```
1373 Объявляет — CvSlice slice = (r.start != INT_MIN && r.end != INT_MAX) ? cvSlice(r.start, r.end) : cvSlice(0, CV_WHOLE_SEQ_END_INDEX);
1374 Возвращает slice
```

<a id="sym-711090"></a>

## CvScalar::CvScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1387 · function

```
CvScalar::CvScalar()
```

AST · строки 1387–1387

```
1387 Пустое тело функции.
```

<a id="sym-711091"></a>

## CvScalar::CvScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1388 · function

```
CvScalar::CvScalar(const std::initializer_list<double> list)
```

AST · строки 1388–1396

```
1390 Вызывает CV_Assert(list.size() == 0 || list.size() == 4)
1391 Записывает в val[0] значение val[1] = val[2] = val[3] = 0
1392 Если (list.size() == 4)
1394   Записывает в val[0] значение list.begin()[0]
1394   Записывает в val[1] значение list.begin()[1]
1394   Записывает в val[2] значение list.begin()[2]
1394   Записывает в val[3] значение list.begin()[3]
```

<a id="sym-711092"></a>

## CvScalar::CvScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1398 · function

```
CvScalar::CvScalar()
```

AST · строки 1398–1398

```
1398 Пустое тело функции.
```

<a id="sym-711093"></a>

## CvScalar::CvScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1399 · function

```
CvScalar::CvScalar(double d0,double d1=0,double d2=0,double d3=0)
```

AST · строки 1399–1399

```
1399 Записывает в val[0] значение d0
1399 Записывает в val[1] значение d1
1399 Записывает в val[2] значение d2
1399 Записывает в val[3] значение d3
```

<a id="sym-711094"></a>

## CvScalar::CvScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1401 · function

```
CvScalar::CvScalar(const cv::Scalar_<_Tp> & s)
```

AST · строки 1401–1401

```
1401 Записывает в val[0] значение s.val[0]
1401 Записывает в val[1] значение s.val[1]
1401 Записывает в val[2] значение s.val[2]
1401 Записывает в val[3] значение s.val[3]
```

<a id="sym-711095"></a>

## CvScalar::CvScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1403 · function

```
CvScalar::CvScalar(const cv::Vec<_Tp,cn> & v)
```

AST · строки 1403–1408

```
1405 Объявляет — int i;
1406 Цикл — for( i = 0; i < (cn < 4 ? cn : 4); i++ )
1406   Записывает в val[i] значение v.val[i]
1407 Цикл — for( ; i < 4; i++ )
1407   Записывает в val[i] значение 0
```

<a id="sym-711096"></a>

## CvScalar::operator cv::Scalar_<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1412 · function

```
CvScalar::operator cv::Scalar_<_Tp>() const
```

Границы Ctags · строки 1412–1412

```
1412 Возвращает cv::Scalar_<_Tp>(cv::saturate_cast<_Tp>(val[0]), cv::saturate_cast<_Tp>(val[1]), cv::saturate_cast<_Tp>(val[2]), cv::saturate_cast<_Tp>(val[3]))
```

<a id="sym-711097"></a>

## cvScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1431 · function

```
CV_INLINE CvScalar cvScalar()
```

AST · строки 1431–1440

```
1433 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1434   Объявляет — CvScalar scalar = CV_STRUCT_INITIALIZER;
1435   Ветка препроцессора — #else
1436     Объявляет — CvScalar scalar;
1438 Записывает в scalar.val[0] значение scalar.val[1] = scalar.val[2] = scalar.val[3] = 0
1439 Возвращает scalar
```

<a id="sym-711098"></a>

## cvScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1441 · function

```
CV_INLINE CvScalar cvScalar(const cv::Scalar & s)
```

AST · строки 1441–1453

```
1443 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1444   Объявляет — CvScalar scalar = CV_STRUCT_INITIALIZER;
1445   Ветка препроцессора — #else
1446     Объявляет — CvScalar scalar;
1448 Записывает в scalar.val[0] значение s.val[0]
1449 Записывает в scalar.val[1] значение s.val[1]
1450 Записывает в scalar.val[2] значение s.val[2]
1451 Записывает в scalar.val[3] значение s.val[3]
1452 Возвращает scalar
```

<a id="sym-711099"></a>

## cvRealScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1456 · function

```
CV_INLINE CvScalar cvRealScalar(double val0)
```

AST · строки 1456–1466

```
1458 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1459   Объявляет — CvScalar scalar = CV_STRUCT_INITIALIZER;
1460   Ветка препроцессора — #else
1461     Объявляет — CvScalar scalar;
1463 Записывает в scalar.val[0] значение val0
1464 Записывает в scalar.val[1] значение scalar.val[2] = scalar.val[3] = 0
1465 Возвращает scalar
```

<a id="sym-711100"></a>

## cvScalarAll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1468 · function

```
CV_INLINE CvScalar cvScalarAll(double val0123)
```

AST · строки 1468–1480

```
1470 Ветка препроцессора — #if !(defined(CV__ENABLE_C_API_CTORS) && defined(__cplusplus))
1471   Объявляет — CvScalar scalar = CV_STRUCT_INITIALIZER;
1472   Ветка препроцессора — #else
1473     Объявляет — CvScalar scalar;
1475 Записывает в scalar.val[0] значение val0123
1476 Записывает в scalar.val[1] значение val0123
1477 Записывает в scalar.val[2] значение val0123
1478 Записывает в scalar.val[3] значение val0123
1479 Возвращает scalar
```

<a id="sym-711101"></a>

## CvGraphVtx2D::CV_GRAPH_VERTEX_FIELDS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1649 · prototype

```
CvGraphVtx2D::CV_GRAPH_VERTEX_FIELDS()
```

[Одноимённые определения макроса](macros.md#macro-207)

<a id="sym-711102"></a>

## CvChain::CV_SEQUENCE_FIELDS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/types_c.h, строка 1676 · prototype

```
CvChain::CV_SEQUENCE_FIELDS()
```

[Одноимённые определения макроса](macros.md#macro-213)

<a id="sym-711103"></a>

## cv::AutoBuffer::AutoBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 107 · prototype

```
cv::AutoBuffer::AutoBuffer()
```

[Разбор связанной реализации](symbols-0712.md#sym-711196)

Комментарий исходника

```
! the default constructor
```

<a id="sym-711104"></a>

## cv::AutoBuffer::AutoBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 109 · prototype

```
cv::AutoBuffer::AutoBuffer(size_t _size)
```

[Разбор связанной реализации](symbols-0712.md#sym-711197)

Комментарий исходника

```
! constructor taking the real buffer size
```

<a id="sym-711105"></a>

## cv::AutoBuffer::AutoBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 112 · prototype

```
cv::AutoBuffer::AutoBuffer(const AutoBuffer<_Tp,fixed_size> & buf)
```

[Разбор связанной реализации](symbols-0712.md#sym-711198)

Комментарий исходника

```
! the copy constructor
```

<a id="sym-711106"></a>

## cv::AutoBuffer::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 114 · prototype

```
AutoBuffer<_Tp,fixed_size> & cv::AutoBuffer::operator =(const AutoBuffer<_Tp,fixed_size> & buf)
```

[Разбор связанной реализации](symbols-0712.md#sym-711199)

Комментарий исходника

```
! the assignment operator
```

<a id="sym-711107"></a>

## cv::AutoBuffer::~AutoBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 117 · prototype

```
cv::AutoBuffer::~AutoBuffer()
```

[Разбор связанной реализации](symbols-0712.md#sym-711200)

Комментарий исходника

```
! destructor. calls deallocate()
```

<a id="sym-711108"></a>

## cv::AutoBuffer::allocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 120 · prototype

```
void cv::AutoBuffer::allocate(size_t _size)
```

[Разбор связанной реализации](symbols-0712.md#sym-711201)

Комментарий исходника

```
! allocates the new buffer of size _size. if the _size is small enough, stack-allocated buffer is used
```

<a id="sym-711109"></a>

## cv::AutoBuffer::deallocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 122 · prototype

```
void cv::AutoBuffer::deallocate()
```

[Разбор связанной реализации](symbols-0712.md#sym-711202)

Комментарий исходника

```
! deallocates the buffer if it was dynamically allocated
```

<a id="sym-711110"></a>

## cv::AutoBuffer::resize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 124 · prototype

```
void cv::AutoBuffer::resize(size_t _size)
```

[Разбор связанной реализации](symbols-0712.md#sym-711203)

Комментарий исходника

```
! resizes the buffer and preserves the content
```

<a id="sym-711111"></a>

## cv::AutoBuffer::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 126 · prototype

```
size_t cv::AutoBuffer::size() const
```

[Разбор связанной реализации](symbols-0712.md#sym-711204)

Комментарий исходника

```
! returns the current buffer size
```

<a id="sym-711112"></a>

## cv::AutoBuffer::data

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 128 · function

```
_Tp * cv::AutoBuffer::data()
```

AST · строки 128–128

```
128 Возвращает ptr
```

<a id="sym-711113"></a>

## cv::AutoBuffer::data

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 130 · function

```
const _Tp * cv::AutoBuffer::data() const
```

AST · строки 130–130

```
130 Возвращает ptr
```

<a id="sym-711114"></a>

## cv::AutoBuffer::operator _Tp*

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 134 · function

```
cv::AutoBuffer::operator _Tp*()
```

Границы Ctags · строки 134–134

```
134 Возвращает ptr
```

<a id="sym-711115"></a>

## cv::AutoBuffer::operator const _Tp*

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 136 · function

```
cv::AutoBuffer::operator const _Tp*() const
```

Границы Ctags · строки 136–136

```
136 Возвращает ptr
```

<a id="sym-711116"></a>

## cv::AutoBuffer::operator [] 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 139 · function

```
_Tp & cv::AutoBuffer::operator [] (size_t i)
```

Границы Ctags · строки 139–139

```
139 Вызывает CV_DbgCheckLT(i, sz, "out of range")
139 Возвращает ptr[i]
```

<a id="sym-711117"></a>

## cv::AutoBuffer::operator [] 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 141 · function

```
const _Tp & cv::AutoBuffer::operator [] (size_t i) const
```

Границы Ctags · строки 141–141

```
141 Вызывает CV_DbgCheckLT(i, sz, "out of range")
141 Возвращает ptr[i]
```

<a id="sym-711118"></a>

## cv::setBreakOnError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 160 · prototype

```
CV_EXPORTS bool cv::setBreakOnError(bool flag)
```

Комментарий исходника

```
@brief Sets/resets the break-on-error mode.

When the break-on-error mode is set, the default error handler issues a hardware exception, which
can make debugging more convenient.

\return the previous state
```

<a id="sym-711119"></a>

## cv::redirectError

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 177 · prototype

```
CV_EXPORTS ErrorCallback cv::redirectError(ErrorCallback errCallback,void * userdata=0,void ** prevUserdata=0)
```

Комментарий исходника

```
@brief Sets the new error handler and the optional user data.

The function sets the new error handler, called from cv::error().

\param errCallback the new error handler. If NULL, the default error handler is used.
\param userdata the optional user data pointer, passed to the callback.
\param prevUserdata the optional output parameter where the previous user data pointer is stored

\return the previous error handler
```

<a id="sym-711120"></a>

## cv::tempfile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 179 · prototype

```
CV_EXPORTS String cv::tempfile(const char * suffix=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-711121"></a>

## cv::glob

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 180 · prototype

```
CV_EXPORTS void cv::glob(String pattern,std::vector<String> & result,bool recursive=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-711122"></a>

## cv::setNumThreads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 200 · prototype

```
CV_EXPORTS_W void cv::setNumThreads(int nthreads)
```

Комментарий исходника

```
@brief OpenCV will try to set the number of threads for the next parallel region.

If threads == 0, OpenCV will disable threading optimizations and run all it's functions
sequentially. Passing threads \< 0 will reset threads number to system default. This function must
be called outside of parallel region.

OpenCV will try to run its functions with specified threads number, but some behaviour differs from
framework:
-   `TBB` - User-defined parallel constructions will run with the same threads number, if
another is not specified. If later on user creates his own scheduler, OpenCV will use it.
-   `OpenMP` - No special defined behaviour.
-   `Concurrency` - If threads == 1, OpenCV will disable threading optimizations and run its
functions sequentially.
-   `GCD` - Supports only values \<= 0.
-   `C=` - No special defined behaviour.
@param nthreads Number of threads used by OpenCV.
@sa getNumThreads, getThreadNum
```

<a id="sym-711123"></a>

## cv::getNumThreads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 218 · prototype

```
CV_EXPORTS_W int cv::getNumThreads()
```

Комментарий исходника

```
@brief Returns the number of threads used by OpenCV for parallel regions.

Always returns 1 if OpenCV is built without threading support.

The exact meaning of return value depends on the threading framework used by OpenCV library:
- `TBB` - The number of threads, that OpenCV will try to use for parallel regions. If there is
any tbb::thread_scheduler_init in user code conflicting with OpenCV, then function returns
default number of threads used by TBB library.
- `OpenMP` - An upper bound on the number of threads that could be used to form a new team.
- `Concurrency` - The number of threads, that OpenCV will try to use for parallel regions.
- `GCD` - Unsupported; returns the GCD thread pool limit (512) for compatibility.
- `C=` - The number of threads, that OpenCV will try to use for parallel regions, if before
called setNumThreads with threads \> 0, otherwise returns the number of logical CPUs,
available for the process.
@sa setNumThreads, getThreadNum
```

<a id="sym-711124"></a>

## cv::getThreadNum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 234 · prototype

```
CV_EXPORTS_W int cv::getThreadNum()
```

Комментарий исходника

```
@brief Returns the index of the currently executed thread within the current parallel region. Always
returns 0 if called outside of parallel region.

@deprecated Current implementation doesn't corresponding to this documentation.

The exact meaning of the return value depends on the threading framework used by OpenCV library:
- `TBB` - Unsupported with current 4.1 TBB release. Maybe will be supported in future.
- `OpenMP` - The thread number, within the current team, of the calling thread.
- `Concurrency` - An ID for the virtual processor that the current context is executing on (0
for master thread and unique number for others, but not necessary 1,2,3,...).
- `GCD` - System calling thread's ID. Never returns 0 inside parallel region.
- `C=` - The index of the current parallel task.
@sa setNumThreads, getNumThreads
```

<a id="sym-711125"></a>

## cv::getBuildInformation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 242 · prototype

```
CV_EXPORTS_W const String & cv::getBuildInformation()
```

Комментарий исходника

```
@brief Returns full configuration time cmake output.

Returned value is raw cmake output including version control system revision, compiler version,
compiler flags, enabled modules and third party libraries, etc. Output format depends on target
architecture.
```

<a id="sym-711126"></a>

## cv::getVersionString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 250 · prototype

```
CV_EXPORTS_W String cv::getVersionString()
```

Комментарий исходника

```
@brief Returns library version string

For example "3.4.1-dev".

@sa getMajorVersion, getMinorVersion, getRevisionVersion
```

<a id="sym-711127"></a>

## cv::getVersionMajor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 253 · prototype

```
CV_EXPORTS_W int cv::getVersionMajor()
```

Комментарий исходника

```
@brief Returns major library version
```

<a id="sym-711128"></a>

## cv::getVersionMinor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 256 · prototype

```
CV_EXPORTS_W int cv::getVersionMinor()
```

Комментарий исходника

```
@brief Returns minor library version
```

<a id="sym-711129"></a>

## cv::getVersionRevision

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 259 · prototype

```
CV_EXPORTS_W int cv::getVersionRevision()
```

Комментарий исходника

```
@brief Returns revision field of the library version
```

<a id="sym-711130"></a>

## cv::getTickCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 268 · prototype

```
CV_EXPORTS_W int64 cv::getTickCount()
```

Комментарий исходника

```
@brief Returns the number of ticks.

The function returns the number of ticks after the certain event (for example, when the machine was
turned on). It can be used to initialize RNG or to measure a function execution time by reading the
tick count before and after the function call.
@sa getTickFrequency, TickMeter
```

<a id="sym-711131"></a>

## cv::getTickFrequency

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 281 · prototype

```
CV_EXPORTS_W double cv::getTickFrequency()
```

Комментарий исходника

```
@brief Returns the number of ticks per second.

The function returns the number of ticks per second. That is, the following code computes the
execution time in seconds:
@code
double t = (double)getTickCount();
// do something ...
t = ((double)getTickCount() - t)/getTickFrequency();
@endcode
@sa getTickCount, TickMeter
```

<a id="sym-711132"></a>

## cv::TickMeter::TickMeter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 298 · function

```
CV_WRAP cv::TickMeter::TickMeter()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает reset()
```

<a id="sym-711133"></a>

## cv::TickMeter::start

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 304 · function

```
CV_WRAP void cv::TickMeter::start()
```

AST · строки 304–307

```
306 Записывает в startTime значение cv::getTickCount()
```

<a id="sym-711134"></a>

## cv::TickMeter::stop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 310 · function

```
CV_WRAP void cv::TickMeter::stop()
```

AST · строки 310–318

```
312 Объявляет — int64 time = cv::getTickCount();
313 Если (startTime == 0)
314   Завершает вызов без значения
315 Операция — ++counter
316 Обновляет sumTime операцией += с (time - startTime)
317 Записывает в startTime значение 0
```

<a id="sym-711135"></a>

## cv::TickMeter::getTimeTicks

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 321 · function

```
CV_WRAP int64 cv::TickMeter::getTimeTicks() const
```

AST · строки 321–324

```
323 Возвращает sumTime
```

<a id="sym-711136"></a>

## cv::TickMeter::getTimeMicro

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 327 · function

```
CV_WRAP double cv::TickMeter::getTimeMicro() const
```

AST · строки 327–330

```
329 Возвращает getTimeMilli()*1e3
```

<a id="sym-711137"></a>

## cv::TickMeter::getTimeMilli

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 333 · function

```
CV_WRAP double cv::TickMeter::getTimeMilli() const
```

AST · строки 333–336

```
335 Возвращает getTimeSec()*1e3
```

<a id="sym-711138"></a>

## cv::TickMeter::getTimeSec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 339 · function

```
CV_WRAP double cv::TickMeter::getTimeSec() const
```

AST · строки 339–342

```
341 Возвращает (double)getTimeTicks() / getTickFrequency()
```

<a id="sym-711139"></a>

## cv::TickMeter::getCounter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 345 · function

```
CV_WRAP int64 cv::TickMeter::getCounter() const
```

AST · строки 345–348

```
347 Возвращает counter
```

<a id="sym-711140"></a>

## cv::TickMeter::getFPS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 351 · function

```
CV_WRAP double cv::TickMeter::getFPS() const
```

AST · строки 351–357

```
353 Объявляет — const double sec = getTimeSec();
354 Если (sec < DBL_EPSILON)
355   Возвращает 0.
356 Возвращает counter / sec
```

<a id="sym-711141"></a>

## cv::TickMeter::getAvgTimeSec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 360 · function

```
CV_WRAP double cv::TickMeter::getAvgTimeSec() const
```

AST · строки 360–365

```
362 Если (counter <= 0)
363   Возвращает 0.
364 Возвращает getTimeSec() / counter
```

<a id="sym-711142"></a>

## cv::TickMeter::getAvgTimeMilli

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 368 · function

```
CV_WRAP double cv::TickMeter::getAvgTimeMilli() const
```

AST · строки 368–371

```
370 Возвращает getAvgTimeSec() * 1e3
```

<a id="sym-711143"></a>

## cv::TickMeter::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 374 · function

```
CV_WRAP void cv::TickMeter::reset()
```

AST · строки 374–379

```
376 Записывает в startTime значение 0
377 Записывает в sumTime значение 0
378 Записывает в counter значение 0
```

<a id="sym-711144"></a>

## cv::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 398 · function

```
std::ostream & cv::operator <<(std::ostream & out,const TickMeter & tm)
```

Границы Ctags · строки 398–401

```
400 Возвращает out << tm.getTimeSec() << "sec"
```

<a id="sym-711145"></a>

## cv::getCPUTickCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 415 · prototype

```
CV_EXPORTS_W int64 cv::getCPUTickCount()
```

Комментарий исходника

```
@brief Returns the number of CPU ticks.

The function returns the current number of CPU ticks on some architectures (such as x86, x64,
PowerPC). On other platforms the function is equivalent to getTickCount. It can also be used for
very accurate time measurements, as well as for RNG initialization. Note that in case of multi-CPU
systems a thread, from which getCPUTickCount is called, can be suspended and resumed at another CPU
with its own counter. So, theoretically (and practically) the subsequent calls to the function do
not necessary return the monotonously increasing values. Also, since a modern CPU varies the CPU
frequency depending on the load, the number of CPU clocks spent in some code cannot be directly
converted to time units. Therefore, getTickCount is generally a preferable solution for measuring
execution time.
```

<a id="sym-711146"></a>

## cv::checkHardwareSupport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 425 · prototype

```
CV_EXPORTS_W bool cv::checkHardwareSupport(int feature)
```

Комментарий исходника

```
@brief Returns true if the specified feature is supported by the host hardware.

The function returns true if the host hardware supports the specified feature. When user calls
setUseOptimized(false), the subsequent calls to checkHardwareSupport() will return false until
setUseOptimized(true) is called. This way user can dynamically switch on and off the optimized code
in OpenCV.
@param feature The feature of interest, one of cv::CpuFeatures
```

<a id="sym-711147"></a>

## cv::getHardwareFeatureName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 431 · prototype

```
CV_EXPORTS_W String cv::getHardwareFeatureName(int feature)
```

Комментарий исходника

```
@brief Returns feature name by ID

Returns empty string if feature is not defined
```

<a id="sym-711148"></a>

## cv::getCPUFeaturesLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 443 · prototype

```
CV_EXPORTS_W std::string cv::getCPUFeaturesLine()
```

Комментарий исходника

```
@brief Returns list of CPU features enabled during compilation.

Returned value is a string containing space separated list of CPU features with following markers:

- no markers - baseline features
- prefix `*` - features enabled in dispatcher
- suffix `?` - features enabled but not available in HW

Example: `SSE SSE2 SSE3 *SSE4.1 *SSE4.2 *FP16 *AVX *AVX2 *AVX512-SKX?`
```

<a id="sym-711149"></a>

## cv::getNumberOfCPUs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 447 · prototype

```
CV_EXPORTS_W int cv::getNumberOfCPUs()
```

Комментарий исходника

```
@brief Returns the number of logical CPUs available for the process.
```

<a id="sym-711150"></a>

## cv::alignPtr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 457 · function

```
_Tp * cv::alignPtr(_Tp * ptr,int n=(int)sizeof (_Tp))
```

AST · строки 457–461

```
459 Вызывает CV_DbgAssert((n & (n - 1)) == 0)
460 Возвращает (_Tp*)(((size_t)ptr + n-1) & -n)
```

<a id="sym-711151"></a>

## cv::alignSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 470 · function

```
size_t cv::alignSize(size_t sz,int n)
```

AST · строки 470–474

```
472 Вызывает CV_DbgAssert((n & (n - 1)) == 0)
473 Возвращает (sz + n-1) & -n
```

<a id="sym-711152"></a>

## cv::divUp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 482 · function

```
int cv::divUp(int a,unsigned int b)
```

AST · строки 482–486

```
484 Вызывает CV_DbgAssert(a >= 0)
485 Возвращает (a + b - 1) / b
```

<a id="sym-711153"></a>

## cv::divUp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 488 · function

```
size_t cv::divUp(size_t a,unsigned int b)
```

AST · строки 488–491

```
490 Возвращает (a + b - 1) / b
```

<a id="sym-711154"></a>

## cv::roundUp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 499 · function

```
int cv::roundUp(int a,unsigned int b)
```

AST · строки 499–503

```
501 Вызывает CV_DbgAssert(a >= 0)
502 Возвращает a + b - 1 - (a + b -1) % b
```

<a id="sym-711155"></a>

## cv::roundUp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 505 · function

```
size_t cv::roundUp(size_t a,unsigned int b)
```

AST · строки 505–508

```
507 Возвращает a + b - 1 - (a + b - 1) % b
```

<a id="sym-711156"></a>

## cv::isAligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 517 · function

```
bool cv::isAligned(const T & data)
```

AST · строки 517–521

```
519 Вызывает CV_StaticAssert((N & (N - 1)) == 0, "")
520 Возвращает (((size_t)data) & (N - 1)) == 0
```

<a id="sym-711157"></a>

## cv::isAligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 524 · function

```
bool cv::isAligned(const void * p1)
```

AST · строки 524–527

```
526 Возвращает isAligned<N>((size_t)p1)
```

<a id="sym-711158"></a>

## cv::isAligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 530 · function

```
bool cv::isAligned(const void * p1,const void * p2)
```

AST · строки 530–533

```
532 Возвращает isAligned<N>(((size_t)p1)|((size_t)p2))
```

<a id="sym-711159"></a>

## cv::isAligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 536 · function

```
bool cv::isAligned(const void * p1,const void * p2,const void * p3)
```

AST · строки 536–539

```
538 Возвращает isAligned<N>(((size_t)p1)|((size_t)p2)|((size_t)p3))
```

<a id="sym-711160"></a>

## cv::isAligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 542 · function

```
bool cv::isAligned(const void * p1,const void * p2,const void * p3,const void * p4)
```

AST · строки 542–545

```
544 Возвращает isAligned<N>(((size_t)p1)|((size_t)p2)|((size_t)p3)|((size_t)p4))
```

<a id="sym-711161"></a>

## cv::setUseOptimized

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 560 · prototype

```
CV_EXPORTS_W void cv::setUseOptimized(bool onoff)
```

Комментарий исходника

```
@brief Enables or disables the optimized code.

The function can be used to dynamically turn on and off optimized dispatched code (code that uses SSE4.2, AVX/AVX2,
and other instructions on the platforms that support it). It sets a global flag that is further
checked by OpenCV functions. Since the flag is not checked in the inner OpenCV loops, it is only
safe to call the function on the very top level in your application where you can be sure that no
other OpenCV function is currently executed.

By default, the optimized code is enabled unless you disable it in CMake. The current status can be
retrieved using useOptimized.
@param onoff The boolean flag specifying whether the optimized code should be used (onoff=true)
or not (onoff=false).
```

<a id="sym-711162"></a>

## cv::useOptimized

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 566 · prototype

```
CV_EXPORTS_W bool cv::useOptimized()
```

Комментарий исходника

```
@brief Returns the status of optimized code usage.

The function returns true if the optimized code is enabled. Otherwise, it returns false.
```

<a id="sym-711163"></a>

## cv::getElemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 568 · function

```
size_t cv::getElemSize(int type)
```

AST · строки 568–568

```
568 Возвращает (size_t)CV_ELEM_SIZE(type)
```

<a id="sym-711164"></a>

## cv::ParallelLoopBody::~ParallelLoopBody

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 579 · prototype

```
cv::ParallelLoopBody::~ParallelLoopBody()
```

Реализация для этой записи пока не установлена.

<a id="sym-711165"></a>

## cv::ParallelLoopBody::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 580 · prototype

```
void cv::ParallelLoopBody::operator () (const Range & range) const
```

Явное объявление · строки 580–580

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-711166"></a>

## cv::parallel_for_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 587 · prototype

```
CV_EXPORTS void cv::parallel_for_(const Range & range,const ParallelLoopBody & body,double nstripes=-1.)
```

Комментарий исходника

```
@brief Parallel data processor

@ingroup core_parallel
```

<a id="sym-711167"></a>

## cv::ParallelLoopBodyLambdaWrapper::ParallelLoopBodyLambdaWrapper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 596 · function

```
cv::ParallelLoopBodyLambdaWrapper::ParallelLoopBodyLambdaWrapper(std::function<void (const Range &)> functor)
```

AST · строки 596–600

```
597 Инициализирует — : m_functor(functor)
598 Пустое тело функции.
```

<a id="sym-711168"></a>

## cv::ParallelLoopBodyLambdaWrapper::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 602 · function

```
void cv::ParallelLoopBodyLambdaWrapper::operator () (const cv::Range & range) const
```

Передаёт управление m_functor с аргументами range. Сам вызов записан как отдельная инструкция.

AST · строки 602–605

```
604 Вызывает m_functor(range)
```

<a id="sym-711169"></a>

## cv::parallel_for_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 610 · function

```
void cv::parallel_for_(const Range & range,std::function<void (const Range &)> functor,double nstripes=-1.)
```

AST · строки 610–613

```
612 Вызывает parallel_for_(range, ParallelLoopBodyLambdaWrapper(functor), nstripes)
```

<a id="sym-711170"></a>

## cv::Mat::forEach_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 618 · function

```
void cv::Mat::forEach_impl(const Functor & operation)
```

AST с фрагментами · строки 618–712

```
619 Если (false)
620   Вызывает operation(*reinterpret_cast<_Tp*>(0), reinterpret_cast<int*>(0))
627 Вызывает CV_Assert(!empty())
628 Вызывает CV_Assert(this->total() / this->size[this->dims - 1] <= INT_MAX)
629 Объявляет — const int LINES = static_cast<int>(this->total() / this->size[this->dims - 1]);
631 Операция — class PixelOperationWrapper :public ParallelLoopBody { public: PixelOperationWrapper(Mat_<_Tp>* const frame, const Functor& _operation) : mat(frame), op(_operation) {} virtual ~PixelOperationWrapper(){} // ! Overloaded virtual operator // convert range call to row call. virtual void operator()(const Range &range) const CV_OVERRIDE { const int DIMS = mat->dims; const int COLS = mat->size[DIMS - 1]; if (DIMS <= 2) { for (int row = range.start; row < range.end; ++row) { this->rowCall2(row, COLS); } } else { std::vector<int> idx(DIMS); /// idx is modified in this->rowCall idx[DIMS - 2] = range.start - 1; for (int line_num = range.start; line_num < range.end; ++line_num) { idx[DIMS - 2]++; for (int i = DIMS - 2; i >= 0; --i) { if (idx[i] >= mat->size[i]) { idx[i - 1] += idx[i] / mat->size[i]; idx[i] %= mat->size[i]; continue; // carry-over; } else { break; } } this->rowCall(&idx[0], COLS, DIMS); } } } private: Mat_<_Tp>* const mat; const Functor op; // ! Call operator for each elements in this row. inline void rowCall(int* const idx, const int COLS, const int DIMS) const { int &col = idx[DIMS - 1]; col = 0; _Tp* pixel = &(mat->template at<_Tp>(idx)); while (col < COLS) { op(*pixel, const_cast<const int*>(idx)); pixel++; col++; } col = 0; } // ! Call operator for each elements in this row. 2d mat special version. inline void rowCall2(const int row, const int COLS) const { union Index{ int body[2]; operator const int*() const { return reinterpret_cast<const int*>(this); } int& operator[](const int i) { return body[i]; } } idx = {{row, 0}}; // Special union is needed to avoid // "error: array subscript is above array bounds [-Werror=array-bounds]" // when call the functor `op` such that access idx[3]. _Tp* pixel = &(mat->template at<_Tp>(idx)); const _Tp* const pixel_end = pixel + COLS; while(pixel < pixel_end) { op(*pixel++, static_cast<const int*>(idx)); idx[1]++; } } PixelOperationWrapper& operator=(const PixelOperationWrapper &) { CV_Assert(false); // We can not remove this implementation because Visual Studio warning C4822. return *this; } }
711 Вызывает parallel_for_(cv::Range(0, LINES), PixelOperationWrapper(reinterpret_cast<Mat_<_Tp>*>(this), operation))
```

<a id="sym-711171"></a>

## cv::Mat::forEach_impl::PixelOperationWrapper::PixelOperationWrapper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 634 · function

```
cv::Mat::forEach_impl::PixelOperationWrapper::PixelOperationWrapper(Mat_<_Tp> * const frame,const Functor & _operation)
```

AST · строки 634–635

```
635 Инициализирует — : mat(frame), op(_operation)
635 Пустое тело функции.
```

<a id="sym-711172"></a>

## cv::Mat::forEach_impl::PixelOperationWrapper::~PixelOperationWrapper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 636 · function

```
cv::Mat::forEach_impl::PixelOperationWrapper::~PixelOperationWrapper()
```

AST · строки 636–636

```
636 Пустое тело функции.
```

<a id="sym-711173"></a>

## cv::Mat::forEach_impl::PixelOperationWrapper::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 639 · function

```
void cv::Mat::forEach_impl::PixelOperationWrapper::operator ()(const Range & range) const
```

AST · строки 639–666

```
641 Объявляет — const int DIMS = mat->dims;
642 Объявляет — const int COLS = mat->size[DIMS - 1];
643 Если (DIMS <= 2)
644   Цикл — for (int row = range.start; row < range.end; ++row)
645     Вызывает this->rowCall2(row, COLS)
647 Иначе
648   Объявляет — std::vector<int> idx(DIMS);
649   Записывает в idx[DIMS - 2] значение range.start - 1
651   Цикл — for (int line_num = range.start; line_num < range.end; ++line_num)
652     Операция — idx[DIMS - 2]++
653     Цикл — for (int i = DIMS - 2; i >= 0; --i)
654       Если (idx[i] >= mat->size[i])
655         Обновляет idx[i - 1] операцией += с idx[i] / mat->size[i]
656         Обновляет idx[i] операцией %= с mat->size[i]
657         Переходит к следующей итерации — continue;
659       Иначе
660         Выходит из ближайшего цикла или switch — break;
663     Вызывает this->rowCall(&idx[0], COLS, DIMS)
```

<a id="sym-711174"></a>

## cv::Mat::forEach_impl::PixelOperationWrapper::rowCall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 671 · function

```
void cv::Mat::forEach_impl::PixelOperationWrapper::rowCall(int * const idx,const int COLS,const int DIMS) const
```

AST · строки 671–681

```
672 Объявляет — int &col = idx[DIMS - 1];
673 Записывает в col значение 0
674 Объявляет — _Tp* pixel = &(mat->template at<_Tp>(idx));
676 Цикл с условием — while (col < COLS)
677   Вызывает op(*pixel, const_cast<const int*>(idx))
678   Операция — pixel++
678   Операция — col++
680 Записывает в col значение 0
```

<a id="sym-711175"></a>

## cv::Mat::forEach_impl::PixelOperationWrapper::rowCall2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 683 · function

```
void cv::Mat::forEach_impl::PixelOperationWrapper::rowCall2(const int row,const int COLS) const
```

AST · строки 683–703

```
684 Объявляет — union Index{ int body[2]; operator const int*() const { return reinterpret_cast<const int*>(this); } int& operator[](const int i) { return body[i]; } } idx = {{row, 0}};
697 Объявляет — _Tp* pixel = &(mat->template at<_Tp>(idx));
698 Объявляет — const _Tp* const pixel_end = pixel + COLS;
699 Цикл с условием — while(pixel < pixel_end)
700   Вызывает op(*pixel++, static_cast<const int*>(idx))
701   Операция — idx[1]++
```

<a id="sym-711176"></a>

## cv::Mat::forEach_impl::PixelOperationWrapper::rowCall2::Index::operator const int*

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 686 · function

```
cv::Mat::forEach_impl::PixelOperationWrapper::rowCall2::Index::operator const int*() const
```

Границы Ctags · строки 686–688

```
687 Возвращает reinterpret_cast<const int*>(this)
```

<a id="sym-711177"></a>

## cv::Mat::forEach_impl::PixelOperationWrapper::rowCall2::Index::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 689 · function

```
int & cv::Mat::forEach_impl::PixelOperationWrapper::rowCall2::Index::operator [](const int i)
```

Возвращает результат индексирования body значением i. Проверка допустимости индекса внутри оператора [] зависит от типа body.

Границы Ctags · строки 689–691

```
690 Возвращает body[i]
```

<a id="sym-711178"></a>

## cv::Mat::forEach_impl::PixelOperationWrapper::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 704 · function

```
PixelOperationWrapper & cv::Mat::forEach_impl::PixelOperationWrapper::operator =(const PixelOperationWrapper &)
```

Границы Ctags · строки 704–708

```
705 Вызывает CV_Assert(false)
707 Возвращает *this
```

<a id="sym-711179"></a>

## cv::Mutex::lock

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 723 · function

```
void cv::Mutex::lock()
```

Передаёт управление CV_Error с аргументами cv::Error::StsNotImplemented, "cv::Mutex is disabled by OPENCV_DISABLE_THREAD_SUPPORT=ON". Сам вызов записан как отдельная инструкция.

AST · строки 723–726

```
724 Вызывает CV_Error(cv::Error::StsNotImplemented, "cv::Mutex is disabled by OPENCV_DISABLE_THREAD_SUPPORT=ON")
```

<a id="sym-711180"></a>

## cv::Mutex::unlock

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 727 · function

```
void cv::Mutex::unlock()
```

Передаёт управление CV_Error с аргументами cv::Error::StsNotImplemented, "cv::Mutex is disabled by OPENCV_DISABLE_THREAD_SUPPORT=ON". Сам вызов записан как отдельная инструкция.

AST · строки 727–730

```
728 Вызывает CV_Error(cv::Error::StsNotImplemented, "cv::Mutex is disabled by OPENCV_DISABLE_THREAD_SUPPORT=ON")
```

<a id="sym-711181"></a>

## cv::AutoLock::AutoLock

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 734 · function

```
cv::AutoLock::AutoLock(Mutex &)
```

AST · строки 734–734

```
734 Пустое тело функции.
```

<a id="sym-711182"></a>

## cv::CommandLineParser::CommandLineParser

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 829 · prototype

```
cv::CommandLineParser::CommandLineParser(int argc,const char * const argv[],const String & keys)
```

Комментарий исходника

```
@brief Constructor

Initializes command line parser object

@param argc number of command line arguments (from main())
@param argv array of command line arguments (from main())
@param keys string describing acceptable command line parameters (see class description for syntax)
```

<a id="sym-711183"></a>

## cv::CommandLineParser::CommandLineParser

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 832 · prototype

```
cv::CommandLineParser::CommandLineParser(const CommandLineParser & parser)
```

Комментарий исходника

```
@brief Copy constructor
```

<a id="sym-711184"></a>

## cv::CommandLineParser::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 835 · prototype

```
CommandLineParser & cv::CommandLineParser::operator =(const CommandLineParser & parser)
```

Комментарий исходника

```
@brief Assignment operator
```

<a id="sym-711185"></a>

## cv::CommandLineParser::~CommandLineParser

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 838 · prototype

```
cv::CommandLineParser::~CommandLineParser()
```

Комментарий исходника

```
@brief Destructor
```

<a id="sym-711186"></a>

## cv::CommandLineParser::getPathToApplication

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 850 · prototype

```
String cv::CommandLineParser::getPathToApplication() const
```

Комментарий исходника

```
@brief Returns application path

This method returns the path to the executable from the command line (`argv[0]`).

For example, if the application has been started with such a command:
@code{.sh}
$ ./bin/my-executable
@endcode
this method will return `./bin`.
```

<a id="sym-711187"></a>

## cv::CommandLineParser::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 884 · function

```
T cv::CommandLineParser::get(const String & name,bool space_delete=true) const
```

AST · строки 884–889

```
886 Объявляет — T val = T();
887 Вызывает getByName(name, space_delete, ParamType<T>::type, (void*)&val)
888 Возвращает val
```

<a id="sym-711188"></a>

## cv::CommandLineParser::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 916 · function

```
T cv::CommandLineParser::get(int index,bool space_delete=true) const
```

AST · строки 916–921

```
918 Объявляет — T val = T();
919 Вызывает getByIndex(index, space_delete, ParamType<T>::type, (void*)&val)
920 Возвращает val
```

<a id="sym-711189"></a>

## cv::CommandLineParser::has

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 927 · prototype

```
bool cv::CommandLineParser::has(const String & name) const
```

Комментарий исходника

```
@brief Check if field was provided in the command line

@param name argument name to check
```

<a id="sym-711190"></a>

## cv::CommandLineParser::check

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 934 · prototype

```
bool cv::CommandLineParser::check() const
```

Комментарий исходника

```
@brief Check for parsing errors

Returns false if error occurred while accessing the parameters (bad conversion, missing arguments,
etc.). Call @ref printErrors to print error messages list.
```

<a id="sym-711191"></a>

## cv::CommandLineParser::about

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 940 · prototype

```
void cv::CommandLineParser::about(const String & message)
```

Комментарий исходника

```
@brief Set the about message

The about message will be shown when @ref printMessage is called, right before arguments table.
```

<a id="sym-711192"></a>

## cv::CommandLineParser::printMessage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 948 · prototype

```
void cv::CommandLineParser::printMessage() const
```

Комментарий исходника

```
@brief Print help message

This method will print standard help message containing the about message and arguments description.

@sa about
```

<a id="sym-711193"></a>

## cv::CommandLineParser::printErrors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 954 · prototype

```
void cv::CommandLineParser::printErrors() const
```

Комментарий исходника

```
@brief Print list of errors occurred

@sa check
```

<a id="sym-711194"></a>

## cv::CommandLineParser::getByName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 957 · prototype

```
void cv::CommandLineParser::getByName(const String & name,bool space_delete,Param type,void * dst) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 887](symbols-0712.md#sym-711187)

<a id="sym-711195"></a>

## cv::CommandLineParser::getByIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 958 · prototype

```
void cv::CommandLineParser::getByIndex(int index,bool space_delete,Param type,void * dst) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 919](symbols-0712.md#sym-711188)

<a id="sym-711196"></a>

## cv::AutoBuffer::AutoBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 971 · function

```
cv::AutoBuffer::AutoBuffer()
```

AST · строки 971–975

```
973 Записывает в ptr значение buf
974 Записывает в sz значение fixed_size
```

<a id="sym-711197"></a>

## cv::AutoBuffer::AutoBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 978 · function

```
cv::AutoBuffer::AutoBuffer(size_t _size)
```

AST · строки 978–983

```
980 Записывает в ptr значение buf
981 Записывает в sz значение fixed_size
982 Вызывает allocate(_size)
```

<a id="sym-711198"></a>

## cv::AutoBuffer::AutoBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 986 · function

```
cv::AutoBuffer::AutoBuffer(const AutoBuffer<_Tp,fixed_size> & abuf)
```

AST · строки 986–993

```
988 Записывает в ptr значение buf
989 Записывает в sz значение fixed_size
990 Вызывает allocate(abuf.size())
991 Цикл — for( size_t i = 0; i < sz; i++ )
992   Записывает в ptr[i] значение abuf.ptr[i]
```

<a id="sym-711199"></a>

## cv::AutoBuffer::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 996 · function

```
AutoBuffer<_Tp,fixed_size> & cv::AutoBuffer::operator =(const AutoBuffer<_Tp,fixed_size> & abuf)
```

AST · строки 996–1006

```
998 Если ( this != &abuf )
1000   Вызывает deallocate()
1001   Вызывает allocate(abuf.size())
1002   Цикл — for( size_t i = 0; i < sz; i++ )
1003     Записывает в ptr[i] значение abuf.ptr[i]
1005 Возвращает *this
```

<a id="sym-711200"></a>

## cv::AutoBuffer::~AutoBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1009 · function

```
cv::AutoBuffer::~AutoBuffer()
```

Передаёт управление deallocate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1009–1010

```
1010 Вызывает deallocate()
```

<a id="sym-711201"></a>

## cv::AutoBuffer::allocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1013 · function

```
void cv::AutoBuffer::allocate(size_t _size)
```

AST · строки 1013–1026

```
1015 Если (_size <= sz)
1017   Записывает в sz значение _size
1018   Завершает вызов без значения
1020 Вызывает deallocate()
1021 Записывает в sz значение _size
1022 Если (_size > fixed_size)
1024   Записывает в ptr значение new _Tp[_size]
```

<a id="sym-711202"></a>

## cv::AutoBuffer::deallocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1029 · function

```
void cv::AutoBuffer::deallocate()
```

AST · строки 1029–1037

```
1031 Если ( ptr != buf )
1033   Операция — delete[] ptr
1034   Записывает в ptr значение buf
1035   Записывает в sz значение fixed_size
```

<a id="sym-711203"></a>

## cv::AutoBuffer::resize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1040 · function

```
void cv::AutoBuffer::resize(size_t _size)
```

AST · строки 1040–1061

```
1042 Если (_size <= sz)
1044   Записывает в sz значение _size
1045   Завершает вызов без значения
1047 Объявляет — size_t i, prevsize = sz, minsize = MIN(prevsize, _size);
1048 Объявляет — _Tp* prevptr = ptr;
1050 Записывает в ptr значение _size > fixed_size ? new _Tp[_size] : buf
1051 Записывает в sz значение _size
1053 Если ( ptr != prevptr )
1054   Цикл — for( i = 0; i < minsize; i++ )
1055     Записывает в ptr[i] значение prevptr[i]
1056 Цикл — for( i = prevsize; i < _size; i++ )
1057   Записывает в ptr[i] значение _Tp()
1059 Если ( prevptr != buf )
1060   Операция — delete[] prevptr
```

<a id="sym-711204"></a>

## cv::AutoBuffer::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1064 · function

```
size_t cv::AutoBuffer::size() const
```

AST · строки 1064–1065

```
1065 Возвращает sz
```

<a id="sym-711205"></a>

## cv::Node::Node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1075 · function

```
cv::Node::Node()
```

Выполняет присваивание m_pParent из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1075–1078

```
1077 Записывает в m_pParent значение 0
```

<a id="sym-711206"></a>

## cv::Node::Node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1079 · function

```
cv::Node::Node(OBJECT & payload)
```

AST · строки 1079–1082

```
1079 Инициализирует — : m_payload(payload)
1081 Записывает в m_pParent значение 0
```

<a id="sym-711207"></a>

## cv::Node::~Node

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1083 · function

```
cv::Node::~Node()
```

AST · строки 1083–1092

```
1085 Вызывает removeChilds()
1086 Если (m_pParent)
1088   Объявляет — int idx = m_pParent->findChild(this);
1089   Если (idx >= 0)
1090     Вызывает m_pParent->m_childs.erase(m_pParent->m_childs.begin() + idx)
```

<a id="sym-711208"></a>

## cv::Node::findChild

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1094 · function

```
Node<OBJECT> * cv::Node::findChild(OBJECT & payload) const
```

AST · строки 1094–1102

```
1096 Цикл — for(size_t i = 0; i < this->m_childs.size(); i++)
1098   Если (this->m_childs[i]->m_payload == payload)
1099     Возвращает this->m_childs[i]
1101 Возвращает NULL
```

<a id="sym-711209"></a>

## cv::Node::findChild

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1104 · function

```
int cv::Node::findChild(Node<OBJECT> * pNode) const
```

AST · строки 1104–1112

```
1106 Цикл — for (size_t i = 0; i < this->m_childs.size(); i++)
1108   Если (this->m_childs[i] == pNode)
1109     Возвращает (int)i
1111 Возвращает -1
```

<a id="sym-711210"></a>

## cv::Node::addChild

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1114 · function

```
void cv::Node::addChild(Node<OBJECT> * pNode)
```

AST · строки 1114–1122

```
1116 Если (!pNode)
1117   Завершает вызов без значения
1119 Вызывает CV_Assert(pNode->m_pParent == 0)
1120 Записывает в pNode->m_pParent значение this
1121 Вызывает this->m_childs.push_back(pNode)
```

<a id="sym-711211"></a>

## cv::Node::removeChilds

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1124 · function

```
void cv::Node::removeChilds()
```

AST · строки 1124–1132

```
1126 Цикл — for(size_t i = 0; i < m_childs.size(); i++)
1128   Записывает в m_childs[i]->m_pParent значение 0
1129   Операция — delete m_childs[i]
1131 Вызывает m_childs.clear()
```

<a id="sym-711212"></a>

## cv::Node::getDepth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1134 · function

```
int cv::Node::getDepth()
```

AST · строки 1134–1140

```
1136 Объявляет — int count = 0;
1137 Объявляет — Node *pParent = m_pParent;
1138 Цикл с условием — while(pParent)
1138   Операция — count++, pParent = pParent->m_pParent
1139 Возвращает count
```

<a id="sym-711213"></a>

## cv::samples::findFile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1181 · prototype

```
CV_EXPORTS_W cv::String cv::samples::findFile(const cv::String & relative_path,bool required=true,bool silentMode=false)
```

Комментарий исходника

```
@brief Try to find requested data file

Search directories:

1. Directories passed via `addSamplesDataSearchPath()`
2. OPENCV_SAMPLES_DATA_PATH_HINT environment variable
3. OPENCV_SAMPLES_DATA_PATH environment variable
If parameter value is not empty and nothing is found then stop searching.
4. Detects build/install path based on:
a. current working directory (CWD)
b. and/or binary module location (opencv_core/opencv_world, doesn't work with static linkage)
5. Scan `<source>/{,data,samples/data}` directories if build directory is detected or the current directory is in source tree.
6. Scan `<install>/share/OpenCV` directory if install directory is detected.

@see cv::utils::findDataFile

@param relative_path Relative path to data file
@param required Specify "file not found" handling.
If true, function prints information message and raises cv::Exception.
If false, function returns empty result
@param silentMode Disables messages
@return Returns path (absolute or relative to the current directory) or empty string if file is not found
```

<a id="sym-711214"></a>

## cv::samples::findFileOrKeep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1183 · prototype

```
CV_EXPORTS_W cv::String cv::samples::findFileOrKeep(const cv::String & relative_path,bool silentMode=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-711215"></a>

## cv::samples::findFileOrKeep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1185 · function

```
cv::String cv::samples::findFileOrKeep(const cv::String & relative_path,bool silentMode)
```

AST · строки 1185–1191

```
1187 Объявляет — cv::String res = findFile(relative_path, false, silentMode);
1188 Если (res.empty())
1189   Возвращает relative_path
1190 Возвращает res
```

<a id="sym-711216"></a>

## cv::samples::addSamplesDataSearchPath

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1200 · prototype

```
CV_EXPORTS_W void cv::samples::addSamplesDataSearchPath(const cv::String & path)
```

Комментарий исходника

```
@brief Override search data path by adding new search location

Use this only to override default behavior
Passed paths are used in LIFO order.

@param path Path to used samples data
```

<a id="sym-711217"></a>

## cv::samples::addSamplesDataSearchSubDirectory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1209 · prototype

```
CV_EXPORTS_W void cv::samples::addSamplesDataSearchSubDirectory(const cv::String & subdir)
```

Комментарий исходника

```
@brief Append samples search data sub directory

General usage is to add OpenCV modules name (`<opencv_contrib>/modules/<name>/samples/data` -> `<name>/samples/data` + `modules/<name>/samples/data`).
Passed subdirectories are used in LIFO order.

@param subdir samples data sub directory
```

<a id="sym-711218"></a>

## cv::utils::getThreadID

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utility.hpp, строка 1216 · prototype

```
CV_EXPORTS int cv::utils::getThreadID()
```

Реализация для этой записи пока не установлена.

<a id="sym-711219"></a>

## cv::utils::AllocatorStatisticsInterface::AllocatorStatisticsInterface

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.hpp, строка 15 · function

```
cv::utils::AllocatorStatisticsInterface::AllocatorStatisticsInterface()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-711220"></a>

## cv::utils::AllocatorStatisticsInterface::~AllocatorStatisticsInterface

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.hpp, строка 16 · function

```
cv::utils::AllocatorStatisticsInterface::~AllocatorStatisticsInterface()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-711221"></a>

## cv::utils::AllocatorStatisticsInterface::getCurrentUsage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.hpp, строка 18 · prototype

```
uint64_t cv::utils::AllocatorStatisticsInterface::getCurrentUsage() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711222"></a>

## cv::utils::AllocatorStatisticsInterface::getTotalUsage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.hpp, строка 19 · prototype

```
uint64_t cv::utils::AllocatorStatisticsInterface::getTotalUsage() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711223"></a>

## cv::utils::AllocatorStatisticsInterface::getNumberOfAllocations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.hpp, строка 20 · prototype

```
uint64_t cv::utils::AllocatorStatisticsInterface::getNumberOfAllocations() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711224"></a>

## cv::utils::AllocatorStatisticsInterface::getPeakUsage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.hpp, строка 21 · prototype

```
uint64_t cv::utils::AllocatorStatisticsInterface::getPeakUsage() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711225"></a>

## cv::utils::AllocatorStatisticsInterface::resetPeakUsage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.hpp, строка 24 · prototype

```
void cv::utils::AllocatorStatisticsInterface::resetPeakUsage()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711226"></a>

## cv::utils::__anon9525f1d30111::AllocatorStatistics::AllocatorStatistics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.impl.hpp, строка 48 · function

```
cv::utils::__anon9525f1d30111::AllocatorStatistics::AllocatorStatistics()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-711227"></a>

## cv::utils::__anon9525f1d30111::AllocatorStatistics::~AllocatorStatistics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.impl.hpp, строка 49 · function

```
cv::utils::__anon9525f1d30111::AllocatorStatistics::~AllocatorStatistics()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-711228"></a>

## cv::utils::__anon9525f1d30111::AllocatorStatistics::getCurrentUsage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.impl.hpp, строка 51 · function

```
uint64_t cv::utils::__anon9525f1d30111::AllocatorStatistics::getCurrentUsage() const
```

AST · строки 51–51

```
51 Возвращает 0
```

<a id="sym-711229"></a>

## cv::utils::__anon9525f1d30111::AllocatorStatistics::getTotalUsage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.impl.hpp, строка 52 · function

```
uint64_t cv::utils::__anon9525f1d30111::AllocatorStatistics::getTotalUsage() const
```

AST · строки 52–52

```
52 Возвращает 0
```

<a id="sym-711230"></a>

## cv::utils::__anon9525f1d30111::AllocatorStatistics::getNumberOfAllocations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.impl.hpp, строка 53 · function

```
uint64_t cv::utils::__anon9525f1d30111::AllocatorStatistics::getNumberOfAllocations() const
```

AST · строки 53–53

```
53 Возвращает 0
```

<a id="sym-711231"></a>

## cv::utils::__anon9525f1d30111::AllocatorStatistics::getPeakUsage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.impl.hpp, строка 54 · function

```
uint64_t cv::utils::__anon9525f1d30111::AllocatorStatistics::getPeakUsage() const
```

AST · строки 54–54

```
54 Возвращает 0
```

<a id="sym-711232"></a>

## cv::utils::__anon9525f1d30111::AllocatorStatistics::resetPeakUsage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.impl.hpp, строка 57 · function

```
void cv::utils::__anon9525f1d30111::AllocatorStatistics::resetPeakUsage()
```

Границы Ctags · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-711233"></a>

## cv::utils::__anon9525f1d30111::AllocatorStatistics::onAllocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.impl.hpp, строка 59 · function

```
void cv::utils::__anon9525f1d30111::AllocatorStatistics::onAllocate(size_t)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-711234"></a>

## cv::utils::__anon9525f1d30111::AllocatorStatistics::onFree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/allocator_stats.impl.hpp, строка 60 · function

```
void cv::utils::__anon9525f1d30111::AllocatorStatistics::onFree(size_t)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-711235"></a>

## cv::utils::fs::exists

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 11 · prototype

```
CV_EXPORTS bool cv::utils::fs::exists(const cv::String & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711236"></a>

## cv::utils::fs::isDirectory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 12 · prototype

```
CV_EXPORTS bool cv::utils::fs::isDirectory(const cv::String & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711237"></a>

## cv::utils::fs::remove_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 14 · prototype

```
CV_EXPORTS void cv::utils::fs::remove_all(const cv::String & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711238"></a>

## cv::utils::fs::getcwd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 17 · prototype

```
CV_EXPORTS cv::String cv::utils::fs::getcwd()
```

[Одноимённые определения макроса](macros.md#macro-2293)

<a id="sym-711239"></a>

## cv::utils::fs::canonical

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 24 · prototype

```
CV_EXPORTS cv::String cv::utils::fs::canonical(const cv::String & path)
```

Комментарий исходника

```
@brief Converts path p to a canonical absolute path
Symlinks are processed if there is support for them on running platform.

@param path input path. Target file/directory should exist.
```

<a id="sym-711240"></a>

## cv::utils::fs::join

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 27 · prototype

```
CV_EXPORTS cv::String cv::utils::fs::join(const cv::String & base,const cv::String & path)
```

Комментарий исходника

```
Join path components
```

<a id="sym-711241"></a>

## cv::utils::fs::getParent

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 30 · prototype

```
CV_EXPORTS cv::String cv::utils::fs::getParent(const cv::String & path)
```

Комментарий исходника

```
Get parent directory
```

<a id="sym-711242"></a>

## cv::utils::fs::getParent

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 31 · prototype

```
CV_EXPORTS std::wstring cv::utils::fs::getParent(const std::wstring & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711243"></a>

## cv::utils::fs::glob

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 44 · prototype

```
CV_EXPORTS void cv::utils::fs::glob(const cv::String & directory,const cv::String & pattern,CV_OUT std::vector<cv::String> & result,bool recursive=false,bool includeDirectories=false)
```

Комментарий исходника

```
Generate a list of all files that match the globbing pattern.

Result entries are prefixed by base directory path.

@param directory base directory
@param pattern filter pattern (based on '*'/'?' symbols). Use empty string to disable filtering and return all results
@param[out] result result of globing.
@param recursive scan nested directories too
@param includeDirectories include directories into results list
```

<a id="sym-711244"></a>

## cv::utils::fs::glob_relative

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 57 · prototype

```
CV_EXPORTS void cv::utils::fs::glob_relative(const cv::String & directory,const cv::String & pattern,CV_OUT std::vector<cv::String> & result,bool recursive=false,bool includeDirectories=false)
```

Комментарий исходника

```
Generate a list of all files that match the globbing pattern.

@param directory base directory
@param pattern filter pattern (based on '*'/'?' symbols). Use empty string to disable filtering and return all results
@param[out] result globbing result with relative paths from base directory
@param recursive scan nested directories too
@param includeDirectories include directories into results list
```

<a id="sym-711245"></a>

## cv::utils::fs::createDirectory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 62 · prototype

```
CV_EXPORTS bool cv::utils::fs::createDirectory(const cv::String & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711246"></a>

## cv::utils::fs::createDirectories

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 63 · prototype

```
CV_EXPORTS bool cv::utils::fs::createDirectories(const cv::String & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711247"></a>

## cv::utils::fs::getCacheDirectory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/filesystem.hpp, строка 76 · prototype

```
CV_EXPORTS cv::String cv::utils::fs::getCacheDirectory(const char * sub_directory_name,const char * configuration_name=NULL)
```

Комментарий исходника

```
@brief Returns directory to store OpenCV cache files
Create sub-directory in common OpenCV cache directory if it doesn't exist.
@param sub_directory_name name of sub-directory. NULL or "" value asks to return root cache directory.
@param configuration_name optional name of configuration parameter name which overrides default behavior.
@return Path to cache directory. Returns empty string if cache directories support is not available. Returns "disabled" if cache disabled by user.
```

<a id="sym-711248"></a>

## cv::setImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 17 · prototype

```
CV_EXPORTS void cv::setImpl(int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-711249"></a>

## cv::addImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 18 · prototype

```
CV_EXPORTS void cv::addImpl(int flag,const char * func=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-711250"></a>

## cv::getImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 21 · prototype

```
CV_EXPORTS int cv::getImpl(std::vector<int> & impl,std::vector<String> & funName)
```

Комментарий исходника

```
Get stored implementation flags and functions names arrays
Each implementation entry correspond to function name entry, so you can find which implementation was executed in which function
```

<a id="sym-711251"></a>

## cv::useCollection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 23 · prototype

```
CV_EXPORTS bool cv::useCollection()
```

Реализация для этой записи пока не установлена.

<a id="sym-711252"></a>

## cv::setUseCollection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 24 · prototype

```
CV_EXPORTS void cv::setUseCollection(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-711253"></a>

## cv::instr::NodeDataTls::NodeDataTls

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 62 · function

```
cv::instr::NodeDataTls::NodeDataTls()
```

Выполняет присваивание m_ticksTotal из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в m_ticksTotal значение 0
```

<a id="sym-711254"></a>

## cv::instr::NodeData::NodeData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 72 · prototype

```
cv::instr::NodeData::NodeData(const char * funName=0,const char * fileName=NULL,int lineNum=0,void * retAddress=NULL,bool alwaysExpand=false,cv::instr::TYPE instrType=TYPE_GENERAL,cv::instr::IMPL implType=IMPL_PLAIN)
```

Вхождение вызова · строки 72–72

```
72 В теле другой функции вызывается NodeData(const char* funName = 0, const char* fileName = NULL, int lineNum = 0, void* retAddress = NULL, bool alwaysExpand = false, cv::instr::TYPE instrType = TYPE_GENERAL, cv::instr::IMPL implType = IMPL_PLAIN). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-711255"></a>

## cv::instr::NodeData::NodeData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 73 · prototype

```
cv::instr::NodeData::NodeData(NodeData & ref)
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается NodeData(NodeData &ref). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-711256"></a>

## cv::instr::NodeData::~NodeData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 74 · prototype

```
cv::instr::NodeData::~NodeData()
```

Реализация для этой записи пока не установлена.

<a id="sym-711257"></a>

## cv::instr::NodeData::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 75 · prototype

```
NodeData & cv::instr::NodeData::operator =(const NodeData &)
```

Реализация для этой записи пока не установлена.

<a id="sym-711258"></a>

## cv::instr::NodeData::getTotalMs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 92 · function

```
double cv::instr::NodeData::getTotalMs() const
```

AST · строки 92–92

```
92 Возвращает ((double)m_ticksTotal / cv::getTickFrequency()) * 1000
```

<a id="sym-711259"></a>

## cv::instr::NodeData::getMeanMs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 93 · function

```
double cv::instr::NodeData::getMeanMs() const
```

AST · строки 93–93

```
93 Возвращает (((double)m_ticksTotal/m_counter) / cv::getTickFrequency()) * 1000
```

<a id="sym-711260"></a>

## cv::instr::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 95 · prototype

```
bool cv::instr::operator ==(const NodeData & lhs,const NodeData & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-711261"></a>

## cv::instr::getTrace

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 99 · prototype

```
CV_EXPORTS InstrNode * cv::instr::getTrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-711262"></a>

## cv::instr::useInstrumentation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 104 · prototype

```
CV_EXPORTS bool cv::instr::useInstrumentation()
```

Реализация для этой записи пока не установлена.

<a id="sym-711263"></a>

## cv::instr::setUseInstrumentation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 105 · prototype

```
CV_EXPORTS void cv::instr::setUseInstrumentation(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-711264"></a>

## cv::instr::resetTrace

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 106 · prototype

```
CV_EXPORTS void cv::instr::resetTrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-711265"></a>

## cv::instr::setFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 115 · prototype

```
CV_EXPORTS void cv::instr::setFlags(FLAGS modeFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-711266"></a>

## cv::instr::setFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 116 · function

```
void cv::instr::setFlags(int modeFlags)
```

AST · строки 116–116

```
116 Вызывает setFlags((FLAGS)modeFlags)
```

<a id="sym-711267"></a>

## cv::instr::getFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/instrumentation.hpp, строка 117 · prototype

```
CV_EXPORTS FLAGS cv::instr::getFlags()
```

Реализация для этой записи пока не установлена.

<a id="sym-711268"></a>

## cv::utils::logging::setLogLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/logger.hpp, строка 25 · prototype

```
CV_EXPORTS LogLevel cv::utils::logging::setLogLevel(LogLevel logLevel)
```

Комментарий исходника

```
Set global logging level
@return previous logging level
```

<a id="sym-711269"></a>

## cv::utils::logging::getLogLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/logger.hpp, строка 27 · prototype

```
CV_EXPORTS LogLevel cv::utils::logging::getLogLevel()
```

Комментарий исходника

```
Get global logging level
```

<a id="sym-711270"></a>

## cv::utils::logging::registerLogTag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/logger.hpp, строка 29 · prototype

```
CV_EXPORTS void cv::utils::logging::registerLogTag(cv::utils::logging::LogTag * plogtag)
```

Реализация для этой записи пока не установлена.

<a id="sym-711271"></a>

## cv::utils::logging::setLogTagLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/logger.hpp, строка 31 · prototype

```
CV_EXPORTS void cv::utils::logging::setLogTagLevel(const char * tag,cv::utils::logging::LogLevel level)
```

Реализация для этой записи пока не установлена.

<a id="sym-711272"></a>

## cv::utils::logging::getLogTagLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/logger.hpp, строка 33 · prototype

```
CV_EXPORTS cv::utils::logging::LogLevel cv::utils::logging::getLogTagLevel(const char * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-711273"></a>

## cv::utils::logging::internal::getGlobalLogTag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/logger.hpp, строка 38 · prototype

```
CV_EXPORTS cv::utils::logging::LogTag * cv::utils::logging::internal::getGlobalLogTag()
```

Комментарий исходника

```
Get global log tag
```

<a id="sym-711274"></a>

## cv::utils::logging::internal::writeLogMessage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/logger.hpp, строка 41 · prototype

```
CV_EXPORTS void cv::utils::logging::internal::writeLogMessage(LogLevel logLevel,const char * message)
```

Комментарий исходника

```
Write log message
```

<a id="sym-711275"></a>

## cv::utils::logging::internal::writeLogMessageEx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/logger.hpp, строка 44 · prototype

```
CV_EXPORTS void cv::utils::logging::internal::writeLogMessageEx(LogLevel logLevel,const char * tag,const char * file,int line,const char * func,const char * message)
```

Комментарий исходника

```
Write log message
```

<a id="sym-711276"></a>

## cv::utils::logging::LogTagAuto::LogTagAuto

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/logger.hpp, строка 51 · function

```
cv::utils::logging::LogTagAuto::LogTagAuto(const char * _name,LogLevel _level)
```

AST · строки 51–55

```
52 Инициализирует — : LogTag(_name, _level)
54 Вызывает registerLogTag(this)
```

<a id="sym-711277"></a>

## cv::utils::logging::LogTag::LogTag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/logtag.hpp, строка 20 · function

```
cv::utils::logging::LogTag::LogTag(const char * _name,LogLevel _level)
```

AST · строки 20–23

```
21 Инициализирует — : name(_name) , level(_level)
23 Пустое тело функции.
```

<a id="sym-711278"></a>

## cv::TLSDataContainer::TLSDataContainer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 28 · prototype

```
cv::TLSDataContainer::TLSDataContainer()
```

Вхождение вызова · строки 28–28

```
28 В теле другой функции вызывается TLSDataContainer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-711279"></a>

## cv::TLSDataContainer::~TLSDataContainer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 29 · prototype

```
cv::TLSDataContainer::~TLSDataContainer()
```

Реализация для этой записи пока не установлена.

<a id="sym-711280"></a>

## cv::TLSDataContainer::gatherData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 32 · prototype

```
void cv::TLSDataContainer::gatherData(std::vector<void * > & data) const
```

Комментарий исходника

```
@deprecated use detachData() instead
```

<a id="sym-711281"></a>

## cv::TLSDataContainer::detachData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 34 · prototype

```
void cv::TLSDataContainer::detachData(std::vector<void * > & data)
```

Комментарий исходника

```
get TLS data and detach all data from threads (similar to cleanup() call)
```

<a id="sym-711282"></a>

## cv::TLSDataContainer::getData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 36 · prototype

```
void * cv::TLSDataContainer::getData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711283"></a>

## cv::TLSDataContainer::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 37 · prototype

```
void cv::TLSDataContainer::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-711284"></a>

## cv::TLSDataContainer::createDataInstance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 40 · prototype

```
void * cv::TLSDataContainer::createDataInstance() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711285"></a>

## cv::TLSDataContainer::deleteDataInstance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 41 · prototype

```
void cv::TLSDataContainer::deleteDataInstance(void * pData) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711286"></a>

## cv::TLSDataContainer::cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 49 · prototype

```
void cv::TLSDataContainer::cleanup()
```

Реализация для этой записи пока не установлена.

<a id="sym-711287"></a>

## cv::TLSDataContainer::TLSDataContainer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 53 · prototype

```
cv::TLSDataContainer::TLSDataContainer(TLSDataContainer &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-711288"></a>

## cv::TLSDataContainer::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 54 · prototype

```
TLSDataContainer & cv::TLSDataContainer::operator =(const TLSDataContainer &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-711289"></a>

## cv::TLSData::TLSData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 66 · function

```
cv::TLSData::TLSData()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-711290"></a>

## cv::TLSData::~TLSData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 67 · function

```
cv::TLSData::~TLSData()
```

Передаёт управление release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает release()
```

<a id="sym-711291"></a>

## cv::TLSData::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 69 · function

```
T * cv::TLSData::get() const
```

AST · строки 69–69

```
69 Возвращает (T*)getData()
```

<a id="sym-711292"></a>

## cv::TLSData::getRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 70 · function

```
T & cv::TLSData::getRef() const
```

Границы Ctags · строки 70–70

```
70 Объявляет — T* ptr = (T*)getData();
70 Вызывает CV_DbgAssert(ptr)
70 Возвращает *ptr
```

<a id="sym-711293"></a>

## cv::TLSData::cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 73 · function

```
void cv::TLSData::cleanup()
```

Передаёт управление TLSDataContainer::cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает TLSDataContainer::cleanup()
```

<a id="sym-711294"></a>

## cv::TLSData::createDataInstance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 80 · function

```
void * cv::TLSData::createDataInstance() const
```

AST · строки 80–80

```
80 Возвращает new T
```

<a id="sym-711295"></a>

## cv::TLSData::deleteDataInstance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 82 · function

```
void cv::TLSData::deleteDataInstance(void * pData) const
```

AST · строки 82–82

```
82 Операция — delete (T*)pData
```

<a id="sym-711296"></a>

## cv::TLSDataAccumulator::TLSDataAccumulator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 95 · function

```
cv::TLSDataAccumulator::TLSDataAccumulator()
```

AST · строки 95–95

```
95 Инициализирует — : cleanupMode(false)
95 Пустое тело функции.
```

<a id="sym-711297"></a>

## cv::TLSDataAccumulator::~TLSDataAccumulator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 96 · function

```
cv::TLSDataAccumulator::~TLSDataAccumulator()
```

Передаёт управление release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает release()
```

<a id="sym-711298"></a>

## cv::TLSDataAccumulator::gather

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 108 · function

```
void cv::TLSDataAccumulator::gather(std::vector<T * > & data) const
```

AST · строки 108–124

```
110 Вызывает CV_Assert(cleanupMode == false)
111 Вызывает CV_Assert(data.empty())
113 Объявляет — std::vector<void*> &dataVoid = reinterpret_cast<std::vector<void*>&>(data);
114 Вызывает TLSDataContainer::gatherData(dataVoid)
117 Объявляет — AutoLock lock(mutex);
118 Вызывает data.reserve(data.size() + dataFromTerminatedThreads.size())
119 Цикл — for (typename std::vector<T*>::const_iterator i = dataFromTerminatedThreads.begin(); i != dataFromTerminatedThreads.end(); ++i)
121   Вызывает data.push_back((T*)*i)
```

<a id="sym-711299"></a>

## cv::TLSDataAccumulator::detachData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 132 · function

```
std::vector<T * > & cv::TLSDataAccumulator::detachData()
```

Границы Ctags · строки 132–154

```
134 Вызывает CV_Assert(cleanupMode == false)
135 Объявляет — std::vector<void*> dataVoid;
137 Вызывает TLSDataContainer::detachData(dataVoid)
140 Объявляет — AutoLock lock(mutex);
141 Вызывает detachedData.reserve(dataVoid.size() + dataFromTerminatedThreads.size())
142 Цикл — for (typename std::vector<T*>::const_iterator i = dataFromTerminatedThreads.begin(); i != dataFromTerminatedThreads.end(); ++i)
144   Вызывает detachedData.push_back((T*)*i)
146 Вызывает dataFromTerminatedThreads.clear()
147 Цикл — for (typename std::vector<void*>::const_iterator i = dataVoid.begin(); i != dataVoid.end(); ++i)
149   Вызывает detachedData.push_back((T*)(void*)*i)
152 Вызывает dataVoid.clear()
153 Возвращает detachedData
```

<a id="sym-711300"></a>

## cv::TLSDataAccumulator::cleanupDetachedData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 157 · function

```
void cv::TLSDataAccumulator::cleanupDetachedData()
```

AST · строки 157–163

```
159 Объявляет — AutoLock lock(mutex);
160 Записывает в cleanupMode значение true
161 Вызывает _cleanupDetachedData()
162 Записывает в cleanupMode значение false
```

<a id="sym-711301"></a>

## cv::TLSDataAccumulator::cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 166 · function

```
void cv::TLSDataAccumulator::cleanup()
```

AST · строки 166–175

```
168 Записывает в cleanupMode значение true
169 Вызывает TLSDataContainer::cleanup()
171 Объявляет — AutoLock lock(mutex);
172 Вызывает _cleanupDetachedData()
173 Вызывает _cleanupTerminatedData()
174 Записывает в cleanupMode значение false
```

<a id="sym-711302"></a>

## cv::TLSDataAccumulator::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 178 · function

```
void cv::TLSDataAccumulator::release()
```

AST · строки 178–187

```
180 Записывает в cleanupMode значение true
181 Вызывает TLSDataContainer::release()
183 Объявляет — AutoLock lock(mutex);
184 Вызывает _cleanupDetachedData()
185 Вызывает _cleanupTerminatedData()
```

<a id="sym-711303"></a>

## cv::TLSDataAccumulator::_cleanupDetachedData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 191 · function

```
void cv::TLSDataAccumulator::_cleanupDetachedData()
```

AST · строки 191–198

```
193 Цикл — for (typename std::vector<T*>::iterator i = detachedData.begin(); i != detachedData.end(); ++i)
195   Вызывает deleteDataInstance((T*)*i)
197 Вызывает detachedData.clear()
```

<a id="sym-711304"></a>

## cv::TLSDataAccumulator::_cleanupTerminatedData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 201 · function

```
void cv::TLSDataAccumulator::_cleanupTerminatedData()
```

AST · строки 201–208

```
203 Цикл — for (typename std::vector<T*>::iterator i = dataFromTerminatedThreads.begin(); i != dataFromTerminatedThreads.end(); ++i)
205   Вызывает deleteDataInstance((T*)*i)
207 Вызывает dataFromTerminatedThreads.clear()
```

<a id="sym-711305"></a>

## cv::TLSDataAccumulator::createDataInstance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 211 · function

```
void * cv::TLSDataAccumulator::createDataInstance() const
```

AST · строки 211–215

```
214 Возвращает new T
```

<a id="sym-711306"></a>

## cv::TLSDataAccumulator::deleteDataInstance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/tls.hpp, строка 216 · function

```
void cv::TLSDataAccumulator::deleteDataInstance(void * pData) const
```

AST · строки 216–227

```
218 Если (cleanupMode)
220   Операция — delete (T*)pData
222 Иначе
224   Объявляет — AutoLock lock(mutex);
225   Вызывает dataFromTerminatedThreads.push_back((T*)pData)
```

<a id="sym-711307"></a>

## cv::utils::trace::details::Region::Region

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/trace.hpp, строка 80 · prototype

```
cv::utils::trace::details::Region::Region(const LocationStaticStorage & location)
```

Реализация для этой записи пока не установлена.

<a id="sym-711308"></a>

## cv::utils::trace::details::Region::~Region

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/trace.hpp, строка 81 · function

```
cv::utils::trace::details::Region::~Region()
```

AST · строки 81–87

```
83 Если (implFlags != 0)
84   Вызывает destroy()
85 Вызывает CV_DbgAssert(implFlags == 0)
86 Вызывает CV_DbgAssert(pImpl == NULL)
```

<a id="sym-711309"></a>

## cv::utils::trace::details::Region::isActive

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/trace.hpp, строка 93 · function

```
bool cv::utils::trace::details::Region::isActive() const
```

Результат определяет оператор != для левого операнда pImpl и правого операнда NULL.

AST · строки 93–93

```
93 Возвращает pImpl != NULL
```

<a id="sym-711310"></a>

## cv::utils::trace::details::Region::destroy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/trace.hpp, строка 95 · prototype

```
void cv::utils::trace::details::Region::destroy()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-0712.md#sym-711308)

<a id="sym-711311"></a>

## cv::utils::trace::details::Region::Region

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/trace.hpp, строка 97 · prototype

```
cv::utils::trace::details::Region::Region(const Region &)
```

Вхождение вызова · строки 97–97

```
97 В теле другой функции вызывается Region(const Region&). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-711312"></a>

## cv::utils::trace::details::Region::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/trace.hpp, строка 98 · prototype

```
Region & cv::utils::trace::details::Region::operator =(const Region &)
```

Реализация для этой записи пока не установлена.

<a id="sym-711313"></a>

## cv::utils::trace::details::traceArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/trace.hpp, строка 131 · prototype

```
CV_EXPORTS void cv::utils::trace::details::traceArg(const TraceArg & arg,const char * value)
```

Комментарий исходника

```
@brief Add meta information to current region (function)
See CV_TRACE_ARG macro
@param arg argument information structure (global static cache)
@param value argument value (can by dynamic string literal in case of string, static allocation is not required)
```

<a id="sym-711314"></a>

## cv::utils::trace::details::traceArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/trace.hpp, строка 133 · prototype

```
CV_EXPORTS void cv::utils::trace::details::traceArg(const TraceArg & arg,int value)
```

Комментарий исходника

```
! @overload
```

<a id="sym-711315"></a>

## cv::utils::trace::details::traceArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/trace.hpp, строка 135 · prototype

```
CV_EXPORTS void cv::utils::trace::details::traceArg(const TraceArg & arg,int64 value)
```

Комментарий исходника

```
! @overload
```

<a id="sym-711316"></a>

## cv::utils::trace::details::traceArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/utils/trace.hpp, строка 137 · prototype

```
CV_EXPORTS void cv::utils::trace::details::traceArg(const TraceArg & arg,double value)
```

Комментарий исходника

```
! @overload
```

<a id="sym-711317"></a>

## cv::va_intel::ocl::initializeContextFromVA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/va_intel.hpp, строка 51 · prototype

```
CV_EXPORTS Context & cv::va_intel::ocl::initializeContextFromVA(VADisplay display,bool tryInterop=true)
```

Комментарий исходника

```
@brief Creates OpenCL context from VA.
@param display    - VADisplay for which CL interop should be established.
@param tryInterop - try to set up for interoperability, if true; set up for use slow copy if false.
@return Returns reference to OpenCL Context
```

<a id="sym-711318"></a>

## cv::va_intel::convertToVASurface

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/va_intel.hpp, строка 61 · prototype

```
CV_EXPORTS void cv::va_intel::convertToVASurface(VADisplay display,InputArray src,VASurfaceID surface,Size size)
```

Комментарий исходника

```
@brief Converts InputArray to VASurfaceID object.
@param display - VADisplay object.
@param src     - source InputArray.
@param surface - destination VASurfaceID object.
@param size    - size of image represented by VASurfaceID object.
```

<a id="sym-711319"></a>

## cv::va_intel::convertFromVASurface

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/va_intel.hpp, строка 69 · prototype

```
CV_EXPORTS void cv::va_intel::convertFromVASurface(VADisplay display,VASurfaceID surface,Size size,OutputArray dst)
```

Комментарий исходника

```
@brief Converts VASurfaceID object to OutputArray.
@param display - VADisplay object.
@param surface - source VASurfaceID object.
@param size    - size of image represented by VASurfaceID object.
@param dst     - destination OutputArray.
```

<a id="sym-711320"></a>

## VSX_REDIRECT_2RG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 137 · function

```
VSX_REDIRECT_2RG(vec_ushort8,vec_uchar16,vec_mule,__builtin_vec_mule)
```

Границы Ctags · строки 137–220

```
220 Возвращает vec_bdword2_c(__builtin_vec_nor(vec_dword2_c(a), vec_dword2_c(b)))
```

<a id="sym-711321"></a>

## VSX_REDIRECT_2RG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 224 · function

```
VSX_REDIRECT_2RG(vec_char16,vec_short8,vec_packs,__builtin_vec_packs)
```

Границы Ctags · строки 224–363

```
363 Возвращает vec_div(vec_float4_sp(1), vec_sqrt(a))
```

<a id="sym-711322"></a>

## vec_rsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 365 · function

```
vec_double2 vec_rsqrt(const vec_double2 & a)
```

AST · строки 365–366

```
366 Возвращает vec_div(vec_double2_sp(1), vec_sqrt(a))
```

<a id="sym-711323"></a>

## vec_promote

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 370 · function

```
vec_dword2 vec_promote(long long a,int b)
```

AST · строки 370–375

```
372 Объявляет — vec_dword2 ret = vec_dword2_z;
373 Записывает в ret[b & 1] значение a
374 Возвращает ret
```

<a id="sym-711324"></a>

## vec_promote

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 377 · function

```
vec_udword2 vec_promote(unsigned long long a,int b)
```

AST · строки 377–382

```
379 Объявляет — vec_udword2 ret = vec_udword2_z;
380 Записывает в ret[b & 1] значение a
381 Возвращает ret
```

<a id="sym-711325"></a>

## VSX_IMPL_POPCNTU

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 388 · prototype

```
VSX_IMPL_POPCNTU(vec_uchar16,vec_char16,vec_uchar16_c)
```

[Одноимённые определения макроса](macros.md#macro-2023)

<a id="sym-711326"></a>

## VSX_IMPL_POPCNTU

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 389 · prototype

```
VSX_IMPL_POPCNTU(vec_ushort8,vec_short8,vec_ushort8_c)
```

[Одноимённые определения макроса](macros.md#macro-2023)

<a id="sym-711327"></a>

## VSX_IMPL_POPCNTU

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 390 · prototype

```
VSX_IMPL_POPCNTU(vec_uint4,vec_int4,vec_uint4_c)
```

[Одноимённые определения макроса](macros.md#macro-2023)

<a id="sym-711328"></a>

## VSX_IMPL_POPCNTU

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 391 · prototype

```
VSX_IMPL_POPCNTU(vec_udword2,vec_dword2,vec_udword2_c)
```

[Одноимённые определения макроса](macros.md#macro-2023)

<a id="sym-711329"></a>

## VSX_REDIRECT_1RG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 393 · function

```
VSX_REDIRECT_1RG(vec_uchar16,vec_uchar16,vec_popcntu,vec_popcnt)
```

Границы Ctags · строки 393–442

```
442 Возвращает vec_ctsl(vec_cvfo(a))
```

<a id="sym-711330"></a>

## VSX_IMPL_CONVERT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 448 · function

```
VSX_IMPL_CONVERT(vec_udword2,vec_double2,vec_ctul)
```

Границы Ctags · строки 448–451

```
451 Возвращает vec_ctul(vec_cvfo(a))
```

<a id="sym-711331"></a>

## VSX_IMPL_CONV_EVEN_4_2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 468 · function

```
VSX_IMPL_CONV_EVEN_4_2(vec_double2,vec_float4,vec_cvf,vec_cvfo)
```

Границы Ctags · строки 468–587

```
587 Возвращает vec_splats((unsigned long long) v)
```

<a id="sym-711332"></a>

## vec_splats

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 589 · function

```
vec_dword2 vec_splats(int64 v)
```

AST · строки 589–590

```
590 Возвращает vec_splats((long long) v)
```

<a id="sym-711333"></a>

## vec_promote

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 592 · function

```
vec_udword2 vec_promote(uint64 a,int b)
```

AST · строки 592–593

```
593 Возвращает vec_promote((unsigned long long) a, b)
```

<a id="sym-711334"></a>

## vec_promote

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 595 · function

```
vec_dword2 vec_promote(int64 a,int b)
```

AST · строки 595–596

```
596 Возвращает vec_promote((long long) a, b)
```

<a id="sym-711335"></a>

## vsx_ld2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 630 · function

```
vec_udword2 vsx_ld2(long o,const uint64 * p)
```

AST · строки 630–631

```
631 Возвращает vec_udword2_c(vsx_ldf(VSX_OFFSET(o, p), (unsigned int*)p))
```

<a id="sym-711336"></a>

## vsx_ld2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 633 · function

```
vec_dword2 vsx_ld2(long o,const int64 * p)
```

AST · строки 633–634

```
634 Возвращает vec_dword2_c(vsx_ldf(VSX_OFFSET(o, p), (int*)p))
```

<a id="sym-711337"></a>

## vsx_st2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 636 · function

```
void vsx_st2(const vec_udword2 & vec,long o,uint64 * p)
```

AST · строки 636–637

```
637 Вызывает vsx_stf(vec_uint4_c(vec), VSX_OFFSET(o, p), (unsigned int*)p)
```

<a id="sym-711338"></a>

## vsx_st2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 639 · function

```
void vsx_st2(const vec_dword2 & vec,long o,int64 * p)
```

AST · строки 639–640

```
640 Вызывает vsx_stf(vec_int4_c(vec), VSX_OFFSET(o, p), (int*)p)
```

<a id="sym-711339"></a>

## vsx_ld2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 642 · function

```
vec_udword2 vsx_ld2(long o,const uint64 * p)
```

AST · строки 642–643

```
643 Возвращает vsx_ldf(VSX_OFFSET(o, p), (unsigned long long*)p)
```

<a id="sym-711340"></a>

## vsx_ld2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 645 · function

```
vec_dword2 vsx_ld2(long o,const int64 * p)
```

AST · строки 645–646

```
646 Возвращает vsx_ldf(VSX_OFFSET(o, p), (long long*)p)
```

<a id="sym-711341"></a>

## vsx_st2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 648 · function

```
void vsx_st2(const vec_udword2 & vec,long o,uint64 * p)
```

AST · строки 648–649

```
649 Вызывает vsx_stf(vec, VSX_OFFSET(o, p), (unsigned long long*)p)
```

<a id="sym-711342"></a>

## vsx_st2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/vsx_utils.hpp, строка 651 · function

```
void vsx_st2(const vec_dword2 & vec,long o,int64 * p)
```

AST · строки 651–652

```
652 Вызывает vsx_stf(vec, VSX_OFFSET(o, p), (long long*)p)
```

<a id="sym-711343"></a>

## cv::WImage::~WImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 178 · prototype

```
cv::WImage::~WImage()
```

[Разбор связанной реализации](symbols-0712.md#sym-711417)

Комментарий исходника

```
WImage is an abstract class with no other virtual methods so make the
destructor virtual.
```

<a id="sym-711344"></a>

## cv::WImage::Ipl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 181 · function

```
IplImage * cv::WImage::Ipl()
```

AST · строки 181–181

```
181 Возвращает image_
```

<a id="sym-711345"></a>

## cv::WImage::Ipl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 182 · function

```
const IplImage * cv::WImage::Ipl() const
```

AST · строки 182–182

```
182 Возвращает image_
```

<a id="sym-711346"></a>

## cv::WImage::ImageData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 183 · function

```
T * cv::WImage::ImageData()
```

AST · строки 183–183

```
183 Возвращает reinterpret_cast<T*>(image_->imageData)
```

<a id="sym-711347"></a>

## cv::WImage::ImageData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 184 · function

```
const T * cv::WImage::ImageData() const
```

AST · строки 184–186

```
185 Возвращает reinterpret_cast<const T*>(image_->imageData)
```

<a id="sym-711348"></a>

## cv::WImage::Width

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 188 · function

```
int cv::WImage::Width() const
```

AST · строки 188–188

```
188 Возвращает image_->width
```

<a id="sym-711349"></a>

## cv::WImage::Height

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 189 · function

```
int cv::WImage::Height() const
```

AST · строки 189–189

```
189 Возвращает image_->height
```

<a id="sym-711350"></a>

## cv::WImage::WidthStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 192 · function

```
int cv::WImage::WidthStep() const
```

AST · строки 192–192

```
192 Возвращает image_->widthStep
```

<a id="sym-711351"></a>

## cv::WImage::Channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 194 · function

```
int cv::WImage::Channels() const
```

AST · строки 194–194

```
194 Возвращает image_->nChannels
```

<a id="sym-711352"></a>

## cv::WImage::ChannelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 195 · function

```
int cv::WImage::ChannelSize() const
```

Возвращает результат sizeof с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает sizeof(T)
```

<a id="sym-711353"></a>

## cv::WImage::PixelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 198 · function

```
int cv::WImage::PixelSize() const
```

AST · строки 198–198

```
198 Возвращает Channels() * ChannelSize()
```

<a id="sym-711354"></a>

## cv::WImage::Depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 203 · prototype

```
int cv::WImage::Depth() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0712.md#sym-711410) · [вариант 2](symbols-0712.md#sym-711411) · [вариант 3](symbols-0712.md#sym-711412) · [вариант 4](symbols-0712.md#sym-711413) · [вариант 5](symbols-0712.md#sym-711414) · [вариант 6](symbols-0712.md#sym-711415) · [вариант 7](symbols-0712.md#sym-711416)

Комментарий исходника

```
Return depth type (e.g. IPL_DEPTH_8U, IPL_DEPTH_32F) which is the number
of bits per channel and with the signed bit set.
This is known at compile time using specializations.
```

<a id="sym-711355"></a>

## cv::WImage::Row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 205 · function

```
const T * cv::WImage::Row(int r) const
```

AST · строки 205–207

```
206 Возвращает reinterpret_cast<T*>(image_->imageData + r*image_->widthStep)
```

<a id="sym-711356"></a>

## cv::WImage::Row

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 209 · function

```
T * cv::WImage::Row(int r)
```

AST · строки 209–211

```
210 Возвращает reinterpret_cast<T*>(image_->imageData + r*image_->widthStep)
```

<a id="sym-711357"></a>

## cv::WImage::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 214 · function

```
T * cv::WImage::operator () (int c,int r)
```

AST · строки 214–217

```
215 Возвращает reinterpret_cast<T*>(image_->imageData + r*image_->widthStep) + c*Channels()
```

<a id="sym-711358"></a>

## cv::WImage::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 219 · function

```
const T * cv::WImage::operator () (int c,int r) const
```

AST · строки 219–222

```
220 Возвращает reinterpret_cast<T*>(image_->imageData + r*image_->widthStep) + c*Channels()
```

<a id="sym-711359"></a>

## cv::WImage::CopyFrom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 225 · function

```
void cv::WImage::CopyFrom(const WImage<T> & src)
```

AST · строки 225–225

```
225 Вызывает cvCopy(src.Ipl(), image_)
```

<a id="sym-711360"></a>

## cv::WImage::SetZero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 228 · function

```
void cv::WImage::SetZero()
```

Передаёт управление cvSetZero с аргументами image_. Сам вызов записан как отдельная инструкция.

AST · строки 228–228

```
228 Вызывает cvSetZero(image_)
```

<a id="sym-711361"></a>

## cv::WImage::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 231 · prototype

```
WImageView<T> cv::WImage::View(int c,int r,int width,int height)
```

[Разбор связанной реализации](symbols-0712.md#sym-711426)

Комментарий исходника

```
Construct a view into a region of this image
```

<a id="sym-711362"></a>

## cv::WImage::WImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 235 · prototype

```
cv::WImage::WImage(const WImage &)
```

Комментарий исходника

```
Disallow copy and assignment
```

<a id="sym-711363"></a>

## cv::WImage::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 236 · prototype

```
void cv::WImage::operator =(const WImage &)
```

Реализация для этой записи пока не установлена.

<a id="sym-711364"></a>

## cv::WImage::WImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 238 · function

```
cv::WImage::WImage(IplImage * img)
```

AST · строки 238–240

```
238 Инициализирует — : image_(img)
239 Вызывает assert(!img || img->depth == Depth())
```

<a id="sym-711365"></a>

## cv::WImage::SetIpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 242 · function

```
void cv::WImage::SetIpl(IplImage * image)
```

AST · строки 242–245

```
243 Вызывает assert(!image || image->depth == Depth())
244 Записывает в image_ значение image
```

<a id="sym-711366"></a>

## cv::WImageC::WImageC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 262 · function

```
cv::WImageC::WImageC(IplImage * img)
```

AST · строки 262–264

```
262 Инициализирует — : WImage<T>(img)
263 Вызывает assert(!img || img->nChannels == Channels())
```

<a id="sym-711367"></a>

## cv::WImageC::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 267 · prototype

```
WImageViewC<T,C> cv::WImageC::View(int c,int r,int width,int height)
```

[Разбор связанной реализации](symbols-0712.md#sym-711427)

Комментарий исходника

```
Construct a view into a region of this image
```

<a id="sym-711368"></a>

## cv::WImageC::CopyFrom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 270 · function

```
void cv::WImageC::CopyFrom(const WImageC<T,C> & src)
```

AST · строки 270–272

```
271 Вызывает cvCopy(src.Ipl(), WImage<T>::image_)
```

<a id="sym-711369"></a>

## cv::WImageC::~WImageC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 276 · prototype

```
cv::WImageC::~WImageC()
```

[Разбор связанной реализации](symbols-0712.md#sym-711418)

Комментарий исходника

```
WImageC is an abstract class with no other virtual methods so make the
destructor virtual.
```

<a id="sym-711370"></a>

## cv::WImageC::Channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 278 · function

```
int cv::WImageC::Channels() const
```

AST · строки 278–278

```
278 Возвращает C
```

<a id="sym-711371"></a>

## cv::WImageC::WImageC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 282 · prototype

```
cv::WImageC::WImageC(const WImageC &)
```

Комментарий исходника

```
Disallow copy and assignment
```

<a id="sym-711372"></a>

## cv::WImageC::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 283 · prototype

```
void cv::WImageC::operator =(const WImageC &)
```

Реализация для этой записи пока не установлена.

<a id="sym-711373"></a>

## cv::WImageC::SetIpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 285 · function

```
void cv::WImageC::SetIpl(IplImage * image)
```

AST · строки 285–288

```
286 Вызывает assert(!image || image->depth == WImage<T>::Depth())
287 Вызывает WImage<T>::SetIpl(image)
```

<a id="sym-711374"></a>

## cv::WImageBuffer::WImageBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 301 · function

```
cv::WImageBuffer::WImageBuffer()
```

AST · строки 301–301

```
301 Инициализирует — : WImage<T>(0)
301 Пустое тело функции.
```

<a id="sym-711375"></a>

## cv::WImageBuffer::WImageBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 303 · function

```
cv::WImageBuffer::WImageBuffer(int width,int height,int nchannels)
```

AST · строки 303–305

```
303 Инициализирует — : WImage<T>(0)
304 Вызывает Allocate(width, height, nchannels)
```

<a id="sym-711376"></a>

## cv::WImageBuffer::WImageBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 309 · function

```
cv::WImageBuffer::WImageBuffer(IplImage * img)
```

AST · строки 309–309

```
309 Инициализирует — : WImage<T>(img)
309 Пустое тело функции.
```

<a id="sym-711377"></a>

## cv::WImageBuffer::Allocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 313 · prototype

```
void cv::WImageBuffer::Allocate(int width,int height,int nchannels)
```

[Разбор связанной реализации](symbols-0712.md#sym-711419)

Комментарий исходника

```
Allocate an image.  Does nothing if current size is the same as
the new size.
```

<a id="sym-711378"></a>

## cv::WImageBuffer::SetIpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 316 · function

```
void cv::WImageBuffer::SetIpl(IplImage * img)
```

AST · строки 316–319

```
317 Вызывает ReleaseImage()
318 Вызывает WImage<T>::SetIpl(img)
```

<a id="sym-711379"></a>

## cv::WImageBuffer::CloneFrom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 322 · function

```
void cv::WImageBuffer::CloneFrom(const WImage<T> & src)
```

AST · строки 322–325

```
323 Вызывает Allocate(src.Width(), src.Height(), src.Channels())
324 Вызывает CopyFrom(src)
```

<a id="sym-711380"></a>

## cv::WImageBuffer::~WImageBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 327 · function

```
cv::WImageBuffer::~WImageBuffer()
```

Передаёт управление ReleaseImage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 327–329

```
328 Вызывает ReleaseImage()
```

<a id="sym-711381"></a>

## cv::WImageBuffer::ReleaseImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 332 · function

```
void cv::WImageBuffer::ReleaseImage()
```

AST · строки 332–338

```
333 Если (WImage<T>::image_)
334   Объявляет — IplImage* image = WImage<T>::image_;
335   Вызывает cvReleaseImage(&image)
336   Вызывает WImage<T>::SetIpl(0)
```

<a id="sym-711382"></a>

## cv::WImageBuffer::IsNull

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 340 · function

```
bool cv::WImageBuffer::IsNull() const
```

AST · строки 340–340

```
340 Возвращает WImage<T>::image_ == NULL
```

<a id="sym-711383"></a>

## cv::WImageBuffer::WImageBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 344 · prototype

```
cv::WImageBuffer::WImageBuffer(const WImageBuffer &)
```

Комментарий исходника

```
Disallow copy and assignment
```

<a id="sym-711384"></a>

## cv::WImageBuffer::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 345 · prototype

```
void cv::WImageBuffer::operator =(const WImageBuffer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-711385"></a>

## cv::WImageBufferC::WImageBufferC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 358 · function

```
cv::WImageBufferC::WImageBufferC()
```

AST · строки 358–358

```
358 Инициализирует — : WImageC<T, C>(0)
358 Пустое тело функции.
```

<a id="sym-711386"></a>

## cv::WImageBufferC::WImageBufferC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 360 · function

```
cv::WImageBufferC::WImageBufferC(int width,int height)
```

AST · строки 360–362

```
360 Инициализирует — : WImageC<T, C>(0)
361 Вызывает Allocate(width, height)
```

<a id="sym-711387"></a>

## cv::WImageBufferC::WImageBufferC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 366 · function

```
cv::WImageBufferC::WImageBufferC(IplImage * img)
```

AST · строки 366–366

```
366 Инициализирует — : WImageC<T, C>(img)
366 Пустое тело функции.
```

<a id="sym-711388"></a>

## cv::WImageBufferC::Allocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 370 · prototype

```
void cv::WImageBufferC::Allocate(int width,int height)
```

[Разбор связанной реализации](symbols-0712.md#sym-711420)

Комментарий исходника

```
Allocate an image.  Does nothing if current size is the same as
the new size.
```

<a id="sym-711389"></a>

## cv::WImageBufferC::SetIpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 373 · function

```
void cv::WImageBufferC::SetIpl(IplImage * img)
```

AST · строки 373–376

```
374 Вызывает ReleaseImage()
375 Вызывает WImageC<T, C>::SetIpl(img)
```

<a id="sym-711390"></a>

## cv::WImageBufferC::CloneFrom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 379 · function

```
void cv::WImageBufferC::CloneFrom(const WImageC<T,C> & src)
```

AST · строки 379–382

```
380 Вызывает Allocate(src.Width(), src.Height())
381 Вызывает CopyFrom(src)
```

<a id="sym-711391"></a>

## cv::WImageBufferC::~WImageBufferC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 384 · function

```
cv::WImageBufferC::~WImageBufferC()
```

Передаёт управление ReleaseImage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 384–386

```
385 Вызывает ReleaseImage()
```

<a id="sym-711392"></a>

## cv::WImageBufferC::ReleaseImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 389 · function

```
void cv::WImageBufferC::ReleaseImage()
```

AST · строки 389–395

```
390 Если (WImage<T>::image_)
391   Объявляет — IplImage* image = WImage<T>::image_;
392   Вызывает cvReleaseImage(&image)
393   Вызывает WImageC<T, C>::SetIpl(0)
```

<a id="sym-711393"></a>

## cv::WImageBufferC::IsNull

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 397 · function

```
bool cv::WImageBufferC::IsNull() const
```

AST · строки 397–397

```
397 Возвращает WImage<T>::image_ == NULL
```

<a id="sym-711394"></a>

## cv::WImageBufferC::WImageBufferC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 401 · prototype

```
cv::WImageBufferC::WImageBufferC(const WImageBufferC &)
```

Комментарий исходника

```
Disallow copy and assignment
```

<a id="sym-711395"></a>

## cv::WImageBufferC::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 402 · prototype

```
void cv::WImageBufferC::operator =(const WImageBufferC &)
```

Реализация для этой записи пока не установлена.

<a id="sym-711396"></a>

## cv::WImageView::WImageView

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 415 · prototype

```
cv::WImageView::WImageView(WImage<T> * img,int c,int r,int width,int height)
```

[Разбор связанной реализации](symbols-0712.md#sym-711421)

Комментарий исходника

```
Construct a subimage.  No checks are done that the subimage lies
completely inside the original image.
```

<a id="sym-711397"></a>

## cv::WImageView::WImageView

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 419 · prototype

```
cv::WImageView::WImageView(T * data,int width,int height,int channels,int width_step=-1)
```

[Разбор связанной реализации](symbols-0712.md#sym-711422)

Комментарий исходника

```
Refer to external data.
If not given width_step assumed to be same as width.
```

<a id="sym-711398"></a>

## cv::WImageView::WImageView

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 423 · function

```
cv::WImageView::WImageView(IplImage * img)
```

AST · строки 423–423

```
423 Инициализирует — : WImage<T>(img)
423 Пустое тело функции.
```

<a id="sym-711399"></a>

## cv::WImageView::WImageView

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 426 · function

```
cv::WImageView::WImageView(const WImage<T> & img)
```

AST · строки 426–429

```
426 Инициализирует — : WImage<T>(0)
427 Записывает в header_ значение *(img.Ipl())
428 Вызывает WImage<T>::SetIpl(&header_)
```

<a id="sym-711400"></a>

## cv::WImageView::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 431 · function

```
WImageView & cv::WImageView::operator =(const WImage<T> & img)
```

Границы Ctags · строки 431–435

```
432 Записывает в header_ значение *(img.Ipl())
433 Вызывает WImage<T>::SetIpl(&header_)
434 Возвращает *this
```

<a id="sym-711401"></a>

## cv::WImageViewC::WImageViewC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 450 · prototype

```
cv::WImageViewC::WImageViewC()
```

[Разбор связанной реализации](symbols-0712.md#sym-711424)

Комментарий исходника

```
Default constructor needed for vectors of views.
```

<a id="sym-711402"></a>

## cv::WImageViewC::~WImageViewC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 452 · function

```
cv::WImageViewC::~WImageViewC()
```

AST · строки 452–452

```
452 Пустое тело функции.
```

<a id="sym-711403"></a>

## cv::WImageViewC::WImageViewC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 456 · prototype

```
cv::WImageViewC::WImageViewC(WImageC<T,C> * img,int c,int r,int width,int height)
```

[Разбор связанной реализации](symbols-0712.md#sym-711423)

Комментарий исходника

```
Construct a subimage.  No checks are done that the subimage lies
completely inside the original image.
```

<a id="sym-711404"></a>

## cv::WImageViewC::WImageViewC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 460 · prototype

```
cv::WImageViewC::WImageViewC(T * data,int width,int height,int width_step=-1)
```

[Разбор связанной реализации](symbols-0712.md#sym-711425)

Комментарий исходника

```
Refer to external data
```

<a id="sym-711405"></a>

## cv::WImageViewC::WImageViewC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 464 · function

```
cv::WImageViewC::WImageViewC(IplImage * img)
```

AST · строки 464–464

```
464 Инициализирует — : WImageC<T, C>(img)
464 Пустое тело функции.
```

<a id="sym-711406"></a>

## cv::WImageViewC::WImageViewC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 469 · function

```
cv::WImageViewC::WImageViewC(const WImageC<T,C> & img)
```

AST · строки 469–472

```
469 Инициализирует — : WImageC<T, C>(0)
470 Записывает в header_ значение *(img.Ipl())
471 Вызывает WImageC<T, C>::SetIpl(&header_)
```

<a id="sym-711407"></a>

## cv::WImageViewC::WImageViewC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 473 · function

```
cv::WImageViewC::WImageViewC(const WImageViewC<T,C> & img)
```

AST · строки 473–476

```
473 Инициализирует — : WImageC<T, C>(0)
474 Записывает в header_ значение *(img.Ipl())
475 Вызывает WImageC<T, C>::SetIpl(&header_)
```

<a id="sym-711408"></a>

## cv::WImageViewC::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 478 · function

```
WImageViewC & cv::WImageViewC::operator =(const WImageC<T,C> & img)
```

Границы Ctags · строки 478–482

```
479 Записывает в header_ значение *(img.Ipl())
480 Вызывает WImageC<T, C>::SetIpl(&header_)
481 Возвращает *this
```

<a id="sym-711409"></a>

## cv::WImageViewC::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 483 · function

```
WImageViewC & cv::WImageViewC::operator =(const WImageViewC<T,C> & img)
```

Границы Ctags · строки 483–487

```
484 Записывает в header_ значение *(img.Ipl())
485 Вызывает WImageC<T, C>::SetIpl(&header_)
486 Возвращает *this
```

<a id="sym-711410"></a>

## cv::WImage::Depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 496 · function

```
int cv::WImage::Depth() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_CORE_WIMAGE_HPP
#ifdef __cplusplus
```

AST · строки 496–496

```
496 Возвращает IPL_DEPTH_8U
```

<a id="sym-711411"></a>

## cv::WImage::Depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 498 · function

```
int cv::WImage::Depth() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_CORE_WIMAGE_HPP
#ifdef __cplusplus
```

AST · строки 498–498

```
498 Возвращает IPL_DEPTH_8S
```

<a id="sym-711412"></a>

## cv::WImage::Depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 500 · function

```
int cv::WImage::Depth() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_CORE_WIMAGE_HPP
#ifdef __cplusplus
```

AST · строки 500–500

```
500 Возвращает IPL_DEPTH_16S
```

<a id="sym-711413"></a>

## cv::WImage::Depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 502 · function

```
int cv::WImage::Depth() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_CORE_WIMAGE_HPP
#ifdef __cplusplus
```

AST · строки 502–502

```
502 Возвращает IPL_DEPTH_16U
```

<a id="sym-711414"></a>

## cv::WImage::Depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 504 · function

```
int cv::WImage::Depth() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_CORE_WIMAGE_HPP
#ifdef __cplusplus
```

AST · строки 504–504

```
504 Возвращает IPL_DEPTH_32S
```

<a id="sym-711415"></a>

## cv::WImage::Depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 506 · function

```
int cv::WImage::Depth() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_CORE_WIMAGE_HPP
#ifdef __cplusplus
```

AST · строки 506–506

```
506 Возвращает IPL_DEPTH_32F
```

<a id="sym-711416"></a>

## cv::WImage::Depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 508 · function

```
int cv::WImage::Depth() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_CORE_WIMAGE_HPP
#ifdef __cplusplus
```

AST · строки 508–508

```
508 Возвращает IPL_DEPTH_64F
```

<a id="sym-711417"></a>

## cv::WImage::~WImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 510 · function

```
cv::WImage::~WImage()
```

AST · строки 510–510

```
510 Пустое тело функции.
```

<a id="sym-711418"></a>

## cv::WImageC::~WImageC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 511 · function

```
cv::WImageC::~WImageC()
```

AST · строки 511–511

```
511 Пустое тело функции.
```

<a id="sym-711419"></a>

## cv::WImageBuffer::Allocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 514 · function

```
void cv::WImageBuffer::Allocate(int width,int height,int nchannels)
```

AST · строки 514–522

```
516 Если (IsNull() || WImage<T>::Width() != width || WImage<T>::Height() != height || WImage<T>::Channels() != nchannels)
518   Вызывает ReleaseImage()
519   Записывает в WImage<T>::image_ значение cvCreateImage(cvSize(width, height), WImage<T>::Depth(), nchannels)
```

<a id="sym-711420"></a>

## cv::WImageBufferC::Allocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 525 · function

```
void cv::WImageBufferC::Allocate(int width,int height)
```

AST · строки 525–531

```
527 Если (IsNull() || WImage<T>::Width() != width || WImage<T>::Height() != height)
528   Вызывает ReleaseImage()
529   Вызывает WImageC<T, C>::SetIpl(cvCreateImage(cvSize(width, height),WImage<T>::Depth(), C))
```

<a id="sym-711421"></a>

## cv::WImageView::WImageView

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 534 · function

```
cv::WImageView::WImageView(WImage<T> * img,int c,int r,int width,int height)
```

AST · строки 534–542

```
535 Инициализирует — : WImage<T>(0)
537 Записывает в header_ значение *(img->Ipl())
538 Записывает в header_.imageData значение reinterpret_cast<char*>((*img)(c, r))
539 Записывает в header_.width значение width
540 Записывает в header_.height значение height
541 Вызывает WImage<T>::SetIpl(&header_)
```

<a id="sym-711422"></a>

## cv::WImageView::WImageView

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 545 · function

```
cv::WImageView::WImageView(T * data,int width,int height,int nchannels,int width_step)
```

AST · строки 545–554

```
546 Инициализирует — : WImage<T>(0)
548 Вызывает cvInitImageHeader(&header_, cvSize(width, height), WImage<T>::Depth(), nchannels)
549 Записывает в header_.imageData значение reinterpret_cast<char*>(data)
550 Если (width_step > 0)
551   Записывает в header_.widthStep значение width_step
553 Вызывает WImage<T>::SetIpl(&header_)
```

<a id="sym-711423"></a>

## cv::WImageViewC::WImageViewC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 557 · function

```
cv::WImageViewC::WImageViewC(WImageC<T,C> * img,int c,int r,int width,int height)
```

AST · строки 557–565

```
558 Инициализирует — : WImageC<T, C>(0)
560 Записывает в header_ значение *(img->Ipl())
561 Записывает в header_.imageData значение reinterpret_cast<char*>((*img)(c, r))
562 Записывает в header_.width значение width
563 Записывает в header_.height значение height
564 Вызывает WImageC<T, C>::SetIpl(&header_)
```

<a id="sym-711424"></a>

## cv::WImageViewC::WImageViewC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 568 · function

```
cv::WImageViewC::WImageViewC()
```

AST · строки 568–572

```
568 Инициализирует — : WImageC<T, C>(0)
569 Вызывает cvInitImageHeader(&header_, cvSize(0, 0), WImage<T>::Depth(), C)
570 Записывает в header_.imageData значение reinterpret_cast<char*>(0)
571 Вызывает WImageC<T, C>::SetIpl(&header_)
```

<a id="sym-711425"></a>

## cv::WImageViewC::WImageViewC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 575 · function

```
cv::WImageViewC::WImageViewC(T * data,int width,int height,int width_step)
```

AST · строки 575–584

```
576 Инициализирует — : WImageC<T, C>(0)
578 Вызывает cvInitImageHeader(&header_, cvSize(width, height), WImage<T>::Depth(), C)
579 Записывает в header_.imageData значение reinterpret_cast<char*>(data)
580 Если (width_step > 0)
581   Записывает в header_.widthStep значение width_step
583 Вызывает WImageC<T, C>::SetIpl(&header_)
```

<a id="sym-711426"></a>

## cv::WImage::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 588 · function

```
WImageView<T> cv::WImage::View(int c,int r,int width,int height)
```

AST · строки 588–590

```
589 Возвращает WImageView<T>(this, c, r, width, height)
```

<a id="sym-711427"></a>

## cv::WImageC::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/wimage.hpp, строка 593 · function

```
WImageViewC<T,C> cv::WImageC::View(int c,int r,int width,int height)
```

AST · строки 593–595

```
594 Возвращает WImageViewC<T, C>(this, c, r, width, height)
```

<a id="sym-711428"></a>

## cv::dnn_objdetect::InferBbox::InferBbox

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core_detect.hpp, строка 45 · prototype

```
cv::dnn_objdetect::InferBbox::InferBbox(Mat _delta_bbox,Mat _class_scores,Mat _conf_scores)
```

Комментарий исходника

```
@brief Default constructer
@param _delta_bbox Blob containing relative coordinates of bounding boxes
@param _class_scores Blob containing the probability values of each class
@param _conf_scores Blob containing the confidence scores
```

<a id="sym-711429"></a>

## cv::dnn_objdetect::InferBbox::filter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core_detect.hpp, строка 49 · prototype

```
void cv::dnn_objdetect::InferBbox::filter(double thresh=0.8)
```

Комментарий исходника

```
@brief Filters the bounding boxes.
```

<a id="sym-711430"></a>

## cv::dnn_objdetect::InferBbox::transform_bboxes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core_detect.hpp, строка 59 · prototype

```
void cv::dnn_objdetect::InferBbox::transform_bboxes(std::vector<std::vector<double>> * bboxes)
```

Комментарий исходника

```
@brief Transform relative coordinates from ConvDet to bounding box coordinates
@param bboxes Vector to hold the predicted bounding boxes
```

<a id="sym-711431"></a>

## cv::dnn_objdetect::InferBbox::final_probability_dist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core_detect.hpp, строка 64 · prototype

```
void cv::dnn_objdetect::InferBbox::final_probability_dist(std::vector<std::vector<double>> * final_probs)
```

Комментарий исходника

```
@brief Computes final probability values of each bounding box
@param final_probs Vector to hold the probability values
```

<a id="sym-711432"></a>

## cv::dnn_objdetect::InferBbox::transform_bboxes_inv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core_detect.hpp, строка 70 · prototype

```
void cv::dnn_objdetect::InferBbox::transform_bboxes_inv(std::vector<std::vector<double>> * pre,std::vector<std::vector<double>> * post)
```

Комментарий исходника

```
@brief Transform bounding boxes from [x, y, h, w] to [xmin, ymin, xmax, ymax]
@param pre Vector conatining initial co-ordinates
@param post Vector containing the transformed co-ordinates
```

<a id="sym-711433"></a>

## cv::dnn_objdetect::InferBbox::assert_predictions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core_detect.hpp, строка 76 · prototype

```
void cv::dnn_objdetect::InferBbox::assert_predictions(std::vector<std::vector<double>> * min_max_boxes)
```

Комментарий исходника

```
@brief Ensures that the bounding box values are within image boundaries
@param min_max_boxes Vector containing bounding boxes of the form [xmin, ymin, xmax, ymax]
```

<a id="sym-711434"></a>

## cv::dnn_objdetect::InferBbox::filter_top_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core_detect.hpp, строка 85 · prototype

```
void cv::dnn_objdetect::InferBbox::filter_top_n(std::vector<std::vector<double>> * probs,std::vector<std::vector<double>> * boxes,std::vector<std::vector<double>> & top_n_boxes,std::vector<size_t> & top_n_idxs,std::vector<double> & top_n_probs)
```

Комментарий исходника

```
@brief Filter top `n` predictions
@param probs Final probability values of bounding boxes
@param boxes Predicted bounding box co-ordinates
@param top_n_boxes Contains bounding box co-ordinates of top `n` boxes
@param top_n_idxs Containes class indices of top `n` bounding boxes
@param top_n_probs Contains probability values of top `n` bounding boxes
```

<a id="sym-711435"></a>

## cv::dnn_objdetect::InferBbox::nms_wrapper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core_detect.hpp, строка 96 · prototype

```
void cv::dnn_objdetect::InferBbox::nms_wrapper(std::vector<std::vector<double>> & top_n_boxes,std::vector<size_t> & top_n_idxs,std::vector<double> & top_n_probs)
```

Комментарий исходника

```
@brief Wrapper to apply Non-Maximal Supression
@param top_n_boxes Contains bounding box co-ordinates of top `n` boxes
@param top_n_idxs Containes class indices of top `n` bounding boxes
@param top_n_probs Contains probability values of top `n` bounding boxes
```

<a id="sym-711436"></a>

## cv::dnn_objdetect::InferBbox::non_maximal_suppression

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core_detect.hpp, строка 104 · prototype

```
std::vector<bool> cv::dnn_objdetect::InferBbox::non_maximal_suppression(std::vector<std::vector<double>> * boxes,std::vector<double> * probs)
```

Комментарий исходника

```
@brief Applies Non-Maximal Supression
@param boxes Bounding box co-ordinates belonging to one class
@param probs Probability values of boxes belonging to one class
```

<a id="sym-711437"></a>

## cv::dnn_objdetect::InferBbox::intersection_over_union

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core_detect.hpp, строка 112 · prototype

```
void cv::dnn_objdetect::InferBbox::intersection_over_union(std::vector<std::vector<double>> * boxes,std::vector<double> * base_box,std::vector<double> * iou)
```

Комментарий исходника

```
@brief Computes intersection over union of bounding boxes
@param boxes Vector of bounding box co-ordinates
@param base_box Base box wrt which IOU is calculated
@param iou Vector to store IOU values
```

<a id="sym-711438"></a>

## cv::dnn_objdetect::InferBbox::comparator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core_detect.hpp, строка 115 · function

```
bool cv::dnn_objdetect::InferBbox::comparator(std::pair<double,size_t> l1,std::pair<double,size_t> l2)
```

Результат определяет оператор > для левого операнда l1.first и правого операнда l2.first.

AST · строки 115–119

```
118 Возвращает l1.first > l2.first
```

<a id="sym-711439"></a>

## cv::datasets::AR_hmdb::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/ar_hmdb.hpp, строка 70 · prototype

```
void cv::datasets::AR_hmdb::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711440"></a>

## cv::datasets::AR_hmdb::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/ar_hmdb.hpp, строка 72 · prototype

```
Ptr<AR_hmdb> cv::datasets::AR_hmdb::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711441"></a>

## cv::datasets::AR_sports::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/ar_sports.hpp, строка 69 · prototype

```
void cv::datasets::AR_sports::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711442"></a>

## cv::datasets::AR_sports::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/ar_sports.hpp, строка 71 · prototype

```
Ptr<AR_sports> cv::datasets::AR_sports::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711443"></a>

## cv::datasets::Dataset::Dataset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/dataset.hpp, строка 567 · function

```
cv::datasets::Dataset::Dataset()
```

AST · строки 567–567

```
567 Пустое тело функции.
```

<a id="sym-711444"></a>

## cv::datasets::Dataset::~Dataset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/dataset.hpp, строка 568 · function

```
cv::datasets::Dataset::~Dataset()
```

AST · строки 568–568

```
568 Пустое тело функции.
```

<a id="sym-711445"></a>

## cv::datasets::Dataset::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/dataset.hpp, строка 570 · prototype

```
void cv::datasets::Dataset::load(const std::string & path)
```

Явное объявление · строки 570–570

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711446"></a>

## cv::datasets::Dataset::getTrain

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/dataset.hpp, строка 572 · prototype

```
std::vector<Ptr<Object>> & cv::datasets::Dataset::getTrain(int splitNum=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-711447"></a>

## cv::datasets::Dataset::getTest

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/dataset.hpp, строка 573 · prototype

```
std::vector<Ptr<Object>> & cv::datasets::Dataset::getTest(int splitNum=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-711448"></a>

## cv::datasets::Dataset::getValidation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/dataset.hpp, строка 574 · prototype

```
std::vector<Ptr<Object>> & cv::datasets::Dataset::getValidation(int splitNum=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-711449"></a>

## cv::datasets::Dataset::getNumSplits

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/dataset.hpp, строка 576 · prototype

```
int cv::datasets::Dataset::getNumSplits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711450"></a>

## cv::datasets::FR_adience::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/fr_adience.hpp, строка 86 · prototype

```
void cv::datasets::FR_adience::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711451"></a>

## cv::datasets::FR_adience::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/fr_adience.hpp, строка 88 · prototype

```
Ptr<FR_adience> cv::datasets::FR_adience::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711452"></a>

## cv::datasets::FR_lfw::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/fr_lfw.hpp, строка 69 · prototype

```
void cv::datasets::FR_lfw::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711453"></a>

## cv::datasets::FR_lfw::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/fr_lfw.hpp, строка 71 · prototype

```
Ptr<FR_lfw> cv::datasets::FR_lfw::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711454"></a>

## cv::datasets::GR_chalearn::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/gr_chalearn.hpp, строка 86 · prototype

```
void cv::datasets::GR_chalearn::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711455"></a>

## cv::datasets::GR_chalearn::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/gr_chalearn.hpp, строка 88 · prototype

```
Ptr<GR_chalearn> cv::datasets::GR_chalearn::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711456"></a>

## cv::datasets::GR_skig::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/gr_skig.hpp, строка 108 · prototype

```
void cv::datasets::GR_skig::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711457"></a>

## cv::datasets::GR_skig::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/gr_skig.hpp, строка 110 · prototype

```
Ptr<GR_skig> cv::datasets::GR_skig::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711458"></a>

## cv::datasets::HPE_humaneva::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/hpe_humaneva.hpp, строка 80 · prototype

```
void cv::datasets::HPE_humaneva::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711459"></a>

## cv::datasets::HPE_humaneva::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/hpe_humaneva.hpp, строка 82 · prototype

```
Ptr<HPE_humaneva> cv::datasets::HPE_humaneva::create(int num=humaneva_1)
```

Реализация для этой записи пока не установлена.

<a id="sym-711460"></a>

## cv::datasets::HPE_parse::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/hpe_parse.hpp, строка 68 · prototype

```
void cv::datasets::HPE_parse::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711461"></a>

## cv::datasets::HPE_parse::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/hpe_parse.hpp, строка 70 · prototype

```
Ptr<HPE_parse> cv::datasets::HPE_parse::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711462"></a>

## cv::datasets::IR_affine::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/ir_affine.hpp, строка 70 · prototype

```
void cv::datasets::IR_affine::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711463"></a>

## cv::datasets::IR_affine::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/ir_affine.hpp, строка 72 · prototype

```
Ptr<IR_affine> cv::datasets::IR_affine::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711464"></a>

## cv::datasets::IR_robot::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/ir_robot.hpp, строка 79 · prototype

```
void cv::datasets::IR_robot::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711465"></a>

## cv::datasets::IR_robot::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/ir_robot.hpp, строка 81 · prototype

```
Ptr<IR_robot> cv::datasets::IR_robot::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711466"></a>

## cv::datasets::IS_bsds::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/is_bsds.hpp, строка 68 · prototype

```
void cv::datasets::IS_bsds::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711467"></a>

## cv::datasets::IS_bsds::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/is_bsds.hpp, строка 70 · prototype

```
Ptr<IS_bsds> cv::datasets::IS_bsds::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711468"></a>

## cv::datasets::IS_weizmann::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/is_weizmann.hpp, строка 71 · prototype

```
void cv::datasets::IS_weizmann::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711469"></a>

## cv::datasets::IS_weizmann::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/is_weizmann.hpp, строка 73 · prototype

```
Ptr<IS_weizmann> cv::datasets::IS_weizmann::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711470"></a>

## cv::datasets::MSM_epfl::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/msm_epfl.hpp, строка 80 · prototype

```
void cv::datasets::MSM_epfl::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711471"></a>

## cv::datasets::MSM_epfl::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/msm_epfl.hpp, строка 82 · prototype

```
Ptr<MSM_epfl> cv::datasets::MSM_epfl::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711472"></a>

## cv::datasets::MSM_middlebury::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/msm_middlebury.hpp, строка 71 · prototype

```
void cv::datasets::MSM_middlebury::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711473"></a>

## cv::datasets::MSM_middlebury::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/msm_middlebury.hpp, строка 73 · prototype

```
Ptr<MSM_middlebury> cv::datasets::MSM_middlebury::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711474"></a>

## cv::datasets::OR_imagenet::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/or_imagenet.hpp, строка 69 · prototype

```
void cv::datasets::OR_imagenet::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711475"></a>

## cv::datasets::OR_imagenet::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/or_imagenet.hpp, строка 71 · prototype

```
Ptr<OR_imagenet> cv::datasets::OR_imagenet::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711476"></a>

## cv::datasets::OR_mnist::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/or_mnist.hpp, строка 69 · prototype

```
void cv::datasets::OR_mnist::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711477"></a>

## cv::datasets::OR_mnist::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/or_mnist.hpp, строка 71 · prototype

```
Ptr<OR_mnist> cv::datasets::OR_mnist::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711478"></a>

## cv::datasets::OR_pascal::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/or_pascal.hpp, строка 92 · prototype

```
void cv::datasets::OR_pascal::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711479"></a>

## cv::datasets::OR_pascal::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/or_pascal.hpp, строка 94 · prototype

```
Ptr<OR_pascal> cv::datasets::OR_pascal::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711480"></a>

## cv::datasets::OR_sun::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/or_sun.hpp, строка 69 · prototype

```
void cv::datasets::OR_sun::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711481"></a>

## cv::datasets::OR_sun::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/or_sun.hpp, строка 71 · prototype

```
Ptr<OR_sun> cv::datasets::OR_sun::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711482"></a>

## cv::datasets::PD_caltech::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/pd_caltech.hpp, строка 79 · prototype

```
void cv::datasets::PD_caltech::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711483"></a>

## cv::datasets::PD_caltech::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/pd_caltech.hpp, строка 81 · prototype

```
Ptr<PD_caltech> cv::datasets::PD_caltech::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711484"></a>

## cv::datasets::PD_inria::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/pd_inria.hpp, строка 86 · prototype

```
void cv::datasets::PD_inria::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711485"></a>

## cv::datasets::PD_inria::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/pd_inria.hpp, строка 88 · prototype

```
Ptr<PD_inria> cv::datasets::PD_inria::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711486"></a>

## cv::datasets::SLAM_kitti::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/slam_kitti.hpp, строка 77 · prototype

```
void cv::datasets::SLAM_kitti::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711487"></a>

## cv::datasets::SLAM_kitti::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/slam_kitti.hpp, строка 79 · prototype

```
Ptr<SLAM_kitti> cv::datasets::SLAM_kitti::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711488"></a>

## cv::datasets::SLAM_tumindoor::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/slam_tumindoor.hpp, строка 77 · prototype

```
void cv::datasets::SLAM_tumindoor::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711489"></a>

## cv::datasets::SLAM_tumindoor::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/slam_tumindoor.hpp, строка 79 · prototype

```
Ptr<SLAM_tumindoor> cv::datasets::SLAM_tumindoor::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711490"></a>

## cv::datasets::SR_bsds::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/sr_bsds.hpp, строка 31 · prototype

```
void cv::datasets::SR_bsds::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711491"></a>

## cv::datasets::SR_bsds::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/sr_bsds.hpp, строка 33 · prototype

```
Ptr<SR_bsds> cv::datasets::SR_bsds::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711492"></a>

## cv::datasets::SR_div2k::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/sr_div2k.hpp, строка 31 · prototype

```
void cv::datasets::SR_div2k::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711493"></a>

## cv::datasets::SR_div2k::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/sr_div2k.hpp, строка 33 · prototype

```
Ptr<SR_div2k> cv::datasets::SR_div2k::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711494"></a>

## cv::datasets::SR_general100::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/sr_general100.hpp, строка 31 · prototype

```
void cv::datasets::SR_general100::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711495"></a>

## cv::datasets::SR_general100::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/sr_general100.hpp, строка 33 · prototype

```
Ptr<SR_general100> cv::datasets::SR_general100::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711496"></a>

## cv::datasets::TR_chars::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/tr_chars.hpp, строка 69 · prototype

```
void cv::datasets::TR_chars::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711497"></a>

## cv::datasets::TR_chars::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/tr_chars.hpp, строка 71 · prototype

```
Ptr<TR_chars> cv::datasets::TR_chars::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711498"></a>

## cv::datasets::TR_icdar::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/tr_icdar.hpp, строка 77 · prototype

```
void cv::datasets::TR_icdar::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711499"></a>

## cv::datasets::TR_icdar::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/tr_icdar.hpp, строка 79 · prototype

```
Ptr<TR_icdar> cv::datasets::TR_icdar::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711500"></a>

## cv::datasets::TR_svt::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/tr_svt.hpp, строка 76 · prototype

```
void cv::datasets::TR_svt::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711501"></a>

## cv::datasets::TR_svt::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/tr_svt.hpp, строка 78 · prototype

```
Ptr<TR_svt> cv::datasets::TR_svt::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711502"></a>

## cv::datasets::TRACK_alov::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_alov.hpp, строка 76 · prototype

```
Ptr<TRACK_alov> cv::datasets::TRACK_alov::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711503"></a>

## cv::datasets::TRACK_alov::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_alov.hpp, строка 78 · prototype

```
void cv::datasets::TRACK_alov::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711504"></a>

## cv::datasets::TRACK_alov::loadAnnotatedOnly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_alov.hpp, строка 81 · prototype

```
void cv::datasets::TRACK_alov::loadAnnotatedOnly(const std::string & path)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711505"></a>

## cv::datasets::TRACK_alov::getDatasetsNum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_alov.hpp, строка 83 · prototype

```
int cv::datasets::TRACK_alov::getDatasetsNum()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711506"></a>

## cv::datasets::TRACK_alov::getDatasetLength

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_alov.hpp, строка 85 · prototype

```
int cv::datasets::TRACK_alov::getDatasetLength(int id)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711507"></a>

## cv::datasets::TRACK_alov::initDataset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_alov.hpp, строка 87 · prototype

```
bool cv::datasets::TRACK_alov::initDataset(int id)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711508"></a>

## cv::datasets::TRACK_alov::getNextFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_alov.hpp, строка 89 · prototype

```
bool cv::datasets::TRACK_alov::getNextFrame(Mat & frame)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711509"></a>

## cv::datasets::TRACK_alov::getNextGT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_alov.hpp, строка 90 · prototype

```
vector<Point2f> cv::datasets::TRACK_alov::getNextGT()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711510"></a>

## cv::datasets::TRACK_alov::getFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_alov.hpp, строка 93 · prototype

```
bool cv::datasets::TRACK_alov::getFrame(Mat & frame,int datasetID,int frameID)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711511"></a>

## cv::datasets::TRACK_alov::getGT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_alov.hpp, строка 94 · prototype

```
vector<Point2f> cv::datasets::TRACK_alov::getGT(int datasetID,int frameID)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711512"></a>

## cv::datasets::TRACK_vot::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_vot.hpp, строка 71 · prototype

```
Ptr<TRACK_vot> cv::datasets::TRACK_vot::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-711513"></a>

## cv::datasets::TRACK_vot::load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_vot.hpp, строка 73 · prototype

```
void cv::datasets::TRACK_vot::load(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711514"></a>

## cv::datasets::TRACK_vot::getDatasetsNum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_vot.hpp, строка 75 · prototype

```
int cv::datasets::TRACK_vot::getDatasetsNum()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711515"></a>

## cv::datasets::TRACK_vot::getDatasetLength

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_vot.hpp, строка 77 · prototype

```
int cv::datasets::TRACK_vot::getDatasetLength(int id)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711516"></a>

## cv::datasets::TRACK_vot::initDataset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_vot.hpp, строка 79 · prototype

```
bool cv::datasets::TRACK_vot::initDataset(int id)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711517"></a>

## cv::datasets::TRACK_vot::getNextFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_vot.hpp, строка 81 · prototype

```
bool cv::datasets::TRACK_vot::getNextFrame(Mat & frame)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711518"></a>

## cv::datasets::TRACK_vot::getGT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/track_vot.hpp, строка 83 · prototype

```
vector<Point2d> cv::datasets::TRACK_vot::getGT()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711519"></a>

## cv::datasets::split

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/util.hpp, строка 63 · prototype

```
void CV_EXPORTS cv::datasets::split(const std::string & s,std::vector<std::string> & elems,char delim)
```

Реализация для этой записи пока не установлена.

<a id="sym-711520"></a>

## cv::datasets::createDirectory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/util.hpp, строка 65 · prototype

```
void CV_EXPORTS cv::datasets::createDirectory(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-711521"></a>

## cv::datasets::getDirList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/datasets/util.hpp, строка 67 · prototype

```
void CV_EXPORTS cv::datasets::getDirList(const std::string & dirName,std::vector<std::string> & fileNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-711522"></a>

## cv::dnn::BlankLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 77 · prototype

```
Ptr<Layer> cv::dnn::BlankLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711523"></a>

## cv::dnn::ConstLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 86 · prototype

```
Ptr<Layer> cv::dnn::ConstLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711524"></a>

## cv::dnn::LSTMLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 94 · prototype

```
Ptr<LSTMLayer> cv::dnn::LSTMLayer::create(const LayerParams & params)
```

Комментарий исходника

```
Creates instance of LSTM layer
```

<a id="sym-711525"></a>

## cv::dnn::LSTMLayer::setWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 128 · prototype

```
CV_DEPRECATED void cv::dnn::LSTMLayer::setWeights(const Mat & Wh,const Mat & Wx,const Mat & b)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711526"></a>

## cv::dnn::LSTMLayer::setOutShape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 134 · prototype

```
void cv::dnn::LSTMLayer::setOutShape(const MatShape & outTailShape=MatShape ())
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711527"></a>

## cv::dnn::LSTMLayer::setUseTimstampsDim

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 145 · prototype

```
CV_DEPRECATED void cv::dnn::LSTMLayer::setUseTimstampsDim(bool use=true)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711528"></a>

## cv::dnn::LSTMLayer::setProduceCellOutput

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 151 · prototype

```
CV_DEPRECATED void cv::dnn::LSTMLayer::setProduceCellOutput(bool produce=false)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711529"></a>

## cv::dnn::LSTMLayer::inputNameToIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 164 · prototype

```
int cv::dnn::LSTMLayer::inputNameToIndex(String inputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-711530"></a>

## cv::dnn::LSTMLayer::outputNameToIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 165 · prototype

```
int cv::dnn::LSTMLayer::outputNameToIndex(const String & outputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-711531"></a>

## cv::dnn::GRULayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 199 · prototype

```
Ptr<GRULayer> cv::dnn::GRULayer::create(const LayerParams & params)
```

Комментарий исходника

```
Creates instance of GRU layer
```

<a id="sym-711532"></a>

## cv::dnn::RNNLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 219 · prototype

```
Ptr<RNNLayer> cv::dnn::RNNLayer::create(const LayerParams & params)
```

Комментарий исходника

```
Creates instance of RNNLayer
```

<a id="sym-711533"></a>

## cv::dnn::RNNLayer::setWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 235 · prototype

```
void cv::dnn::RNNLayer::setWeights(const Mat & Wxh,const Mat & bh,const Mat & Whh,const Mat & Who,const Mat & bo)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711534"></a>

## cv::dnn::RNNLayer::setProduceHiddenOutput

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 240 · prototype

```
void cv::dnn::RNNLayer::setProduceHiddenOutput(bool produce=false)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711535"></a>

## cv::dnn::ConvolutionLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 258 · prototype

```
Ptr<BaseConvolutionLayer> cv::dnn::ConvolutionLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711536"></a>

## cv::dnn::ConvolutionLayerInt8::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 266 · prototype

```
Ptr<BaseConvolutionLayer> cv::dnn::ConvolutionLayerInt8::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711537"></a>

## cv::dnn::DeconvolutionLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 272 · prototype

```
Ptr<BaseConvolutionLayer> cv::dnn::DeconvolutionLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711538"></a>

## cv::dnn::LRNLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 284 · prototype

```
Ptr<LRNLayer> cv::dnn::LRNLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711539"></a>

## cv::dnn::ArgLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 294 · prototype

```
Ptr<ArgLayer> cv::dnn::ArgLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711540"></a>

## cv::dnn::PoolingLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 318 · prototype

```
Ptr<PoolingLayer> cv::dnn::PoolingLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711541"></a>

## cv::dnn::PoolingLayerInt8::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 325 · prototype

```
Ptr<PoolingLayerInt8> cv::dnn::PoolingLayerInt8::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711542"></a>

## cv::dnn::SoftmaxLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 333 · prototype

```
Ptr<SoftmaxLayer> cv::dnn::SoftmaxLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711543"></a>

## cv::dnn::SoftmaxLayerInt8::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 341 · prototype

```
Ptr<SoftmaxLayerInt8> cv::dnn::SoftmaxLayerInt8::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711544"></a>

## cv::dnn::InnerProductLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 348 · prototype

```
Ptr<InnerProductLayer> cv::dnn::InnerProductLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711545"></a>

## cv::dnn::InnerProductLayerInt8::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 355 · prototype

```
Ptr<InnerProductLayerInt8> cv::dnn::InnerProductLayerInt8::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711546"></a>

## cv::dnn::MVNLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 364 · prototype

```
Ptr<MVNLayer> cv::dnn::MVNLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711547"></a>

## cv::dnn::ReshapeLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 375 · prototype

```
Ptr<ReshapeLayer> cv::dnn::ReshapeLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711548"></a>

## cv::dnn::FlattenLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 381 · prototype

```
Ptr<FlattenLayer> cv::dnn::FlattenLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711549"></a>

## cv::dnn::QuantizeLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 389 · prototype

```
Ptr<QuantizeLayer> cv::dnn::QuantizeLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711550"></a>

## cv::dnn::DequantizeLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 397 · prototype

```
Ptr<DequantizeLayer> cv::dnn::DequantizeLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711551"></a>

## cv::dnn::RequantizeLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 404 · prototype

```
Ptr<RequantizeLayer> cv::dnn::RequantizeLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711552"></a>

## cv::dnn::ConcatLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 420 · prototype

```
Ptr<ConcatLayer> cv::dnn::ConcatLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711553"></a>

## cv::dnn::SplitLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 428 · prototype

```
Ptr<SplitLayer> cv::dnn::SplitLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711554"></a>

## cv::dnn::SliceLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 469 · prototype

```
Ptr<SliceLayer> cv::dnn::SliceLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711555"></a>

## cv::dnn::PermuteLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 475 · prototype

```
Ptr<PermuteLayer> cv::dnn::PermuteLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711556"></a>

## cv::dnn::ShuffleChannelLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 490 · prototype

```
Ptr<Layer> cv::dnn::ShuffleChannelLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711557"></a>

## cv::dnn::PaddingLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 518 · prototype

```
Ptr<PaddingLayer> cv::dnn::PaddingLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711558"></a>

## cv::dnn::ActivationLayer::forwardSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 525 · function

```
void cv::dnn::ActivationLayer::forwardSlice(const float * src,float * dst,int len,size_t outPlaneSize,int cn0,int cn1) const
```

Границы Ctags · строки 525–526

```
526 Пустое тело функции.
```

<a id="sym-711559"></a>

## cv::dnn::ActivationLayer::forwardSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 527 · function

```
void cv::dnn::ActivationLayer::forwardSlice(const int * src,const int * lut,int * dst,int len,size_t outPlaneSize,int cn0,int cn1) const
```

Границы Ctags · строки 527–528

```
528 Пустое тело функции.
```

<a id="sym-711560"></a>

## cv::dnn::ActivationLayer::forwardSlice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 529 · function

```
void cv::dnn::ActivationLayer::forwardSlice(const int8_t * src,const int8_t * lut,int8_t * dst,int len,size_t outPlaneSize,int cn0,int cn1) const
```

Границы Ctags · строки 529–530

```
530 Пустое тело функции.
```

<a id="sym-711561"></a>

## cv::dnn::ReLULayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 538 · prototype

```
Ptr<ReLULayer> cv::dnn::ReLULayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711562"></a>

## cv::dnn::ReLU6Layer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 546 · prototype

```
Ptr<ReLU6Layer> cv::dnn::ReLU6Layer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711563"></a>

## cv::dnn::ChannelsPReLULayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 552 · prototype

```
Ptr<Layer> cv::dnn::ChannelsPReLULayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711564"></a>

## cv::dnn::ELULayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 560 · prototype

```
Ptr<ELULayer> cv::dnn::ELULayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711565"></a>

## cv::dnn::TanHLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 566 · prototype

```
Ptr<TanHLayer> cv::dnn::TanHLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711566"></a>

## cv::dnn::SwishLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 572 · prototype

```
Ptr<SwishLayer> cv::dnn::SwishLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711567"></a>

## cv::dnn::MishLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 578 · prototype

```
Ptr<MishLayer> cv::dnn::MishLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711568"></a>

## cv::dnn::SigmoidLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 584 · prototype

```
Ptr<SigmoidLayer> cv::dnn::SigmoidLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711569"></a>

## cv::dnn::BNLLLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 590 · prototype

```
Ptr<BNLLLayer> cv::dnn::BNLLLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711570"></a>

## cv::dnn::AbsLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 596 · prototype

```
Ptr<AbsLayer> cv::dnn::AbsLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711571"></a>

## cv::dnn::PowerLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 604 · prototype

```
Ptr<PowerLayer> cv::dnn::PowerLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711572"></a>

## cv::dnn::ExpLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 612 · prototype

```
Ptr<ExpLayer> cv::dnn::ExpLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711573"></a>

## cv::dnn::CeilLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 618 · prototype

```
Ptr<CeilLayer> cv::dnn::CeilLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711574"></a>

## cv::dnn::FloorLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 624 · prototype

```
Ptr<FloorLayer> cv::dnn::FloorLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711575"></a>

## cv::dnn::LogLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 630 · prototype

```
Ptr<LogLayer> cv::dnn::LogLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711576"></a>

## cv::dnn::RoundLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 636 · prototype

```
Ptr<RoundLayer> cv::dnn::RoundLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711577"></a>

## cv::dnn::SqrtLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 642 · prototype

```
Ptr<SqrtLayer> cv::dnn::SqrtLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711578"></a>

## cv::dnn::NotLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 648 · prototype

```
Ptr<NotLayer> cv::dnn::NotLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711579"></a>

## cv::dnn::AcosLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 654 · prototype

```
Ptr<AcosLayer> cv::dnn::AcosLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711580"></a>

## cv::dnn::AcoshLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 660 · prototype

```
Ptr<AcoshLayer> cv::dnn::AcoshLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711581"></a>

## cv::dnn::AsinLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 666 · prototype

```
Ptr<AsinLayer> cv::dnn::AsinLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711582"></a>

## cv::dnn::AsinhLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 672 · prototype

```
Ptr<AsinhLayer> cv::dnn::AsinhLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711583"></a>

## cv::dnn::AtanLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 678 · prototype

```
Ptr<AtanLayer> cv::dnn::AtanLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711584"></a>

## cv::dnn::AtanhLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 684 · prototype

```
Ptr<AtanhLayer> cv::dnn::AtanhLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711585"></a>

## cv::dnn::CosLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 690 · prototype

```
Ptr<CosLayer> cv::dnn::CosLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711586"></a>

## cv::dnn::CoshLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 696 · prototype

```
Ptr<CoshLayer> cv::dnn::CoshLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711587"></a>

## cv::dnn::ErfLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 702 · prototype

```
Ptr<ErfLayer> cv::dnn::ErfLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711588"></a>

## cv::dnn::HardSwishLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 708 · prototype

```
Ptr<HardSwishLayer> cv::dnn::HardSwishLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711589"></a>

## cv::dnn::SinLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 714 · prototype

```
Ptr<SinLayer> cv::dnn::SinLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711590"></a>

## cv::dnn::SinhLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 720 · prototype

```
Ptr<SinhLayer> cv::dnn::SinhLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711591"></a>

## cv::dnn::SoftplusLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 726 · prototype

```
Ptr<SoftplusLayer> cv::dnn::SoftplusLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711592"></a>

## cv::dnn::SoftsignLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 732 · prototype

```
Ptr<SoftsignLayer> cv::dnn::SoftsignLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711593"></a>

## cv::dnn::TanLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 738 · prototype

```
Ptr<TanLayer> cv::dnn::TanLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711594"></a>

## cv::dnn::CeluLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 746 · prototype

```
Ptr<CeluLayer> cv::dnn::CeluLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711595"></a>

## cv::dnn::HardSigmoidLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 755 · prototype

```
Ptr<HardSigmoidLayer> cv::dnn::HardSigmoidLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711596"></a>

## cv::dnn::SeluLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 764 · prototype

```
Ptr<SeluLayer> cv::dnn::SeluLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711597"></a>

## cv::dnn::ThresholdedReluLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 772 · prototype

```
Ptr<ThresholdedReluLayer> cv::dnn::ThresholdedReluLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711598"></a>

## cv::dnn::ActivationLayerInt8::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 778 · prototype

```
Ptr<ActivationLayerInt8> cv::dnn::ActivationLayerInt8::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711599"></a>

## cv::dnn::CropLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 786 · prototype

```
Ptr<Layer> cv::dnn::CropLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711600"></a>

## cv::dnn::EltwiseLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 799 · prototype

```
Ptr<EltwiseLayer> cv::dnn::EltwiseLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711601"></a>

## cv::dnn::EltwiseLayerInt8::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 805 · prototype

```
Ptr<EltwiseLayerInt8> cv::dnn::EltwiseLayerInt8::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711602"></a>

## cv::dnn::BatchNormLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 814 · prototype

```
Ptr<BatchNormLayer> cv::dnn::BatchNormLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711603"></a>

## cv::dnn::BatchNormLayerInt8::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 822 · prototype

```
Ptr<BatchNormLayerInt8> cv::dnn::BatchNormLayerInt8::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711604"></a>

## cv::dnn::MaxUnpoolLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 832 · prototype

```
Ptr<MaxUnpoolLayer> cv::dnn::MaxUnpoolLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711605"></a>

## cv::dnn::ScaleLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 842 · prototype

```
Ptr<ScaleLayer> cv::dnn::ScaleLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711606"></a>

## cv::dnn::ScaleLayerInt8::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 850 · prototype

```
Ptr<ScaleLayerInt8> cv::dnn::ScaleLayerInt8::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711607"></a>

## cv::dnn::ShiftLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 856 · prototype

```
Ptr<Layer> cv::dnn::ShiftLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711608"></a>

## cv::dnn::ShiftLayerInt8::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 862 · prototype

```
Ptr<Layer> cv::dnn::ShiftLayerInt8::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711609"></a>

## cv::dnn::CompareLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 868 · prototype

```
Ptr<Layer> cv::dnn::CompareLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711610"></a>

## cv::dnn::DataAugmentationLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 874 · prototype

```
Ptr<DataAugmentationLayer> cv::dnn::DataAugmentationLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711611"></a>

## cv::dnn::CorrelationLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 880 · prototype

```
Ptr<CorrelationLayer> cv::dnn::CorrelationLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711612"></a>

## cv::dnn::AccumLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 886 · prototype

```
Ptr<AccumLayer> cv::dnn::AccumLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711613"></a>

## cv::dnn::FlowWarpLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 892 · prototype

```
Ptr<FlowWarpLayer> cv::dnn::FlowWarpLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711614"></a>

## cv::dnn::PriorBoxLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 898 · prototype

```
Ptr<PriorBoxLayer> cv::dnn::PriorBoxLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711615"></a>

## cv::dnn::ReorgLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 904 · prototype

```
Ptr<ReorgLayer> cv::dnn::ReorgLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711616"></a>

## cv::dnn::RegionLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 912 · prototype

```
Ptr<RegionLayer> cv::dnn::RegionLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711617"></a>

## cv::dnn::DetectionOutputLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 926 · prototype

```
Ptr<DetectionOutputLayer> cv::dnn::DetectionOutputLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711618"></a>

## cv::dnn::NormalizeBBoxLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 960 · prototype

```
Ptr<NormalizeBBoxLayer> cv::dnn::NormalizeBBoxLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711619"></a>

## cv::dnn::ResizeLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 971 · prototype

```
Ptr<ResizeLayer> cv::dnn::ResizeLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711620"></a>

## cv::dnn::InterpLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 982 · prototype

```
Ptr<Layer> cv::dnn::InterpLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711621"></a>

## cv::dnn::ProposalLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 988 · prototype

```
Ptr<ProposalLayer> cv::dnn::ProposalLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711622"></a>

## cv::dnn::CropAndResizeLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 994 · prototype

```
Ptr<Layer> cv::dnn::CropAndResizeLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711623"></a>

## cv::dnn::CumSumLayer::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/all_layers.hpp, строка 1003 · prototype

```
Ptr<CumSumLayer> cv::dnn::CumSumLayer::create(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711624"></a>

## cv::dnn::DictValue::DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 62 · prototype

```
cv::dnn::DictValue::DictValue(const DictValue & r)
```

[Разбор связанной реализации](symbols-0712.md#sym-711873)

<a id="sym-711625"></a>

## cv::dnn::DictValue::DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 63 · function

```
cv::dnn::DictValue::DictValue(bool i)
```

AST · строки 63–63

```
63 Инициализирует — : type(Param::INT), pi(new AutoBuffer<int64,1>)
63 Записывает в (*pi)[0] значение i ? 1 : 0
```

<a id="sym-711626"></a>

## cv::dnn::DictValue::DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 64 · function

```
cv::dnn::DictValue::DictValue(int64 i=0)
```

AST · строки 64–64

```
64 Инициализирует — : type(Param::INT), pi(new AutoBuffer<int64,1>)
64 Записывает в (*pi)[0] значение i
```

<a id="sym-711627"></a>

## cv::dnn::DictValue::DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 65 · function

```
CV_WRAP cv::dnn::DictValue::DictValue(int i)
```

Границы Ctags · строки 65–65

```
65 Записывает в (*pi)[0] значение i
```

<a id="sym-711628"></a>

## cv::dnn::DictValue::DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 66 · function

```
cv::dnn::DictValue::DictValue(unsigned p)
```

AST · строки 66–66

```
66 Инициализирует — : type(Param::INT), pi(new AutoBuffer<int64,1>)
66 Записывает в (*pi)[0] значение p
```

<a id="sym-711629"></a>

## cv::dnn::DictValue::DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 67 · function

```
CV_WRAP cv::dnn::DictValue::DictValue(double p)
```

Границы Ctags · строки 67–67

```
67 Записывает в (*pd)[0] значение p
```

<a id="sym-711630"></a>

## cv::dnn::DictValue::DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 68 · function

```
CV_WRAP cv::dnn::DictValue::DictValue(const String & s)
```

Границы Ctags · строки 68–68

```
68 Записывает в (*ps)[0] значение s
```

<a id="sym-711631"></a>

## cv::dnn::DictValue::DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 69 · function

```
cv::dnn::DictValue::DictValue(const char * s)
```

AST · строки 69–69

```
69 Инициализирует — : type(Param::STRING), ps(new AutoBuffer<String,1>)
69 Записывает в (*ps)[0] значение s
```

<a id="sym-711632"></a>

## cv::dnn::DictValue::arrayInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 72 · prototype

```
DictValue cv::dnn::DictValue::arrayInt(TypeIter begin,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-711633"></a>

## cv::dnn::DictValue::arrayReal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 74 · prototype

```
DictValue cv::dnn::DictValue::arrayReal(TypeIter begin,int size)
```

[Разбор связанной реализации](symbols-0712.md#sym-711857)

<a id="sym-711634"></a>

## cv::dnn::DictValue::arrayString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 76 · prototype

```
DictValue cv::dnn::DictValue::arrayString(TypeIter begin,int size)
```

[Разбор связанной реализации](symbols-0712.md#sym-711858)

<a id="sym-711635"></a>

## cv::dnn::DictValue::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 79 · prototype

```
T cv::dnn::DictValue::get(int idx=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711636"></a>

## cv::dnn::DictValue::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 81 · prototype

```
int cv::dnn::DictValue::size() const
```

[Разбор связанной реализации](symbols-0712.md#sym-711877)

<a id="sym-711637"></a>

## cv::dnn::DictValue::isInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 83 · prototype

```
CV_WRAP bool cv::dnn::DictValue::isInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711638"></a>

## cv::dnn::DictValue::isString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 84 · prototype

```
CV_WRAP bool cv::dnn::DictValue::isString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711639"></a>

## cv::dnn::DictValue::isReal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 85 · prototype

```
CV_WRAP bool cv::dnn::DictValue::isReal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711640"></a>

## cv::dnn::DictValue::getIntValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 87 · prototype

```
CV_WRAP int cv::dnn::DictValue::getIntValue(int idx=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711641"></a>

## cv::dnn::DictValue::getRealValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 88 · prototype

```
CV_WRAP double cv::dnn::DictValue::getRealValue(int idx=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711642"></a>

## cv::dnn::DictValue::getStringValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 89 · prototype

```
CV_WRAP String cv::dnn::DictValue::getStringValue(int idx=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711643"></a>

## cv::dnn::DictValue::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 91 · prototype

```
DictValue & cv::dnn::DictValue::operator =(const DictValue & r)
```

[Разбор связанной реализации](symbols-0712.md#sym-711872)

<a id="sym-711644"></a>

## cv::dnn::DictValue::~DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 95 · prototype

```
cv::dnn::DictValue::~DictValue()
```

[Разбор связанной реализации](symbols-0712.md#sym-711871)

<a id="sym-711645"></a>

## cv::dnn::DictValue::DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 109 · function

```
cv::dnn::DictValue::DictValue(Param _type,void * _p)
```

AST · строки 109–109

```
109 Инициализирует — : type(_type), pv(_p)
109 Пустое тело функции.
```

<a id="sym-711646"></a>

## cv::dnn::DictValue::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 110 · prototype

```
void cv::dnn::DictValue::release()
```

[Разбор связанной реализации](symbols-0712.md#sym-711870)

<a id="sym-711647"></a>

## cv::dnn::Dict::has

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 122 · prototype

```
bool cv::dnn::Dict::has(const String & key) const
```

[Разбор связанной реализации](symbols-0712.md#sym-711879)

Комментарий исходника

```
! Checks a presence of the @p key in the dictionary.
```

<a id="sym-711648"></a>

## cv::dnn::Dict::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 125 · prototype

```
DictValue * cv::dnn::Dict::ptr(const String & key)
```

[Разбор связанной реализации](symbols-0712.md#sym-711880)

Комментарий исходника

```
! If the @p key in the dictionary then returns pointer to its value, else returns NULL.
```

<a id="sym-711649"></a>

## cv::dnn::Dict::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 128 · prototype

```
const DictValue * cv::dnn::Dict::ptr(const String & key) const
```

[Разбор связанной реализации](symbols-0712.md#sym-711881)

Комментарий исходника

```
@overload
```

<a id="sym-711650"></a>

## cv::dnn::Dict::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 131 · prototype

```
const DictValue & cv::dnn::Dict::get(const String & key) const
```

[Разбор связанной реализации](symbols-0712.md#sym-711882)

Комментарий исходника

```
! If the @p key in the dictionary then returns its value, else an error will be generated.
```

<a id="sym-711651"></a>

## cv::dnn::Dict::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 135 · prototype

```
T cv::dnn::Dict::get(const String & key) const
```

[Разбор связанной реализации](symbols-0712.md#sym-711883)

Комментарий исходника

```
@overload
```

<a id="sym-711652"></a>

## cv::dnn::Dict::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 139 · prototype

```
T cv::dnn::Dict::get(const String & key,const T & defaultValue) const
```

[Разбор связанной реализации](symbols-0712.md#sym-711884)

Комментарий исходника

```
! If the @p key in the dictionary then returns its value, else returns @p defaultValue.
```

<a id="sym-711653"></a>

## cv::dnn::Dict::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 143 · prototype

```
const T & cv::dnn::Dict::set(const String & key,const T & value)
```

[Разбор связанной реализации](symbols-0712.md#sym-711885)

Комментарий исходника

```
! Sets new @p value for the @p key, or adds new key-value pair into the dictionary.
```

<a id="sym-711654"></a>

## cv::dnn::Dict::erase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 146 · prototype

```
void cv::dnn::Dict::erase(const String & key)
```

[Разбор связанной реализации](symbols-0712.md#sym-711886)

Комментарий исходника

```
! Erase @p key from the dictionary.
```

<a id="sym-711655"></a>

## cv::dnn::Dict::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 150 · prototype

```
std::map<String,DictValue>::const_iterator cv::dnn::Dict::begin() const
```

[Разбор связанной реализации](symbols-0712.md#sym-711888)

<a id="sym-711656"></a>

## cv::dnn::Dict::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dict.hpp, строка 152 · prototype

```
std::map<String,DictValue>::const_iterator cv::dnn::Dict::end() const
```

[Разбор связанной реализации](symbols-0712.md#sym-711889)

<a id="sym-711657"></a>

## cv::dnn::getAvailableBackends

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 101 · prototype

```
CV_EXPORTS std::vector<std::pair<Backend,Target>> cv::dnn::getAvailableBackends()
```

Реализация для этой записи пока не установлена.

<a id="sym-711658"></a>

## cv::dnn::getAvailableTargets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 102 · prototype

```
CV_EXPORTS_W std::vector<Target> cv::dnn::getAvailableTargets(dnn::Backend be)
```

Реализация для этой записи пока не установлена.

<a id="sym-711659"></a>

## cv::dnn::enableModelDiagnostics

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 114 · prototype

```
CV_EXPORTS void cv::dnn::enableModelDiagnostics(bool isDiagnosticsMode)
```

Комментарий исходника

```
@brief Enables detailed logging of the DNN model loading with CV DNN API.
@param[in] isDiagnosticsMode Indicates whether diagnostic mode should be set.

Diagnostic mode provides detailed logging of the model loading stage to explore
potential problems (ex.: not implemented layer type).

@note In diagnostic mode series of assertions will be skipped, it can lead to the
expected application crash.
```

<a id="sym-711660"></a>

## cv::dnn::BackendNode::BackendNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 137 · prototype

```
cv::dnn::BackendNode::BackendNode(int backendId)
```

Реализация для этой записи пока не установлена.

<a id="sym-711661"></a>

## cv::dnn::BackendNode::~BackendNode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 139 · prototype

```
cv::dnn::BackendNode::~BackendNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-711662"></a>

## cv::dnn::BackendWrapper::BackendWrapper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 150 · prototype

```
cv::dnn::BackendWrapper::BackendWrapper(int backendId,int targetId)
```

Реализация для этой записи пока не установлена.

<a id="sym-711663"></a>

## cv::dnn::BackendWrapper::BackendWrapper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 159 · prototype

```
cv::dnn::BackendWrapper::BackendWrapper(int targetId,const cv::Mat & m)
```

Комментарий исходника

```
@brief Wrap cv::Mat for specific backend and target.
@param[in] targetId Target identifier.
@param[in] m cv::Mat for wrapping.

Make CPU->GPU data transfer if it's require for the target.
```

<a id="sym-711664"></a>

## cv::dnn::BackendWrapper::BackendWrapper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 171 · prototype

```
cv::dnn::BackendWrapper::BackendWrapper(const Ptr<BackendWrapper> & base,const MatShape & shape)
```

Комментарий исходника

```
@brief Make wrapper for reused cv::Mat.
@param[in] base Wrapper of cv::Mat that will be reused.
@param[in] shape Specific shape.

Initialize wrapper from another one. It'll wrap the same host CPU
memory and mustn't allocate memory on device(i.e. GPU). It might
has different shape. Use in case of CPU memory reusing for reuse
associated memory on device too.
```

<a id="sym-711665"></a>

## cv::dnn::BackendWrapper::~BackendWrapper

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 173 · prototype

```
cv::dnn::BackendWrapper::~BackendWrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-711666"></a>

## cv::dnn::BackendWrapper::copyToHost

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 178 · prototype

```
void cv::dnn::BackendWrapper::copyToHost()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711667"></a>

## cv::dnn::BackendWrapper::setHostDirty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 183 · prototype

```
void cv::dnn::BackendWrapper::setHostDirty()
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711668"></a>

## cv::dnn::Layer::finalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 212 · prototype

```
CV_DEPRECATED_EXTERNAL void cv::dnn::Layer::finalize(const std::vector<Mat * > & input,std::vector<Mat> & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-711669"></a>

## cv::dnn::Layer::finalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 221 · prototype

```
CV_WRAP void cv::dnn::Layer::finalize(InputArrayOfArrays inputs,OutputArrayOfArrays outputs)
```

Комментарий исходника

```
@brief Computes and sets internal parameters according to inputs, outputs and blobs.
 @param[in]  inputs  vector of already allocated input blobs
 @param[out] outputs vector of already allocated output blobs

If this method is called after network has allocated all memory for input and output blobs
and before inferencing.
```

<a id="sym-711670"></a>

## cv::dnn::Layer::forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 230 · prototype

```
CV_DEPRECATED_EXTERNAL void cv::dnn::Layer::forward(std::vector<Mat * > & input,std::vector<Mat> & output,std::vector<Mat> & internals)
```

Реализация для этой записи пока не установлена.

<a id="sym-711671"></a>

## cv::dnn::Layer::forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 237 · prototype

```
void cv::dnn::Layer::forward(InputArrayOfArrays inputs,OutputArrayOfArrays outputs,OutputArrayOfArrays internals)
```

Комментарий исходника

```
@brief Given the @p input blobs, computes the output @p blobs.
 @param[in]  inputs  the input blobs.
 @param[out] outputs allocated output blobs, which will store results of the computation.
 @param[out] internals allocated internal blobs
```

<a id="sym-711672"></a>

## cv::dnn::Layer::tryQuantize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 245 · prototype

```
bool cv::dnn::Layer::tryQuantize(const std::vector<std::vector<float>> & scales,const std::vector<std::vector<int>> & zeropoints,LayerParams & params)
```

Комментарий исходника

```
@brief Tries to quantize the given layer and compute the quantization parameters required for fixed point implementation.
 @param[in] scales input and output scales.
 @param[in] zeropoints input and output zeropoints.
 @param[out] params Quantized parameters required for fixed point implementation of that layer.
 @returns True if layer can be quantized.
```

<a id="sym-711673"></a>

## cv::dnn::Layer::forward_fallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 253 · prototype

```
void cv::dnn::Layer::forward_fallback(InputArrayOfArrays inputs,OutputArrayOfArrays outputs,OutputArrayOfArrays internals)
```

Комментарий исходника

```
@brief Given the @p input blobs, computes the output @p blobs.
 @param[in]  inputs  the input blobs.
 @param[out] outputs allocated output blobs, which will store results of the computation.
 @param[out] internals allocated internal blobs
```

<a id="sym-711674"></a>

## cv::dnn::Layer::finalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 260 · prototype

```
CV_DEPRECATED_EXTERNAL void cv::dnn::Layer::finalize(const std::vector<Mat> & inputs,CV_OUT std::vector<Mat> & outputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-711675"></a>

## cv::dnn::Layer::finalize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 266 · prototype

```
CV_DEPRECATED std::vector<Mat> cv::dnn::Layer::finalize(const std::vector<Mat> & inputs)
```

Комментарий исходника

```
@brief
@overload
@deprecated Use Layer::finalize(InputArrayOfArrays, OutputArrayOfArrays) instead
```

<a id="sym-711676"></a>

## cv::dnn::Layer::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 271 · prototype

```
CV_DEPRECATED CV_WRAP void cv::dnn::Layer::run(const std::vector<Mat> & inputs,CV_OUT std::vector<Mat> & outputs,CV_IN_OUT std::vector<Mat> & internals)
```

Комментарий исходника

```
@brief Allocates layer and computes output.
 @deprecated This method will be removed in the future release.
```

<a id="sym-711677"></a>

## cv::dnn::Layer::inputNameToIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 280 · prototype

```
int cv::dnn::Layer::inputNameToIndex(String inputName)
```

Комментарий исходника

```
@brief Returns index of input blob into the input array.
 @param inputName label of input blob

Each layer input and output can be labeled to easily identify them using "%<layer_name%>[.output_name]" notation.
This method maps label of input blob to its index into input vector.
```

<a id="sym-711678"></a>

## cv::dnn::Layer::outputNameToIndex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 284 · prototype

```
CV_WRAP int cv::dnn::Layer::outputNameToIndex(const String & outputName)
```

Комментарий исходника

```
@brief Returns index of output blob in output array.
 @see inputNameToIndex()
```

<a id="sym-711679"></a>

## cv::dnn::Layer::supportBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 291 · prototype

```
bool cv::dnn::Layer::supportBackend(int backendId)
```

Комментарий исходника

```
@brief Ask layer if it support specific backend for doing computations.
@param[in] backendId computation backend identifier.
@see Backend
```

<a id="sym-711680"></a>

## cv::dnn::Layer::initHalide

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 303 · prototype

```
Ptr<BackendNode> cv::dnn::Layer::initHalide(const std::vector<Ptr<BackendWrapper>> & inputs)
```

Комментарий исходника

```
@brief Returns Halide backend node.
@param[in] inputs Input Halide buffers.
@see BackendNode, BackendWrapper

Input buffers should be exactly the same that will be used in forward invocations.
Despite we can use Halide::ImageParam based on input shape only,
it helps prevent some memory management issues (if something wrong,
Halide tests will be failed).
```

<a id="sym-711681"></a>

## cv::dnn::Layer::initInfEngine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 305 · prototype

```
Ptr<BackendNode> cv::dnn::Layer::initInfEngine(const std::vector<Ptr<BackendWrapper>> & inputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-711682"></a>

## cv::dnn::Layer::initNgraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 307 · prototype

```
Ptr<BackendNode> cv::dnn::Layer::initNgraph(const std::vector<Ptr<BackendWrapper>> & inputs,const std::vector<Ptr<BackendNode>> & nodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-711683"></a>

## cv::dnn::Layer::initVkCom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 309 · prototype

```
Ptr<BackendNode> cv::dnn::Layer::initVkCom(const std::vector<Ptr<BackendWrapper>> & inputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-711684"></a>

## cv::dnn::Layer::initWebnn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 311 · prototype

```
Ptr<BackendNode> cv::dnn::Layer::initWebnn(const std::vector<Ptr<BackendWrapper>> & inputs,const std::vector<Ptr<BackendNode>> & nodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-711685"></a>

## cv::dnn::Layer::initCUDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 320 · prototype

```
Ptr<BackendNode> cv::dnn::Layer::initCUDA(void * context,const std::vector<Ptr<BackendWrapper>> & inputs,const std::vector<Ptr<BackendWrapper>> & outputs)
```

Комментарий исходника

```
@brief Returns a CUDA backend node

@param   context  void pointer to CSLContext object
@param   inputs   layer inputs
@param   outputs  layer outputs
```

<a id="sym-711686"></a>

## cv::dnn::Layer::applyHalideScheduler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 337 · prototype

```
void cv::dnn::Layer::applyHalideScheduler(Ptr<BackendNode> & node,const std::vector<Mat * > & inputs,const std::vector<Mat> & outputs,int targetId) const
```

Комментарий исходника

```
@brief Automatic Halide scheduling based on layer hyper-parameters.
@param[in] node Backend node with Halide functions.
@param[in] inputs Blobs that will be used in forward invocations.
@param[in] outputs Blobs that will be used in forward invocations.
@param[in] targetId Target identifier
@see BackendNode, Target

Layer don't use own Halide::Func members because we can have applied
layers fusing. In this way the fused function should be scheduled.
```

<a id="sym-711687"></a>

## cv::dnn::Layer::tryAttach

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 351 · prototype

```
Ptr<BackendNode> cv::dnn::Layer::tryAttach(const Ptr<BackendNode> & node)
```

Комментарий исходника

```
@brief Implement layers fusing.
@param[in] node Backend node of bottom layer.
@see BackendNode

Actual for graph-based backends. If layer attached successfully,
returns non-empty cv::Ptr to node of the same backend.
Fuse only over the last function.
```

<a id="sym-711688"></a>

## cv::dnn::Layer::setActivation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 359 · prototype

```
bool cv::dnn::Layer::setActivation(const Ptr<ActivationLayer> & layer)
```

Комментарий исходника

```
@brief Tries to attach to the layer the subsequent activation layer, i.e. do the layer fusion in a partial case.
@param[in] layer The subsequent activation layer.

Returns true if the activation layer has been attached successfully.
```

<a id="sym-711689"></a>

## cv::dnn::Layer::tryFuse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 366 · prototype

```
bool cv::dnn::Layer::tryFuse(Ptr<Layer> & top)
```

Комментарий исходника

```
@brief Try to fuse current layer with a next one
@param[in] top Next layer to be fused.
@returns True if fusion was performed.
```

<a id="sym-711690"></a>

## cv::dnn::Layer::getScaleShift

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 381 · prototype

```
void cv::dnn::Layer::getScaleShift(Mat & scale,Mat & shift) const
```

Комментарий исходника

```
@brief Returns parameters of layers with channel-wise multiplication and addition.
@param[out] scale Channel-wise multipliers. Total number of values should
                  be equal to number of channels.
@param[out] shift Channel-wise offsets. Total number of values should
                  be equal to number of channels.

Some layers can fuse their transformations with further layers.
In example, convolution + batch normalization. This way base layer
use weights from layer after it. Fused layer is skipped.
By default, @p scale and @p shift are empty that means layer has no
element-wise multiplications or additions.
```

<a id="sym-711691"></a>

## cv::dnn::Layer::getScaleZeropoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 390 · prototype

```
void cv::dnn::Layer::getScaleZeropoint(float & scale,int & zeropoint) const
```

Комментарий исходника

```
@brief Returns scale and zeropoint of layers
@param[out] scale Output scale
@param[out] zeropoint Output zeropoint

By default, @p scale is 1 and @p zeropoint is 0.
```

<a id="sym-711692"></a>

## cv::dnn::Layer::unsetAttached

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 396 · prototype

```
void cv::dnn::Layer::unsetAttached()
```

Комментарий исходника

```
@brief "Deattaches" all the layers, attached to particular layer.
```

<a id="sym-711693"></a>

## cv::dnn::Layer::getMemoryShapes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 398 · prototype

```
bool cv::dnn::Layer::getMemoryShapes(const std::vector<MatShape> & inputs,const int requiredOutputs,std::vector<MatShape> & outputs,std::vector<MatShape> & internals) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711694"></a>

## cv::dnn::Layer::getFLOPS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 403 · function

```
int64 cv::dnn::Layer::getFLOPS(const std::vector<MatShape> & inputs,const std::vector<MatShape> & outputs) const
```

AST · строки 403–404

```
404 Вызывает CV_UNUSED(inputs)
404 Вызывает CV_UNUSED(outputs)
404 Возвращает 0
```

<a id="sym-711695"></a>

## cv::dnn::Layer::updateMemoryShapes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 406 · prototype

```
bool cv::dnn::Layer::updateMemoryShapes(const std::vector<MatShape> & inputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-711696"></a>

## cv::dnn::Layer::Layer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 412 · prototype

```
cv::dnn::Layer::Layer()
```

Вхождение вызова · строки 412–412

```
412 В теле другой функции вызывается Layer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-711697"></a>

## cv::dnn::Layer::Layer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 413 · prototype

```
cv::dnn::Layer::Layer(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711698"></a>

## cv::dnn::Layer::setParamsFrom

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 414 · prototype

```
void cv::dnn::Layer::setParamsFrom(const LayerParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-711699"></a>

## cv::dnn::Layer::~Layer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 415 · prototype

```
cv::dnn::Layer::~Layer()
```

Реализация для этой записи пока не установлена.

<a id="sym-711700"></a>

## cv::dnn::Net::Net

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 432 · prototype

```
CV_WRAP cv::dnn::Net::Net()
```

Реализация для этой записи пока не установлена.

<a id="sym-711701"></a>

## cv::dnn::Net::~Net

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 433 · prototype

```
CV_WRAP cv::dnn::Net::~Net()
```

Реализация для этой записи пока не установлена.

<a id="sym-711702"></a>

## cv::dnn::Net::readFromModelOptimizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 441 · prototype

```
CV_WRAP Net cv::dnn::Net::readFromModelOptimizer(const String & xml,const String & bin)
```

Комментарий исходника

```
@brief Create a network from Intel's Model Optimizer intermediate representation (IR).
 @param[in] xml XML configuration file with network's topology.
 @param[in] bin Binary file with trained weights.
 Networks imported from Intel's Model Optimizer are launched in Intel's Inference Engine
 backend.
```

<a id="sym-711703"></a>

## cv::dnn::Net::readFromModelOptimizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 449 · prototype

```
CV_WRAP Net cv::dnn::Net::readFromModelOptimizer(const std::vector<uchar> & bufferModelConfig,const std::vector<uchar> & bufferWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-711704"></a>

## cv::dnn::Net::readFromModelOptimizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 459 · prototype

```
Net cv::dnn::Net::readFromModelOptimizer(const uchar * bufferModelConfigPtr,size_t bufferModelConfigSize,const uchar * bufferWeightsPtr,size_t bufferWeightsSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-711705"></a>

## cv::dnn::Net::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 463 · prototype

```
CV_WRAP bool cv::dnn::Net::empty() const
```

Комментарий исходника

```
Returns true if there are no layers in the network.
```

<a id="sym-711706"></a>

## cv::dnn::Net::dump

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 469 · prototype

```
CV_WRAP String cv::dnn::Net::dump()
```

Комментарий исходника

```
@brief Dump net to String
 @returns String with structure, hyperparameters, backend, target and fusion
 Call method after setInput(). To see correct backend, target and fusion run after forward().
```

<a id="sym-711707"></a>

## cv::dnn::Net::dumpToFile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 474 · prototype

```
CV_WRAP void cv::dnn::Net::dumpToFile(const String & path)
```

Комментарий исходника

```
@brief Dump net structure, hyperparameters, backend, target and fusion to dot file
 @param path   path to output file with .dot extension
 @see dump()
```

<a id="sym-711708"></a>

## cv::dnn::Net::addLayer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 482 · prototype

```
int cv::dnn::Net::addLayer(const String & name,const String & type,const int & dtype,LayerParams & params)
```

Комментарий исходника

```
@brief Adds new layer to the net.
 @param name   unique name of the adding layer.
 @param type   typename of the adding layer (type must be registered in LayerRegister).
 @param dtype  datatype of output blobs.
 @param params parameters which will be used to initialize the creating layer.
 @returns unique identifier of created layer, or -1 if a failure will happen.
```

<a id="sym-711709"></a>

## cv::dnn::Net::addLayer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 485 · prototype

```
int cv::dnn::Net::addLayer(const String & name,const String & type,LayerParams & params)
```

Комментарий исходника

```
@overload Datatype of output blobs set to default CV_32F
```

<a id="sym-711710"></a>

## cv::dnn::Net::addLayerToPrev

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 490 · prototype

```
int cv::dnn::Net::addLayerToPrev(const String & name,const String & type,const int & dtype,LayerParams & params)
```

Комментарий исходника

```
@brief Adds new layer and connects its first input to the first output of previously added layer.
 @see addLayer()
```

<a id="sym-711711"></a>

## cv::dnn::Net::addLayerToPrev

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 493 · prototype

```
int cv::dnn::Net::addLayerToPrev(const String & name,const String & type,LayerParams & params)
```

Комментарий исходника

```
@overload
```

<a id="sym-711712"></a>

## cv::dnn::Net::getLayerId

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 498 · prototype

```
CV_WRAP int cv::dnn::Net::getLayerId(const String & layer)
```

Комментарий исходника

```
@brief Converts string name of the layer to the integer identifier.
 @returns id of the layer, or -1 if the layer wasn't found.
```

<a id="sym-711713"></a>

## cv::dnn::Net::getLayerNames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 500 · prototype

```
CV_WRAP std::vector<String> cv::dnn::Net::getLayerNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711714"></a>

## cv::dnn::Net::getLayer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 506 · prototype

```
CV_WRAP Ptr<Layer> cv::dnn::Net::getLayer(LayerId layerId)
```

Комментарий исходника

```
@brief Returns pointer to layer with specified id or name which the network use.
```

<a id="sym-711715"></a>

## cv::dnn::Net::getLayerInputs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 509 · prototype

```
std::vector<Ptr<Layer>> cv::dnn::Net::getLayerInputs(LayerId layerId)
```

Комментарий исходника

```
@brief Returns pointers to input layers of specific layer.
```

<a id="sym-711716"></a>

## cv::dnn::Net::connect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 524 · prototype

```
CV_WRAP void cv::dnn::Net::connect(String outPin,String inpPin)
```

Комментарий исходника

```
@brief Connects output of the first layer to input of the second layer.
 @param outPin descriptor of the first layer output.
 @param inpPin descriptor of the second layer input.

Descriptors have the following template <DFN>&lt;layer_name&gt;[.input_number]</DFN>:
- the first part of the template <DFN>layer_name</DFN> is string name of the added layer.
  If this part is empty then the network input pseudo layer will be used;
- the second optional part of the template <DFN>input_number</DFN>
  is either number of the layer input, either label one.
  If this part is omitted then the first layer input will be used.

 @see setNetInputs(), Layer::inputNameToIndex(), Layer::outputNameToIndex()
```

<a id="sym-711717"></a>

## cv::dnn::Net::connect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 532 · prototype

```
void cv::dnn::Net::connect(int outLayerId,int outNum,int inpLayerId,int inpNum)
```

Комментарий исходника

```
@brief Connects #@p outNum output of the first layer to #@p inNum input of the second layer.
 @param outLayerId identifier of the first layer
 @param outNum number of the first layer output
 @param inpLayerId identifier of the second layer
 @param inpNum number of the second layer input
```

<a id="sym-711718"></a>

## cv::dnn::Net::setInputsNames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 541 · prototype

```
CV_WRAP void cv::dnn::Net::setInputsNames(const std::vector<String> & inputBlobNames)
```

Комментарий исходника

```
@brief Sets outputs names of the network input pseudo layer.

Each net always has special own the network input pseudo layer with id=0.
This layer stores the user blobs only and don't make any computations.
In fact, this layer provides the only way to pass user data into the network.
As any other layer, this layer can label its outputs and this function provides an easy way to do this.
```

<a id="sym-711719"></a>

## cv::dnn::Net::setInputShape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 545 · prototype

```
CV_WRAP void cv::dnn::Net::setInputShape(const String & inputName,const MatShape & shape)
```

Комментарий исходника

```
@brief Specify shape of network input.
```

<a id="sym-711720"></a>

## cv::dnn::Net::forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 552 · prototype

```
CV_WRAP Mat cv::dnn::Net::forward(const String & outputName=String ())
```

Комментарий исходника

```
@brief Runs forward pass to compute output of layer with name @p outputName.
 @param outputName name for layer which output is needed to get
 @return blob for first output of specified layer.
 @details By default runs forward pass for the whole network.
```

<a id="sym-711721"></a>

## cv::dnn::Net::forwardAsync

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 561 · prototype

```
CV_WRAP AsyncArray cv::dnn::Net::forwardAsync(const String & outputName=String ())
```

Комментарий исходника

```
@brief Runs forward pass to compute output of layer with name @p outputName.
 @param outputName name for layer which output is needed to get
 @details By default runs forward pass for the whole network.

 This is an asynchronous version of forward(const String&).
 dnn::DNN_BACKEND_INFERENCE_ENGINE backend is required.
```

<a id="sym-711722"></a>

## cv::dnn::Net::forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 568 · prototype

```
CV_WRAP void cv::dnn::Net::forward(OutputArrayOfArrays outputBlobs,const String & outputName=String ())
```

Комментарий исходника

```
@brief Runs forward pass to compute output of layer with name @p outputName.
 @param outputBlobs contains all output blobs for specified layer.
 @param outputName name for layer which output is needed to get
 @details If @p outputName is empty, runs forward pass for the whole network.
```

<a id="sym-711723"></a>

## cv::dnn::Net::forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 574 · prototype

```
CV_WRAP void cv::dnn::Net::forward(OutputArrayOfArrays outputBlobs,const std::vector<String> & outBlobNames)
```

Комментарий исходника

```
@brief Runs forward pass to compute outputs of layers listed in @p outBlobNames.
 @param outputBlobs contains blobs for first outputs of specified layers.
 @param outBlobNames names for layers which outputs are needed to get
```

<a id="sym-711724"></a>

## cv::dnn::Net::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 581 · prototype

```
cv::dnn::Net::CV_WRAP_AS(forwardAndRetrieve)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@brief Runs forward pass to compute outputs of layers listed in @p outBlobNames.
 @param outputBlobs contains all output blobs for each layer specified in @p outBlobNames.
 @param outBlobNames names for layers which outputs are needed to get
```

<a id="sym-711725"></a>

## cv::dnn::Net::quantize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 589 · prototype

```
CV_WRAP Net cv::dnn::Net::quantize(InputArrayOfArrays calibData,int inputsDtype,int outputsDtype)
```

Комментарий исходника

```
@brief Returns a quantized Net from a floating-point Net.
 @param calibData Calibration data to compute the quantization parameters.
 @param inputsDtype Datatype of quantized net's inputs. Can be CV_32F or CV_8S.
 @param outputsDtype Datatype of quantized net's outputs. Can be CV_32F or CV_8S.
```

<a id="sym-711726"></a>

## cv::dnn::Net::getInputDetails

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 595 · prototype

```
CV_WRAP void cv::dnn::Net::getInputDetails(CV_OUT std::vector<float> & scales,CV_OUT std::vector<int> & zeropoints) const
```

Комментарий исходника

```
@brief Returns input scale and zeropoint for a quantized Net.
 @param scales output parameter for returning input scales.
 @param zeropoints output parameter for returning input zeropoints.
```

<a id="sym-711727"></a>

## cv::dnn::Net::getOutputDetails

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 601 · prototype

```
CV_WRAP void cv::dnn::Net::getOutputDetails(CV_OUT std::vector<float> & scales,CV_OUT std::vector<int> & zeropoints) const
```

Комментарий исходника

```
@brief Returns output scale and zeropoint for a quantized Net.
 @param scales output parameter for returning output scales.
 @param zeropoints output parameter for returning output zeropoints.
```

<a id="sym-711728"></a>

## cv::dnn::Net::setHalideScheduler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 612 · prototype

```
CV_WRAP void cv::dnn::Net::setHalideScheduler(const String & scheduler)
```

Комментарий исходника

```
@brief Compile Halide layers.
@param[in] scheduler Path to YAML file with scheduling directives.
@see setPreferableBackend

Schedule layers that support Halide backend. Then compile them for
specific target. For layers that not represented in scheduling file
or if no manual scheduling used at all, automatic scheduling will be applied.
```

<a id="sym-711729"></a>

## cv::dnn::Net::setPreferableBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 622 · prototype

```
CV_WRAP void cv::dnn::Net::setPreferableBackend(int backendId)
```

Комментарий исходника

```
@brief Ask network to use specific computation backend where it supported.
@param[in] backendId backend identifier.
@see Backend

If OpenCV is compiled with Intel's Inference Engine library, DNN_BACKEND_DEFAULT
means DNN_BACKEND_INFERENCE_ENGINE. Otherwise it equals to DNN_BACKEND_OPENCV.
```

<a id="sym-711730"></a>

## cv::dnn::Net::setPreferableTarget

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 641 · prototype

```
CV_WRAP void cv::dnn::Net::setPreferableTarget(int targetId)
```

Комментарий исходника

```
@brief Ask network to make computations on specific target device.
@param[in] targetId target identifier.
@see Target

List of supported combinations backend / target:
|                        | DNN_BACKEND_OPENCV | DNN_BACKEND_INFERENCE_ENGINE | DNN_BACKEND_HALIDE |  DNN_BACKEND_CUDA |
|------------------------|--------------------|------------------------------|--------------------|-------------------|
| DNN_TARGET_CPU         |                  + |                            + |                  + |                   |
| DNN_TARGET_OPENCL      |                  + |                            + |                  + |                   |
| DNN_TARGET_OPENCL_FP16 |                  + |                            + |                    |                   |
| DNN_TARGET_MYRIAD      |                    |                            + |                    |                   |
| DNN_TARGET_FPGA        |                    |                            + |                    |                   |
| DNN_TARGET_CUDA        |                    |                              |                    |                 + |
| DNN_TARGET_CUDA_FP16   |                    |                              |                    |                 + |
| DNN_TARGET_HDDL        |                    |                            + |                    |                   |
```

<a id="sym-711731"></a>

## cv::dnn::Net::setInput

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 654 · prototype

```
CV_WRAP void cv::dnn::Net::setInput(InputArray blob,const String & name="",double scalefactor=1.0,const Scalar & mean=Scalar ())
```

Комментарий исходника

```
@brief Sets the new input value for the network
 @param blob        A new blob. Should have CV_32F or CV_8U depth.
 @param name        A name of input layer.
 @param scalefactor An optional normalization scale.
 @param mean        An optional mean subtraction values.
 @see connect(String, String) to know format of the descriptor.

 If scale or mean values are specified, a final input blob is computed
 as:
\f[input(n,c,h,w) = scalefactor \times (blob(n,c,h,w) - mean_c)\f]
```

<a id="sym-711732"></a>

## cv::dnn::Net::setParam

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 665 · prototype

```
CV_WRAP void cv::dnn::Net::setParam(LayerId layer,int numParam,const Mat & blob)
```

Комментарий исходника

```
@brief Sets the new value for the learned param of the layer.
 @param layer name or id of the layer.
 @param numParam index of the layer parameter in the Layer::blobs array.
 @param blob the new value.
 @see Layer::blobs
 @note If shape of the new blob differs from the previous shape,
 then the following forward pass may fail.
```

<a id="sym-711733"></a>

## cv::dnn::Net::getParam

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 672 · prototype

```
CV_WRAP Mat cv::dnn::Net::getParam(LayerId layer,int numParam=0)
```

Комментарий исходника

```
@brief Returns parameter blob of the layer.
 @param layer name or id of the layer.
 @param numParam index of the layer parameter in the Layer::blobs array.
 @see Layer::blobs
```

<a id="sym-711734"></a>

## cv::dnn::Net::getUnconnectedOutLayers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 676 · prototype

```
CV_WRAP std::vector<int> cv::dnn::Net::getUnconnectedOutLayers() const
```

Комментарий исходника

```
@brief Returns indexes of layers with unconnected outputs.
```

<a id="sym-711735"></a>

## cv::dnn::Net::getUnconnectedOutLayersNames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 680 · prototype

```
CV_WRAP std::vector<String> cv::dnn::Net::getUnconnectedOutLayersNames() const
```

Комментарий исходника

```
@brief Returns names of layers with unconnected outputs.
```

<a id="sym-711736"></a>

## cv::dnn::Net::getLayersShapes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 691 · prototype

```
CV_WRAP void cv::dnn::Net::getLayersShapes(const std::vector<MatShape> & netInputShapes,CV_OUT std::vector<int> & layersIds,CV_OUT std::vector<std::vector<MatShape>> & inLayersShapes,CV_OUT std::vector<std::vector<MatShape>> & outLayersShapes) const
```

Комментарий исходника

```
@brief Returns input and output shapes for all layers in loaded model;
 preliminary inferencing isn't necessary.
 @param netInputShapes shapes for all input blobs in net input layer.
 @param layersIds output parameter for layer IDs.
 @param inLayersShapes output parameter for input layers shapes;
order is the same as in layersIds
 @param outLayersShapes output parameter for output layers shapes;
order is the same as in layersIds
```

<a id="sym-711737"></a>

## cv::dnn::Net::getLayersShapes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 697 · prototype

```
CV_WRAP void cv::dnn::Net::getLayersShapes(const MatShape & netInputShape,CV_OUT std::vector<int> & layersIds,CV_OUT std::vector<std::vector<MatShape>> & inLayersShapes,CV_OUT std::vector<std::vector<MatShape>> & outLayersShapes) const
```

Комментарий исходника

```
@overload
```

<a id="sym-711738"></a>

## cv::dnn::Net::getLayerShapes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 711 · prototype

```
void cv::dnn::Net::getLayerShapes(const MatShape & netInputShape,const int layerId,CV_OUT std::vector<MatShape> & inLayerShapes,CV_OUT std::vector<MatShape> & outLayerShapes) const
```

Комментарий исходника

```
@brief Returns input and output shapes for layer with specified
id in loaded model; preliminary inferencing isn't necessary.
 @param netInputShape shape input blob in net input layer.
 @param layerId id for layer.
 @param inLayerShapes output parameter for input layers shapes;
order is the same as in layersIds
 @param outLayerShapes output parameter for output layers shapes;
order is the same as in layersIds
```

<a id="sym-711739"></a>

## cv::dnn::Net::getLayerShapes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 717 · prototype

```
void cv::dnn::Net::getLayerShapes(const std::vector<MatShape> & netInputShapes,const int layerId,CV_OUT std::vector<MatShape> & inLayerShapes,CV_OUT std::vector<MatShape> & outLayerShapes) const
```

Комментарий исходника

```
@overload
```

<a id="sym-711740"></a>

## cv::dnn::Net::getFLOPS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 726 · prototype

```
CV_WRAP int64 cv::dnn::Net::getFLOPS(const std::vector<MatShape> & netInputShapes) const
```

Комментарий исходника

```
@brief Computes FLOP for whole loaded model with specified input shapes.
@param netInputShapes vector of shapes for all net inputs.
@returns computed FLOP.
```

<a id="sym-711741"></a>

## cv::dnn::Net::getFLOPS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 728 · prototype

```
CV_WRAP int64 cv::dnn::Net::getFLOPS(const MatShape & netInputShape) const
```

Комментарий исходника

```
@overload
```

<a id="sym-711742"></a>

## cv::dnn::Net::getFLOPS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 730 · prototype

```
CV_WRAP int64 cv::dnn::Net::getFLOPS(const int layerId,const std::vector<MatShape> & netInputShapes) const
```

Комментарий исходника

```
@overload
```

<a id="sym-711743"></a>

## cv::dnn::Net::getFLOPS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 733 · prototype

```
CV_WRAP int64 cv::dnn::Net::getFLOPS(const int layerId,const MatShape & netInputShape) const
```

Комментарий исходника

```
@overload
```

<a id="sym-711744"></a>

## cv::dnn::Net::getLayerTypes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 739 · prototype

```
CV_WRAP void cv::dnn::Net::getLayerTypes(CV_OUT std::vector<String> & layersTypes) const
```

Комментарий исходника

```
@brief Returns list of types for layer used in model.
@param layersTypes output parameter for returning types.
```

<a id="sym-711745"></a>

## cv::dnn::Net::getLayersCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 745 · prototype

```
CV_WRAP int cv::dnn::Net::getLayersCount(const String & layerType) const
```

Комментарий исходника

```
@brief Returns count of layers of specified type.
@param layerType type.
@returns count of layers
```

<a id="sym-711746"></a>

## cv::dnn::Net::getMemoryConsumption

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 753 · prototype

```
void cv::dnn::Net::getMemoryConsumption(const std::vector<MatShape> & netInputShapes,CV_OUT size_t & weights,CV_OUT size_t & blobs) const
```

Комментарий исходника

```
@brief Computes bytes number which are required to store
all weights and intermediate blobs for model.
@param netInputShapes vector of shapes for all net inputs.
@param weights output parameter to store resulting bytes for weights.
@param blobs output parameter to store resulting bytes for intermediate blobs.
```

<a id="sym-711747"></a>

## cv::dnn::Net::getMemoryConsumption

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 756 · prototype

```
CV_WRAP void cv::dnn::Net::getMemoryConsumption(const MatShape & netInputShape,CV_OUT size_t & weights,CV_OUT size_t & blobs) const
```

Комментарий исходника

```
@overload
```

<a id="sym-711748"></a>

## cv::dnn::Net::getMemoryConsumption

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 759 · prototype

```
CV_WRAP void cv::dnn::Net::getMemoryConsumption(const int layerId,const std::vector<MatShape> & netInputShapes,CV_OUT size_t & weights,CV_OUT size_t & blobs) const
```

Комментарий исходника

```
@overload
```

<a id="sym-711749"></a>

## cv::dnn::Net::getMemoryConsumption

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 763 · prototype

```
CV_WRAP void cv::dnn::Net::getMemoryConsumption(const int layerId,const MatShape & netInputShape,CV_OUT size_t & weights,CV_OUT size_t & blobs) const
```

Комментарий исходника

```
@overload
```

<a id="sym-711750"></a>

## cv::dnn::Net::getMemoryConsumption

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 774 · prototype

```
void cv::dnn::Net::getMemoryConsumption(const std::vector<MatShape> & netInputShapes,CV_OUT std::vector<int> & layerIds,CV_OUT std::vector<size_t> & weights,CV_OUT std::vector<size_t> & blobs) const
```

Комментарий исходника

```
@brief Computes bytes number which are required to store
all weights and intermediate blobs for each layer.
@param netInputShapes vector of shapes for all net inputs.
@param layerIds output vector to save layer IDs.
@param weights output parameter to store resulting bytes for weights.
@param blobs output parameter to store resulting bytes for intermediate blobs.
```

<a id="sym-711751"></a>

## cv::dnn::Net::getMemoryConsumption

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 779 · prototype

```
void cv::dnn::Net::getMemoryConsumption(const MatShape & netInputShape,CV_OUT std::vector<int> & layerIds,CV_OUT std::vector<size_t> & weights,CV_OUT std::vector<size_t> & blobs) const
```

Комментарий исходника

```
@overload
```

<a id="sym-711752"></a>

## cv::dnn::Net::enableFusion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 787 · prototype

```
CV_WRAP void cv::dnn::Net::enableFusion(bool fusion)
```

Комментарий исходника

```
@brief Enables or disables layer fusion in the network.
@param fusion true to enable the fusion, false to disable. The fusion is enabled by default.
```

<a id="sym-711753"></a>

## cv::dnn::Net::getPerfProfile

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 797 · prototype

```
CV_WRAP int64 cv::dnn::Net::getPerfProfile(CV_OUT std::vector<double> & timings)
```

Комментарий исходника

```
@brief Returns overall time for inference and timings (in ticks) for layers.

Indexes in returned vector correspond to layers ids. Some layers can be fused with others,
in this case zero ticks count will be return for that skipped layers. Supported by DNN_BACKEND_OPENCV on DNN_TARGET_CPU only.

@param[out] timings vector for tick timings for all layers.
@return overall ticks for model inference.
```

<a id="sym-711754"></a>

## cv::dnn::readNetFromDarknet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 810 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNetFromDarknet(const String & cfgFile,const String & darknetModel=String ())
```

Комментарий исходника

```
@brief Reads a network model stored in <a href="https://pjreddie.com/darknet/">Darknet</a> model files.
 @param cfgFile      path to the .cfg file with text description of the network architecture.
 @param darknetModel path to the .weights file with learned network.
 @returns Network object that ready to do forward, throw an exception in failure cases.
 @returns Net object.
```

<a id="sym-711755"></a>

## cv::dnn::readNetFromDarknet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 817 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNetFromDarknet(const std::vector<uchar> & bufferCfg,const std::vector<uchar> & bufferModel=std::vector<uchar> ())
```

Комментарий исходника

```
@brief Reads a network model stored in <a href="https://pjreddie.com/darknet/">Darknet</a> model files.
 @param bufferCfg   A buffer contains a content of .cfg file with text description of the network architecture.
 @param bufferModel A buffer contains a content of .weights file with learned network.
 @returns Net object.
```

<a id="sym-711756"></a>

## cv::dnn::readNetFromDarknet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 827 · prototype

```
CV_EXPORTS Net cv::dnn::readNetFromDarknet(const char * bufferCfg,size_t lenCfg,const char * bufferModel=NULL,size_t lenModel=0)
```

Комментарий исходника

```
@brief Reads a network model stored in <a href="https://pjreddie.com/darknet/">Darknet</a> model files.
 @param bufferCfg   A buffer contains a content of .cfg file with text description of the network architecture.
 @param lenCfg      Number of bytes to read from bufferCfg
 @param bufferModel A buffer contains a content of .weights file with learned network.
 @param lenModel    Number of bytes to read from bufferModel
 @returns Net object.
```

<a id="sym-711757"></a>

## cv::dnn::readNetFromCaffe

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 835 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNetFromCaffe(const String & prototxt,const String & caffeModel=String ())
```

Комментарий исходника

```
@brief Reads a network model stored in <a href="http://caffe.berkeleyvision.org">Caffe</a> framework's format.
@param prototxt   path to the .prototxt file with text description of the network architecture.
@param caffeModel path to the .caffemodel file with learned network.
@returns Net object.
```

<a id="sym-711758"></a>

## cv::dnn::readNetFromCaffe

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 842 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNetFromCaffe(const std::vector<uchar> & bufferProto,const std::vector<uchar> & bufferModel=std::vector<uchar> ())
```

Комментарий исходника

```
@brief Reads a network model stored in Caffe model in memory.
@param bufferProto buffer containing the content of the .prototxt file
@param bufferModel buffer containing the content of the .caffemodel file
@returns Net object.
```

<a id="sym-711759"></a>

## cv::dnn::readNetFromCaffe

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 854 · prototype

```
CV_EXPORTS Net cv::dnn::readNetFromCaffe(const char * bufferProto,size_t lenProto,const char * bufferModel=NULL,size_t lenModel=0)
```

Комментарий исходника

```
@brief Reads a network model stored in Caffe model in memory.
@details This is an overloaded member function, provided for convenience.
It differs from the above function only in what argument(s) it accepts.
@param bufferProto buffer containing the content of the .prototxt file
@param lenProto length of bufferProto
@param bufferModel buffer containing the content of the .caffemodel file
@param lenModel length of bufferModel
@returns Net object.
```

<a id="sym-711760"></a>

## cv::dnn::readNetFromTensorflow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 864 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNetFromTensorflow(const String & model,const String & config=String ())
```

Комментарий исходника

```
@brief Reads a network model stored in <a href="https://www.tensorflow.org/">TensorFlow</a> framework's format.
@param model  path to the .pb file with binary protobuf description of the network architecture
@param config path to the .pbtxt file that contains text graph definition in protobuf format.
              Resulting Net object is built by text graph using weights from a binary one that
              let us make it more flexible.
@returns Net object.
```

<a id="sym-711761"></a>

## cv::dnn::readNetFromTensorflow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 871 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNetFromTensorflow(const std::vector<uchar> & bufferModel,const std::vector<uchar> & bufferConfig=std::vector<uchar> ())
```

Комментарий исходника

```
@brief Reads a network model stored in <a href="https://www.tensorflow.org/">TensorFlow</a> framework's format.
@param bufferModel buffer containing the content of the pb file
@param bufferConfig buffer containing the content of the pbtxt file
@returns Net object.
```

<a id="sym-711762"></a>

## cv::dnn::readNetFromTensorflow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 882 · prototype

```
CV_EXPORTS Net cv::dnn::readNetFromTensorflow(const char * bufferModel,size_t lenModel,const char * bufferConfig=NULL,size_t lenConfig=0)
```

Комментарий исходника

```
@brief Reads a network model stored in <a href="https://www.tensorflow.org/">TensorFlow</a> framework's format.
@details This is an overloaded member function, provided for convenience.
It differs from the above function only in what argument(s) it accepts.
@param bufferModel buffer containing the content of the pb file
@param lenModel length of bufferModel
@param bufferConfig buffer containing the content of the pbtxt file
@param lenConfig length of bufferConfig
```

<a id="sym-711763"></a>

## cv::dnn::readNetFromTorch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 911 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNetFromTorch(const String & model,bool isBinary=true,bool evaluate=true)
```

Комментарий исходника

```
@brief Reads a network model stored in <a href="http://torch.ch">Torch7</a> framework's format.
 @param model    path to the file, dumped from Torch by using torch.save() function.
 @param isBinary specifies whether the network was serialized in ascii mode or binary.
 @param evaluate specifies testing phase of network. If true, it's similar to evaluate() method in Torch.
 @returns Net object.

 @note Ascii mode of Torch serializer is more preferable, because binary mode extensively use `long` type of C language,
 which has various bit-length on different systems.

The loading file must contain serialized <a href="https://github.com/torch/nn/blob/master/doc/module.md">nn.Module</a> object
with importing network. Try to eliminate a custom objects from serialazing data to avoid importing errors.

List of supported layers (i.e. object instances derived from Torch nn.Module class):
- nn.Sequential
- nn.Parallel
- nn.Concat
- nn.Linear
- nn.SpatialConvolution
- nn.SpatialMaxPooling, nn.SpatialAveragePooling
- nn.ReLU, nn.TanH, nn.Sigmoid
- nn.Reshape
- nn.SoftMax, nn.LogSoftMax

Also some equivalents of these classes from cunn, cudnn, and fbcunn may be successfully imported.
```

<a id="sym-711764"></a>

## cv::dnn::readNet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 937 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNet(const String & model,const String & config="",const String & framework="")
```

Комментарий исходника

```
@brief Read deep learning network represented in one of the supported formats.
@param[in] model Binary file contains trained weights. The following file
                 extensions are expected for models from different frameworks:
                 * `*.caffemodel` (Caffe, http://caffe.berkeleyvision.org/)
                 * `*.pb` (TensorFlow, https://www.tensorflow.org/)
                 * `*.t7` | `*.net` (Torch, http://torch.ch/)
                 * `*.weights` (Darknet, https://pjreddie.com/darknet/)
                 * `*.bin` (DLDT, https://software.intel.com/openvino-toolkit)
                 * `*.onnx` (ONNX, https://onnx.ai/)
@param[in] config Text file contains network configuration. It could be a
                  file with the following extensions:
                 * `*.prototxt` (Caffe, http://caffe.berkeleyvision.org/)
                 * `*.pbtxt` (TensorFlow, https://www.tensorflow.org/)
                 * `*.cfg` (Darknet, https://pjreddie.com/darknet/)
                 * `*.xml` (DLDT, https://software.intel.com/openvino-toolkit)
@param[in] framework Explicit framework name tag to determine a format.
@returns Net object.

This function automatically detects an origin framework of trained model
and calls an appropriate function such @ref readNetFromCaffe, @ref readNetFromTensorflow,
@ref readNetFromTorch or @ref readNetFromDarknet. An order of @p model and @p config
arguments does not matter.
```

<a id="sym-711765"></a>

## cv::dnn::readNet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 948 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNet(const String & framework,const std::vector<uchar> & bufferModel,const std::vector<uchar> & bufferConfig=std::vector<uchar> ())
```

Комментарий исходника

```
@brief Read deep learning network represented in one of the supported formats.
@details This is an overloaded member function, provided for convenience.
         It differs from the above function only in what argument(s) it accepts.
@param[in] framework    Name of origin framework.
@param[in] bufferModel  A buffer with a content of binary file with weights
@param[in] bufferConfig A buffer with a content of text file contains network configuration.
@returns Net object.
```

<a id="sym-711766"></a>

## cv::dnn::readTorchBlob

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 954 · prototype

```
CV_EXPORTS_W Mat cv::dnn::readTorchBlob(const String & filename,bool isBinary=true)
```

Комментарий исходника

```
@brief Loads blob which was serialized as torch.Tensor object of Torch7 framework.
 @warning This function has the same limitations as readNetFromTorch().
```

<a id="sym-711767"></a>

## cv::dnn::readNetFromModelOptimizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 964 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNetFromModelOptimizer(const String & xml,const String & bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-711768"></a>

## cv::dnn::readNetFromModelOptimizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 974 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNetFromModelOptimizer(const std::vector<uchar> & bufferModelConfig,const std::vector<uchar> & bufferWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-711769"></a>

## cv::dnn::readNetFromModelOptimizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 986 · prototype

```
CV_EXPORTS Net cv::dnn::readNetFromModelOptimizer(const uchar * bufferModelConfigPtr,size_t bufferModelConfigSize,const uchar * bufferWeightsPtr,size_t bufferWeightsSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-711770"></a>

## cv::dnn::readNetFromONNX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 993 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNetFromONNX(const String & onnxFile)
```

Комментарий исходника

```
@brief Reads a network model <a href="https://onnx.ai/">ONNX</a>.
 @param onnxFile path to the .onnx file with text description of the network architecture.
 @returns Network object that ready to do forward, throw an exception in failure cases.
```

<a id="sym-711771"></a>

## cv::dnn::readNetFromONNX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1002 · prototype

```
CV_EXPORTS Net cv::dnn::readNetFromONNX(const char * buffer,size_t sizeBuffer)
```

Комментарий исходника

```
@brief Reads a network model from <a href="https://onnx.ai/">ONNX</a>
        in-memory buffer.
 @param buffer memory address of the first byte of the buffer.
 @param sizeBuffer size of the buffer.
 @returns Network object that ready to do forward, throw an exception
       in failure cases.
```

<a id="sym-711772"></a>

## cv::dnn::readNetFromONNX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1010 · prototype

```
CV_EXPORTS_W Net cv::dnn::readNetFromONNX(const std::vector<uchar> & buffer)
```

Комментарий исходника

```
@brief Reads a network model from <a href="https://onnx.ai/">ONNX</a>
        in-memory buffer.
 @param buffer in-memory buffer that stores the ONNX model bytes.
 @returns Network object that ready to do forward, throw an exception
       in failure cases.
```

<a id="sym-711773"></a>

## cv::dnn::readTensorFromONNX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1016 · prototype

```
CV_EXPORTS_W Mat cv::dnn::readTensorFromONNX(const String & path)
```

Комментарий исходника

```
@brief Creates blob from .pb file.
 @param path to the .pb file with input tensor.
 @returns Mat.
```

<a id="sym-711774"></a>

## cv::dnn::blobFromImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1034 · prototype

```
CV_EXPORTS_W Mat cv::dnn::blobFromImage(InputArray image,double scalefactor=1.0,const Size & size=Size (),const Scalar & mean=Scalar (),bool swapRB=false,bool crop=false,int ddepth=CV_32F)
```

Комментарий исходника

```
@brief Creates 4-dimensional blob from image. Optionally resizes and crops @p image from center,
 subtract @p mean values, scales values by @p scalefactor, swap Blue and Red channels.
 @param image input image (with 1-, 3- or 4-channels).
 @param size spatial size for output image
 @param mean scalar with mean values which are subtracted from channels. Values are intended
 to be in (mean-R, mean-G, mean-B) order if @p image has BGR ordering and @p swapRB is true.
 @param scalefactor multiplier for @p image values.
 @param swapRB flag which indicates that swap first and last channels
 in 3-channel image is necessary.
 @param crop flag which indicates whether image will be cropped after resize or not
 @param ddepth Depth of output blob. Choose CV_32F or CV_8U.
 @details if @p crop is true, input image is resized so one side after resize is equal to corresponding
 dimension in @p size and another one is equal or larger. Then, crop from the center is performed.
 If @p crop is false, direct resize without cropping and preserving aspect ratio is performed.
 @returns 4-dimensional Mat with NCHW dimensions order.
```

<a id="sym-711775"></a>

## cv::dnn::blobFromImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1042 · prototype

```
CV_EXPORTS void cv::dnn::blobFromImage(InputArray image,OutputArray blob,double scalefactor=1.0,const Size & size=Size (),const Scalar & mean=Scalar (),bool swapRB=false,bool crop=false,int ddepth=CV_32F)
```

Комментарий исходника

```
@brief Creates 4-dimensional blob from image.
 @details This is an overloaded member function, provided for convenience.
          It differs from the above function only in what argument(s) it accepts.
```

<a id="sym-711776"></a>

## cv::dnn::blobFromImages

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1064 · prototype

```
CV_EXPORTS_W Mat cv::dnn::blobFromImages(InputArrayOfArrays images,double scalefactor=1.0,Size size=Size (),const Scalar & mean=Scalar (),bool swapRB=false,bool crop=false,int ddepth=CV_32F)
```

Комментарий исходника

```
@brief Creates 4-dimensional blob from series of images. Optionally resizes and
 crops @p images from center, subtract @p mean values, scales values by @p scalefactor,
 swap Blue and Red channels.
 @param images input images (all with 1-, 3- or 4-channels).
 @param size spatial size for output image
 @param mean scalar with mean values which are subtracted from channels. Values are intended
 to be in (mean-R, mean-G, mean-B) order if @p image has BGR ordering and @p swapRB is true.
 @param scalefactor multiplier for @p images values.
 @param swapRB flag which indicates that swap first and last channels
 in 3-channel image is necessary.
 @param crop flag which indicates whether image will be cropped after resize or not
 @param ddepth Depth of output blob. Choose CV_32F or CV_8U.
 @details if @p crop is true, input image is resized so one side after resize is equal to corresponding
 dimension in @p size and another one is equal or larger. Then, crop from the center is performed.
 If @p crop is false, direct resize without cropping and preserving aspect ratio is performed.
 @returns 4-dimensional Mat with NCHW dimensions order.
```

<a id="sym-711777"></a>

## cv::dnn::blobFromImages

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1072 · prototype

```
CV_EXPORTS void cv::dnn::blobFromImages(InputArrayOfArrays images,OutputArray blob,double scalefactor=1.0,Size size=Size (),const Scalar & mean=Scalar (),bool swapRB=false,bool crop=false,int ddepth=CV_32F)
```

Комментарий исходника

```
@brief Creates 4-dimensional blob from series of images.
 @details This is an overloaded member function, provided for convenience.
          It differs from the above function only in what argument(s) it accepts.
```

<a id="sym-711778"></a>

## cv::dnn::imagesFromBlob

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1085 · prototype

```
CV_EXPORTS_W void cv::dnn::imagesFromBlob(const cv::Mat & blob_,OutputArrayOfArrays images_)
```

Комментарий исходника

```
@brief Parse a 4D blob and output the images it contains as 2D arrays through a simpler data structure
 (std::vector<cv::Mat>).
 @param[in] blob_ 4 dimensional array (images, channels, height, width) in floating point precision (CV_32F) from
 which you would like to extract the images.
 @param[out] images_ array of 2D Mat containing the images extracted from the blob in floating point precision
 (CV_32F). They are non normalized neither mean added. The number of returned images equals the first dimension
 of the blob (batch size). Every image has a number of channels equals to the second dimension of the blob (depth).
```

<a id="sym-711779"></a>

## cv::dnn::shrinkCaffeModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1100 · prototype

```
CV_EXPORTS_W void cv::dnn::shrinkCaffeModel(const String & src,const String & dst,const std::vector<String> & layersTypes=std::vector<String> ())
```

Комментарий исходника

```
@brief Convert all weights of Caffe network to half precision floating point.
@param src Path to origin model from Caffe framework contains single
           precision floating point weights (usually has `.caffemodel` extension).
@param dst Path to destination model with updated weights.
@param layersTypes Set of layers types which parameters will be converted.
                   By default, converts only Convolutional and Fully-Connected layers'
                   weights.

@note Shrinked model has no origin float32 weights so it can't be used
      in origin Caffe framework anymore. However the structure of data
      is taken from NVidia's Caffe fork: https://github.com/NVIDIA/caffe.
      So the resulting model may be used there.
```

<a id="sym-711780"></a>

## cv::dnn::writeTextGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1109 · prototype

```
CV_EXPORTS_W void cv::dnn::writeTextGraph(const String & model,const String & output)
```

Комментарий исходника

```
@brief Create a text representation for a binary network stored in protocol buffer format.
 @param[in] model  A path to binary network.
 @param[in] output A path to output text file to be created.

 @note To reduce output file size, trained weights are not included.
```

<a id="sym-711781"></a>

## cv::dnn::NMSBoxes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1121 · prototype

```
CV_EXPORTS void cv::dnn::NMSBoxes(const std::vector<Rect> & bboxes,const std::vector<float> & scores,const float score_threshold,const float nms_threshold,CV_OUT std::vector<int> & indices,const float eta=1.f,const int top_k=0)
```

Комментарий исходника

```
@brief Performs non maximum suppression given boxes and corresponding scores.

@param bboxes a set of bounding boxes to apply NMS.
@param scores a set of corresponding confidences.
@param score_threshold a threshold used to filter boxes by score.
@param nms_threshold a threshold used in non maximum suppression.
@param indices the kept indices of bboxes after NMS.
@param eta a coefficient in adaptive threshold formula: \f$nms\_threshold_{i+1}=eta\cdot nms\_threshold_i\f$.
@param top_k if `>0`, keep at most @p top_k picked indices.
```

<a id="sym-711782"></a>

## cv::dnn::NMSBoxes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1126 · prototype

```
CV_EXPORTS_W void cv::dnn::NMSBoxes(const std::vector<Rect2d> & bboxes,const std::vector<float> & scores,const float score_threshold,const float nms_threshold,CV_OUT std::vector<int> & indices,const float eta=1.f,const int top_k=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-711783"></a>

## cv::dnn::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1131 · prototype

```
cv::dnn::CV_EXPORTS_AS(NMSBoxesRotated)
```

[Одноимённые определения макроса](macros.md#macro-206)

<a id="sym-711784"></a>

## cv::dnn::softNMSBoxes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1159 · prototype

```
CV_EXPORTS_W void cv::dnn::softNMSBoxes(const std::vector<Rect> & bboxes,const std::vector<float> & scores,CV_OUT std::vector<float> & updated_scores,const float score_threshold,const float nms_threshold,CV_OUT std::vector<int> & indices,size_t top_k=0,const float sigma=0.5,SoftNMSMethod method=SoftNMSMethod::SOFTNMS_GAUSSIAN)
```

Комментарий исходника

```
@brief Performs soft non maximum suppression given boxes and corresponding scores.
Reference: https://arxiv.org/abs/1704.04503
@param bboxes a set of bounding boxes to apply Soft NMS.
@param scores a set of corresponding confidences.
@param updated_scores a set of corresponding updated confidences.
@param score_threshold a threshold used to filter boxes by score.
@param nms_threshold a threshold used in non maximum suppression.
@param indices the kept indices of bboxes after NMS.
@param top_k keep at most @p top_k picked indices.
@param sigma parameter of Gaussian weighting.
@param method Gaussian or linear.
@see SoftNMSMethod
```

<a id="sym-711785"></a>

## cv::dnn::Model::Model

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1180 · prototype

```
CV_DEPRECATED_EXTERNAL cv::dnn::Model::Model()
```

Реализация для этой записи пока не установлена.

<a id="sym-711786"></a>

## cv::dnn::Model::Model

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1182 · prototype

```
cv::dnn::Model::Model(const Model &)
```

Явное объявление · строки 1182–1182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-711787"></a>

## cv::dnn::Model::Model

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1183 · prototype

```
cv::dnn::Model::Model(Model &&)
```

Явное объявление · строки 1183–1183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-711788"></a>

## cv::dnn::Model::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1184 · prototype

```
Model & cv::dnn::Model::operator =(const Model &)
```

Явное объявление · строки 1184–1184

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-711789"></a>

## cv::dnn::Model::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1185 · prototype

```
Model & cv::dnn::Model::operator =(Model &&)
```

Явное объявление · строки 1185–1185

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-711790"></a>

## cv::dnn::Model::Model

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1193 · prototype

```
CV_WRAP cv::dnn::Model::Model(const String & model,const String & config="")
```

Комментарий исходника

```
@brief Create model from deep learning network represented in one of the supported formats.
An order of @p model and @p config arguments does not matter.
@param[in] model Binary file contains trained weights.
@param[in] config Text file contains network configuration.
```

<a id="sym-711791"></a>

## cv::dnn::Model::Model

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1199 · prototype

```
CV_WRAP cv::dnn::Model::Model(const Net & network)
```

Комментарий исходника

```
@brief Create model from deep learning network.
@param[in] network Net object.
```

<a id="sym-711792"></a>

## cv::dnn::Model::setInputSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1205 · prototype

```
CV_WRAP Model & cv::dnn::Model::setInputSize(const Size & size)
```

Комментарий исходника

```
@brief Set input size for frame.
 @param[in] size New input size.
 @note If shape of the new blob less than 0, then frame size not change.
```

<a id="sym-711793"></a>

## cv::dnn::Model::setInputSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1212 · function

```
CV_WRAP Model & cv::dnn::Model::setInputSize(int width,int height)
```

Границы Ctags · строки 1212–1212

```
1212 Возвращает setInputSize(Size(width, height))
```

<a id="sym-711794"></a>

## cv::dnn::Model::setInputMean

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1217 · prototype

```
CV_WRAP Model & cv::dnn::Model::setInputMean(const Scalar & mean)
```

Комментарий исходника

```
@brief Set mean value for frame.
 @param[in] mean Scalar with mean values which are subtracted from channels.
```

<a id="sym-711795"></a>

## cv::dnn::Model::setInputScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1222 · prototype

```
CV_WRAP Model & cv::dnn::Model::setInputScale(double scale)
```

Комментарий исходника

```
@brief Set scalefactor value for frame.
 @param[in] scale Multiplier for frame values.
```

<a id="sym-711796"></a>

## cv::dnn::Model::setInputCrop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1227 · prototype

```
CV_WRAP Model & cv::dnn::Model::setInputCrop(bool crop)
```

Комментарий исходника

```
@brief Set flag crop for frame.
 @param[in] crop Flag which indicates whether image will be cropped after resize or not.
```

<a id="sym-711797"></a>

## cv::dnn::Model::setInputSwapRB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1232 · prototype

```
CV_WRAP Model & cv::dnn::Model::setInputSwapRB(bool swapRB)
```

Комментарий исходника

```
@brief Set flag swapRB for frame.
 @param[in] swapRB Flag which indicates that swap first and last channels.
```

<a id="sym-711798"></a>

## cv::dnn::Model::setInputParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1242 · prototype

```
CV_WRAP void cv::dnn::Model::setInputParams(double scale=1.0,const Size & size=Size (),const Scalar & mean=Scalar (),bool swapRB=false,bool crop=false)
```

Комментарий исходника

```
@brief Set preprocessing parameters for frame.
 @param[in] size New input size.
 @param[in] mean Scalar with mean values which are subtracted from channels.
 @param[in] scale Multiplier for frame values.
 @param[in] swapRB Flag which indicates that swap first and last channels.
 @param[in] crop Flag which indicates whether image will be cropped after resize or not.
 blob(n, c, y, x) = scale * resize( frame(y, x, c) ) - mean(c) )
```

<a id="sym-711799"></a>

## cv::dnn::Model::predict

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1249 · prototype

```
CV_WRAP void cv::dnn::Model::predict(InputArray frame,OutputArrayOfArrays outs) const
```

Комментарий исходника

```
@brief Given the @p input frame, create input blob, run net and return the output @p blobs.
 @param[in]  frame  The input image.
 @param[out] outs Allocated output blobs, which will store results of the computation.
```

<a id="sym-711800"></a>

## cv::dnn::Model::setPreferableBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1259 · prototype

```
CV_WRAP Model & cv::dnn::Model::setPreferableBackend(dnn::Backend backendId)
```

Комментарий исходника

```
@sa Net::setPreferableBackend
```

<a id="sym-711801"></a>

## cv::dnn::Model::setPreferableTarget

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1261 · prototype

```
CV_WRAP Model & cv::dnn::Model::setPreferableTarget(dnn::Target targetId)
```

Комментарий исходника

```
@sa Net::setPreferableTarget
```

<a id="sym-711802"></a>

## cv::dnn::Model::operator Net&

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1264 · function

```
CV_DEPRECATED_EXTERNAL cv::dnn::Model::operator Net&() const
```

Возвращает результат getNetwork_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1264–1264

```
1264 Возвращает getNetwork_()
```

<a id="sym-711803"></a>

## cv::dnn::Model::getNetwork_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1267 · prototype

```
Net & cv::dnn::Model::getNetwork_() const
```

Комментарий исходника

```
protected: - internal/tests usage only
```

<a id="sym-711804"></a>

## cv::dnn::Model::getNetwork_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1268 · function

```
Net & cv::dnn::Model::getNetwork_()
```

Границы Ctags · строки 1268–1268

```
1268 Возвращает const_cast<const Model*>(this)->getNetwork_()
```

<a id="sym-711805"></a>

## cv::dnn::Model::getImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1271 · function

```
Impl * cv::dnn::Model::getImpl() const
```

Возвращает результат impl.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1271–1271

```
1271 Возвращает impl.get()
```

<a id="sym-711806"></a>

## cv::dnn::Model::getImplRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1272 · function

```
Impl & cv::dnn::Model::getImplRef() const
```

Границы Ctags · строки 1272–1272

```
1272 Вызывает CV_DbgAssert(impl)
1272 Возвращает *impl.get()
```

<a id="sym-711807"></a>

## cv::dnn::ClassificationModel::ClassificationModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1292 · prototype

```
CV_WRAP cv::dnn::ClassificationModel::ClassificationModel(const String & model,const String & config="")
```

Комментарий исходника

```
@brief Create classification model from network represented in one of the supported formats.
An order of @p model and @p config arguments does not matter.
@param[in] model Binary file contains trained weights.
@param[in] config Text file contains network configuration.
```

<a id="sym-711808"></a>

## cv::dnn::ClassificationModel::ClassificationModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1298 · prototype

```
CV_WRAP cv::dnn::ClassificationModel::ClassificationModel(const Net & network)
```

Комментарий исходника

```
@brief Create model from deep learning network.
@param[in] network Net object.
```

<a id="sym-711809"></a>

## cv::dnn::ClassificationModel::classify

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1303 · prototype

```
std::pair<int,float> cv::dnn::ClassificationModel::classify(InputArray frame)
```

Комментарий исходника

```
@brief Given the @p input frame, create input blob, run net and return top-1 prediction.
 @param[in]  frame  The input image.
```

<a id="sym-711810"></a>

## cv::dnn::ClassificationModel::classify

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1306 · prototype

```
CV_WRAP void cv::dnn::ClassificationModel::classify(InputArray frame,CV_OUT int & classId,CV_OUT float & conf)
```

Комментарий исходника

```
@overload
```

<a id="sym-711811"></a>

## cv::dnn::KeypointsModel::KeypointsModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1324 · prototype

```
CV_WRAP cv::dnn::KeypointsModel::KeypointsModel(const String & model,const String & config="")
```

Комментарий исходника

```
@brief Create keypoints model from network represented in one of the supported formats.
An order of @p model and @p config arguments does not matter.
@param[in] model Binary file contains trained weights.
@param[in] config Text file contains network configuration.
```

<a id="sym-711812"></a>

## cv::dnn::KeypointsModel::KeypointsModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1330 · prototype

```
CV_WRAP cv::dnn::KeypointsModel::KeypointsModel(const Net & network)
```

Комментарий исходника

```
@brief Create model from deep learning network.
@param[in] network Net object.
```

<a id="sym-711813"></a>

## cv::dnn::KeypointsModel::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1338 · prototype

```
CV_WRAP std::vector<Point2f> cv::dnn::KeypointsModel::estimate(InputArray frame,float thresh=0.5)
```

Комментарий исходника

```
@brief Given the @p input frame, create input blob, run net
 @param[in]  frame  The input image.
 @param thresh minimum confidence threshold to select a keypoint
 @returns a vector holding the x and y coordinates of each detected keypoint
```

<a id="sym-711814"></a>

## cv::dnn::SegmentationModel::SegmentationModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1356 · prototype

```
CV_WRAP cv::dnn::SegmentationModel::SegmentationModel(const String & model,const String & config="")
```

Комментарий исходника

```
@brief Create segmentation model from network represented in one of the supported formats.
An order of @p model and @p config arguments does not matter.
@param[in] model Binary file contains trained weights.
@param[in] config Text file contains network configuration.
```

<a id="sym-711815"></a>

## cv::dnn::SegmentationModel::SegmentationModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1362 · prototype

```
CV_WRAP cv::dnn::SegmentationModel::SegmentationModel(const Net & network)
```

Комментарий исходника

```
@brief Create model from deep learning network.
@param[in] network Net object.
```

<a id="sym-711816"></a>

## cv::dnn::SegmentationModel::segment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1368 · prototype

```
CV_WRAP void cv::dnn::SegmentationModel::segment(InputArray frame,OutputArray mask)
```

Комментарий исходника

```
@brief Given the @p input frame, create input blob, run net
 @param[in]  frame  The input image.
 @param[out] mask Allocated class prediction for each pixel
```

<a id="sym-711817"></a>

## cv::dnn::DetectionModel::DetectionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1387 · prototype

```
CV_WRAP cv::dnn::DetectionModel::DetectionModel(const String & model,const String & config="")
```

Комментарий исходника

```
@brief Create detection model from network represented in one of the supported formats.
An order of @p model and @p config arguments does not matter.
@param[in] model Binary file contains trained weights.
@param[in] config Text file contains network configuration.
```

<a id="sym-711818"></a>

## cv::dnn::DetectionModel::DetectionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1393 · prototype

```
CV_WRAP cv::dnn::DetectionModel::DetectionModel(const Net & network)
```

Комментарий исходника

```
@brief Create model from deep learning network.
@param[in] network Net object.
```

<a id="sym-711819"></a>

## cv::dnn::DetectionModel::DetectionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1396 · prototype

```
CV_DEPRECATED_EXTERNAL cv::dnn::DetectionModel::DetectionModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-711820"></a>

## cv::dnn::DetectionModel::setNmsAcrossClasses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1404 · prototype

```
CV_WRAP DetectionModel & cv::dnn::DetectionModel::setNmsAcrossClasses(bool value)
```

Комментарий исходника

```
@brief nmsAcrossClasses defaults to false,
such that when non max suppression is used during the detect() function, it will do so per-class.
This function allows you to toggle this behaviour.
@param[in] value The new value for nmsAcrossClasses
```

<a id="sym-711821"></a>

## cv::dnn::DetectionModel::getNmsAcrossClasses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1410 · prototype

```
CV_WRAP bool cv::dnn::DetectionModel::getNmsAcrossClasses()
```

Комментарий исходника

```
@brief Getter for nmsAcrossClasses. This variable defaults to false,
such that when non max suppression is used during the detect() function, it will do so only per-class
```

<a id="sym-711822"></a>

## cv::dnn::DetectionModel::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1420 · prototype

```
CV_WRAP void cv::dnn::DetectionModel::detect(InputArray frame,CV_OUT std::vector<int> & classIds,CV_OUT std::vector<float> & confidences,CV_OUT std::vector<Rect> & boxes,float confThreshold=0.5f,float nmsThreshold=0.0f)
```

Комментарий исходника

```
@brief Given the @p input frame, create input blob, run net and return result detections.
 @param[in]  frame  The input image.
 @param[out] classIds Class indexes in result detection.
 @param[out] confidences A set of corresponding confidences.
 @param[out] boxes A set of bounding boxes.
 @param[in] confThreshold A threshold used to filter boxes by confidences.
 @param[in] nmsThreshold A threshold used in non maximum suppression.
```

<a id="sym-711823"></a>

## cv::dnn::TextRecognitionModel::TextRecognitionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1437 · prototype

```
CV_DEPRECATED_EXTERNAL cv::dnn::TextRecognitionModel::TextRecognitionModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-711824"></a>

## cv::dnn::TextRecognitionModel::TextRecognitionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1444 · prototype

```
CV_WRAP cv::dnn::TextRecognitionModel::TextRecognitionModel(const Net & network)
```

Комментарий исходника

```
@brief Create Text Recognition model from deep learning network
Call setDecodeType() and setVocabulary() after constructor to initialize the decoding method
@param[in] network Net object
```

<a id="sym-711825"></a>

## cv::dnn::TextRecognitionModel::TextRecognitionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1453 · function

```
CV_WRAP cv::dnn::TextRecognitionModel::TextRecognitionModel(const std::string & model,const std::string & config="")
```

AST · строки 1453–1454

```
1454 Инициализирует — : TextRecognitionModel(readNet(model, config))
1454 Пустое тело функции.
```

<a id="sym-711826"></a>

## cv::dnn::TextRecognitionModel::setDecodeType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1463 · prototype

```
CV_WRAP TextRecognitionModel & cv::dnn::TextRecognitionModel::setDecodeType(const std::string & decodeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-711827"></a>

## cv::dnn::TextRecognitionModel::getDecodeType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1470 · prototype

```
CV_WRAP const std::string & cv::dnn::TextRecognitionModel::getDecodeType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711828"></a>

## cv::dnn::TextRecognitionModel::setDecodeOptsCTCPrefixBeamSearch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1479 · prototype

```
CV_WRAP TextRecognitionModel & cv::dnn::TextRecognitionModel::setDecodeOptsCTCPrefixBeamSearch(int beamSize,int vocPruneSize=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-711829"></a>

## cv::dnn::TextRecognitionModel::setVocabulary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1486 · prototype

```
CV_WRAP TextRecognitionModel & cv::dnn::TextRecognitionModel::setVocabulary(const std::vector<std::string> & vocabulary)
```

Реализация для этой записи пока не установлена.

<a id="sym-711830"></a>

## cv::dnn::TextRecognitionModel::getVocabulary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1493 · prototype

```
CV_WRAP const std::vector<std::string> & cv::dnn::TextRecognitionModel::getVocabulary() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711831"></a>

## cv::dnn::TextRecognitionModel::recognize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1501 · prototype

```
CV_WRAP std::string cv::dnn::TextRecognitionModel::recognize(InputArray frame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711832"></a>

## cv::dnn::TextRecognitionModel::recognize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1510 · prototype

```
CV_WRAP void cv::dnn::TextRecognitionModel::recognize(InputArray frame,InputArrayOfArrays roiRects,CV_OUT std::vector<std::string> & results) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711833"></a>

## cv::dnn::TextDetectionModel::TextDetectionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1520 · prototype

```
CV_DEPRECATED_EXTERNAL cv::dnn::TextDetectionModel::TextDetectionModel()
```

Реализация для этой записи пока не установлена.

<a id="sym-711834"></a>

## cv::dnn::TextDetectionModel::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1543 · prototype

```
CV_WRAP void cv::dnn::TextDetectionModel::detect(InputArray frame,CV_OUT std::vector<std::vector<Point>> & detections,CV_OUT std::vector<float> & confidences) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711835"></a>

## cv::dnn::TextDetectionModel::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1551 · prototype

```
CV_WRAP void cv::dnn::TextDetectionModel::detect(InputArray frame,CV_OUT std::vector<std::vector<Point>> & detections) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711836"></a>

## cv::dnn::TextDetectionModel::detectTextRectangles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1569 · prototype

```
CV_WRAP void cv::dnn::TextDetectionModel::detectTextRectangles(InputArray frame,CV_OUT std::vector<cv::RotatedRect> & detections,CV_OUT std::vector<float> & confidences) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711837"></a>

## cv::dnn::TextDetectionModel::detectTextRectangles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1577 · prototype

```
CV_WRAP void cv::dnn::TextDetectionModel::detectTextRectangles(InputArray frame,CV_OUT std::vector<cv::RotatedRect> & detections) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711838"></a>

## cv::dnn::TextDetectionModel_EAST::TextDetectionModel_EAST

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1593 · prototype

```
CV_DEPRECATED_EXTERNAL cv::dnn::TextDetectionModel_EAST::TextDetectionModel_EAST()
```

Реализация для этой записи пока не установлена.

<a id="sym-711839"></a>

## cv::dnn::TextDetectionModel_EAST::TextDetectionModel_EAST

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1599 · prototype

```
CV_WRAP cv::dnn::TextDetectionModel_EAST::TextDetectionModel_EAST(const Net & network)
```

Комментарий исходника

```
@brief Create text detection algorithm from deep learning network
@param[in] network Net object
```

<a id="sym-711840"></a>

## cv::dnn::TextDetectionModel_EAST::TextDetectionModel_EAST

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1608 · function

```
CV_WRAP cv::dnn::TextDetectionModel_EAST::TextDetectionModel_EAST(const std::string & model,const std::string & config="")
```

AST · строки 1608–1609

```
1609 Инициализирует — : TextDetectionModel_EAST(readNet(model, config))
1609 Пустое тело функции.
```

<a id="sym-711841"></a>

## cv::dnn::TextDetectionModel_EAST::setConfidenceThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1616 · prototype

```
CV_WRAP TextDetectionModel_EAST & cv::dnn::TextDetectionModel_EAST::setConfidenceThreshold(float confThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-711842"></a>

## cv::dnn::TextDetectionModel_EAST::getConfidenceThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1622 · prototype

```
CV_WRAP float cv::dnn::TextDetectionModel_EAST::getConfidenceThreshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711843"></a>

## cv::dnn::TextDetectionModel_EAST::setNMSThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1629 · prototype

```
CV_WRAP TextDetectionModel_EAST & cv::dnn::TextDetectionModel_EAST::setNMSThreshold(float nmsThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-711844"></a>

## cv::dnn::TextDetectionModel_EAST::getNMSThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1635 · prototype

```
CV_WRAP float cv::dnn::TextDetectionModel_EAST::getNMSThreshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711845"></a>

## cv::dnn::TextDetectionModel_DB::TextDetectionModel_DB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1654 · prototype

```
CV_DEPRECATED_EXTERNAL cv::dnn::TextDetectionModel_DB::TextDetectionModel_DB()
```

Реализация для этой записи пока не установлена.

<a id="sym-711846"></a>

## cv::dnn::TextDetectionModel_DB::TextDetectionModel_DB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1660 · prototype

```
CV_WRAP cv::dnn::TextDetectionModel_DB::TextDetectionModel_DB(const Net & network)
```

Комментарий исходника

```
@brief Create text detection algorithm from deep learning network.
@param[in] network Net object.
```

<a id="sym-711847"></a>

## cv::dnn::TextDetectionModel_DB::TextDetectionModel_DB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1669 · function

```
CV_WRAP cv::dnn::TextDetectionModel_DB::TextDetectionModel_DB(const std::string & model,const std::string & config="")
```

AST · строки 1669–1670

```
1670 Инициализирует — : TextDetectionModel_DB(readNet(model, config))
1670 Пустое тело функции.
```

<a id="sym-711848"></a>

## cv::dnn::TextDetectionModel_DB::setBinaryThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1672 · prototype

```
CV_WRAP TextDetectionModel_DB & cv::dnn::TextDetectionModel_DB::setBinaryThreshold(float binaryThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-711849"></a>

## cv::dnn::TextDetectionModel_DB::getBinaryThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1673 · prototype

```
CV_WRAP float cv::dnn::TextDetectionModel_DB::getBinaryThreshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711850"></a>

## cv::dnn::TextDetectionModel_DB::setPolygonThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1675 · prototype

```
CV_WRAP TextDetectionModel_DB & cv::dnn::TextDetectionModel_DB::setPolygonThreshold(float polygonThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-711851"></a>

## cv::dnn::TextDetectionModel_DB::getPolygonThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1676 · prototype

```
CV_WRAP float cv::dnn::TextDetectionModel_DB::getPolygonThreshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711852"></a>

## cv::dnn::TextDetectionModel_DB::setUnclipRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1678 · prototype

```
CV_WRAP TextDetectionModel_DB & cv::dnn::TextDetectionModel_DB::setUnclipRatio(double unclipRatio)
```

Реализация для этой записи пока не установлена.

<a id="sym-711853"></a>

## cv::dnn::TextDetectionModel_DB::getUnclipRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1679 · prototype

```
CV_WRAP double cv::dnn::TextDetectionModel_DB::getUnclipRatio() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711854"></a>

## cv::dnn::TextDetectionModel_DB::setMaxCandidates

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1681 · prototype

```
CV_WRAP TextDetectionModel_DB & cv::dnn::TextDetectionModel_DB::setMaxCandidates(int maxCandidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-711855"></a>

## cv::dnn::TextDetectionModel_DB::getMaxCandidates

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.hpp, строка 1682 · prototype

```
CV_WRAP int cv::dnn::TextDetectionModel_DB::getMaxCandidates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-711856"></a>

## cv::dnn::DictValue::arrayInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 52 · function

```
CV__DNN_INLINE_NS_BEGIN DictValue cv::dnn::DictValue::arrayInt(TypeIter begin,int size)
```

AST · строки 52–58

```
54 Объявляет — DictValue res(Param::INT, new AutoBuffer<int64, 1>(size));
55 Цикл — for (int j = 0; j < size; begin++, j++)
56   Записывает в (*res.pi)[j] значение *begin
57 Возвращает res
```

<a id="sym-711857"></a>

## cv::dnn::DictValue::arrayReal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 61 · function

```
DictValue cv::dnn::DictValue::arrayReal(TypeIter begin,int size)
```

AST · строки 61–67

```
63 Объявляет — DictValue res(Param::REAL, new AutoBuffer<double, 1>(size));
64 Цикл — for (int j = 0; j < size; begin++, j++)
65   Записывает в (*res.pd)[j] значение *begin
66 Возвращает res
```

<a id="sym-711858"></a>

## cv::dnn::DictValue::arrayString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 70 · function

```
DictValue cv::dnn::DictValue::arrayString(TypeIter begin,int size)
```

AST · строки 70–76

```
72 Объявляет — DictValue res(Param::STRING, new AutoBuffer<String, 1>(size));
73 Цикл — for (int j = 0; j < size; begin++, j++)
74   Записывает в (*res.ps)[j] значение *begin
75 Возвращает res
```

<a id="sym-711859"></a>

## cv::dnn::DictValue::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 79 · function

```
DictValue cv::dnn::DictValue::get(int idx) const
```

Границы Ctags · строки 79–83

```
81 Вызывает CV_Assert(idx == -1)
82 Возвращает *this
```

<a id="sym-711860"></a>

## cv::dnn::DictValue::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 86 · function

```
int64 cv::dnn::DictValue::get(int idx) const
```

Границы Ctags · строки 86–114

```
88 Вызывает CV_Assert((idx == -1 && size() == 1) || (idx >= 0 && idx < size()))
89 Записывает в idx значение (idx == -1) ? 0 : idx
91 Если (type == Param::INT)
93   Возвращает (*pi)[idx]
95 Иначе
95   Если (type == Param::REAL)
97     Объявляет — double doubleValue = (*pd)[idx];
99     Объявляет — double fracpart, intpart;
100     Записывает в fracpart значение std::modf(doubleValue, &intpart)
101     Вызывает CV_Assert(fracpart == 0.0)
103     Возвращает (int64)doubleValue
105   Иначе
105     Если (type == Param::STRING)
107       Возвращает std::atoi((*ps)[idx].c_str())
109     Иначе
111       Вызывает CV_Assert(isInt() || isReal() || isString())
112       Возвращает 0
```

<a id="sym-711861"></a>

## cv::dnn::DictValue::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 117 · function

```
int cv::dnn::DictValue::get(int idx) const
```

Границы Ctags · строки 117–120

```
119 Возвращает (int)get<int64>(idx)
```

<a id="sym-711862"></a>

## cv::dnn::DictValue::getIntValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 122 · function

```
int cv::dnn::DictValue::getIntValue(int idx) const
```

AST · строки 122–125

```
124 Возвращает (int)get<int64>(idx)
```

<a id="sym-711863"></a>

## cv::dnn::DictValue::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 128 · function

```
unsigned cv::dnn::DictValue::get(int idx) const
```

Границы Ctags · строки 128–131

```
130 Возвращает (unsigned)get<int64>(idx)
```

<a id="sym-711864"></a>

## cv::dnn::DictValue::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 134 · function

```
bool cv::dnn::DictValue::get(int idx) const
```

Границы Ctags · строки 134–137

```
136 Возвращает (get<int64>(idx) != 0)
```

<a id="sym-711865"></a>

## cv::dnn::DictValue::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 140 · function

```
double cv::dnn::DictValue::get(int idx) const
```

Границы Ctags · строки 140–162

```
142 Вызывает CV_Assert((idx == -1 && size() == 1) || (idx >= 0 && idx < size()))
143 Записывает в idx значение (idx == -1) ? 0 : idx
145 Если (type == Param::REAL)
147   Возвращает (*pd)[idx]
149 Иначе
149   Если (type == Param::INT)
151     Возвращает (double)(*pi)[idx]
153   Иначе
153     Если (type == Param::STRING)
155       Возвращает std::atof((*ps)[idx].c_str())
157     Иначе
159       Вызывает CV_Assert(isReal() || isInt() || isString())
160       Возвращает 0
```

<a id="sym-711866"></a>

## cv::dnn::DictValue::getRealValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 164 · function

```
double cv::dnn::DictValue::getRealValue(int idx) const
```

AST · строки 164–167

```
166 Возвращает get<double>(idx)
```

<a id="sym-711867"></a>

## cv::dnn::DictValue::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 170 · function

```
float cv::dnn::DictValue::get(int idx) const
```

Границы Ctags · строки 170–173

```
172 Возвращает (float)get<double>(idx)
```

<a id="sym-711868"></a>

## cv::dnn::DictValue::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 176 · function

```
String cv::dnn::DictValue::get(int idx) const
```

Границы Ctags · строки 176–181

```
178 Вызывает CV_Assert(isString())
179 Вызывает CV_Assert((idx == -1 && ps->size() == 1) || (idx >= 0 && idx < (int)ps->size()))
180 Возвращает (*ps)[(idx == -1) ? 0 : idx]
```

<a id="sym-711869"></a>

## cv::dnn::DictValue::getStringValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 184 · function

```
String cv::dnn::DictValue::getStringValue(int idx) const
```

AST · строки 184–187

```
186 Возвращает get<String>(idx)
```

<a id="sym-711870"></a>

## cv::dnn::DictValue::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 189 · function

```
void cv::dnn::DictValue::release()
```

AST · строки 189–213

```
191 Выбор ветви — switch (type)
193   Ветка Param::INT
194     Операция — delete pi
195     Выходит из ближайшего цикла или switch — break;
196   Ветка Param::STRING
197     Операция — delete ps
198     Выходит из ближайшего цикла или switch — break;
199   Ветка Param::REAL
200     Операция — delete pd
201     Выходит из ближайшего цикла или switch — break;
202   Ветка Param::BOOLEAN
203   Ветка Param::MAT
204   Ветка Param::MAT_VECTOR
205   Ветка Param::ALGORITHM
206   Ветка Param::FLOAT
207   Ветка Param::UNSIGNED_INT
208   Ветка Param::UINT64
209   Ветка Param::UCHAR
210   Ветка Param::SCALAR
211     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-711871"></a>

## cv::dnn::DictValue::~DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 215 · function

```
cv::dnn::DictValue::~DictValue()
```

Передаёт управление release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает release()
```

<a id="sym-711872"></a>

## cv::dnn::DictValue::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 220 · function

```
DictValue & cv::dnn::DictValue::operator =(const DictValue & r)
```

Границы Ctags · строки 220–247

```
222 Если (&r == this)
223   Возвращает *this
225 Если (r.type == Param::INT)
227   Объявляет — AutoBuffer<int64, 1> *tmp = new AutoBuffer<int64, 1>(*r.pi);
228   Вызывает release()
229   Записывает в pi значение tmp
231 Иначе
231   Если (r.type == Param::STRING)
233     Объявляет — AutoBuffer<String, 1> *tmp = new AutoBuffer<String, 1>(*r.ps);
234     Вызывает release()
235     Записывает в ps значение tmp
237   Иначе
237     Если (r.type == Param::REAL)
239       Объявляет — AutoBuffer<double, 1> *tmp = new AutoBuffer<double, 1>(*r.pd);
240       Вызывает release()
241       Записывает в pd значение tmp
244 Записывает в type значение r.type
246 Возвращает *this
```

<a id="sym-711873"></a>

## cv::dnn::DictValue::DictValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 249 · function

```
cv::dnn::DictValue::DictValue(const DictValue & r)
```

AST · строки 249–260

```
250 Инициализирует — : pv(NULL)
252 Записывает в type значение r.type
254 Если (r.type == Param::INT)
255   Записывает в pi значение new AutoBuffer<int64, 1>(*r.pi)
256 Иначе
256   Если (r.type == Param::STRING)
257     Записывает в ps значение new AutoBuffer<String, 1>(*r.ps)
258   Иначе
258     Если (r.type == Param::REAL)
259       Записывает в pd значение new AutoBuffer<double, 1>(*r.pd)
```

<a id="sym-711874"></a>

## cv::dnn::DictValue::isString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 262 · function

```
bool cv::dnn::DictValue::isString() const
```

AST · строки 262–265

```
264 Возвращает (type == Param::STRING)
```

<a id="sym-711875"></a>

## cv::dnn::DictValue::isInt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 267 · function

```
bool cv::dnn::DictValue::isInt() const
```

AST · строки 267–270

```
269 Возвращает (type == Param::INT)
```

<a id="sym-711876"></a>

## cv::dnn::DictValue::isReal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 272 · function

```
bool cv::dnn::DictValue::isReal() const
```

AST · строки 272–275

```
274 Возвращает (type == Param::REAL || type == Param::INT)
```

<a id="sym-711877"></a>

## cv::dnn::DictValue::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 277 · function

```
int cv::dnn::DictValue::size() const
```

AST · строки 277–299

```
279 Выбор ветви — switch (type)
281   Ветка Param::INT
282     Возвращает (int)pi->size()
283   Ветка Param::STRING
284     Возвращает (int)ps->size()
285   Ветка Param::REAL
286     Возвращает (int)pd->size()
287   Ветка Param::BOOLEAN
288   Ветка Param::MAT
289   Ветка Param::MAT_VECTOR
290   Ветка Param::ALGORITHM
291   Ветка Param::FLOAT
292   Ветка Param::UNSIGNED_INT
293   Ветка Param::UINT64
294   Ветка Param::UCHAR
295   Ветка Param::SCALAR
296     Выходит из ближайшего цикла или switch — break;
298 Вызывает CV_Error_(Error::StsInternal, ("Unhandled type (%d)", static_cast<int>(type)))
```

<a id="sym-711878"></a>

## cv::dnn::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 301 · function

```
std::ostream & cv::dnn::operator <<(std::ostream & stream,const DictValue & dictv)
```

Границы Ctags · строки 301–325

```
303 Объявляет — int i;
305 Если (dictv.isInt())
307   Цикл — for (i = 0; i < dictv.size() - 1; i++)
308     Операция — stream << dictv.get<int64>(i) << ", "
309   Операция — stream << dictv.get<int64>(i)
311 Иначе
311   Если (dictv.isReal())
313     Цикл — for (i = 0; i < dictv.size() - 1; i++)
314       Операция — stream << dictv.get<double>(i) << ", "
315     Операция — stream << dictv.get<double>(i)
317   Иначе
317     Если (dictv.isString())
319       Цикл — for (i = 0; i < dictv.size() - 1; i++)
320         Операция — stream << "\"" << dictv.get<String>(i) << "\", "
321       Операция — stream << dictv.get<String>(i)
324 Возвращает stream
```

<a id="sym-711879"></a>

## cv::dnn::Dict::has

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 329 · function

```
bool cv::dnn::Dict::has(const String & key) const
```

AST · строки 329–332

```
331 Возвращает dict.count(key) != 0
```

<a id="sym-711880"></a>

## cv::dnn::Dict::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 334 · function

```
DictValue * cv::dnn::Dict::ptr(const String & key)
```

AST · строки 334–338

```
336 Объявляет — _Dict::iterator i = dict.find(key);
337 Возвращает (i == dict.end()) ? NULL : &i->second
```

<a id="sym-711881"></a>

## cv::dnn::Dict::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 340 · function

```
const DictValue * cv::dnn::Dict::ptr(const String & key) const
```

AST · строки 340–344

```
342 Объявляет — _Dict::const_iterator i = dict.find(key);
343 Возвращает (i == dict.end()) ? NULL : &i->second
```

<a id="sym-711882"></a>

## cv::dnn::Dict::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 346 · function

```
const DictValue & cv::dnn::Dict::get(const String & key) const
```

Границы Ctags · строки 346–352

```
348 Объявляет — _Dict::const_iterator i = dict.find(key);
349 Если (i == dict.end())
350   Вызывает CV_Error(Error::StsObjectNotFound, "Required argument \"" + key + "\" not found into dictionary")
351 Возвращает i->second
```

<a id="sym-711883"></a>

## cv::dnn::Dict::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 355 · function

```
T cv::dnn::Dict::get(const String & key) const
```

AST · строки 355–358

```
357 Возвращает this->get(key).get<T>()
```

<a id="sym-711884"></a>

## cv::dnn::Dict::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 361 · function

```
T cv::dnn::Dict::get(const String & key,const T & defaultValue) const
```

AST · строки 361–369

```
363 Объявляет — _Dict::const_iterator i = dict.find(key);
365 Если (i != dict.end())
366   Возвращает i->second.get<T>()
367 Иначе
368   Возвращает defaultValue
```

<a id="sym-711885"></a>

## cv::dnn::Dict::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 372 · function

```
const T & cv::dnn::Dict::set(const String & key,const T & value)
```

Границы Ctags · строки 372–382

```
374 Объявляет — _Dict::iterator i = dict.find(key);
376 Если (i != dict.end())
377   Записывает в i->second значение DictValue(value)
378 Иначе
379   Вызывает dict.insert(std::make_pair(key, DictValue(value)))
381 Возвращает value
```

<a id="sym-711886"></a>

## cv::dnn::Dict::erase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 384 · function

```
void cv::dnn::Dict::erase(const String & key)
```

Передаёт управление dict.erase с аргументами key. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает dict.erase(key)
```

<a id="sym-711887"></a>

## cv::dnn::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 389 · function

```
std::ostream & cv::dnn::operator <<(std::ostream & stream,const Dict & dict)
```

Границы Ctags · строки 389–396

```
391 Объявляет — Dict::_Dict::const_iterator it;
392 Цикл — for (it = dict.dict.begin(); it != dict.dict.end(); it++)
393   Операция — stream << it->first << " : " << it->second << "\n"
395 Возвращает stream
```

<a id="sym-711888"></a>

## cv::dnn::Dict::begin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 398 · function

```
std::map<String,DictValue>::const_iterator cv::dnn::Dict::begin() const
```

Возвращает результат dict.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает dict.begin()
```

<a id="sym-711889"></a>

## cv::dnn::Dict::end

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/dnn.inl.hpp, строка 403 · function

```
std::map<String,DictValue>::const_iterator cv::dnn::Dict::end() const
```

Возвращает результат dict.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает dict.end()
```

<a id="sym-711890"></a>

## cv::dnn::details::_layerDynamicRegisterer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/layer.details.hpp, строка 51 · function

```
Ptr<Layer> cv::dnn::details::_layerDynamicRegisterer(LayerParams & params)
```

AST · строки 51–54

```
53 Возвращает Ptr<Layer>(LayerClass::create(params))
```

<a id="sym-711891"></a>

## cv::dnn::details::_LayerStaticRegisterer::_LayerStaticRegisterer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/layer.details.hpp, строка 62 · function

```
cv::dnn::details::_LayerStaticRegisterer::_LayerStaticRegisterer(const String & layerType,LayerFactory::Constructor layerConstructor)
```

AST · строки 62–66

```
64 Записывает в this->type значение layerType
65 Вызывает LayerFactory::registerLayer(layerType, layerConstructor)
```

<a id="sym-711892"></a>

## cv::dnn::details::_LayerStaticRegisterer::~_LayerStaticRegisterer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/layer.details.hpp, строка 68 · function

```
cv::dnn::details::_LayerStaticRegisterer::~_LayerStaticRegisterer()
```

Передаёт управление LayerFactory::unregisterLayer с аргументами type. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает LayerFactory::unregisterLayer(type)
```

<a id="sym-711893"></a>

## cv::dnn::LayerFactory::registerLayer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/layer.hpp, строка 64 · prototype

```
void cv::dnn::LayerFactory::registerLayer(const String & type,Constructor constructor)
```

Комментарий исходника

```
! Registers the layer class with typename @p type and specified @p constructor. Thread-safe.
```

<a id="sym-711894"></a>

## cv::dnn::LayerFactory::unregisterLayer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/layer.hpp, строка 67 · prototype

```
void cv::dnn::LayerFactory::unregisterLayer(const String & type)
```

Комментарий исходника

```
! Unregisters registered layer with specified type name. Thread-safe.
```

<a id="sym-711895"></a>

## cv::dnn::LayerFactory::createLayerInstance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/layer.hpp, строка 74 · prototype

```
Ptr<Layer> cv::dnn::LayerFactory::createLayerInstance(const String & type,LayerParams & params)
```

Комментарий исходника

```
@brief Creates instance of registered layer.
 @param type type name of creating layer.
 @param params parameters which will be used for layer initialization.
 @note Thread-safe.
```

<a id="sym-711896"></a>

## cv::dnn::LayerFactory::LayerFactory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/layer.hpp, строка 77 · prototype

```
cv::dnn::LayerFactory::LayerFactory()
```

Вхождение вызова · строки 77–77

```
77 В теле другой функции вызывается LayerFactory(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-711897"></a>

## cv::dnn::_Range::_Range

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 59 · function

```
cv::dnn::_Range::_Range(const Range & r)
```

AST · строки 59–59

```
59 Инициализирует — : cv::Range(r)
59 Пустое тело функции.
```

<a id="sym-711898"></a>

## cv::dnn::_Range::_Range

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 60 · function

```
cv::dnn::_Range::_Range(int start_,int size_=1)
```

AST · строки 60–60

```
60 Инициализирует — : cv::Range(start_, start_ + size_)
60 Пустое тело функции.
```

<a id="sym-711899"></a>

## cv::dnn::slice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 63 · function

```
Mat cv::dnn::slice(const Mat & m,const _Range & r0)
```

AST · строки 63–70

```
65 Объявляет — Range ranges[CV_MAX_DIM];
66 Цикл — for (int i = 1; i < m.dims; i++)
67   Записывает в ranges[i] значение Range::all()
68 Записывает в ranges[0] значение r0
69 Возвращает m(&ranges[0])
```

<a id="sym-711900"></a>

## cv::dnn::slice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 72 · function

```
Mat cv::dnn::slice(const Mat & m,const _Range & r0,const _Range & r1)
```

AST · строки 72–81

```
74 Вызывает CV_Assert(m.dims >= 2)
75 Объявляет — Range ranges[CV_MAX_DIM];
76 Цикл — for (int i = 2; i < m.dims; i++)
77   Записывает в ranges[i] значение Range::all()
78 Записывает в ranges[0] значение r0
79 Записывает в ranges[1] значение r1
80 Возвращает m(&ranges[0])
```

<a id="sym-711901"></a>

## cv::dnn::slice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 83 · function

```
Mat cv::dnn::slice(const Mat & m,const _Range & r0,const _Range & r1,const _Range & r2)
```

AST · строки 83–93

```
85 Вызывает CV_Assert(m.dims >= 3)
86 Объявляет — Range ranges[CV_MAX_DIM];
87 Цикл — for (int i = 3; i < m.dims; i++)
88   Записывает в ranges[i] значение Range::all()
89 Записывает в ranges[0] значение r0
90 Записывает в ranges[1] значение r1
91 Записывает в ranges[2] значение r2
92 Возвращает m(&ranges[0])
```

<a id="sym-711902"></a>

## cv::dnn::slice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 95 · function

```
Mat cv::dnn::slice(const Mat & m,const _Range & r0,const _Range & r1,const _Range & r2,const _Range & r3)
```

AST · строки 95–106

```
97 Вызывает CV_Assert(m.dims >= 4)
98 Объявляет — Range ranges[CV_MAX_DIM];
99 Цикл — for (int i = 4; i < m.dims; i++)
100   Записывает в ranges[i] значение Range::all()
101 Записывает в ranges[0] значение r0
102 Записывает в ranges[1] значение r1
103 Записывает в ranges[2] значение r2
104 Записывает в ranges[3] значение r3
105 Возвращает m(&ranges[0])
```

<a id="sym-711903"></a>

## cv::dnn::getPlane

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 108 · function

```
Mat cv::dnn::getPlane(const Mat & m,int n,int cn)
```

AST · строки 108–117

```
110 Вызывает CV_Assert(m.dims > 2)
111 Объявляет — int sz[CV_MAX_DIM];
112 Цикл — for(int i = 2; i < m.dims; i++)
114   Записывает в sz[i-2] значение m.size.p[i]
116 Возвращает Mat(m.dims - 2, sz, m.type(), (void*)m.ptr<float>(n, cn))
```

<a id="sym-711904"></a>

## cv::dnn::shape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 119 · function

```
MatShape cv::dnn::shape(const int * dims,const int n)
```

AST · строки 119–124

```
121 Объявляет — MatShape shape;
122 Вызывает shape.assign(dims, dims + n)
123 Возвращает shape
```

<a id="sym-711905"></a>

## cv::dnn::shape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 126 · function

```
MatShape cv::dnn::shape(const Mat & mat)
```

Возвращает результат shape с аргументами mat.size.p, mat.dims. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает shape(mat.size.p, mat.dims)
```

<a id="sym-711906"></a>

## cv::dnn::shape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 131 · function

```
MatShape cv::dnn::shape(const MatSize & sz)
```

AST · строки 131–134

```
133 Возвращает shape(sz.p, sz.dims())
```

<a id="sym-711907"></a>

## cv::dnn::shape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 136 · function

```
MatShape cv::dnn::shape(const UMat & mat)
```

Возвращает результат shape с аргументами mat.size.p, mat.dims. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает shape(mat.size.p, mat.dims)
```

<a id="sym-711908"></a>

## cv::dnn::__anon03866e5c0111::is_neg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 151 · function

```
bool cv::dnn::__anon03866e5c0111::is_neg(int i)
```

Результат определяет оператор < для левого операнда i и правого операнда 0.

AST · строки 151–151

```
151 Возвращает i < 0
```

<a id="sym-711909"></a>

## cv::dnn::shape

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 153 · function

```
MatShape cv::dnn::shape(int a0,int a1=-1,int a2=-1,int a3=-1)
```

AST · строки 153–159

```
155 Объявляет — int dims[] = {a0, a1, a2, a3};
156 Объявляет — MatShape s = shape(dims, 4);
157 Вызывает s.erase(std::remove_if(s.begin(), s.end(), is_neg), s.end())
158 Возвращает s
```

<a id="sym-711910"></a>

## cv::dnn::total

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 161 · function

```
int cv::dnn::total(const MatShape & shape,int start=-1,int end=-1)
```

AST · строки 161–177

```
163 Если (start == -1)
163   Записывает в start значение 0
164 Если (end == -1)
164   Записывает в end значение (int)shape.size()
166 Если (shape.empty())
167   Возвращает 0
169 Объявляет — int elems = 1;
170 Вызывает CV_Assert(start <= (int)shape.size() && end <= (int)shape.size() && start <= end)
172 Цикл — for(int i = start; i < end; i++)
174   Обновляет elems операцией *= с shape[i]
176 Возвращает elems
```

<a id="sym-711911"></a>

## cv::dnn::concat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 179 · function

```
MatShape cv::dnn::concat(const MatShape & a,const MatShape & b)
```

AST · строки 179–185

```
181 Объявляет — MatShape c = a;
182 Вызывает c.insert(c.end(), b.begin(), b.end())
184 Возвращает c
```

<a id="sym-711912"></a>

## cv::dnn::toString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 187 · function

```
std::string cv::dnn::toString(const MatShape & shape,const String & name="")
```

AST · строки 187–197

```
189 Объявляет — std::ostringstream ss;
190 Если (!name.empty())
191   Операция — ss << name << ' '
192 Операция — ss << '['
193 Цикл — for(size_t i = 0, n = shape.size(); i < n; ++i)
194   Операция — ss << ' ' << shape[i]
195 Операция — ss << " ]"
196 Возвращает ss.str()
```

<a id="sym-711913"></a>

## cv::dnn::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 198 · function

```
void cv::dnn::print(const MatShape & shape,const String & name="")
```

AST · строки 198–201

```
200 Операция — std::cout << toString(shape, name) << std::endl
```

<a id="sym-711914"></a>

## cv::dnn::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 202 · function

```
std::ostream & cv::dnn::operator <<(std::ostream & out,const MatShape & shape)
```

Границы Ctags · строки 202–206

```
204 Операция — out << toString(shape)
205 Возвращает out
```

<a id="sym-711915"></a>

## cv::dnn::normalize_axis

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 210 · function

```
int cv::dnn::normalize_axis(int axis,int dims)
```

AST · строки 210–216

```
212 Вызывает CV_Check(axis, axis >= -dims && axis < dims, "")
213 Записывает в axis значение (axis < 0) ? (dims + axis) : axis
214 Вызывает CV_DbgCheck(axis, axis >= 0 && axis < dims, "")
215 Возвращает axis
```

<a id="sym-711916"></a>

## cv::dnn::normalize_axis

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 219 · function

```
int cv::dnn::normalize_axis(int axis,const MatShape & shape)
```

AST · строки 219–222

```
221 Возвращает normalize_axis(axis, (int)shape.size())
```

<a id="sym-711917"></a>

## cv::dnn::normalize_axis_range

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 225 · function

```
Range cv::dnn::normalize_axis_range(const Range & r,int axisSize)
```

AST · строки 225–236

```
227 Если (r == Range::all())
228   Возвращает Range(0, axisSize)
229 Вызывает CV_CheckGE(r.start, 0, "")
230 Объявляет — Range clamped(r.start, r.end > 0 ? std::min(r.end, axisSize) : axisSize + r.end + 1);
232 Вызывает CV_DbgCheckGE(clamped.start, 0, "")
233 Вызывает CV_CheckLT(clamped.start, clamped.end, "")
234 Вызывает CV_CheckLE(clamped.end, axisSize, "")
235 Возвращает clamped
```

<a id="sym-711918"></a>

## cv::dnn::isAllOnes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/shape_utils.hpp, строка 239 · function

```
bool cv::dnn::isAllOnes(const MatShape & inputShape,int startPos,int endPos)
```

AST · строки 239–254

```
241 Вызывает CV_Assert(!inputShape.empty())
243 Вызывает CV_CheckGE((int) inputShape.size(), startPos, "")
244 Вызывает CV_CheckGE(startPos, 0, "")
245 Вызывает CV_CheckLE(startPos, endPos, "")
246 Вызывает CV_CheckLE((size_t)endPos, inputShape.size(), "")
248 Цикл — for (size_t i = startPos; i < endPos; i++)
250   Если (inputShape[i] != 1)
251     Возвращает false
253 Возвращает true
```

<a id="sym-711919"></a>

## cv::dnn::skipModelImport

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/utils/debug_utils.hpp, строка 19 · prototype

```
CV__DNN_INLINE_NS_BEGIN CV_EXPORTS void cv::dnn::skipModelImport(bool skip)
```

Комментарий исходника

```
@brief Skip model import after diagnostic run in readNet() functions.
@param[in] skip Indicates whether to skip the import.

This is an internal OpenCV function not intended for users.
```

<a id="sym-711920"></a>

## cv::dnn::getInferenceEngineBackendType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/utils/inference_engine.hpp, строка 27 · prototype

```
CV__DNN_INLINE_NS_BEGIN CV_EXPORTS_W cv::String cv::dnn::getInferenceEngineBackendType()
```

Комментарий исходника

```
@brief Returns Inference Engine internal backend API.

See values of `CV_DNN_BACKEND_INFERENCE_ENGINE_*` macros.

Default value is controlled through `OPENCV_DNN_BACKEND_INFERENCE_ENGINE_TYPE` runtime parameter (environment variable).
```

<a id="sym-711921"></a>

## cv::dnn::setInferenceEngineBackendType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/utils/inference_engine.hpp, строка 35 · prototype

```
CV_EXPORTS_W cv::String cv::dnn::setInferenceEngineBackendType(const cv::String & newBackendType)
```

Комментарий исходника

```
@brief Specify Inference Engine internal backend API.

See values of `CV_DNN_BACKEND_INFERENCE_ENGINE_*` macros.

@returns previous value of internal backend API
```

<a id="sym-711922"></a>

## cv::dnn::resetMyriadDevice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/utils/inference_engine.hpp, строка 43 · prototype

```
CV_EXPORTS_W void cv::dnn::resetMyriadDevice()
```

Комментарий исходника

```
@brief Release a Myriad device (binded by OpenCV).

Single Myriad device cannot be shared across multiple processes which uses
Inference Engine's Myriad plugin.
```

<a id="sym-711923"></a>

## cv::dnn::getInferenceEngineVPUType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/utils/inference_engine.hpp, строка 60 · prototype

```
CV_EXPORTS_W cv::String cv::dnn::getInferenceEngineVPUType()
```

Комментарий исходника

```
@brief Returns Inference Engine VPU type.

See values of `CV_DNN_INFERENCE_ENGINE_VPU_TYPE_*` macros.
```

<a id="sym-711924"></a>

## cv::dnn::getInferenceEngineCPUType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/utils/inference_engine.hpp, строка 66 · prototype

```
CV_EXPORTS_W cv::String cv::dnn::getInferenceEngineCPUType()
```

Комментарий исходника

```
@brief Returns Inference Engine CPU type.

Specify OpenVINO plugin: CPU or ARM.
```

<a id="sym-711925"></a>

## cv::dnn::releaseHDDLPlugin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn/utils/inference_engine.hpp, строка 70 · prototype

```
CV_EXPORTS_W void cv::dnn::releaseHDDLPlugin()
```

Комментарий исходника

```
@brief Release a HDDL plugin.
```

<a id="sym-711926"></a>

## cv::dnn_superres::DnnSuperResImpl::reconstruct_YCrCb

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 52 · prototype

```
void cv::dnn_superres::DnnSuperResImpl::reconstruct_YCrCb(InputArray inpImg,InputArray origImg,OutputArray outpImg,int scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-711927"></a>

## cv::dnn_superres::DnnSuperResImpl::preprocess_YCrCb

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 54 · prototype

```
void cv::dnn_superres::DnnSuperResImpl::preprocess_YCrCb(InputArray inpImg,OutputArray outpImg)
```

Реализация для этой записи пока не установлена.

<a id="sym-711928"></a>

## cv::dnn_superres::DnnSuperResImpl::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 60 · prototype

```
CV_WRAP Ptr<DnnSuperResImpl> cv::dnn_superres::DnnSuperResImpl::create()
```

Комментарий исходника

```
@brief Empty constructor for python
```

<a id="sym-711929"></a>

## cv::dnn_superres::DnnSuperResImpl::DnnSuperResImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 64 · prototype

```
cv::dnn_superres::DnnSuperResImpl::DnnSuperResImpl()
```

Комментарий исходника

```
/** @brief Empty constructor
*/
```

<a id="sym-711930"></a>

## cv::dnn_superres::DnnSuperResImpl::DnnSuperResImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 74 · prototype

```
cv::dnn_superres::DnnSuperResImpl::DnnSuperResImpl(const String & algo,int scale)
```

Комментарий исходника

```
@brief Constructor which immediately sets the desired model
@param algo String containing one of the desired models:
- __edsr__
- __espcn__
- __fsrcnn__
- __lapsrn__
@param scale Integer specifying the upscale factor
```

<a id="sym-711931"></a>

## cv::dnn_superres::DnnSuperResImpl::readModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 79 · prototype

```
CV_WRAP void cv::dnn_superres::DnnSuperResImpl::readModel(const String & path)
```

Комментарий исходника

```
@brief Read the model from the given path
@param path Path to the model file.
```

<a id="sym-711932"></a>

## cv::dnn_superres::DnnSuperResImpl::readModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 85 · prototype

```
void cv::dnn_superres::DnnSuperResImpl::readModel(const String & weights,const String & definition)
```

Комментарий исходника

```
@brief Read the model from the given path
@param weights Path to the model weights file.
@param definition Path to the model definition file.
```

<a id="sym-711933"></a>

## cv::dnn_superres::DnnSuperResImpl::setModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 95 · prototype

```
CV_WRAP void cv::dnn_superres::DnnSuperResImpl::setModel(const String & algo,int scale)
```

Комментарий исходника

```
@brief Set desired model
@param algo String containing one of the desired models:
- __edsr__
- __espcn__
- __fsrcnn__
- __lapsrn__
@param scale Integer specifying the upscale factor
```

<a id="sym-711934"></a>

## cv::dnn_superres::DnnSuperResImpl::setPreferableBackend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 99 · prototype

```
CV_WRAP void cv::dnn_superres::DnnSuperResImpl::setPreferableBackend(int backendId)
```

Комментарий исходника

```
@brief Set computation backend
```

<a id="sym-711935"></a>

## cv::dnn_superres::DnnSuperResImpl::setPreferableTarget

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 103 · prototype

```
CV_WRAP void cv::dnn_superres::DnnSuperResImpl::setPreferableTarget(int targetId)
```

Комментарий исходника

```
@brief Set computation target
```

<a id="sym-711936"></a>

## cv::dnn_superres::DnnSuperResImpl::upsample

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 109 · prototype

```
CV_WRAP void cv::dnn_superres::DnnSuperResImpl::upsample(InputArray img,OutputArray result)
```

Комментарий исходника

```
@brief Upsample via neural network
@param img Image to upscale
@param result Destination upscaled image
```

<a id="sym-711937"></a>

## cv::dnn_superres::DnnSuperResImpl::upsampleMultioutput

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 117 · prototype

```
CV_WRAP void cv::dnn_superres::DnnSuperResImpl::upsampleMultioutput(InputArray img,std::vector<Mat> & imgs_new,const std::vector<int> & scale_factors,const std::vector<String> & node_names)
```

Комментарий исходника

```
@brief Upsample via neural network of multiple outputs
@param img Image to upscale
@param imgs_new Destination upscaled images
@param scale_factors Scaling factors of the output nodes
@param node_names Names of the output nodes in the neural network
```

<a id="sym-711938"></a>

## cv::dnn_superres::DnnSuperResImpl::getScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 122 · prototype

```
CV_WRAP int cv::dnn_superres::DnnSuperResImpl::getScale()
```

Комментарий исходника

```
@brief Returns the scale factor of the model:
@return Current scale factor.
```

<a id="sym-711939"></a>

## cv::dnn_superres::DnnSuperResImpl::getAlgorithm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dnn_superres.hpp, строка 127 · prototype

```
CV_WRAP String cv::dnn_superres::DnnSuperResImpl::getAlgorithm()
```

Комментарий исходника

```
@brief Returns the scale factor of the model:
@return Current algorithm.
```

<a id="sym-711940"></a>

## cv::dpm::DPMDetector::ObjectDetection::ObjectDetection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dpm.hpp, строка 110 · prototype

```
cv::dpm::DPMDetector::ObjectDetection::ObjectDetection()
```

Вхождение вызова · строки 110–110

```
110 В теле другой функции вызывается ObjectDetection(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-711941"></a>

## cv::dpm::DPMDetector::ObjectDetection::ObjectDetection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dpm.hpp, строка 111 · prototype

```
cv::dpm::DPMDetector::ObjectDetection::ObjectDetection(const Rect & rect,float score,int classID=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-711942"></a>

## cv::dpm::DPMDetector::isEmpty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dpm.hpp, строка 117 · prototype

```
bool cv::dpm::DPMDetector::isEmpty() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711943"></a>

## cv::dpm::DPMDetector::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dpm.hpp, строка 124 · prototype

```
void cv::dpm::DPMDetector::detect(cv::Mat & image,CV_OUT std::vector<ObjectDetection> & objects)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711944"></a>

## cv::dpm::DPMDetector::getClassNames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dpm.hpp, строка 129 · prototype

```
std::vector<std::string> const & cv::dpm::DPMDetector::getClassNames() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711945"></a>

## cv::dpm::DPMDetector::getClassCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dpm.hpp, строка 133 · prototype

```
size_t cv::dpm::DPMDetector::getClassCount() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711946"></a>

## cv::dpm::DPMDetector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dpm.hpp, строка 142 · prototype

```
cv::Ptr<DPMDetector> cv::dpm::DPMDetector::create(std::vector<std::string> const & filenames,std::vector<std::string> const & classNames=std::vector<std::string> ())
```

Комментарий исходника

```
@brief Load the trained models from given .xml files and return cv::Ptr\<DPMDetector\>.
@param filenames A set of filenames storing the trained detectors (models). Each file contains one
model. See examples of such files here `/opencv_extra/testdata/cv/dpm/VOC2007_Cascade/`.
@param classNames A set of trained models names. If it's empty then the name of each model will be
constructed from the name of file containing the model. E.g. the model stored in
"/home/user/cat.xml" will get the name "cat".
```

<a id="sym-711947"></a>

## cv::dpm::DPMDetector::~DPMDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/dpm.hpp, строка 145 · function

```
cv::dpm::DPMDetector::~DPMDetector()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-711948"></a>

## cv::face::FaceRecognizer::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 209 · prototype

```
CV_WRAP void cv::face::FaceRecognizer::train(InputArrayOfArrays src,InputArray labels)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711949"></a>

## cv::face::FaceRecognizer::update

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 258 · prototype

```
CV_WRAP void cv::face::FaceRecognizer::update(InputArrayOfArrays src,InputArray labels)
```

Комментарий исходника

```
@brief Updates a FaceRecognizer with given data and associated labels.

@param src The training images, that means the faces you want to learn. The data has to be given
as a vector\<Mat\>.
@param labels The labels corresponding to the images have to be given either as a vector\<int\> or
a Mat of type CV_32SC1.

This method updates a (probably trained) FaceRecognizer, but only if the algorithm supports it. The
Local Binary Patterns Histograms (LBPH) recognizer (see createLBPHFaceRecognizer) can be updated.
For the Eigenfaces and Fisherfaces method, this is algorithmically not possible and you have to
re-estimate the model with FaceRecognizer::train. In any case, a call to train empties the existing
model and learns a new model, while update does not delete any model data.

@code
// Create a new LBPH model (it can be updated) and use the default parameters,
// this is the most common usage of this specific FaceRecognizer:
//
Ptr<FaceRecognizer> model =  LBPHFaceRecognizer::create();
// This is the common interface to train all of the available cv::FaceRecognizer
// implementations:
//
model->train(images, labels);
// Some containers to hold new image:
vector<Mat> newImages;
vector<int> newLabels;
// You should add some images to the containers:
//
// ...
//
// Now updating the model is as easy as calling:
model->update(newImages,newLabels);
// This will preserve the old model data and extend the existing model
// with the new features extracted from newImages!
@endcode

Calling update on an Eigenfaces model (see EigenFaceRecognizer::create), which doesn't support
updating, will throw an error similar to:

@code
OpenCV Error: The function/feature is not implemented (This FaceRecognizer (FaceRecognizer.Eigenfaces) does not support updating, you have to use FaceRecognizer::train to update it.) in update, file /home/philipp/git/opencv/modules/contrib/src/facerec.cpp, line 305
terminate called after throwing an instance of 'cv::Exception'
@endcode

@note The FaceRecognizer does not store your training images, because this would be very
memory intense and it's not the responsibility of te FaceRecognizer to do so. The caller is
responsible for maintaining the dataset, he want to work with.
```

<a id="sym-711950"></a>

## cv::face::FaceRecognizer::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 261 · prototype

```
cv::face::FaceRecognizer::CV_WRAP_AS(predict_label)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@overload
```

<a id="sym-711951"></a>

## cv::face::FaceRecognizer::predict

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 299 · prototype

```
CV_WRAP void cv::face::FaceRecognizer::predict(InputArray src,CV_OUT int & label,CV_OUT double & confidence) const
```

Комментарий исходника

```
@brief Predicts a label and associated confidence (e.g. distance) for a given input image.

@param src Sample image to get a prediction from.
@param label The predicted label for the given image.
@param confidence Associated confidence (e.g. distance) for the predicted label.

The suffix const means that prediction does not affect the internal model state, so the method can
be safely called from within different threads.

The following example shows how to get a prediction from a trained model:

@code
using namespace cv;
// Do your initialization here (create the cv::FaceRecognizer model) ...
// ...
// Read in a sample image:
Mat img = imread("person1/3.jpg", IMREAD_GRAYSCALE);
// And get a prediction from the cv::FaceRecognizer:
int predicted = model->predict(img);
@endcode

Or to get a prediction and the associated confidence (e.g. distance):

@code
using namespace cv;
// Do your initialization here (create the cv::FaceRecognizer model) ...
// ...
Mat img = imread("person1/3.jpg", IMREAD_GRAYSCALE);
// Some variables for the predicted label and associated confidence (e.g. distance):
int predicted_label = -1;
double predicted_confidence = 0.0;
// Get the prediction and associated confidence from the model
model->predict(img, predicted_label, predicted_confidence);
@endcode
```

<a id="sym-711952"></a>

## cv::face::FaceRecognizer::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 309 · prototype

```
cv::face::FaceRecognizer::CV_WRAP_AS(predict_collect)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@brief - if implemented - send all result of prediction to collector that can be used for somehow custom result handling
@param src Sample image to get a prediction from.
@param collector User-defined collector object that accepts all results

To implement this method u just have to do same internal cycle as in predict(InputArray src, CV_OUT int &label, CV_OUT double &confidence) but
not try to get "best@ result, just resend it to caller side with given collector
```

<a id="sym-711953"></a>

## cv::face::FaceRecognizer::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 323 · prototype

```
CV_WRAP void cv::face::FaceRecognizer::write(const String & filename) const
```

Комментарий исходника

```
@brief Saves a FaceRecognizer and its model state.

Saves this model to a given filename, either as XML or YAML.
@param filename The filename to store this FaceRecognizer to (either XML/YAML).

Every FaceRecognizer overwrites FaceRecognizer::save(FileStorage& fs) to save the internal model
state. FaceRecognizer::save(const String& filename) saves the state of a model to the given
filename.

The suffix const means that prediction does not affect the internal model state, so the method can
be safely called from within different threads.
```

<a id="sym-711954"></a>

## cv::face::FaceRecognizer::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 332 · prototype

```
CV_WRAP void cv::face::FaceRecognizer::read(const String & filename)
```

Комментарий исходника

```
@brief Loads a FaceRecognizer and its model state.

Loads a persisted model and state from a given XML or YAML file . Every FaceRecognizer has to
overwrite FaceRecognizer::load(FileStorage& fs) to enable loading the model state.
FaceRecognizer::load(FileStorage& fs) in turn gets called by
FaceRecognizer::load(const String& filename), to ease saving a model.
```

<a id="sym-711955"></a>

## cv::face::FaceRecognizer::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 338 · prototype

```
void cv::face::FaceRecognizer::write(FileStorage & fs) const
```

Комментарий исходника

```
@overload
Saves this model to a given FileStorage.
@param fs The FileStorage to store this FaceRecognizer to.
```

<a id="sym-711956"></a>

## cv::face::FaceRecognizer::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 341 · prototype

```
void cv::face::FaceRecognizer::read(const FileNode & fn)
```

Комментарий исходника

```
@overload
```

<a id="sym-711957"></a>

## cv::face::FaceRecognizer::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 344 · prototype

```
bool cv::face::FaceRecognizer::empty() const
```

Комментарий исходника

```
@overload
```

<a id="sym-711958"></a>

## cv::face::FaceRecognizer::setLabelInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 350 · prototype

```
CV_WRAP void cv::face::FaceRecognizer::setLabelInfo(int label,const String & strInfo)
```

Комментарий исходника

```
@brief Sets string info for the specified model's label.

The string info is replaced by the provided value if it was set before for the specified label.
```

<a id="sym-711959"></a>

## cv::face::FaceRecognizer::getLabelInfo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 357 · prototype

```
CV_WRAP String cv::face::FaceRecognizer::getLabelInfo(int label) const
```

Комментарий исходника

```
@brief Gets string information by label.

If an unknown label id is provided or there is no label information associated with the specified
label id the method returns an empty string.
```

<a id="sym-711960"></a>

## cv::face::FaceRecognizer::getLabelsByString

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 364 · prototype

```
CV_WRAP std::vector<int> cv::face::FaceRecognizer::getLabelsByString(const String & str) const
```

Комментарий исходника

```
@brief Gets vector of labels by string.

The function searches for the labels containing the specified sub-string in the associated string
info.
```

<a id="sym-711961"></a>

## cv::face::FaceRecognizer::getThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 366 · prototype

```
double cv::face::FaceRecognizer::getThreshold() const
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711962"></a>

## cv::face::FaceRecognizer::setThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face.hpp, строка 368 · prototype

```
void cv::face::FaceRecognizer::setThreshold(double val)
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711963"></a>

## cv::face::BIF::getNumBands

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/bif.hpp, строка 60 · prototype

```
CV_WRAP int cv::face::BIF::getNumBands() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711964"></a>

## cv::face::BIF::getNumRotations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/bif.hpp, строка 63 · prototype

```
CV_WRAP int cv::face::BIF::getNumRotations() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711965"></a>

## cv::face::BIF::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/bif.hpp, строка 69 · prototype

```
CV_WRAP void cv::face::BIF::compute(InputArray image,OutputArray features) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711966"></a>

## cv::face::BIF::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/bif.hpp, строка 77 · prototype

```
CV_WRAP Ptr<BIF> cv::face::BIF::create(int num_bands=8,int num_rotations=12)
```

Комментарий исходника

```
@param num_bands The number of filter bands (<=8) used for computing BIF.
@param num_rotations The number of image rotations for computing BIF.
@returns Object for computing BIF.
```

<a id="sym-711967"></a>

## cv::face::FacemarkKazemi::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/face_alignment.hpp, строка 19 · prototype

```
cv::face::FacemarkKazemi::Params::Params()
```

Комментарий исходника

```
\brief Constructor
```

<a id="sym-711968"></a>

## cv::face::FacemarkKazemi::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/face_alignment.hpp, строка 39 · prototype

```
Ptr<FacemarkKazemi> cv::face::FacemarkKazemi::create(const FacemarkKazemi::Params & parameters=FacemarkKazemi::Params ())
```

Реализация для этой записи пока не установлена.

<a id="sym-711969"></a>

## cv::face::FacemarkKazemi::~FacemarkKazemi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/face_alignment.hpp, строка 40 · prototype

```
cv::face::FacemarkKazemi::~FacemarkKazemi()
```

Реализация для этой записи пока не установлена.

<a id="sym-711970"></a>

## cv::face::FacemarkKazemi::training

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/face_alignment.hpp, строка 51 · prototype

```
bool cv::face::FacemarkKazemi::training(std::vector<Mat> & images,std::vector<std::vector<Point2f>> & landmarks,std::string configfile,Size scale,std::string modelFilename="face_landmarks.dat")
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711971"></a>

## cv::face::FacemarkKazemi::setFaceDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/face_alignment.hpp, строка 54 · prototype

```
bool cv::face::FacemarkKazemi::setFaceDetector(bool (* f)(InputArray,OutputArray,void *),void * userData)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711972"></a>

## cv::face::FacemarkKazemi::getFaces

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/face_alignment.hpp, строка 56 · prototype

```
bool cv::face::FacemarkKazemi::getFaces(InputArray image,OutputArray faces)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711973"></a>

## cv::face::Facemark::loadModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark.hpp, строка 59 · prototype

```
CV_WRAP void cv::face::Facemark::loadModel(String model)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711974"></a>

## cv::face::Facemark::fit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark.hpp, строка 76 · prototype

```
CV_WRAP bool cv::face::Facemark::fit(InputArray image,InputArray faces,OutputArrayOfArrays landmarks)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711975"></a>

## cv::face::createFacemarkAAM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark.hpp, строка 83 · prototype

```
CV_EXPORTS_W Ptr<Facemark> cv::face::createFacemarkAAM()
```

Комментарий исходника

```
! construct an AAM facemark detector
```

<a id="sym-711976"></a>

## cv::face::createFacemarkLBF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark.hpp, строка 86 · prototype

```
CV_EXPORTS_W Ptr<Facemark> cv::face::createFacemarkLBF()
```

Комментарий исходника

```
! construct an LBF facemark detector
```

<a id="sym-711977"></a>

## cv::face::createFacemarkKazemi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark.hpp, строка 89 · prototype

```
CV_EXPORTS_W Ptr<Facemark> cv::face::createFacemarkKazemi()
```

Комментарий исходника

```
! construct a Kazemi facemark detector
```

<a id="sym-711978"></a>

## cv::face::FacemarkAAM::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkAAM.hpp, строка 55 · prototype

```
cv::face::FacemarkAAM::Params::Params()
```

Комментарий исходника

```
\brief Constructor
```

<a id="sym-711979"></a>

## cv::face::FacemarkAAM::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkAAM.hpp, строка 60 · prototype

```
void cv::face::FacemarkAAM::Params::read(const FileNode &)
```

Комментарий исходника

```
\brief Read parameters from file, currently unused
```

<a id="sym-711980"></a>

## cv::face::FacemarkAAM::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkAAM.hpp, строка 65 · prototype

```
void cv::face::FacemarkAAM::Params::write(FileStorage &) const
```

Комментарий исходника

```
\brief Read parameters from file, currently unused
```

<a id="sym-711981"></a>

## cv::face::FacemarkAAM::Config::Config

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkAAM.hpp, строка 82 · prototype

```
cv::face::FacemarkAAM::Config::Config(Mat rot=Mat::eye (2,2,CV_32F),Point2f trans=Point2f (0.0f,0.0f),float scaling=1.0f,int scale_id=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-711982"></a>

## cv::face::FacemarkAAM::fitConfig

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkAAM.hpp, строка 149 · prototype

```
bool cv::face::FacemarkAAM::fitConfig(InputArray image,InputArray roi,OutputArrayOfArrays _landmarks,const std::vector<Config> & runtime_params)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-711983"></a>

## cv::face::FacemarkAAM::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkAAM.hpp, строка 153 · prototype

```
Ptr<FacemarkAAM> cv::face::FacemarkAAM::create(const FacemarkAAM::Params & parameters=FacemarkAAM::Params ())
```

Комментарий исходника

```
!  initializer
```

<a id="sym-711984"></a>

## cv::face::FacemarkAAM::~FacemarkAAM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkAAM.hpp, строка 154 · function

```
cv::face::FacemarkAAM::~FacemarkAAM()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-711985"></a>

## cv::face::FacemarkLBF::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkLBF.hpp, строка 56 · prototype

```
cv::face::FacemarkLBF::Params::Params()
```

Комментарий исходника

```
\brief Constructor
```

<a id="sym-711986"></a>

## cv::face::FacemarkLBF::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkLBF.hpp, строка 91 · prototype

```
void cv::face::FacemarkLBF::Params::read(const FileNode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-711987"></a>

## cv::face::FacemarkLBF::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkLBF.hpp, строка 92 · prototype

```
void cv::face::FacemarkLBF::Params::write(FileStorage &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711988"></a>

## cv::face::FacemarkLBF::BBox::BBox

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkLBF.hpp, строка 98 · prototype

```
cv::face::FacemarkLBF::BBox::BBox()
```

Реализация для этой записи пока не установлена.

<a id="sym-711989"></a>

## cv::face::FacemarkLBF::BBox::~BBox

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkLBF.hpp, строка 99 · prototype

```
cv::face::FacemarkLBF::BBox::~BBox()
```

Реализация для этой записи пока не установлена.

<a id="sym-711990"></a>

## cv::face::FacemarkLBF::BBox::BBox

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkLBF.hpp, строка 100 · prototype

```
cv::face::FacemarkLBF::BBox::BBox(double x,double y,double w,double h)
```

Реализация для этой записи пока не установлена.

<a id="sym-711991"></a>

## cv::face::FacemarkLBF::BBox::project

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkLBF.hpp, строка 102 · prototype

```
Mat cv::face::FacemarkLBF::BBox::project(const Mat & shape) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711992"></a>

## cv::face::FacemarkLBF::BBox::reproject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkLBF.hpp, строка 103 · prototype

```
Mat cv::face::FacemarkLBF::BBox::reproject(const Mat & shape) const
```

Реализация для этой записи пока не установлена.

<a id="sym-711993"></a>

## cv::face::FacemarkLBF::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkLBF.hpp, строка 111 · prototype

```
Ptr<FacemarkLBF> cv::face::FacemarkLBF::create(const FacemarkLBF::Params & parameters=FacemarkLBF::Params ())
```

Реализация для этой записи пока не установлена.

<a id="sym-711994"></a>

## cv::face::FacemarkLBF::~FacemarkLBF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemarkLBF.hpp, строка 112 · function

```
cv::face::FacemarkLBF::~FacemarkLBF()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-711995"></a>

## cv::face::CParams::CParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 42 · prototype

```
CV_EXPORTS cv::face::CParams::CParams(String cascade_model,double sf=1.1,int minN=3,Size minSz=Size (30,30),Size maxSz=Size ())
```

Реализация для этой записи пока не установлена.

<a id="sym-711996"></a>

## cv::face::getFaces

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 74 · prototype

```
CV_EXPORTS bool cv::face::getFaces(InputArray image,OutputArray faces,CParams * params)
```

Комментарий исходника

```
@brief Default face detector
This function is mainly utilized by the implementation of a Facemark Algorithm.
End users are advised to use function Facemark::getFaces which can be manually defined
and circumvented to the algorithm by Facemark::setFaceDetector.

@param image The input image to be processed.
@param faces Output of the function which represent region of interest of the detected faces.
Each face is stored in cv::Rect container.
@param params detector parameters

<B>Example of usage</B>
@code
std::vector<cv::Rect> faces;
CParams params("haarcascade_frontalface_alt.xml");
cv::face::getFaces(frame, faces, &params);
for(int j=0;j<faces.size();j++){
cv::rectangle(frame, faces[j], cv::Scalar(255,0,255));
}
cv::imshow("detection", frame);
@endcode
```

<a id="sym-711997"></a>

## cv::face::getFacesHAAR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 76 · prototype

```
CV_EXPORTS_W bool cv::face::getFacesHAAR(InputArray image,OutputArray faces,const String & face_cascade_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-711998"></a>

## cv::face::loadDatasetList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 93 · prototype

```
CV_EXPORTS_W bool cv::face::loadDatasetList(String imageList,String annotationList,std::vector<String> & images,std::vector<String> & annotations)
```

Комментарий исходника

```
@brief A utility to load list of paths to training image and annotation file.
@param imageList The specified file contains paths to the training images.
@param annotationList The specified file contains paths to the training annotations.
@param images The loaded paths of training images.
@param annotations The loaded paths of annotation files.

Example of usage:
@code
String imageFiles = "images_path.txt";
String ptsFiles = "annotations_path.txt";
std::vector<String> images_train;
std::vector<String> landmarks_train;
loadDatasetList(imageFiles,ptsFiles,images_train,landmarks_train);
@endcode
```

<a id="sym-711999"></a>

## cv::face::loadTrainingData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 123 · prototype

```
CV_EXPORTS_W bool cv::face::loadTrainingData(String filename,std::vector<String> & images,OutputArray facePoints,char delim=' ',float offset=0.0f)
```

Комментарий исходника

```
@brief A utility to load facial landmark dataset from a single file.

@param filename The filename of a file that contains the dataset information.
Each line contains the filename of an image followed by
pairs of x and y values of facial landmarks points separated by a space.
Example
@code
/home/user/ibug/image_003_1.jpg 336.820955 240.864510 334.238298 260.922709 335.266918 ...
/home/user/ibug/image_005_1.jpg 376.158428 230.845712 376.736984 254.924635 383.265403 ...
@endcode
@param images A vector where each element represent the filename of image in the dataset.
Images are not loaded by default to save the memory.
@param facePoints The loaded landmark points for all training data.
@param delim Delimiter between each element, the default value is a whitespace.
@param offset An offset value to adjust the loaded points.

<B>Example of usage</B>
@code
cv::String imageFiles = "../data/images_train.txt";
cv::String ptsFiles = "../data/points_train.txt";
std::vector<String> images;
std::vector<std::vector<Point2f> > facePoints;
loadTrainingData(imageFiles, ptsFiles, images, facePoints, 0.0f);
@endcode
```

<a id="sym-712000"></a>

## cv::face::loadTrainingData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/face/facemark_train.hpp, строка 163 · prototype

```
CV_EXPORTS_W bool cv::face::loadTrainingData(String imageList,String groundTruth,std::vector<String> & images,OutputArray facePoints,float offset=0.0f)
```

Комментарий исходника

```
@brief A utility to load facial landmark information from the dataset.

@param imageList A file contains the list of image filenames in the training dataset.
@param groundTruth A file contains the list of filenames
where the landmarks points information are stored.
The content in each file should follow the standard format (see face::loadFacePoints).
@param images A vector where each element represent the filename of image in the dataset.
Images are not loaded by default to save the memory.
@param facePoints The loaded landmark points for all training data.
@param offset An offset value to adjust the loaded points.

<B>Example of usage</B>
@code
cv::String imageFiles = "../data/images_train.txt";
cv::String ptsFiles = "../data/points_train.txt";
std::vector<String> images;
std::vector<std::vector<Point2f> > facePoints;
loadTrainingData(imageFiles, ptsFiles, images, facePoints, 0.0f);
@endcode

example of content in the images_train.txt
@code
/home/user/ibug/image_003_1.jpg
/home/user/ibug/image_004_1.jpg
/home/user/ibug/image_005_1.jpg
/home/user/ibug/image_006.jpg
@endcode

example of content in the points_train.txt
@code
/home/user/ibug/image_003_1.pts
/home/user/ibug/image_004_1.pts
/home/user/ibug/image_005_1.pts
/home/user/ibug/image_006.pts
@endcode
```

