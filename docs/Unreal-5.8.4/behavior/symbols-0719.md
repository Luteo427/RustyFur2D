# Записи 718001–719000

[По модулям](README.md) · [Предыдущий том](symbols-0718.md) · [Следующий том](symbols-0720.md)

<a id="sym-718001"></a>

## cvQueryFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/videoio_c.h, строка 98 · prototype

```
IplImage * cvQueryFrame(CvCapture * capture)
```

Комментарий исходника

```
@brief Just a combination of cvGrabFrame and cvRetrieveFrame

@warning !!!DO NOT RELEASE or MODIFY the retrieved frame!!!
```

<a id="sym-718002"></a>

## cvReleaseCapture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/videoio_c.h, строка 102 · prototype

```
void cvReleaseCapture(CvCapture ** capture)
```

Комментарий исходника

```
@brief stop capturing/reading and free resources
```

<a id="sym-718003"></a>

## cvGetCaptureProperty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/videoio_c.h, строка 106 · prototype

```
double cvGetCaptureProperty(CvCapture * capture,int property_id)
```

Комментарий исходника

```
@brief retrieve capture properties
```

<a id="sym-718004"></a>

## cvSetCaptureProperty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/videoio_c.h, строка 109 · prototype

```
int cvSetCaptureProperty(CvCapture * capture,int property_id,double value)
```

Комментарий исходника

```
@brief set capture properties
```

<a id="sym-718005"></a>

## cvGetCaptureDomain

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/videoio_c.h, строка 115 · prototype

```
int cvGetCaptureDomain(CvCapture * capture)
```

Комментарий исходника

```
@brief Return the type of the capturer (eg, ::CV_CAP_VFW, ::CV_CAP_UNICAP)

It is unknown if created with ::CV_CAP_ANY
```

<a id="sym-718006"></a>

## cvWriteFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/videoio_c.h, строка 131 · prototype

```
int cvWriteFrame(CvVideoWriter * writer,const IplImage * image)
```

Комментарий исходника

```
@brief write frame to video file
```

<a id="sym-718007"></a>

## cvReleaseVideoWriter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videoio/videoio_c.h, строка 135 · prototype

```
void cvReleaseVideoWriter(CvVideoWriter ** writer)
```

Комментарий исходника

```
@brief close video file writer
```

<a id="sym-718008"></a>

## cv::videostab::calcBlurriness

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 57 · prototype

```
CV_EXPORTS float cv::videostab::calcBlurriness(const Mat & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-718009"></a>

## cv::videostab::DeblurerBase::DeblurerBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 62 · function

```
cv::videostab::DeblurerBase::DeblurerBase()
```

AST · строки 62–62

```
62 Инициализирует — : radius_(0), frames_(0), motions_(0), blurrinessRates_(0)
62 Пустое тело функции.
```

<a id="sym-718010"></a>

## cv::videostab::DeblurerBase::~DeblurerBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 64 · function

```
cv::videostab::DeblurerBase::~DeblurerBase()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-718011"></a>

## cv::videostab::DeblurerBase::setRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 66 · function

```
void cv::videostab::DeblurerBase::setRadius(int val)
```

Выполняет присваивание radius_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в radius_ значение val
```

<a id="sym-718012"></a>

## cv::videostab::DeblurerBase::radius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 67 · function

```
int cv::videostab::DeblurerBase::radius() const
```

AST · строки 67–67

```
67 Возвращает radius_
```

<a id="sym-718013"></a>

## cv::videostab::DeblurerBase::deblur

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 69 · prototype

```
void cv::videostab::DeblurerBase::deblur(int idx,Mat & frame,const Range & range)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718014"></a>

## cv::videostab::DeblurerBase::setFrames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 74 · function

```
void cv::videostab::DeblurerBase::setFrames(const std::vector<Mat> & val)
```

AST · строки 74–74

```
74 Записывает в frames_ значение &val
```

<a id="sym-718015"></a>

## cv::videostab::DeblurerBase::frames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 75 · function

```
const std::vector<Mat> & cv::videostab::DeblurerBase::frames() const
```

Границы Ctags · строки 75–75

```
75 Возвращает *frames_
```

<a id="sym-718016"></a>

## cv::videostab::DeblurerBase::setMotions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 77 · function

```
void cv::videostab::DeblurerBase::setMotions(const std::vector<Mat> & val)
```

AST · строки 77–77

```
77 Записывает в motions_ значение &val
```

<a id="sym-718017"></a>

## cv::videostab::DeblurerBase::motions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 78 · function

```
const std::vector<Mat> & cv::videostab::DeblurerBase::motions() const
```

Границы Ctags · строки 78–78

```
78 Возвращает *motions_
```

<a id="sym-718018"></a>

## cv::videostab::DeblurerBase::setBlurrinessRates

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 80 · function

```
void cv::videostab::DeblurerBase::setBlurrinessRates(const std::vector<float> & val)
```

AST · строки 80–80

```
80 Записывает в blurrinessRates_ значение &val
```

<a id="sym-718019"></a>

## cv::videostab::DeblurerBase::blurrinessRates

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 81 · function

```
const std::vector<float> & cv::videostab::DeblurerBase::blurrinessRates() const
```

Границы Ctags · строки 81–81

```
81 Возвращает *blurrinessRates_
```

<a id="sym-718020"></a>

## cv::videostab::NullDeblurer::deblur

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 93 · function

```
void cv::videostab::NullDeblurer::deblur(int,Mat &,const Range &)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-718021"></a>

## cv::videostab::WeightingDeblurer::WeightingDeblurer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 99 · prototype

```
cv::videostab::WeightingDeblurer::WeightingDeblurer()
```

Вхождение вызова · строки 99–99

```
99 В теле другой функции вызывается WeightingDeblurer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718022"></a>

## cv::videostab::WeightingDeblurer::setSensitivity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 101 · function

```
void cv::videostab::WeightingDeblurer::setSensitivity(float val)
```

Выполняет присваивание sensitivity_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в sensitivity_ значение val
```

<a id="sym-718023"></a>

## cv::videostab::WeightingDeblurer::sensitivity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 102 · function

```
float cv::videostab::WeightingDeblurer::sensitivity() const
```

AST · строки 102–102

```
102 Возвращает sensitivity_
```

<a id="sym-718024"></a>

## cv::videostab::WeightingDeblurer::deblur

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/deblurring.hpp, строка 104 · prototype

```
void cv::videostab::WeightingDeblurer::deblur(int idx,Mat & frame,const Range & range)
```

Реализация для этой записи пока не установлена.

<a id="sym-718025"></a>

## cv::videostab::FastMarchingMethod::FastMarchingMethod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 66 · function

```
cv::videostab::FastMarchingMethod::FastMarchingMethod()
```

AST · строки 66–66

```
66 Инициализирует — : inf_(1e6f), size_(0)
66 Пустое тело функции.
```

<a id="sym-718026"></a>

## cv::videostab::FastMarchingMethod::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 76 · prototype

```
Inpaint cv::videostab::FastMarchingMethod::run(const Mat & mask,Inpaint inpaint)
```

Комментарий исходника

```
@brief Template method that runs the Fast Marching Method.

@param mask Image mask. 0 value indicates that the pixel value must be inpainted, 255 indicates
that the pixel value is known, other values aren't acceptable.
@param inpaint Inpainting functor that overloads void operator ()(int x, int y).
@return Inpainting functor.
```

<a id="sym-718027"></a>

## cv::videostab::FastMarchingMethod::distanceMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 81 · function

```
Mat cv::videostab::FastMarchingMethod::distanceMap() const
```

AST · строки 81–81

```
81 Возвращает dist_
```

<a id="sym-718028"></a>

## cv::videostab::FastMarchingMethod::DXY::DXY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 91 · function

```
cv::videostab::FastMarchingMethod::DXY::DXY()
```

AST · строки 91–91

```
91 Инициализирует — : dist(0), x(0), y(0)
91 Пустое тело функции.
```

<a id="sym-718029"></a>

## cv::videostab::FastMarchingMethod::DXY::DXY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 92 · function

```
cv::videostab::FastMarchingMethod::DXY::DXY(float _dist,int _x,int _y)
```

AST · строки 92–92

```
92 Инициализирует — : dist(_dist), x(_x), y(_y)
92 Пустое тело функции.
```

<a id="sym-718030"></a>

## cv::videostab::FastMarchingMethod::DXY::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 93 · function

```
bool cv::videostab::FastMarchingMethod::DXY::operator <(const DXY & dxy) const
```

Результат определяет оператор < для левого операнда dist и правого операнда dxy.dist.

AST · строки 93–93

```
93 Возвращает dist < dxy.dist
```

<a id="sym-718031"></a>

## cv::videostab::FastMarchingMethod::solve

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 96 · prototype

```
float cv::videostab::FastMarchingMethod::solve(int x1,int y1,int x2,int y2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-718032"></a>

## cv::videostab::FastMarchingMethod::indexOf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 97 · function

```
int & cv::videostab::FastMarchingMethod::indexOf(const DXY & dxy)
```

Возвращает результат index_ с аргументами dxy.y, dxy.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–97

```
97 Возвращает index_(dxy.y, dxy.x)
```

<a id="sym-718033"></a>

## cv::videostab::FastMarchingMethod::heapUp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 99 · prototype

```
void cv::videostab::FastMarchingMethod::heapUp(int idx)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 146](symbols-0719.md#sym-718037)

<a id="sym-718034"></a>

## cv::videostab::FastMarchingMethod::heapDown

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 100 · prototype

```
void cv::videostab::FastMarchingMethod::heapDown(int idx)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 114](symbols-0719.md#sym-718037)

<a id="sym-718035"></a>

## cv::videostab::FastMarchingMethod::heapAdd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 101 · prototype

```
void cv::videostab::FastMarchingMethod::heapAdd(const DXY & dxy)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 138](symbols-0719.md#sym-718037)

<a id="sym-718036"></a>

## cv::videostab::FastMarchingMethod::heapRemoveMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching.hpp, строка 102 · prototype

```
void cv::videostab::FastMarchingMethod::heapRemoveMin()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 121](symbols-0719.md#sym-718037)

<a id="sym-718037"></a>

## cv::videostab::FastMarchingMethod::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/fast_marching_inl.hpp, строка 54 · function

```
Inpaint cv::videostab::FastMarchingMethod::run(const cv::Mat & mask,Inpaint inpaint)
```

AST · строки 54–160

```
56 Объявляет — using namespace cv;
58 Вызывает CV_Assert(mask.type() == CV_8U)
60 Объявляет — static const int lut[4][2] = {{-1,0}, {0,-1}, {1,0}, {0,1}};
62 Вызывает mask.copyTo(flag_)
63 Вызывает flag_.create(mask.size())
64 Вызывает dist_.create(mask.size())
65 Вызывает index_.create(mask.size())
66 Вызывает narrowBand_.clear()
67 Записывает в size_ значение 0
70 Цикл — for (int y = 0; y < flag_.rows; ++y)
72   Цикл — for (int x = 0; x < flag_.cols; ++x)
74     Если (flag_(y,x) == KNOWN)
75       Записывает в dist_(y,x) значение 0.f
76     Иначе
78       Объявляет — int n = 0;
79       Объявляет — int nunknown = 0;
81       Цикл — for (int i = 0; i < 4; ++i)
83         Объявляет — int xn = x + lut[i][0];
84         Объявляет — int yn = y + lut[i][1];
86         Если (xn >= 0 && xn < flag_.cols && yn >= 0 && yn < flag_.rows)
88           Операция — n++
89           Если (flag_(yn,xn) != KNOWN)
90             Операция — nunknown++
94       Если (n>0 && nunknown == n)
96         Записывает в dist_(y,x) значение inf_
97         Записывает в flag_(y,x) значение INSIDE
99       Иначе
101         Записывает в dist_(y,x) значение 0.f
102         Записывает в flag_(y,x) значение BAND
103         Вызывает inpaint(x, y)
105         Вызывает narrowBand_.push_back(DXY(0.f,x,y))
106         Записывает в index_(y,x) значение size_++
113 Цикл — for (int i = size_/2-1; i >= 0; --i)
114   Вызывает heapDown(i)
117 Цикл с условием — while (size_ > 0)
119   Объявляет — int x = narrowBand_[0].x;
120   Объявляет — int y = narrowBand_[0].y;
121   Вызывает heapRemoveMin()
123   Записывает в flag_(y,x) значение KNOWN
124   Цикл — for (int n = 0; n < 4; ++n)
126     Объявляет — int xn = x + lut[n][0];
127     Объявляет — int yn = y + lut[n][1];
129     Если (xn >= 0 && xn < flag_.cols && yn >= 0 && yn < flag_.rows && flag_(yn,xn) != KNOWN)
131       Записывает в dist_(yn,xn) значение std::min(std::min(solve(xn-1, yn, xn, yn-1), solve(xn+1, yn, xn, yn-1)), std::min(solve(xn-1, yn, xn, yn+1), solve(xn+1, yn, xn, yn+1)))
134       Если (flag_(yn,xn) == INSIDE)
136         Записывает в flag_(yn,xn) значение BAND
137         Вызывает inpaint(xn, yn)
138         Вызывает heapAdd(DXY(dist_(yn,xn),xn,yn))
140       Иначе
142         Объявляет — int i = index_(yn,xn);
143         Если (dist_(yn,xn) < narrowBand_[i].dist)
145           Записывает в narrowBand_[i].dist значение dist_(yn,xn)
146           Вызывает heapUp(i)
159 Возвращает inpaint
```

<a id="sym-718038"></a>

## cv::videostab::IFrameSource::~IFrameSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 60 · function

```
cv::videostab::IFrameSource::~IFrameSource()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-718039"></a>

## cv::videostab::IFrameSource::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 61 · prototype

```
void cv::videostab::IFrameSource::reset()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718040"></a>

## cv::videostab::IFrameSource::nextFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 62 · prototype

```
Mat cv::videostab::IFrameSource::nextFrame()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718041"></a>

## cv::videostab::NullFrameSource::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 68 · function

```
void cv::videostab::NullFrameSource::reset()
```

Границы Ctags · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-718042"></a>

## cv::videostab::NullFrameSource::nextFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 69 · function

```
Mat cv::videostab::NullFrameSource::nextFrame()
```

Возвращает результат Mat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает Mat()
```

<a id="sym-718043"></a>

## cv::videostab::VideoFileSource::VideoFileSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 75 · prototype

```
cv::videostab::VideoFileSource::VideoFileSource(const String & path,bool volatileFrame=false)
```

Вхождение вызова · строки 75–75

```
75 В теле другой функции вызывается VideoFileSource(const String &path, bool volatileFrame = false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718044"></a>

## cv::videostab::VideoFileSource::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 77 · prototype

```
void cv::videostab::VideoFileSource::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-718045"></a>

## cv::videostab::VideoFileSource::nextFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 78 · prototype

```
Mat cv::videostab::VideoFileSource::nextFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-718046"></a>

## cv::videostab::VideoFileSource::width

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 80 · prototype

```
int cv::videostab::VideoFileSource::width()
```

Реализация для этой записи пока не установлена.

<a id="sym-718047"></a>

## cv::videostab::VideoFileSource::height

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 81 · prototype

```
int cv::videostab::VideoFileSource::height()
```

Реализация для этой записи пока не установлена.

<a id="sym-718048"></a>

## cv::videostab::VideoFileSource::count

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 82 · prototype

```
int cv::videostab::VideoFileSource::count()
```

Реализация для этой записи пока не установлена.

<a id="sym-718049"></a>

## cv::videostab::VideoFileSource::fps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 83 · prototype

```
double cv::videostab::VideoFileSource::fps()
```

Реализация для этой записи пока не установлена.

<a id="sym-718050"></a>

## cv::videostab::MaskFrameSource::MaskFrameSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 92 · function

```
cv::videostab::MaskFrameSource::MaskFrameSource(const Ptr<IFrameSource> & source)
```

AST · строки 92–92

```
92 Инициализирует — : impl(source)
92 Пустое тело функции.
```

<a id="sym-718051"></a>

## cv::videostab::MaskFrameSource::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 94 · function

```
void cv::videostab::MaskFrameSource::reset()
```

Передаёт управление impl->reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 94–94

```
94 Вызывает impl->reset()
```

<a id="sym-718052"></a>

## cv::videostab::MaskFrameSource::nextFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 95 · function

```
Mat cv::videostab::MaskFrameSource::nextFrame()
```

AST · строки 95–99

```
96 Объявляет — Mat nextFrame = impl->nextFrame();
97 Вызывает maskCallback_(nextFrame)
98 Возвращает nextFrame
```

<a id="sym-718053"></a>

## cv::videostab::MaskFrameSource::setMaskCallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/frame_source.hpp, строка 101 · function

```
void cv::videostab::MaskFrameSource::setMaskCallback(std::function<void (Mat &)> MaskCallback)
```

AST · строки 101–104

```
103 Записывает в maskCallback_ значение std::bind(MaskCallback, std::placeholders::_1)
```

<a id="sym-718054"></a>

## cv::videostab::estimateGlobalMotionLeastSquares

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 77 · prototype

```
CV_EXPORTS Mat cv::videostab::estimateGlobalMotionLeastSquares(InputOutputArray points0,InputOutputArray points1,int model=MM_AFFINE,float * rmse=0)
```

Комментарий исходника

```
@brief Estimates best global motion between two 2D point clouds in the least-squares sense.

@note Works in-place and changes input point arrays.

@param points0 Source set of 2D points (32F).
@param points1 Destination set of 2D points (32F).
@param model Motion model (up to MM_AFFINE).
@param rmse Final root-mean-square error.
@return 3x3 2D transformation matrix (32F).
```

<a id="sym-718055"></a>

## cv::videostab::estimateGlobalMotionRansac

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 90 · prototype

```
CV_EXPORTS Mat cv::videostab::estimateGlobalMotionRansac(InputArray points0,InputArray points1,int model=MM_AFFINE,const RansacParams & params=RansacParams::default2dMotion (MM_AFFINE),float * rmse=0,int * ninliers=0)
```

Комментарий исходника

```
@brief Estimates best global motion between two 2D point clouds robustly (using RANSAC method).

@param points0 Source set of 2D points (32F).
@param points1 Destination set of 2D points (32F).
@param model Motion model. See cv::videostab::MotionModel.
@param params RANSAC method parameters. See videostab::RansacParams.
@param rmse Final root-mean-square error.
@param ninliers Final number of inliers.
```

<a id="sym-718056"></a>

## cv::videostab::MotionEstimatorBase::~MotionEstimatorBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 100 · function

```
cv::videostab::MotionEstimatorBase::~MotionEstimatorBase()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-718057"></a>

## cv::videostab::MotionEstimatorBase::setMotionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 106 · function

```
void cv::videostab::MotionEstimatorBase::setMotionModel(MotionModel val)
```

Выполняет присваивание motionModel_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в motionModel_ значение val
```

<a id="sym-718058"></a>

## cv::videostab::MotionEstimatorBase::motionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 111 · function

```
MotionModel cv::videostab::MotionEstimatorBase::motionModel() const
```

AST · строки 111–111

```
111 Возвращает motionModel_
```

<a id="sym-718059"></a>

## cv::videostab::MotionEstimatorBase::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 120 · prototype

```
Mat cv::videostab::MotionEstimatorBase::estimate(InputArray points0,InputArray points1,bool * ok=0)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718060"></a>

## cv::videostab::MotionEstimatorBase::MotionEstimatorBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 123 · function

```
cv::videostab::MotionEstimatorBase::MotionEstimatorBase(MotionModel model)
```

Передаёт управление setMotionModel с аргументами model. Сам вызов записан как отдельная инструкция.

AST · строки 123–123

```
123 Вызывает setMotionModel(model)
```

<a id="sym-718061"></a>

## cv::videostab::MotionEstimatorRansacL2::MotionEstimatorRansacL2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 134 · prototype

```
cv::videostab::MotionEstimatorRansacL2::MotionEstimatorRansacL2(MotionModel model=MM_AFFINE)
```

Вхождение вызова · строки 134–134

```
134 В теле другой функции вызывается MotionEstimatorRansacL2(MotionModel model = MM_AFFINE). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718062"></a>

## cv::videostab::MotionEstimatorRansacL2::setRansacParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 136 · function

```
void cv::videostab::MotionEstimatorRansacL2::setRansacParams(const RansacParams & val)
```

Выполняет присваивание ransacParams_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–136

```
136 Записывает в ransacParams_ значение val
```

<a id="sym-718063"></a>

## cv::videostab::MotionEstimatorRansacL2::ransacParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 137 · function

```
RansacParams cv::videostab::MotionEstimatorRansacL2::ransacParams() const
```

AST · строки 137–137

```
137 Возвращает ransacParams_
```

<a id="sym-718064"></a>

## cv::videostab::MotionEstimatorRansacL2::setMinInlierRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 139 · function

```
void cv::videostab::MotionEstimatorRansacL2::setMinInlierRatio(float val)
```

Выполняет присваивание minInlierRatio_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в minInlierRatio_ значение val
```

<a id="sym-718065"></a>

## cv::videostab::MotionEstimatorRansacL2::minInlierRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 140 · function

```
float cv::videostab::MotionEstimatorRansacL2::minInlierRatio() const
```

AST · строки 140–140

```
140 Возвращает minInlierRatio_
```

<a id="sym-718066"></a>

## cv::videostab::MotionEstimatorRansacL2::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 142 · prototype

```
Mat cv::videostab::MotionEstimatorRansacL2::estimate(InputArray points0,InputArray points1,bool * ok=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-718067"></a>

## cv::videostab::MotionEstimatorL1::MotionEstimatorL1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 156 · prototype

```
cv::videostab::MotionEstimatorL1::MotionEstimatorL1(MotionModel model=MM_AFFINE)
```

Вхождение вызова · строки 156–156

```
156 В теле другой функции вызывается MotionEstimatorL1(MotionModel model = MM_AFFINE). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718068"></a>

## cv::videostab::MotionEstimatorL1::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 158 · prototype

```
Mat cv::videostab::MotionEstimatorL1::estimate(InputArray points0,InputArray points1,bool * ok=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-718069"></a>

## cv::videostab::MotionEstimatorL1::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 165 · function

```
void cv::videostab::MotionEstimatorL1::set(int row,int col,double coef)
```

AST · строки 165–170

```
167 Вызывает rows_.push_back(row)
168 Вызывает cols_.push_back(col)
169 Вызывает elems_.push_back(coef)
```

<a id="sym-718070"></a>

## cv::videostab::ImageMotionEstimatorBase::~ImageMotionEstimatorBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 178 · function

```
cv::videostab::ImageMotionEstimatorBase::~ImageMotionEstimatorBase()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-718071"></a>

## cv::videostab::ImageMotionEstimatorBase::setMotionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 180 · function

```
void cv::videostab::ImageMotionEstimatorBase::setMotionModel(MotionModel val)
```

Выполняет присваивание motionModel_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–180

```
180 Записывает в motionModel_ значение val
```

<a id="sym-718072"></a>

## cv::videostab::ImageMotionEstimatorBase::motionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 181 · function

```
MotionModel cv::videostab::ImageMotionEstimatorBase::motionModel() const
```

AST · строки 181–181

```
181 Возвращает motionModel_
```

<a id="sym-718073"></a>

## cv::videostab::ImageMotionEstimatorBase::setFrameMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 183 · function

```
void cv::videostab::ImageMotionEstimatorBase::setFrameMask(InputArray mask)
```

AST · строки 183–187

```
185 Если (!mask.empty())
186   Вызывает CV_Error(Error::StsNotImplemented, "Mask support is not implemented.")
```

<a id="sym-718074"></a>

## cv::videostab::ImageMotionEstimatorBase::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 189 · prototype

```
Mat cv::videostab::ImageMotionEstimatorBase::estimate(const Mat & frame0,const Mat & frame1,bool * ok=0)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718075"></a>

## cv::videostab::ImageMotionEstimatorBase::ImageMotionEstimatorBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 192 · function

```
cv::videostab::ImageMotionEstimatorBase::ImageMotionEstimatorBase(MotionModel model)
```

Передаёт управление setMotionModel с аргументами model. Сам вызов записан как отдельная инструкция.

AST · строки 192–192

```
192 Вызывает setMotionModel(model)
```

<a id="sym-718076"></a>

## cv::videostab::FromFileMotionReader::FromFileMotionReader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 201 · prototype

```
cv::videostab::FromFileMotionReader::FromFileMotionReader(const String & path)
```

Вхождение вызова · строки 201–201

```
201 В теле другой функции вызывается FromFileMotionReader(const String &path). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718077"></a>

## cv::videostab::FromFileMotionReader::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 203 · prototype

```
Mat cv::videostab::FromFileMotionReader::estimate(const Mat & frame0,const Mat & frame1,bool * ok=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-718078"></a>

## cv::videostab::ToFileMotionWriter::ToFileMotionWriter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 212 · prototype

```
cv::videostab::ToFileMotionWriter::ToFileMotionWriter(const String & path,Ptr<ImageMotionEstimatorBase> estimator)
```

Вхождение вызова · строки 212–212

```
212 В теле другой функции вызывается ToFileMotionWriter(const String &path, Ptr<ImageMotionEstimatorBase> estimator). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718079"></a>

## cv::videostab::ToFileMotionWriter::setMotionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 214 · function

```
void cv::videostab::ToFileMotionWriter::setMotionModel(MotionModel val)
```

Передаёт управление motionEstimator_->setMotionModel с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 214–214

```
214 Вызывает motionEstimator_->setMotionModel(val)
```

<a id="sym-718080"></a>

## cv::videostab::ToFileMotionWriter::motionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 215 · function

```
MotionModel cv::videostab::ToFileMotionWriter::motionModel() const
```

Возвращает результат motionEstimator_->motionModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает motionEstimator_->motionModel()
```

<a id="sym-718081"></a>

## cv::videostab::ToFileMotionWriter::setFrameMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 217 · function

```
void cv::videostab::ToFileMotionWriter::setFrameMask(InputArray mask)
```

Передаёт управление motionEstimator_->setFrameMask с аргументами mask. Сам вызов записан как отдельная инструкция.

AST · строки 217–217

```
217 Вызывает motionEstimator_->setFrameMask(mask)
```

<a id="sym-718082"></a>

## cv::videostab::ToFileMotionWriter::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 219 · prototype

```
Mat cv::videostab::ToFileMotionWriter::estimate(const Mat & frame0,const Mat & frame1,bool * ok=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-718083"></a>

## cv::videostab::KeypointBasedMotionEstimator::KeypointBasedMotionEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 232 · prototype

```
cv::videostab::KeypointBasedMotionEstimator::KeypointBasedMotionEstimator(Ptr<MotionEstimatorBase> estimator)
```

Вхождение вызова · строки 232–232

```
232 В теле другой функции вызывается KeypointBasedMotionEstimator(Ptr<MotionEstimatorBase> estimator). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718084"></a>

## cv::videostab::KeypointBasedMotionEstimator::setMotionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 234 · function

```
void cv::videostab::KeypointBasedMotionEstimator::setMotionModel(MotionModel val)
```

Передаёт управление motionEstimator_->setMotionModel с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 234–234

```
234 Вызывает motionEstimator_->setMotionModel(val)
```

<a id="sym-718085"></a>

## cv::videostab::KeypointBasedMotionEstimator::motionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 235 · function

```
MotionModel cv::videostab::KeypointBasedMotionEstimator::motionModel() const
```

Возвращает результат motionEstimator_->motionModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает motionEstimator_->motionModel()
```

<a id="sym-718086"></a>

## cv::videostab::KeypointBasedMotionEstimator::setDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 237 · function

```
void cv::videostab::KeypointBasedMotionEstimator::setDetector(Ptr<FeatureDetector> val)
```

Выполняет присваивание detector_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 237–237

```
237 Записывает в detector_ значение val
```

<a id="sym-718087"></a>

## cv::videostab::KeypointBasedMotionEstimator::detector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 238 · function

```
Ptr<FeatureDetector> cv::videostab::KeypointBasedMotionEstimator::detector() const
```

AST · строки 238–238

```
238 Возвращает detector_
```

<a id="sym-718088"></a>

## cv::videostab::KeypointBasedMotionEstimator::setOpticalFlowEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 240 · function

```
void cv::videostab::KeypointBasedMotionEstimator::setOpticalFlowEstimator(Ptr<ISparseOptFlowEstimator> val)
```

Выполняет присваивание optFlowEstimator_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–240

```
240 Записывает в optFlowEstimator_ значение val
```

<a id="sym-718089"></a>

## cv::videostab::KeypointBasedMotionEstimator::opticalFlowEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 241 · function

```
Ptr<ISparseOptFlowEstimator> cv::videostab::KeypointBasedMotionEstimator::opticalFlowEstimator() const
```

AST · строки 241–241

```
241 Возвращает optFlowEstimator_
```

<a id="sym-718090"></a>

## cv::videostab::KeypointBasedMotionEstimator::setOutlierRejector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 243 · function

```
void cv::videostab::KeypointBasedMotionEstimator::setOutlierRejector(Ptr<IOutlierRejector> val)
```

Выполняет присваивание outlierRejector_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–243

```
243 Записывает в outlierRejector_ значение val
```

<a id="sym-718091"></a>

## cv::videostab::KeypointBasedMotionEstimator::outlierRejector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 244 · function

```
Ptr<IOutlierRejector> cv::videostab::KeypointBasedMotionEstimator::outlierRejector() const
```

AST · строки 244–244

```
244 Возвращает outlierRejector_
```

<a id="sym-718092"></a>

## cv::videostab::KeypointBasedMotionEstimator::setFrameMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 246 · function

```
void cv::videostab::KeypointBasedMotionEstimator::setFrameMask(InputArray mask)
```

AST · строки 246–246

```
246 Записывает в mask_ значение mask.getMat()
```

<a id="sym-718093"></a>

## cv::videostab::KeypointBasedMotionEstimator::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 248 · prototype

```
Mat cv::videostab::KeypointBasedMotionEstimator::estimate(const Mat & frame0,const Mat & frame1,bool * ok=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-718094"></a>

## cv::videostab::KeypointBasedMotionEstimator::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 249 · prototype

```
Mat cv::videostab::KeypointBasedMotionEstimator::estimate(InputArray frame0,InputArray frame1,bool * ok=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-718095"></a>

## cv::videostab::KeypointBasedMotionEstimatorGpu::KeypointBasedMotionEstimatorGpu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 269 · prototype

```
cv::videostab::KeypointBasedMotionEstimatorGpu::KeypointBasedMotionEstimatorGpu(Ptr<MotionEstimatorBase> estimator)
```

Вхождение вызова · строки 269–269

```
269 В теле другой функции вызывается KeypointBasedMotionEstimatorGpu(Ptr<MotionEstimatorBase> estimator). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718096"></a>

## cv::videostab::KeypointBasedMotionEstimatorGpu::setMotionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 271 · function

```
void cv::videostab::KeypointBasedMotionEstimatorGpu::setMotionModel(MotionModel val)
```

Передаёт управление motionEstimator_->setMotionModel с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 271–271

```
271 Вызывает motionEstimator_->setMotionModel(val)
```

<a id="sym-718097"></a>

## cv::videostab::KeypointBasedMotionEstimatorGpu::motionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 272 · function

```
MotionModel cv::videostab::KeypointBasedMotionEstimatorGpu::motionModel() const
```

Возвращает результат motionEstimator_->motionModel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает motionEstimator_->motionModel()
```

<a id="sym-718098"></a>

## cv::videostab::KeypointBasedMotionEstimatorGpu::setOutlierRejector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 274 · function

```
void cv::videostab::KeypointBasedMotionEstimatorGpu::setOutlierRejector(Ptr<IOutlierRejector> val)
```

Выполняет присваивание outlierRejector_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–274

```
274 Записывает в outlierRejector_ значение val
```

<a id="sym-718099"></a>

## cv::videostab::KeypointBasedMotionEstimatorGpu::outlierRejector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 275 · function

```
Ptr<IOutlierRejector> cv::videostab::KeypointBasedMotionEstimatorGpu::outlierRejector() const
```

AST · строки 275–275

```
275 Возвращает outlierRejector_
```

<a id="sym-718100"></a>

## cv::videostab::KeypointBasedMotionEstimatorGpu::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 277 · prototype

```
Mat cv::videostab::KeypointBasedMotionEstimatorGpu::estimate(const Mat & frame0,const Mat & frame1,bool * ok=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-718101"></a>

## cv::videostab::KeypointBasedMotionEstimatorGpu::estimate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 278 · prototype

```
Mat cv::videostab::KeypointBasedMotionEstimatorGpu::estimate(const cuda::GpuMat & frame0,const cuda::GpuMat & frame1,bool * ok=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-718102"></a>

## cv::videostab::getMotion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/global_motion.hpp, строка 304 · prototype

```
CV_EXPORTS Mat cv::videostab::getMotion(int from,int to,const std::vector<Mat> & motions)
```

Комментарий исходника

```
@brief Computes motion between two frames assuming that all the intermediate motions are known.

@param from Source frame index.
@param to Destination frame index.
@param motions Pair-wise motions. motions[i] denotes motion from the frame i to the frame i+1
@return Motion from the Source frame to the Destination frame.
```

<a id="sym-718103"></a>

## cv::videostab::InpainterBase::InpainterBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 64 · function

```
cv::videostab::InpainterBase::InpainterBase()
```

AST · строки 64–66

```
65 Инициализирует — : radius_(0), motionModel_(MM_UNKNOWN), frames_(0), motions_(0), stabilizedFrames_(0), stabilizationMotions_(0)
66 Пустое тело функции.
```

<a id="sym-718104"></a>

## cv::videostab::InpainterBase::~InpainterBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 68 · function

```
cv::videostab::InpainterBase::~InpainterBase()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-718105"></a>

## cv::videostab::InpainterBase::setRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 70 · function

```
void cv::videostab::InpainterBase::setRadius(int val)
```

Выполняет присваивание radius_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в radius_ значение val
```

<a id="sym-718106"></a>

## cv::videostab::InpainterBase::radius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 71 · function

```
int cv::videostab::InpainterBase::radius() const
```

AST · строки 71–71

```
71 Возвращает radius_
```

<a id="sym-718107"></a>

## cv::videostab::InpainterBase::setMotionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 73 · function

```
void cv::videostab::InpainterBase::setMotionModel(MotionModel val)
```

Выполняет присваивание motionModel_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в motionModel_ значение val
```

<a id="sym-718108"></a>

## cv::videostab::InpainterBase::motionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 74 · function

```
MotionModel cv::videostab::InpainterBase::motionModel() const
```

AST · строки 74–74

```
74 Возвращает motionModel_
```

<a id="sym-718109"></a>

## cv::videostab::InpainterBase::inpaint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 76 · prototype

```
void cv::videostab::InpainterBase::inpaint(int idx,Mat & frame,Mat & mask)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718110"></a>

## cv::videostab::InpainterBase::setFrames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 81 · function

```
void cv::videostab::InpainterBase::setFrames(const std::vector<Mat> & val)
```

AST · строки 81–81

```
81 Записывает в frames_ значение &val
```

<a id="sym-718111"></a>

## cv::videostab::InpainterBase::frames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 82 · function

```
const std::vector<Mat> & cv::videostab::InpainterBase::frames() const
```

Границы Ctags · строки 82–82

```
82 Возвращает *frames_
```

<a id="sym-718112"></a>

## cv::videostab::InpainterBase::setMotions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 84 · function

```
void cv::videostab::InpainterBase::setMotions(const std::vector<Mat> & val)
```

AST · строки 84–84

```
84 Записывает в motions_ значение &val
```

<a id="sym-718113"></a>

## cv::videostab::InpainterBase::motions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 85 · function

```
const std::vector<Mat> & cv::videostab::InpainterBase::motions() const
```

Границы Ctags · строки 85–85

```
85 Возвращает *motions_
```

<a id="sym-718114"></a>

## cv::videostab::InpainterBase::setStabilizedFrames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 87 · function

```
void cv::videostab::InpainterBase::setStabilizedFrames(const std::vector<Mat> & val)
```

AST · строки 87–87

```
87 Записывает в stabilizedFrames_ значение &val
```

<a id="sym-718115"></a>

## cv::videostab::InpainterBase::stabilizedFrames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 88 · function

```
const std::vector<Mat> & cv::videostab::InpainterBase::stabilizedFrames() const
```

Границы Ctags · строки 88–88

```
88 Возвращает *stabilizedFrames_
```

<a id="sym-718116"></a>

## cv::videostab::InpainterBase::setStabilizationMotions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 90 · function

```
void cv::videostab::InpainterBase::setStabilizationMotions(const std::vector<Mat> & val)
```

AST · строки 90–90

```
90 Записывает в stabilizationMotions_ значение &val
```

<a id="sym-718117"></a>

## cv::videostab::InpainterBase::stabilizationMotions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 91 · function

```
const std::vector<Mat> & cv::videostab::InpainterBase::stabilizationMotions() const
```

Границы Ctags · строки 91–91

```
91 Возвращает *stabilizationMotions_
```

<a id="sym-718118"></a>

## cv::videostab::NullInpainter::inpaint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 105 · function

```
void cv::videostab::NullInpainter::inpaint(int,Mat &,Mat &)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-718119"></a>

## cv::videostab::InpaintingPipeline::pushBack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 111 · function

```
void cv::videostab::InpaintingPipeline::pushBack(Ptr<InpainterBase> inpainter)
```

Передаёт управление inpainters_.push_back с аргументами inpainter. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает inpainters_.push_back(inpainter)
```

<a id="sym-718120"></a>

## cv::videostab::InpaintingPipeline::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 112 · function

```
bool cv::videostab::InpaintingPipeline::empty() const
```

Возвращает результат inpainters_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает inpainters_.empty()
```

<a id="sym-718121"></a>

## cv::videostab::InpaintingPipeline::setRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 114 · prototype

```
void cv::videostab::InpaintingPipeline::setRadius(int val)
```

Реализация для этой записи пока не установлена.

<a id="sym-718122"></a>

## cv::videostab::InpaintingPipeline::setMotionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 115 · prototype

```
void cv::videostab::InpaintingPipeline::setMotionModel(MotionModel val)
```

Реализация для этой записи пока не установлена.

<a id="sym-718123"></a>

## cv::videostab::InpaintingPipeline::setFrames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 116 · prototype

```
void cv::videostab::InpaintingPipeline::setFrames(const std::vector<Mat> & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-718124"></a>

## cv::videostab::InpaintingPipeline::setMotions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 117 · prototype

```
void cv::videostab::InpaintingPipeline::setMotions(const std::vector<Mat> & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-718125"></a>

## cv::videostab::InpaintingPipeline::setStabilizedFrames

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 118 · prototype

```
void cv::videostab::InpaintingPipeline::setStabilizedFrames(const std::vector<Mat> & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-718126"></a>

## cv::videostab::InpaintingPipeline::setStabilizationMotions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 119 · prototype

```
void cv::videostab::InpaintingPipeline::setStabilizationMotions(const std::vector<Mat> & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-718127"></a>

## cv::videostab::InpaintingPipeline::inpaint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 121 · prototype

```
void cv::videostab::InpaintingPipeline::inpaint(int idx,Mat & frame,Mat & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-718128"></a>

## cv::videostab::ConsistentMosaicInpainter::ConsistentMosaicInpainter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 130 · prototype

```
cv::videostab::ConsistentMosaicInpainter::ConsistentMosaicInpainter()
```

Вхождение вызова · строки 130–130

```
130 В теле другой функции вызывается ConsistentMosaicInpainter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718129"></a>

## cv::videostab::ConsistentMosaicInpainter::setStdevThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 132 · function

```
void cv::videostab::ConsistentMosaicInpainter::setStdevThresh(float val)
```

Выполняет присваивание stdevThresh_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–132

```
132 Записывает в stdevThresh_ значение val
```

<a id="sym-718130"></a>

## cv::videostab::ConsistentMosaicInpainter::stdevThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 133 · function

```
float cv::videostab::ConsistentMosaicInpainter::stdevThresh() const
```

AST · строки 133–133

```
133 Возвращает stdevThresh_
```

<a id="sym-718131"></a>

## cv::videostab::ConsistentMosaicInpainter::inpaint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 135 · prototype

```
void cv::videostab::ConsistentMosaicInpainter::inpaint(int idx,Mat & frame,Mat & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-718132"></a>

## cv::videostab::MotionInpainter::MotionInpainter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 144 · prototype

```
cv::videostab::MotionInpainter::MotionInpainter()
```

Вхождение вызова · строки 144–144

```
144 В теле другой функции вызывается MotionInpainter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718133"></a>

## cv::videostab::MotionInpainter::setOptFlowEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 146 · function

```
void cv::videostab::MotionInpainter::setOptFlowEstimator(Ptr<IDenseOptFlowEstimator> val)
```

Выполняет присваивание optFlowEstimator_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–146

```
146 Записывает в optFlowEstimator_ значение val
```

<a id="sym-718134"></a>

## cv::videostab::MotionInpainter::optFlowEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 147 · function

```
Ptr<IDenseOptFlowEstimator> cv::videostab::MotionInpainter::optFlowEstimator() const
```

AST · строки 147–147

```
147 Возвращает optFlowEstimator_
```

<a id="sym-718135"></a>

## cv::videostab::MotionInpainter::setFlowErrorThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 149 · function

```
void cv::videostab::MotionInpainter::setFlowErrorThreshold(float val)
```

Выполняет присваивание flowErrorThreshold_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–149

```
149 Записывает в flowErrorThreshold_ значение val
```

<a id="sym-718136"></a>

## cv::videostab::MotionInpainter::flowErrorThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 150 · function

```
float cv::videostab::MotionInpainter::flowErrorThreshold() const
```

AST · строки 150–150

```
150 Возвращает flowErrorThreshold_
```

<a id="sym-718137"></a>

## cv::videostab::MotionInpainter::setDistThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 152 · function

```
void cv::videostab::MotionInpainter::setDistThreshold(float val)
```

Выполняет присваивание distThresh_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–152

```
152 Записывает в distThresh_ значение val
```

<a id="sym-718138"></a>

## cv::videostab::MotionInpainter::distThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 153 · function

```
float cv::videostab::MotionInpainter::distThresh() const
```

AST · строки 153–153

```
153 Возвращает distThresh_
```

<a id="sym-718139"></a>

## cv::videostab::MotionInpainter::setBorderMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 155 · function

```
void cv::videostab::MotionInpainter::setBorderMode(int val)
```

Выполняет присваивание borderMode_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–155

```
155 Записывает в borderMode_ значение val
```

<a id="sym-718140"></a>

## cv::videostab::MotionInpainter::borderMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 156 · function

```
int cv::videostab::MotionInpainter::borderMode() const
```

AST · строки 156–156

```
156 Возвращает borderMode_
```

<a id="sym-718141"></a>

## cv::videostab::MotionInpainter::inpaint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 158 · prototype

```
void cv::videostab::MotionInpainter::inpaint(int idx,Mat & frame,Mat & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-718142"></a>

## cv::videostab::ColorAverageInpainter::inpaint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 177 · prototype

```
void cv::videostab::ColorAverageInpainter::inpaint(int idx,Mat & frame,Mat & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-718143"></a>

## cv::videostab::ColorInpainter::ColorInpainter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 186 · prototype

```
cv::videostab::ColorInpainter::ColorInpainter(int method=INPAINT_TELEA,double radius=2.)
```

[Разбор связанной реализации](symbols-0719.md#sym-718145)

<a id="sym-718144"></a>

## cv::videostab::ColorInpainter::inpaint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 188 · prototype

```
void cv::videostab::ColorInpainter::inpaint(int idx,Mat & frame,Mat & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-718145"></a>

## cv::videostab::ColorInpainter::ColorInpainter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 196 · function

```
cv::videostab::ColorInpainter::ColorInpainter(int _method,double _radius)
```

AST · строки 196–197

```
197 Инициализирует — : method_(_method), radius_(_radius)
197 Пустое тело функции.
```

<a id="sym-718146"></a>

## cv::videostab::calcFlowMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 199 · prototype

```
CV_EXPORTS void cv::videostab::calcFlowMask(const Mat & flowX,const Mat & flowY,const Mat & errors,float maxError,const Mat & mask0,const Mat & mask1,Mat & flowMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-718147"></a>

## cv::videostab::completeFrameAccordingToFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/inpainting.hpp, строка 203 · prototype

```
CV_EXPORTS void cv::videostab::completeFrameAccordingToFlow(const Mat & flowMask,const Mat & flowX,const Mat & flowY,const Mat & frame1,const Mat & mask1,float distThresh,Mat & frame0,Mat & mask0)
```

Реализация для этой записи пока не установлена.

<a id="sym-718148"></a>

## cv::videostab::ILog::~ILog

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/log.hpp, строка 59 · function

```
cv::videostab::ILog::~ILog()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-718149"></a>

## cv::videostab::ILog::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/log.hpp, строка 60 · prototype

```
void cv::videostab::ILog::print(const char * format,...)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718150"></a>

## cv::videostab::NullLog::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/log.hpp, строка 66 · function

```
void cv::videostab::NullLog::print(const char *,...)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-718151"></a>

## cv::videostab::LogToStdout::print

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/log.hpp, строка 72 · prototype

```
void cv::videostab::LogToStdout::print(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-718152"></a>

## cv::videostab::RansacParams::RansacParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_core.hpp, строка 80 · function

```
cv::videostab::RansacParams::RansacParams()
```

AST · строки 80–80

```
80 Инициализирует — : size(0), thresh(0), eps(0), prob(0)
80 Пустое тело функции.
```

<a id="sym-718153"></a>

## cv::videostab::RansacParams::RansacParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_core.hpp, строка 87 · prototype

```
cv::videostab::RansacParams::RansacParams(int size,float thresh,float eps,float prob)
```

[Разбор связанной реализации](symbols-0719.md#sym-718156)

Комментарий исходника

```
@brief Constructor
@param size Subset size.
@param thresh Maximum re-projection error value to classify as inlier.
@param eps Maximum ratio of incorrect correspondences.
@param prob Required success probability.
```

<a id="sym-718154"></a>

## cv::videostab::RansacParams::niters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_core.hpp, строка 92 · function

```
int cv::videostab::RansacParams::niters() const
```

AST · строки 92–96

```
94 Возвращает static_cast<int>( std::ceil(std::log(1 - prob) / std::log(1 - std::pow(1 - eps, size))))
```

<a id="sym-718155"></a>

## cv::videostab::RansacParams::default2dMotion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_core.hpp, строка 102 · function

```
RansacParams cv::videostab::RansacParams::default2dMotion(MotionModel model)
```

AST · строки 102–118

```
104 Вызывает CV_Assert(model < MM_UNKNOWN)
105 Если (model == MM_TRANSLATION)
106   Возвращает RansacParams(1, 0.5f, 0.5f, 0.99f)
107 Если (model == MM_TRANSLATION_AND_SCALE)
108   Возвращает RansacParams(2, 0.5f, 0.5f, 0.99f)
109 Если (model == MM_ROTATION)
110   Возвращает RansacParams(1, 0.5f, 0.5f, 0.99f)
111 Если (model == MM_RIGID)
112   Возвращает RansacParams(2, 0.5f, 0.5f, 0.99f)
113 Если (model == MM_SIMILARITY)
114   Возвращает RansacParams(2, 0.5f, 0.5f, 0.99f)
115 Если (model == MM_AFFINE)
116   Возвращает RansacParams(3, 0.5f, 0.5f, 0.99f)
117 Возвращает RansacParams(4, 0.5f, 0.5f, 0.99f)
```

<a id="sym-718156"></a>

## cv::videostab::RansacParams::RansacParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_core.hpp, строка 121 · function

```
cv::videostab::RansacParams::RansacParams(int _size,float _thresh,float _eps,float _prob)
```

AST · строки 121–122

```
122 Инициализирует — : size(_size), thresh(_thresh), eps(_eps), prob(_prob)
122 Пустое тело функции.
```

<a id="sym-718157"></a>

## cv::videostab::IMotionStabilizer::~IMotionStabilizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 62 · function

```
cv::videostab::IMotionStabilizer::~IMotionStabilizer()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-718158"></a>

## cv::videostab::IMotionStabilizer::stabilize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 65 · prototype

```
void cv::videostab::IMotionStabilizer::stabilize(int size,const std::vector<Mat> & motions,const Range & range,Mat * stabilizationMotions)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718159"></a>

## cv::videostab::MotionStabilizationPipeline::pushBack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 73 · function

```
void cv::videostab::MotionStabilizationPipeline::pushBack(Ptr<IMotionStabilizer> stabilizer)
```

Передаёт управление stabilizers_.push_back с аргументами stabilizer. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает stabilizers_.push_back(stabilizer)
```

<a id="sym-718160"></a>

## cv::videostab::MotionStabilizationPipeline::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 74 · function

```
bool cv::videostab::MotionStabilizationPipeline::empty() const
```

Возвращает результат stabilizers_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает stabilizers_.empty()
```

<a id="sym-718161"></a>

## cv::videostab::MotionStabilizationPipeline::stabilize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 76 · prototype

```
void cv::videostab::MotionStabilizationPipeline::stabilize(int size,const std::vector<Mat> & motions,const Range & range,Mat * stabilizationMotions)
```

Реализация для этой записи пока не установлена.

<a id="sym-718162"></a>

## cv::videostab::MotionFilterBase::~MotionFilterBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 87 · function

```
cv::videostab::MotionFilterBase::~MotionFilterBase()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-718163"></a>

## cv::videostab::MotionFilterBase::stabilize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 89 · prototype

```
Mat cv::videostab::MotionFilterBase::stabilize(int idx,const std::vector<Mat> & motions,const Range & range)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718164"></a>

## cv::videostab::MotionFilterBase::stabilize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 92 · prototype

```
void cv::videostab::MotionFilterBase::stabilize(int size,const std::vector<Mat> & motions,const Range & range,Mat * stabilizationMotions)
```

Реализация для этой записи пока не установлена.

<a id="sym-718165"></a>

## cv::videostab::GaussianMotionFilter::GaussianMotionFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 100 · prototype

```
cv::videostab::GaussianMotionFilter::GaussianMotionFilter(int radius=15,float stdev=-1.f)
```

[Разбор связанной реализации](symbols-0719.md#sym-718170)

<a id="sym-718166"></a>

## cv::videostab::GaussianMotionFilter::setParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 102 · prototype

```
void cv::videostab::GaussianMotionFilter::setParams(int radius,float stdev=-1.f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 115](symbols-0719.md#sym-718170)

<a id="sym-718167"></a>

## cv::videostab::GaussianMotionFilter::radius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 103 · function

```
int cv::videostab::GaussianMotionFilter::radius() const
```

AST · строки 103–103

```
103 Возвращает radius_
```

<a id="sym-718168"></a>

## cv::videostab::GaussianMotionFilter::stdev

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 104 · function

```
float cv::videostab::GaussianMotionFilter::stdev() const
```

AST · строки 104–104

```
104 Возвращает stdev_
```

<a id="sym-718169"></a>

## cv::videostab::GaussianMotionFilter::stabilize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 106 · prototype

```
Mat cv::videostab::GaussianMotionFilter::stabilize(int idx,const std::vector<Mat> & motions,const Range & range)
```

Реализация для этой записи пока не установлена.

<a id="sym-718170"></a>

## cv::videostab::GaussianMotionFilter::GaussianMotionFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 115 · function

```
cv::videostab::GaussianMotionFilter::GaussianMotionFilter(int _radius,float _stdev)
```

Передаёт управление setParams с аргументами _radius, _stdev. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает setParams(_radius, _stdev)
```

<a id="sym-718171"></a>

## cv::videostab::LpMotionStabilizer::LpMotionStabilizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 120 · prototype

```
cv::videostab::LpMotionStabilizer::LpMotionStabilizer(MotionModel model=MM_SIMILARITY)
```

Вхождение вызова · строки 120–120

```
120 В теле другой функции вызывается LpMotionStabilizer(MotionModel model = MM_SIMILARITY). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718172"></a>

## cv::videostab::LpMotionStabilizer::setMotionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 122 · function

```
void cv::videostab::LpMotionStabilizer::setMotionModel(MotionModel val)
```

Выполняет присваивание model_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–122

```
122 Записывает в model_ значение val
```

<a id="sym-718173"></a>

## cv::videostab::LpMotionStabilizer::motionModel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 123 · function

```
MotionModel cv::videostab::LpMotionStabilizer::motionModel() const
```

AST · строки 123–123

```
123 Возвращает model_
```

<a id="sym-718174"></a>

## cv::videostab::LpMotionStabilizer::setFrameSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 125 · function

```
void cv::videostab::LpMotionStabilizer::setFrameSize(Size val)
```

Выполняет присваивание frameSize_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в frameSize_ значение val
```

<a id="sym-718175"></a>

## cv::videostab::LpMotionStabilizer::frameSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 126 · function

```
Size cv::videostab::LpMotionStabilizer::frameSize() const
```

AST · строки 126–126

```
126 Возвращает frameSize_
```

<a id="sym-718176"></a>

## cv::videostab::LpMotionStabilizer::setTrimRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 128 · function

```
void cv::videostab::LpMotionStabilizer::setTrimRatio(float val)
```

Выполняет присваивание trimRatio_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в trimRatio_ значение val
```

<a id="sym-718177"></a>

## cv::videostab::LpMotionStabilizer::trimRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 129 · function

```
float cv::videostab::LpMotionStabilizer::trimRatio() const
```

AST · строки 129–129

```
129 Возвращает trimRatio_
```

<a id="sym-718178"></a>

## cv::videostab::LpMotionStabilizer::setWeight1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 131 · function

```
void cv::videostab::LpMotionStabilizer::setWeight1(float val)
```

Выполняет присваивание w1_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–131

```
131 Записывает в w1_ значение val
```

<a id="sym-718179"></a>

## cv::videostab::LpMotionStabilizer::weight1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 132 · function

```
float cv::videostab::LpMotionStabilizer::weight1() const
```

AST · строки 132–132

```
132 Возвращает w1_
```

<a id="sym-718180"></a>

## cv::videostab::LpMotionStabilizer::setWeight2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 134 · function

```
void cv::videostab::LpMotionStabilizer::setWeight2(float val)
```

Выполняет присваивание w2_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в w2_ значение val
```

<a id="sym-718181"></a>

## cv::videostab::LpMotionStabilizer::weight2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 135 · function

```
float cv::videostab::LpMotionStabilizer::weight2() const
```

AST · строки 135–135

```
135 Возвращает w2_
```

<a id="sym-718182"></a>

## cv::videostab::LpMotionStabilizer::setWeight3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 137 · function

```
void cv::videostab::LpMotionStabilizer::setWeight3(float val)
```

Выполняет присваивание w3_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–137

```
137 Записывает в w3_ значение val
```

<a id="sym-718183"></a>

## cv::videostab::LpMotionStabilizer::weight3

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 138 · function

```
float cv::videostab::LpMotionStabilizer::weight3() const
```

AST · строки 138–138

```
138 Возвращает w3_
```

<a id="sym-718184"></a>

## cv::videostab::LpMotionStabilizer::setWeight4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 140 · function

```
void cv::videostab::LpMotionStabilizer::setWeight4(float val)
```

Выполняет присваивание w4_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в w4_ значение val
```

<a id="sym-718185"></a>

## cv::videostab::LpMotionStabilizer::weight4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 141 · function

```
float cv::videostab::LpMotionStabilizer::weight4() const
```

AST · строки 141–141

```
141 Возвращает w4_
```

<a id="sym-718186"></a>

## cv::videostab::LpMotionStabilizer::stabilize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 143 · prototype

```
void cv::videostab::LpMotionStabilizer::stabilize(int size,const std::vector<Mat> & motions,const Range & range,Mat * stabilizationMotions)
```

Реализация для этой записи пока не установлена.

<a id="sym-718187"></a>

## cv::videostab::LpMotionStabilizer::set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 157 · function

```
void cv::videostab::LpMotionStabilizer::set(int row,int col,double coef)
```

AST · строки 157–162

```
159 Вызывает rows_.push_back(row)
160 Вызывает cols_.push_back(col)
161 Вызывает elems_.push_back(coef)
```

<a id="sym-718188"></a>

## cv::videostab::ensureInclusionConstraint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 165 · prototype

```
CV_EXPORTS Mat cv::videostab::ensureInclusionConstraint(const Mat & M,Size size,float trimRatio)
```

Реализация для этой записи пока не установлена.

<a id="sym-718189"></a>

## cv::videostab::estimateOptimalTrimRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/motion_stabilizing.hpp, строка 167 · prototype

```
CV_EXPORTS float cv::videostab::estimateOptimalTrimRatio(const Mat & M,Size size)
```

Реализация для этой записи пока не установлена.

<a id="sym-718190"></a>

## cv::videostab::ISparseOptFlowEstimator::~ISparseOptFlowEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 64 · function

```
cv::videostab::ISparseOptFlowEstimator::~ISparseOptFlowEstimator()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-718191"></a>

## cv::videostab::ISparseOptFlowEstimator::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 65 · prototype

```
void cv::videostab::ISparseOptFlowEstimator::run(InputArray frame0,InputArray frame1,InputArray points0,InputOutputArray points1,OutputArray status,OutputArray errors)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718192"></a>

## cv::videostab::IDenseOptFlowEstimator::~IDenseOptFlowEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 73 · function

```
cv::videostab::IDenseOptFlowEstimator::~IDenseOptFlowEstimator()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-718193"></a>

## cv::videostab::IDenseOptFlowEstimator::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 74 · prototype

```
void cv::videostab::IDenseOptFlowEstimator::run(InputArray frame0,InputArray frame1,InputOutputArray flowX,InputOutputArray flowY,OutputArray errors)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718194"></a>

## cv::videostab::PyrLkOptFlowEstimatorBase::PyrLkOptFlowEstimatorBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 82 · function

```
cv::videostab::PyrLkOptFlowEstimatorBase::PyrLkOptFlowEstimatorBase()
```

AST · строки 82–82

```
82 Вызывает setWinSize(Size(21, 21))
82 Вызывает setMaxLevel(3)
```

<a id="sym-718195"></a>

## cv::videostab::PyrLkOptFlowEstimatorBase::setWinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 84 · function

```
void cv::videostab::PyrLkOptFlowEstimatorBase::setWinSize(Size val)
```

Выполняет присваивание winSize_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в winSize_ значение val
```

<a id="sym-718196"></a>

## cv::videostab::PyrLkOptFlowEstimatorBase::winSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 85 · function

```
Size cv::videostab::PyrLkOptFlowEstimatorBase::winSize() const
```

AST · строки 85–85

```
85 Возвращает winSize_
```

<a id="sym-718197"></a>

## cv::videostab::PyrLkOptFlowEstimatorBase::setMaxLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 87 · function

```
void cv::videostab::PyrLkOptFlowEstimatorBase::setMaxLevel(int val)
```

Выполняет присваивание maxLevel_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в maxLevel_ значение val
```

<a id="sym-718198"></a>

## cv::videostab::PyrLkOptFlowEstimatorBase::maxLevel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 88 · function

```
int cv::videostab::PyrLkOptFlowEstimatorBase::maxLevel() const
```

AST · строки 88–88

```
88 Возвращает maxLevel_
```

<a id="sym-718199"></a>

## cv::videostab::PyrLkOptFlowEstimatorBase::~PyrLkOptFlowEstimatorBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 89 · function

```
cv::videostab::PyrLkOptFlowEstimatorBase::~PyrLkOptFlowEstimatorBase()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-718200"></a>

## cv::videostab::SparsePyrLkOptFlowEstimator::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 100 · prototype

```
void cv::videostab::SparsePyrLkOptFlowEstimator::run(InputArray frame0,InputArray frame1,InputArray points0,InputOutputArray points1,OutputArray status,OutputArray errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-718201"></a>

## cv::videostab::SparsePyrLkOptFlowEstimatorGpu::SparsePyrLkOptFlowEstimatorGpu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 111 · prototype

```
cv::videostab::SparsePyrLkOptFlowEstimatorGpu::SparsePyrLkOptFlowEstimatorGpu()
```

Реализация для этой записи пока не установлена.

<a id="sym-718202"></a>

## cv::videostab::SparsePyrLkOptFlowEstimatorGpu::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 113 · prototype

```
void cv::videostab::SparsePyrLkOptFlowEstimatorGpu::run(InputArray frame0,InputArray frame1,InputArray points0,InputOutputArray points1,OutputArray status,OutputArray errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-718203"></a>

## cv::videostab::SparsePyrLkOptFlowEstimatorGpu::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 117 · prototype

```
void cv::videostab::SparsePyrLkOptFlowEstimatorGpu::run(const cuda::GpuMat & frame0,const cuda::GpuMat & frame1,const cuda::GpuMat & points0,cuda::GpuMat & points1,cuda::GpuMat & status,cuda::GpuMat & errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-718204"></a>

## cv::videostab::SparsePyrLkOptFlowEstimatorGpu::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 120 · prototype

```
void cv::videostab::SparsePyrLkOptFlowEstimatorGpu::run(const cuda::GpuMat & frame0,const cuda::GpuMat & frame1,const cuda::GpuMat & points0,cuda::GpuMat & points1,cuda::GpuMat & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-718205"></a>

## cv::videostab::DensePyrLkOptFlowEstimatorGpu::DensePyrLkOptFlowEstimatorGpu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 132 · prototype

```
cv::videostab::DensePyrLkOptFlowEstimatorGpu::DensePyrLkOptFlowEstimatorGpu()
```

Реализация для этой записи пока не установлена.

<a id="sym-718206"></a>

## cv::videostab::DensePyrLkOptFlowEstimatorGpu::run

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/optical_flow.hpp, строка 134 · prototype

```
void cv::videostab::DensePyrLkOptFlowEstimatorGpu::run(InputArray frame0,InputArray frame1,InputOutputArray flowX,InputOutputArray flowY,OutputArray errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-718207"></a>

## cv::videostab::IOutlierRejector::~IOutlierRejector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/outlier_rejection.hpp, строка 61 · function

```
cv::videostab::IOutlierRejector::~IOutlierRejector()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-718208"></a>

## cv::videostab::IOutlierRejector::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/outlier_rejection.hpp, строка 63 · prototype

```
void cv::videostab::IOutlierRejector::process(Size frameSize,InputArray points0,InputArray points1,OutputArray mask)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718209"></a>

## cv::videostab::NullOutlierRejector::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/outlier_rejection.hpp, строка 70 · prototype

```
void cv::videostab::NullOutlierRejector::process(Size frameSize,InputArray points0,InputArray points1,OutputArray mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-718210"></a>

## cv::videostab::TranslationBasedLocalOutlierRejector::TranslationBasedLocalOutlierRejector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/outlier_rejection.hpp, строка 77 · prototype

```
cv::videostab::TranslationBasedLocalOutlierRejector::TranslationBasedLocalOutlierRejector()
```

Вхождение вызова · строки 77–77

```
77 В теле другой функции вызывается TranslationBasedLocalOutlierRejector(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718211"></a>

## cv::videostab::TranslationBasedLocalOutlierRejector::setCellSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/outlier_rejection.hpp, строка 79 · function

```
void cv::videostab::TranslationBasedLocalOutlierRejector::setCellSize(Size val)
```

Выполняет присваивание cellSize_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в cellSize_ значение val
```

<a id="sym-718212"></a>

## cv::videostab::TranslationBasedLocalOutlierRejector::cellSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/outlier_rejection.hpp, строка 80 · function

```
Size cv::videostab::TranslationBasedLocalOutlierRejector::cellSize() const
```

AST · строки 80–80

```
80 Возвращает cellSize_
```

<a id="sym-718213"></a>

## cv::videostab::TranslationBasedLocalOutlierRejector::setRansacParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/outlier_rejection.hpp, строка 82 · function

```
void cv::videostab::TranslationBasedLocalOutlierRejector::setRansacParams(RansacParams val)
```

Выполняет присваивание ransacParams_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в ransacParams_ значение val
```

<a id="sym-718214"></a>

## cv::videostab::TranslationBasedLocalOutlierRejector::ransacParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/outlier_rejection.hpp, строка 83 · function

```
RansacParams cv::videostab::TranslationBasedLocalOutlierRejector::ransacParams() const
```

AST · строки 83–83

```
83 Возвращает ransacParams_
```

<a id="sym-718215"></a>

## cv::videostab::TranslationBasedLocalOutlierRejector::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/outlier_rejection.hpp, строка 85 · prototype

```
void cv::videostab::TranslationBasedLocalOutlierRejector::process(Size frameSize,InputArray points0,InputArray points1,OutputArray mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-718216"></a>

## cv::videostab::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/ring_buffer.hpp, строка 57 · function

```
T & cv::videostab::at(int idx,std::vector<T> & items)
```

Границы Ctags · строки 57–60

```
59 Возвращает items[cv::borderInterpolate(idx, static_cast<int>(items.size()), cv::BORDER_WRAP)]
```

<a id="sym-718217"></a>

## cv::videostab::at

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/ring_buffer.hpp, строка 62 · function

```
const T & cv::videostab::at(int idx,const std::vector<T> & items)
```

Границы Ctags · строки 62–65

```
64 Возвращает items[cv::borderInterpolate(idx, static_cast<int>(items.size()), cv::BORDER_WRAP)]
```

<a id="sym-718218"></a>

## cv::videostab::StabilizerBase::~StabilizerBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 69 · function

```
cv::videostab::StabilizerBase::~StabilizerBase()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-718219"></a>

## cv::videostab::StabilizerBase::setLog

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 71 · function

```
void cv::videostab::StabilizerBase::setLog(Ptr<ILog> ilog)
```

Выполняет присваивание log_ из ilog. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–71

```
71 Записывает в log_ значение ilog
```

<a id="sym-718220"></a>

## cv::videostab::StabilizerBase::log

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 72 · function

```
Ptr<ILog> cv::videostab::StabilizerBase::log() const
```

AST · строки 72–72

```
72 Возвращает log_
```

<a id="sym-718221"></a>

## cv::videostab::StabilizerBase::setRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 74 · function

```
void cv::videostab::StabilizerBase::setRadius(int val)
```

Выполняет присваивание radius_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в radius_ значение val
```

<a id="sym-718222"></a>

## cv::videostab::StabilizerBase::radius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 75 · function

```
int cv::videostab::StabilizerBase::radius() const
```

AST · строки 75–75

```
75 Возвращает radius_
```

<a id="sym-718223"></a>

## cv::videostab::StabilizerBase::setFrameSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 77 · function

```
void cv::videostab::StabilizerBase::setFrameSource(Ptr<IFrameSource> val)
```

Выполняет присваивание frameSource_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в frameSource_ значение val
```

<a id="sym-718224"></a>

## cv::videostab::StabilizerBase::frameSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 78 · function

```
Ptr<IFrameSource> cv::videostab::StabilizerBase::frameSource() const
```

AST · строки 78–78

```
78 Возвращает frameSource_
```

<a id="sym-718225"></a>

## cv::videostab::StabilizerBase::setMaskSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 80 · function

```
void cv::videostab::StabilizerBase::setMaskSource(const Ptr<IFrameSource> & val)
```

Выполняет присваивание maskSource_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в maskSource_ значение val
```

<a id="sym-718226"></a>

## cv::videostab::StabilizerBase::maskSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 81 · function

```
Ptr<IFrameSource> cv::videostab::StabilizerBase::maskSource() const
```

AST · строки 81–81

```
81 Возвращает maskSource_
```

<a id="sym-718227"></a>

## cv::videostab::StabilizerBase::setMotionEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 83 · function

```
void cv::videostab::StabilizerBase::setMotionEstimator(Ptr<ImageMotionEstimatorBase> val)
```

Выполняет присваивание motionEstimator_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в motionEstimator_ значение val
```

<a id="sym-718228"></a>

## cv::videostab::StabilizerBase::motionEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 84 · function

```
Ptr<ImageMotionEstimatorBase> cv::videostab::StabilizerBase::motionEstimator() const
```

AST · строки 84–84

```
84 Возвращает motionEstimator_
```

<a id="sym-718229"></a>

## cv::videostab::StabilizerBase::setDeblurer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 86 · function

```
void cv::videostab::StabilizerBase::setDeblurer(Ptr<DeblurerBase> val)
```

Выполняет присваивание deblurer_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в deblurer_ значение val
```

<a id="sym-718230"></a>

## cv::videostab::StabilizerBase::deblurrer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 87 · function

```
Ptr<DeblurerBase> cv::videostab::StabilizerBase::deblurrer() const
```

AST · строки 87–87

```
87 Возвращает deblurer_
```

<a id="sym-718231"></a>

## cv::videostab::StabilizerBase::setTrimRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 89 · function

```
void cv::videostab::StabilizerBase::setTrimRatio(float val)
```

Выполняет присваивание trimRatio_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в trimRatio_ значение val
```

<a id="sym-718232"></a>

## cv::videostab::StabilizerBase::trimRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 90 · function

```
float cv::videostab::StabilizerBase::trimRatio() const
```

AST · строки 90–90

```
90 Возвращает trimRatio_
```

<a id="sym-718233"></a>

## cv::videostab::StabilizerBase::setCorrectionForInclusion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 92 · function

```
void cv::videostab::StabilizerBase::setCorrectionForInclusion(bool val)
```

Выполняет присваивание doCorrectionForInclusion_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в doCorrectionForInclusion_ значение val
```

<a id="sym-718234"></a>

## cv::videostab::StabilizerBase::doCorrectionForInclusion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 93 · function

```
bool cv::videostab::StabilizerBase::doCorrectionForInclusion() const
```

AST · строки 93–93

```
93 Возвращает doCorrectionForInclusion_
```

<a id="sym-718235"></a>

## cv::videostab::StabilizerBase::setBorderMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 95 · function

```
void cv::videostab::StabilizerBase::setBorderMode(int val)
```

Выполняет присваивание borderMode_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в borderMode_ значение val
```

<a id="sym-718236"></a>

## cv::videostab::StabilizerBase::borderMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 96 · function

```
int cv::videostab::StabilizerBase::borderMode() const
```

AST · строки 96–96

```
96 Возвращает borderMode_
```

<a id="sym-718237"></a>

## cv::videostab::StabilizerBase::setInpainter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 98 · function

```
void cv::videostab::StabilizerBase::setInpainter(Ptr<InpainterBase> val)
```

Выполняет присваивание inpainter_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в inpainter_ значение val
```

<a id="sym-718238"></a>

## cv::videostab::StabilizerBase::inpainter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 99 · function

```
Ptr<InpainterBase> cv::videostab::StabilizerBase::inpainter() const
```

AST · строки 99–99

```
99 Возвращает inpainter_
```

<a id="sym-718239"></a>

## cv::videostab::StabilizerBase::StabilizerBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 102 · prototype

```
cv::videostab::StabilizerBase::StabilizerBase()
```

Вхождение вызова · строки 102–102

```
102 В теле другой функции вызывается StabilizerBase(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718240"></a>

## cv::videostab::StabilizerBase::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 104 · prototype

```
void cv::videostab::StabilizerBase::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-718241"></a>

## cv::videostab::StabilizerBase::nextStabilizedFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 105 · prototype

```
Mat cv::videostab::StabilizerBase::nextStabilizedFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-718242"></a>

## cv::videostab::StabilizerBase::doOneIteration

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 106 · prototype

```
bool cv::videostab::StabilizerBase::doOneIteration()
```

Реализация для этой записи пока не установлена.

<a id="sym-718243"></a>

## cv::videostab::StabilizerBase::setUp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 107 · prototype

```
void cv::videostab::StabilizerBase::setUp(const Mat & firstFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-718244"></a>

## cv::videostab::StabilizerBase::estimateMotion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 108 · prototype

```
Mat cv::videostab::StabilizerBase::estimateMotion()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718245"></a>

## cv::videostab::StabilizerBase::estimateStabilizationMotion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 109 · prototype

```
Mat cv::videostab::StabilizerBase::estimateStabilizationMotion()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718246"></a>

## cv::videostab::StabilizerBase::stabilizeFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 110 · prototype

```
void cv::videostab::StabilizerBase::stabilizeFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-718247"></a>

## cv::videostab::StabilizerBase::postProcessFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 111 · prototype

```
Mat cv::videostab::StabilizerBase::postProcessFrame(const Mat & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-718248"></a>

## cv::videostab::StabilizerBase::logProcessingTime

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 112 · prototype

```
void cv::videostab::StabilizerBase::logProcessingTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-718249"></a>

## cv::videostab::OnePassStabilizer::OnePassStabilizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 146 · prototype

```
cv::videostab::OnePassStabilizer::OnePassStabilizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-718250"></a>

## cv::videostab::OnePassStabilizer::setMotionFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 148 · function

```
void cv::videostab::OnePassStabilizer::setMotionFilter(Ptr<MotionFilterBase> val)
```

Выполняет присваивание motionFilter_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–148

```
148 Записывает в motionFilter_ значение val
```

<a id="sym-718251"></a>

## cv::videostab::OnePassStabilizer::motionFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 149 · function

```
Ptr<MotionFilterBase> cv::videostab::OnePassStabilizer::motionFilter() const
```

AST · строки 149–149

```
149 Возвращает motionFilter_
```

<a id="sym-718252"></a>

## cv::videostab::OnePassStabilizer::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 151 · prototype

```
void cv::videostab::OnePassStabilizer::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-718253"></a>

## cv::videostab::OnePassStabilizer::nextFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 152 · function

```
Mat cv::videostab::OnePassStabilizer::nextFrame()
```

Возвращает результат nextStabilizedFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает nextStabilizedFrame()
```

<a id="sym-718254"></a>

## cv::videostab::OnePassStabilizer::setUp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 155 · prototype

```
void cv::videostab::OnePassStabilizer::setUp(const Mat & firstFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-718255"></a>

## cv::videostab::OnePassStabilizer::estimateMotion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 156 · prototype

```
Mat cv::videostab::OnePassStabilizer::estimateMotion()
```

Реализация для этой записи пока не установлена.

<a id="sym-718256"></a>

## cv::videostab::OnePassStabilizer::estimateStabilizationMotion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 157 · prototype

```
Mat cv::videostab::OnePassStabilizer::estimateStabilizationMotion()
```

Реализация для этой записи пока не установлена.

<a id="sym-718257"></a>

## cv::videostab::OnePassStabilizer::postProcessFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 158 · prototype

```
Mat cv::videostab::OnePassStabilizer::postProcessFrame(const Mat & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-718258"></a>

## cv::videostab::TwoPassStabilizer::TwoPassStabilizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 166 · prototype

```
cv::videostab::TwoPassStabilizer::TwoPassStabilizer()
```

Реализация для этой записи пока не установлена.

<a id="sym-718259"></a>

## cv::videostab::TwoPassStabilizer::setMotionStabilizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 168 · function

```
void cv::videostab::TwoPassStabilizer::setMotionStabilizer(Ptr<IMotionStabilizer> val)
```

Выполняет присваивание motionStabilizer_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–168

```
168 Записывает в motionStabilizer_ значение val
```

<a id="sym-718260"></a>

## cv::videostab::TwoPassStabilizer::motionStabilizer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 169 · function

```
Ptr<IMotionStabilizer> cv::videostab::TwoPassStabilizer::motionStabilizer() const
```

AST · строки 169–169

```
169 Возвращает motionStabilizer_
```

<a id="sym-718261"></a>

## cv::videostab::TwoPassStabilizer::setWobbleSuppressor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 171 · function

```
void cv::videostab::TwoPassStabilizer::setWobbleSuppressor(Ptr<WobbleSuppressorBase> val)
```

Выполняет присваивание wobbleSuppressor_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–171

```
171 Записывает в wobbleSuppressor_ значение val
```

<a id="sym-718262"></a>

## cv::videostab::TwoPassStabilizer::wobbleSuppressor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 172 · function

```
Ptr<WobbleSuppressorBase> cv::videostab::TwoPassStabilizer::wobbleSuppressor() const
```

AST · строки 172–172

```
172 Возвращает wobbleSuppressor_
```

<a id="sym-718263"></a>

## cv::videostab::TwoPassStabilizer::setEstimateTrimRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 174 · function

```
void cv::videostab::TwoPassStabilizer::setEstimateTrimRatio(bool val)
```

Выполняет присваивание mustEstTrimRatio_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–174

```
174 Записывает в mustEstTrimRatio_ значение val
```

<a id="sym-718264"></a>

## cv::videostab::TwoPassStabilizer::mustEstimateTrimaRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 175 · function

```
bool cv::videostab::TwoPassStabilizer::mustEstimateTrimaRatio() const
```

AST · строки 175–175

```
175 Возвращает mustEstTrimRatio_
```

<a id="sym-718265"></a>

## cv::videostab::TwoPassStabilizer::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 177 · prototype

```
void cv::videostab::TwoPassStabilizer::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-718266"></a>

## cv::videostab::TwoPassStabilizer::nextFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 178 · prototype

```
Mat cv::videostab::TwoPassStabilizer::nextFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-718267"></a>

## cv::videostab::TwoPassStabilizer::runPrePassIfNecessary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 181 · prototype

```
void cv::videostab::TwoPassStabilizer::runPrePassIfNecessary()
```

Реализация для этой записи пока не установлена.

<a id="sym-718268"></a>

## cv::videostab::TwoPassStabilizer::setUp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 183 · prototype

```
void cv::videostab::TwoPassStabilizer::setUp(const Mat & firstFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-718269"></a>

## cv::videostab::TwoPassStabilizer::estimateMotion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 184 · prototype

```
Mat cv::videostab::TwoPassStabilizer::estimateMotion()
```

Реализация для этой записи пока не установлена.

<a id="sym-718270"></a>

## cv::videostab::TwoPassStabilizer::estimateStabilizationMotion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 185 · prototype

```
Mat cv::videostab::TwoPassStabilizer::estimateStabilizationMotion()
```

Реализация для этой записи пока не установлена.

<a id="sym-718271"></a>

## cv::videostab::TwoPassStabilizer::postProcessFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/stabilizer.hpp, строка 186 · prototype

```
Mat cv::videostab::TwoPassStabilizer::postProcessFrame(const Mat & frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-718272"></a>

## cv::videostab::WobbleSuppressorBase::WobbleSuppressorBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 63 · prototype

```
cv::videostab::WobbleSuppressorBase::WobbleSuppressorBase()
```

Вхождение вызова · строки 63–63

```
63 В теле другой функции вызывается WobbleSuppressorBase(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718273"></a>

## cv::videostab::WobbleSuppressorBase::~WobbleSuppressorBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 65 · function

```
cv::videostab::WobbleSuppressorBase::~WobbleSuppressorBase()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-718274"></a>

## cv::videostab::WobbleSuppressorBase::setMotionEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 67 · function

```
void cv::videostab::WobbleSuppressorBase::setMotionEstimator(Ptr<ImageMotionEstimatorBase> val)
```

Выполняет присваивание motionEstimator_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в motionEstimator_ значение val
```

<a id="sym-718275"></a>

## cv::videostab::WobbleSuppressorBase::motionEstimator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 68 · function

```
Ptr<ImageMotionEstimatorBase> cv::videostab::WobbleSuppressorBase::motionEstimator() const
```

AST · строки 68–68

```
68 Возвращает motionEstimator_
```

<a id="sym-718276"></a>

## cv::videostab::WobbleSuppressorBase::suppress

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 70 · prototype

```
void cv::videostab::WobbleSuppressorBase::suppress(int idx,const Mat & frame,Mat & result)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718277"></a>

## cv::videostab::WobbleSuppressorBase::setFrameCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 75 · function

```
void cv::videostab::WobbleSuppressorBase::setFrameCount(int val)
```

Выполняет присваивание frameCount_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в frameCount_ значение val
```

<a id="sym-718278"></a>

## cv::videostab::WobbleSuppressorBase::frameCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 76 · function

```
int cv::videostab::WobbleSuppressorBase::frameCount() const
```

AST · строки 76–76

```
76 Возвращает frameCount_
```

<a id="sym-718279"></a>

## cv::videostab::WobbleSuppressorBase::setMotions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 78 · function

```
void cv::videostab::WobbleSuppressorBase::setMotions(const std::vector<Mat> & val)
```

AST · строки 78–78

```
78 Записывает в motions_ значение &val
```

<a id="sym-718280"></a>

## cv::videostab::WobbleSuppressorBase::motions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 79 · function

```
const std::vector<Mat> & cv::videostab::WobbleSuppressorBase::motions() const
```

Границы Ctags · строки 79–79

```
79 Возвращает *motions_
```

<a id="sym-718281"></a>

## cv::videostab::WobbleSuppressorBase::setMotions2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 81 · function

```
void cv::videostab::WobbleSuppressorBase::setMotions2(const std::vector<Mat> & val)
```

AST · строки 81–81

```
81 Записывает в motions2_ значение &val
```

<a id="sym-718282"></a>

## cv::videostab::WobbleSuppressorBase::motions2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 82 · function

```
const std::vector<Mat> & cv::videostab::WobbleSuppressorBase::motions2() const
```

Границы Ctags · строки 82–82

```
82 Возвращает *motions2_
```

<a id="sym-718283"></a>

## cv::videostab::WobbleSuppressorBase::setStabilizationMotions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 84 · function

```
void cv::videostab::WobbleSuppressorBase::setStabilizationMotions(const std::vector<Mat> & val)
```

AST · строки 84–84

```
84 Записывает в stabilizationMotions_ значение &val
```

<a id="sym-718284"></a>

## cv::videostab::WobbleSuppressorBase::stabilizationMotions

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 85 · function

```
const std::vector<Mat> & cv::videostab::WobbleSuppressorBase::stabilizationMotions() const
```

Границы Ctags · строки 85–85

```
85 Возвращает *stabilizationMotions_
```

<a id="sym-718285"></a>

## cv::videostab::NullWobbleSuppressor::suppress

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 98 · prototype

```
void cv::videostab::NullWobbleSuppressor::suppress(int idx,const Mat & frame,Mat & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-718286"></a>

## cv::videostab::MoreAccurateMotionWobbleSuppressorBase::setPeriod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 104 · function

```
void cv::videostab::MoreAccurateMotionWobbleSuppressorBase::setPeriod(int val)
```

Выполняет присваивание period_ из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в period_ значение val
```

<a id="sym-718287"></a>

## cv::videostab::MoreAccurateMotionWobbleSuppressorBase::period

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 105 · function

```
int cv::videostab::MoreAccurateMotionWobbleSuppressorBase::period() const
```

AST · строки 105–105

```
105 Возвращает period_
```

<a id="sym-718288"></a>

## cv::videostab::MoreAccurateMotionWobbleSuppressorBase::MoreAccurateMotionWobbleSuppressorBase

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 108 · function

```
cv::videostab::MoreAccurateMotionWobbleSuppressorBase::MoreAccurateMotionWobbleSuppressorBase()
```

Передаёт управление setPeriod с аргументами 30. Сам вызов записан как отдельная инструкция.

AST · строки 108–108

```
108 Вызывает setPeriod(30)
```

<a id="sym-718289"></a>

## cv::videostab::MoreAccurateMotionWobbleSuppressor::suppress

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 116 · prototype

```
void cv::videostab::MoreAccurateMotionWobbleSuppressor::suppress(int idx,const Mat & frame,Mat & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-718290"></a>

## cv::videostab::MoreAccurateMotionWobbleSuppressorGpu::suppress

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 126 · prototype

```
void cv::videostab::MoreAccurateMotionWobbleSuppressorGpu::suppress(int idx,const cuda::GpuMat & frame,cuda::GpuMat & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-718291"></a>

## cv::videostab::MoreAccurateMotionWobbleSuppressorGpu::suppress

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/videostab/wobble_suppression.hpp, строка 127 · prototype

```
void cv::videostab::MoreAccurateMotionWobbleSuppressorGpu::suppress(int idx,const Mat & frame,Mat & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-718292"></a>

## cv::wechat_qrcode::WeChatQRCode::WeChatQRCode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/wechat_qrcode.hpp, строка 36 · prototype

```
CV_WRAP cv::wechat_qrcode::WeChatQRCode::WeChatQRCode(const std::string & detector_prototxt_path="",const std::string & detector_caffe_model_path="",const std::string & super_resolution_prototxt_path="",const std::string & super_resolution_caffe_model_path="")
```

Комментарий исходника

```
@brief Initialize the WeChatQRCode.
It includes two models, which are packaged with caffe format.
Therefore, there are prototxt and caffe models (In total, four paramenters).

@param detector_prototxt_path prototxt file path for the detector
@param detector_caffe_model_path caffe model file path for the detector
@param super_resolution_prototxt_path prototxt file path for the super resolution model
@param super_resolution_caffe_model_path caffe file path for the super resolution model
```

<a id="sym-718293"></a>

## cv::wechat_qrcode::WeChatQRCode::~WeChatQRCode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/wechat_qrcode.hpp, строка 40 · function

```
cv::wechat_qrcode::WeChatQRCode::~WeChatQRCode()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-718294"></a>

## cv::wechat_qrcode::WeChatQRCode::detectAndDecode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/wechat_qrcode.hpp, строка 51 · prototype

```
CV_WRAP std::vector<std::string> cv::wechat_qrcode::WeChatQRCode::detectAndDecode(InputArray img,OutputArrayOfArrays points=noArray ())
```

Комментарий исходника

```
@brief  Both detects and decodes QR code.
To simplify the usage, there is a only API: detectAndDecode

@param img supports grayscale or color (BGR) image.
@param points optional output array of vertices of the found QR code quadrangle. Will be
empty if not found.
@return list of decoded string.
```

<a id="sym-718295"></a>

## cv::initAll

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/world.hpp, строка 52 · prototype

```
CV_EXPORTS_W bool cv::initAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-718296"></a>

## cv::xfeatures2d::FREAK::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 100 · prototype

```
CV_WRAP Ptr<FREAK> cv::xfeatures2d::FREAK::create(bool orientationNormalized=true,bool scaleNormalized=true,float patternScale=22.0f,int nOctaves=4,const std::vector<int> & selectedPairs=std::vector<int> ())
```

Комментарий исходника

```
@param orientationNormalized Enable orientation normalization.
@param scaleNormalized Enable scale normalization.
@param patternScale Scaling of the description pattern.
@param nOctaves Number of octaves covered by the detected keypoints.
@param selectedPairs (Optional) user defined selected pairs indexes,
```

<a id="sym-718297"></a>

## cv::xfeatures2d::StarDetector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 114 · prototype

```
CV_WRAP Ptr<StarDetector> cv::xfeatures2d::StarDetector::create(int maxSize=45,int responseThreshold=30,int lineThresholdProjected=10,int lineThresholdBinarized=8,int suppressNonmaxSize=5)
```

Комментарий исходника

```
! the full constructor
```

<a id="sym-718298"></a>

## cv::xfeatures2d::BriefDescriptorExtractor::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 133 · prototype

```
CV_WRAP Ptr<BriefDescriptorExtractor> cv::xfeatures2d::BriefDescriptorExtractor::create(int bytes=32,bool use_orientation=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-718299"></a>

## cv::xfeatures2d::LUCID::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 150 · prototype

```
CV_WRAP Ptr<LUCID> cv::xfeatures2d::LUCID::create(const int lucid_kernel=1,const int blur_kernel=2)
```

Комментарий исходника

```
@param lucid_kernel kernel for descriptor construction, where 1=3x3, 2=5x5, 3=7x7 and so forth
@param blur_kernel kernel for blurring image prior to descriptor construction, where 1=3x3, 2=5x5, 3=7x7 and so forth
```

<a id="sym-718300"></a>

## cv::xfeatures2d::LATCH::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 179 · prototype

```
CV_WRAP Ptr<LATCH> cv::xfeatures2d::LATCH::create(int bytes=32,bool rotationInvariance=true,int half_ssd_size=3,double sigma=2.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-718301"></a>

## cv::xfeatures2d::BEBLID::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 224 · prototype

```
CV_WRAP Ptr<BEBLID> cv::xfeatures2d::BEBLID::create(float scale_factor,int n_bits=BEBLID::SIZE_512_BITS)
```

Комментарий исходника

```
@brief Creates the BEBLID descriptor.
@param scale_factor Adjust the sampling window around detected keypoints:
- <b> 1.00f </b> should be the scale for ORB keypoints
- <b> 6.75f </b> should be the scale for SIFT detected keypoints
- <b> 6.25f </b> is default and fits for KAZE, SURF detected keypoints
- <b> 5.00f </b> should be the scale for AKAZE, MSD, AGAST, FAST, BRISK keypoints
@param n_bits Determine the number of bits in the descriptor. Should be either
BEBLID::SIZE_512_BITS or BEBLID::SIZE_256_BITS.
```

<a id="sym-718302"></a>

## cv::xfeatures2d::DAISY::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 250 · prototype

```
CV_WRAP Ptr<DAISY> cv::xfeatures2d::DAISY::create(float radius=15,int q_radius=3,int q_theta=8,int q_hist=8,DAISY::NormalizationType norm=DAISY::NRM_NONE,InputArray H=noArray (),bool interpolation=true,bool use_orientation=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-718303"></a>

## cv::xfeatures2d::DAISY::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 259 · prototype

```
void cv::xfeatures2d::DAISY::compute(InputArray image,std::vector<KeyPoint> & keypoints,OutputArray descriptors)
```

Комментарий исходника

```
@overload
@param image image to extract descriptors
@param keypoints of interest within image
@param descriptors resulted descriptors array
```

<a id="sym-718304"></a>

## cv::xfeatures2d::DAISY::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 261 · prototype

```
void cv::xfeatures2d::DAISY::compute(InputArrayOfArrays images,std::vector<std::vector<KeyPoint>> & keypoints,OutputArrayOfArrays descriptors)
```

Реализация для этой записи пока не установлена.

<a id="sym-718305"></a>

## cv::xfeatures2d::DAISY::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 270 · prototype

```
void cv::xfeatures2d::DAISY::compute(InputArray image,Rect roi,OutputArray descriptors)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718306"></a>

## cv::xfeatures2d::DAISY::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 276 · prototype

```
void cv::xfeatures2d::DAISY::compute(InputArray image,OutputArray descriptors)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718307"></a>

## cv::xfeatures2d::DAISY::GetDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 284 · prototype

```
void cv::xfeatures2d::DAISY::GetDescriptor(double y,double x,int orientation,float * descriptor) const
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718308"></a>

## cv::xfeatures2d::DAISY::GetDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 293 · prototype

```
bool cv::xfeatures2d::DAISY::GetDescriptor(double y,double x,int orientation,float * descriptor,double * H) const
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718309"></a>

## cv::xfeatures2d::DAISY::GetUnnormalizedDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 301 · prototype

```
void cv::xfeatures2d::DAISY::GetUnnormalizedDescriptor(double y,double x,int orientation,float * descriptor) const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718310"></a>

## cv::xfeatures2d::DAISY::GetUnnormalizedDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 310 · prototype

```
bool cv::xfeatures2d::DAISY::GetUnnormalizedDescriptor(double y,double x,int orientation,float * descriptor,double * H) const
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718311"></a>

## cv::xfeatures2d::MSDDetector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 331 · prototype

```
Ptr<MSDDetector> cv::xfeatures2d::MSDDetector::create(int m_patch_radius=3,int m_search_area_radius=5,int m_nms_radius=5,int m_nms_scale_radius=0,float m_th_saliency=250.0f,int m_kNN=4,float m_scale_factor=1.25f,int m_n_scales=-1,bool m_compute_orientation=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-718312"></a>

## cv::xfeatures2d::VGG::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 362 · prototype

```
CV_WRAP Ptr<VGG> cv::xfeatures2d::VGG::create(int desc=VGG::VGG_120,float isigma=1.4f,bool img_normalize=true,bool use_scale_orientation=true,float scale_factor=6.25f,bool dsc_normalize=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-718313"></a>

## cv::xfeatures2d::VGG::setSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 366 · prototype

```
CV_WRAP void cv::xfeatures2d::VGG::setSigma(const float isigma)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718314"></a>

## cv::xfeatures2d::VGG::getSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 367 · prototype

```
CV_WRAP float cv::xfeatures2d::VGG::getSigma() const
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718315"></a>

## cv::xfeatures2d::VGG::setUseNormalizeImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 369 · prototype

```
CV_WRAP void cv::xfeatures2d::VGG::setUseNormalizeImage(const bool img_normalize)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718316"></a>

## cv::xfeatures2d::VGG::getUseNormalizeImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 370 · prototype

```
CV_WRAP bool cv::xfeatures2d::VGG::getUseNormalizeImage() const
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718317"></a>

## cv::xfeatures2d::VGG::setUseScaleOrientation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 372 · prototype

```
CV_WRAP void cv::xfeatures2d::VGG::setUseScaleOrientation(const bool use_scale_orientation)
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718318"></a>

## cv::xfeatures2d::VGG::getUseScaleOrientation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 373 · prototype

```
CV_WRAP bool cv::xfeatures2d::VGG::getUseScaleOrientation() const
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718319"></a>

## cv::xfeatures2d::VGG::setScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 375 · prototype

```
CV_WRAP void cv::xfeatures2d::VGG::setScaleFactor(const float scale_factor)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718320"></a>

## cv::xfeatures2d::VGG::getScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 376 · prototype

```
CV_WRAP float cv::xfeatures2d::VGG::getScaleFactor() const
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718321"></a>

## cv::xfeatures2d::VGG::setUseNormalizeDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 378 · prototype

```
CV_WRAP void cv::xfeatures2d::VGG::setUseNormalizeDescriptor(const bool dsc_normalize)
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718322"></a>

## cv::xfeatures2d::VGG::getUseNormalizeDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 379 · prototype

```
CV_WRAP bool cv::xfeatures2d::VGG::getUseNormalizeDescriptor() const
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718323"></a>

## cv::xfeatures2d::BoostDesc::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 419 · prototype

```
CV_WRAP Ptr<BoostDesc> cv::xfeatures2d::BoostDesc::create(int desc=BoostDesc::BINBOOST_256,bool use_scale_orientation=true,float scale_factor=6.25f)
```

Реализация для этой записи пока не установлена.

<a id="sym-718324"></a>

## cv::xfeatures2d::BoostDesc::setUseScaleOrientation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 422 · prototype

```
CV_WRAP void cv::xfeatures2d::BoostDesc::setUseScaleOrientation(const bool use_scale_orientation)
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718325"></a>

## cv::xfeatures2d::BoostDesc::getUseScaleOrientation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 423 · prototype

```
CV_WRAP bool cv::xfeatures2d::BoostDesc::getUseScaleOrientation() const
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718326"></a>

## cv::xfeatures2d::BoostDesc::setScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 425 · prototype

```
CV_WRAP void cv::xfeatures2d::BoostDesc::setScaleFactor(const float scale_factor)
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718327"></a>

## cv::xfeatures2d::BoostDesc::getScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 426 · prototype

```
CV_WRAP float cv::xfeatures2d::BoostDesc::getScaleFactor() const
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718328"></a>

## cv::xfeatures2d::PCTSignatures::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 497 · prototype

```
CV_WRAP Ptr<PCTSignatures> cv::xfeatures2d::PCTSignatures::create(const int initSampleCount=2000,const int initSeedCount=400,const int pointDistribution=0)
```

Комментарий исходника

```
@brief Creates PCTSignatures algorithm using sample and seed count.
      It generates its own sets of sampling points and clusterization seed indexes.
@param initSampleCount Number of points used for image sampling.
@param initSeedCount Number of initial clusterization seeds.
      Must be lower or equal to initSampleCount
@param pointDistribution Distribution of generated points. Default: UNIFORM.
      Available: UNIFORM, REGULAR, NORMAL.
@return Created algorithm.
```

<a id="sym-718329"></a>

## cv::xfeatures2d::PCTSignatures::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 511 · prototype

```
CV_WRAP Ptr<PCTSignatures> cv::xfeatures2d::PCTSignatures::create(const std::vector<Point2f> & initSamplingPoints,const int initSeedCount)
```

Комментарий исходника

```
@brief Creates PCTSignatures algorithm using pre-generated sampling points
      and number of clusterization seeds. It uses the provided
      sampling points and generates its own clusterization seed indexes.
@param initSamplingPoints Sampling points used in image sampling.
@param initSeedCount Number of initial clusterization seeds.
      Must be lower or equal to initSamplingPoints.size().
@return Created algorithm.
```

<a id="sym-718330"></a>

## cv::xfeatures2d::PCTSignatures::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 523 · prototype

```
CV_WRAP Ptr<PCTSignatures> cv::xfeatures2d::PCTSignatures::create(const std::vector<Point2f> & initSamplingPoints,const std::vector<int> & initClusterSeedIndexes)
```

Комментарий исходника

```
@brief Creates PCTSignatures algorithm using pre-generated sampling points
      and clusterization seeds indexes.
@param initSamplingPoints Sampling points used in image sampling.
@param initClusterSeedIndexes Indexes of initial clusterization seeds.
      Its size must be lower or equal to initSamplingPoints.size().
@return Created algorithm.
```

<a id="sym-718331"></a>

## cv::xfeatures2d::PCTSignatures::computeSignature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 534 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::computeSignature(InputArray image,OutputArray signature) const
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718332"></a>

## cv::xfeatures2d::PCTSignatures::computeSignatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 543 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::computeSignatures(const std::vector<Mat> & images,std::vector<Mat> & signatures) const
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718333"></a>

## cv::xfeatures2d::PCTSignatures::drawSignature

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 559 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::drawSignature(InputArray source,InputArray signature,OutputArray result,float radiusToShorterSideRatio=1.0/8,int borderThickness=1)
```

Комментарий исходника

```
@brief Draws signature in the source image and outputs the result.
      Signatures are visualized as a circle
      with radius based on signature weight
      and color based on signature color.
      Contrast and entropy are not visualized.
@param source Source image.
@param signature Image signature.
@param result Output result.
@param radiusToShorterSideRatio Determines maximal radius of signature in the output image.
@param borderThickness Border thickness of the visualized signature.
```

<a id="sym-718334"></a>

## cv::xfeatures2d::PCTSignatures::generateInitPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 574 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::generateInitPoints(std::vector<Point2f> & initPoints,const int count,int pointDistribution)
```

Комментарий исходника

```
@brief Generates initial sampling points according to selected point distribution.
@param initPoints Output vector where the generated points will be saved.
@param count Number of points to generate.
@param pointDistribution Point distribution selector.
      Available: UNIFORM, REGULAR, NORMAL.
@note Generated coordinates are in range [0..1)
```

<a id="sym-718335"></a>

## cv::xfeatures2d::PCTSignatures::getSampleCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 585 · prototype

```
CV_WRAP int cv::xfeatures2d::PCTSignatures::getSampleCount() const
```

Явное объявление · строки 585–585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718336"></a>

## cv::xfeatures2d::PCTSignatures::getGrayscaleBits

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 592 · prototype

```
CV_WRAP int cv::xfeatures2d::PCTSignatures::getGrayscaleBits() const
```

Явное объявление · строки 592–592

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718337"></a>

## cv::xfeatures2d::PCTSignatures::setGrayscaleBits

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 598 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setGrayscaleBits(int grayscaleBits)
```

Явное объявление · строки 598–598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718338"></a>

## cv::xfeatures2d::PCTSignatures::getWindowRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 605 · prototype

```
CV_WRAP int cv::xfeatures2d::PCTSignatures::getWindowRadius() const
```

Явное объявление · строки 605–605

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718339"></a>

## cv::xfeatures2d::PCTSignatures::setWindowRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 611 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setWindowRadius(int radius)
```

Явное объявление · строки 611–611

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718340"></a>

## cv::xfeatures2d::PCTSignatures::getWeightX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 618 · prototype

```
CV_WRAP float cv::xfeatures2d::PCTSignatures::getWeightX() const
```

Явное объявление · строки 618–618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718341"></a>

## cv::xfeatures2d::PCTSignatures::setWeightX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 623 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setWeightX(float weight)
```

Явное объявление · строки 623–623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718342"></a>

## cv::xfeatures2d::PCTSignatures::getWeightY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 629 · prototype

```
CV_WRAP float cv::xfeatures2d::PCTSignatures::getWeightY() const
```

Явное объявление · строки 629–629

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718343"></a>

## cv::xfeatures2d::PCTSignatures::setWeightY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 634 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setWeightY(float weight)
```

Явное объявление · строки 634–634

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718344"></a>

## cv::xfeatures2d::PCTSignatures::getWeightL

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 640 · prototype

```
CV_WRAP float cv::xfeatures2d::PCTSignatures::getWeightL() const
```

Явное объявление · строки 640–640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718345"></a>

## cv::xfeatures2d::PCTSignatures::setWeightL

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 645 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setWeightL(float weight)
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718346"></a>

## cv::xfeatures2d::PCTSignatures::getWeightA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 651 · prototype

```
CV_WRAP float cv::xfeatures2d::PCTSignatures::getWeightA() const
```

Явное объявление · строки 651–651

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718347"></a>

## cv::xfeatures2d::PCTSignatures::setWeightA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 656 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setWeightA(float weight)
```

Явное объявление · строки 656–656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718348"></a>

## cv::xfeatures2d::PCTSignatures::getWeightB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 662 · prototype

```
CV_WRAP float cv::xfeatures2d::PCTSignatures::getWeightB() const
```

Явное объявление · строки 662–662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718349"></a>

## cv::xfeatures2d::PCTSignatures::setWeightB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 667 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setWeightB(float weight)
```

Явное объявление · строки 667–667

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718350"></a>

## cv::xfeatures2d::PCTSignatures::getWeightContrast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 673 · prototype

```
CV_WRAP float cv::xfeatures2d::PCTSignatures::getWeightContrast() const
```

Явное объявление · строки 673–673

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718351"></a>

## cv::xfeatures2d::PCTSignatures::setWeightContrast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 678 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setWeightContrast(float weight)
```

Явное объявление · строки 678–678

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718352"></a>

## cv::xfeatures2d::PCTSignatures::getWeightEntropy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 684 · prototype

```
CV_WRAP float cv::xfeatures2d::PCTSignatures::getWeightEntropy() const
```

Явное объявление · строки 684–684

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718353"></a>

## cv::xfeatures2d::PCTSignatures::setWeightEntropy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 689 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setWeightEntropy(float weight)
```

Явное объявление · строки 689–689

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718354"></a>

## cv::xfeatures2d::PCTSignatures::getSamplingPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 695 · prototype

```
CV_WRAP std::vector<Point2f> cv::xfeatures2d::PCTSignatures::getSamplingPoints() const
```

Явное объявление · строки 695–695

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718355"></a>

## cv::xfeatures2d::PCTSignatures::setWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 713 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setWeight(int idx,float value)
```

Явное объявление · строки 713–713

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718356"></a>

## cv::xfeatures2d::PCTSignatures::setWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 727 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setWeights(const std::vector<float> & weights)
```

Явное объявление · строки 727–727

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718357"></a>

## cv::xfeatures2d::PCTSignatures::setTranslation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 743 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setTranslation(int idx,float value)
```

Явное объявление · строки 743–743

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718358"></a>

## cv::xfeatures2d::PCTSignatures::setTranslations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 757 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setTranslations(const std::vector<float> & translations)
```

Явное объявление · строки 757–757

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718359"></a>

## cv::xfeatures2d::PCTSignatures::setSamplingPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 764 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setSamplingPoints(std::vector<Point2f> samplingPoints)
```

Явное объявление · строки 764–764

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718360"></a>

## cv::xfeatures2d::PCTSignatures::getInitSeedIndexes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 772 · prototype

```
CV_WRAP std::vector<int> cv::xfeatures2d::PCTSignatures::getInitSeedIndexes() const
```

Явное объявление · строки 772–772

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718361"></a>

## cv::xfeatures2d::PCTSignatures::setInitSeedIndexes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 776 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setInitSeedIndexes(std::vector<int> initSeedIndexes)
```

Явное объявление · строки 776–776

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718362"></a>

## cv::xfeatures2d::PCTSignatures::getInitSeedCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 780 · prototype

```
CV_WRAP int cv::xfeatures2d::PCTSignatures::getInitSeedCount() const
```

Явное объявление · строки 780–780

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718363"></a>

## cv::xfeatures2d::PCTSignatures::getIterationCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 787 · prototype

```
CV_WRAP int cv::xfeatures2d::PCTSignatures::getIterationCount() const
```

Явное объявление · строки 787–787

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718364"></a>

## cv::xfeatures2d::PCTSignatures::setIterationCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 793 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setIterationCount(int iterationCount)
```

Явное объявление · строки 793–793

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718365"></a>

## cv::xfeatures2d::PCTSignatures::getMaxClustersCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 799 · prototype

```
CV_WRAP int cv::xfeatures2d::PCTSignatures::getMaxClustersCount() const
```

Явное объявление · строки 799–799

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718366"></a>

## cv::xfeatures2d::PCTSignatures::setMaxClustersCount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 804 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setMaxClustersCount(int maxClustersCount)
```

Явное объявление · строки 804–804

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718367"></a>

## cv::xfeatures2d::PCTSignatures::getClusterMinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 811 · prototype

```
CV_WRAP int cv::xfeatures2d::PCTSignatures::getClusterMinSize() const
```

Явное объявление · строки 811–811

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718368"></a>

## cv::xfeatures2d::PCTSignatures::setClusterMinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 817 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setClusterMinSize(int clusterMinSize)
```

Явное объявление · строки 817–817

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718369"></a>

## cv::xfeatures2d::PCTSignatures::getJoiningDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 824 · prototype

```
CV_WRAP float cv::xfeatures2d::PCTSignatures::getJoiningDistance() const
```

Явное объявление · строки 824–824

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718370"></a>

## cv::xfeatures2d::PCTSignatures::setJoiningDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 830 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setJoiningDistance(float joiningDistance)
```

Явное объявление · строки 830–830

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718371"></a>

## cv::xfeatures2d::PCTSignatures::getDropThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 835 · prototype

```
CV_WRAP float cv::xfeatures2d::PCTSignatures::getDropThreshold() const
```

Явное объявление · строки 835–835

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718372"></a>

## cv::xfeatures2d::PCTSignatures::setDropThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 839 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setDropThreshold(float dropThreshold)
```

Явное объявление · строки 839–839

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718373"></a>

## cv::xfeatures2d::PCTSignatures::getDistanceFunction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 844 · prototype

```
CV_WRAP int cv::xfeatures2d::PCTSignatures::getDistanceFunction() const
```

Явное объявление · строки 844–844

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718374"></a>

## cv::xfeatures2d::PCTSignatures::setDistanceFunction

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 849 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignatures::setDistanceFunction(int distanceFunction)
```

Явное объявление · строки 849–849

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718375"></a>

## cv::xfeatures2d::PCTSignaturesSQFD::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 874 · prototype

```
CV_WRAP Ptr<PCTSignaturesSQFD> cv::xfeatures2d::PCTSignaturesSQFD::create(const int distanceFunction=3,const int similarityFunction=2,const float similarityParameter=1.0f)
```

Комментарий исходника

```
@brief Creates the algorithm instance using selected distance function,
      similarity function and similarity function parameter.
@param distanceFunction Distance function selector. Default: L2
      Available: L0_25, L0_5, L1, L2, L2SQUARED, L5, L_INFINITY
@param similarityFunction Similarity function selector. Default: HEURISTIC
      Available: MINUS, GAUSSIAN, HEURISTIC
@param similarityParameter Parameter of the similarity function.
```

<a id="sym-718376"></a>

## cv::xfeatures2d::PCTSignaturesSQFD::computeQuadraticFormDistance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 884 · prototype

```
CV_WRAP float cv::xfeatures2d::PCTSignaturesSQFD::computeQuadraticFormDistance(InputArray _signature0,InputArray _signature1) const
```

Явное объявление · строки 884–884

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718377"></a>

## cv::xfeatures2d::PCTSignaturesSQFD::computeQuadraticFormDistances

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 895 · prototype

```
CV_WRAP void cv::xfeatures2d::PCTSignaturesSQFD::computeQuadraticFormDistances(const Mat & sourceSignature,const std::vector<Mat> & imageSignatures,std::vector<float> & distances) const
```

Явное объявление · строки 895–895

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718378"></a>

## cv::xfeatures2d::Elliptic_KeyPoint::Elliptic_KeyPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 911 · prototype

```
cv::xfeatures2d::Elliptic_KeyPoint::Elliptic_KeyPoint()
```

Вхождение вызова · строки 911–911

```
911 В теле другой функции вызывается Elliptic_KeyPoint(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-718379"></a>

## cv::xfeatures2d::Elliptic_KeyPoint::Elliptic_KeyPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 912 · prototype

```
cv::xfeatures2d::Elliptic_KeyPoint::Elliptic_KeyPoint(Point2f pt,float angle,Size axes,float size,float si)
```

Реализация для этой записи пока не установлена.

<a id="sym-718380"></a>

## cv::xfeatures2d::Elliptic_KeyPoint::~Elliptic_KeyPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 913 · prototype

```
cv::xfeatures2d::Elliptic_KeyPoint::~Elliptic_KeyPoint()
```

Реализация для этой записи пока не установлена.

<a id="sym-718381"></a>

## cv::xfeatures2d::HarrisLaplaceFeatureDetector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 931 · prototype

```
CV_WRAP Ptr<HarrisLaplaceFeatureDetector> cv::xfeatures2d::HarrisLaplaceFeatureDetector::create(int numOctaves=6,float corn_thresh=0.01f,float DOG_thresh=0.01f,int maxCorners=5000,int num_layers=4)
```

Комментарий исходника

```
@brief Creates a new implementation instance.

@param numOctaves the number of octaves in the scale-space pyramid
@param corn_thresh the threshold for the Harris cornerness measure
@param DOG_thresh the threshold for the Difference-of-Gaussians scale selection
@param maxCorners the maximum number of corners to consider
@param num_layers the number of intermediate scales per octave
```

<a id="sym-718382"></a>

## cv::xfeatures2d::AffineFeature2D::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 956 · prototype

```
Ptr<AffineFeature2D> cv::xfeatures2d::AffineFeature2D::create(Ptr<FeatureDetector> keypoint_detector,Ptr<DescriptorExtractor> descriptor_extractor)
```

Комментарий исходника

```
@brief Creates an instance wrapping the given keypoint detector and
descriptor extractor.
```

<a id="sym-718383"></a>

## cv::xfeatures2d::AffineFeature2D::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 964 · function

```
Ptr<AffineFeature2D> cv::xfeatures2d::AffineFeature2D::create(Ptr<FeatureDetector> keypoint_detector)
```

Возвращает результат create с аргументами keypoint_detector, keypoint_detector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 964–968

```
967 Возвращает create(keypoint_detector, keypoint_detector)
```

<a id="sym-718384"></a>

## cv::xfeatures2d::AffineFeature2D::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 975 · prototype

```
void cv::xfeatures2d::AffineFeature2D::detect(InputArray image,CV_OUT std::vector<Elliptic_KeyPoint> & keypoints,InputArray mask=noArray ())
```

Явное объявление · строки 975–975

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718385"></a>

## cv::xfeatures2d::AffineFeature2D::detectAndCompute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 985 · prototype

```
void cv::xfeatures2d::AffineFeature2D::detectAndCompute(InputArray image,InputArray mask,CV_OUT std::vector<Elliptic_KeyPoint> & keypoints,OutputArray descriptors,bool useProvidedKeypoints=false)
```

Явное объявление · строки 985–985

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718386"></a>

## cv::xfeatures2d::TBMR::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1013 · prototype

```
CV_WRAP Ptr<TBMR> cv::xfeatures2d::TBMR::create(int min_area=60,float max_area_relative=0.01f,float scale_factor=1.25f,int n_scales=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-718387"></a>

## cv::xfeatures2d::TBMR::setMinArea

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1018 · prototype

```
CV_WRAP void cv::xfeatures2d::TBMR::setMinArea(int minArea)
```

Явное объявление · строки 1018–1018

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718388"></a>

## cv::xfeatures2d::TBMR::getMinArea

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1019 · prototype

```
CV_WRAP int cv::xfeatures2d::TBMR::getMinArea() const
```

Явное объявление · строки 1019–1019

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718389"></a>

## cv::xfeatures2d::TBMR::setMaxAreaRelative

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1020 · prototype

```
CV_WRAP void cv::xfeatures2d::TBMR::setMaxAreaRelative(float maxArea)
```

Явное объявление · строки 1020–1020

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718390"></a>

## cv::xfeatures2d::TBMR::getMaxAreaRelative

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1021 · prototype

```
CV_WRAP float cv::xfeatures2d::TBMR::getMaxAreaRelative() const
```

Явное объявление · строки 1021–1021

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718391"></a>

## cv::xfeatures2d::TBMR::setScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1022 · prototype

```
CV_WRAP void cv::xfeatures2d::TBMR::setScaleFactor(float scale_factor)
```

Явное объявление · строки 1022–1022

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718392"></a>

## cv::xfeatures2d::TBMR::getScaleFactor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1023 · prototype

```
CV_WRAP float cv::xfeatures2d::TBMR::getScaleFactor() const
```

Явное объявление · строки 1023–1023

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718393"></a>

## cv::xfeatures2d::TBMR::setNScales

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1024 · prototype

```
CV_WRAP void cv::xfeatures2d::TBMR::setNScales(int n_scales)
```

Явное объявление · строки 1024–1024

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718394"></a>

## cv::xfeatures2d::TBMR::getNScales

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1025 · prototype

```
CV_WRAP int cv::xfeatures2d::TBMR::getNScales() const
```

Явное объявление · строки 1025–1025

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718395"></a>

## cv::xfeatures2d::FASTForPointSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1043 · prototype

```
CV_EXPORTS void cv::xfeatures2d::FASTForPointSet(InputArray image,CV_IN_OUT std::vector<KeyPoint> & keypoints,int threshold,bool nonmaxSuppression=true,cv::FastFeatureDetector::DetectorType type=FastFeatureDetector::TYPE_9_16)
```

Комментарий исходника

```
@brief Estimates cornerness for prespecified KeyPoints using the FAST algorithm

@param image grayscale image where keypoints (corners) are detected.
@param keypoints keypoints which should be tested to fit the FAST criteria. Keypoints not being
detected as corners are removed.
@param threshold threshold on difference between intensity of the central pixel and pixels of a
circle around this pixel.
@param nonmaxSuppression if true, non-maximum suppression is applied to detected corners
(keypoints).
@param type one of the three neighborhoods as defined in the paper:
FastFeatureDetector::TYPE_9_16, FastFeatureDetector::TYPE_7_12,
FastFeatureDetector::TYPE_5_8

Detects corners using the FAST algorithm by @cite Rosten06 .
```

<a id="sym-718396"></a>

## cv::xfeatures2d::matchGMS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1068 · prototype

```
CV_EXPORTS_W void cv::xfeatures2d::matchGMS(const Size & size1,const Size & size2,const std::vector<KeyPoint> & keypoints1,const std::vector<KeyPoint> & keypoints2,const std::vector<DMatch> & matches1to2,CV_OUT std::vector<DMatch> & matchesGMS,const bool withRotation=false,const bool withScale=false,const double thresholdFactor=6.0)
```

Комментарий исходника

```
@brief GMS (Grid-based Motion Statistics) feature matching strategy described in @cite Bian2017gms .
@param size1 Input size of image1.
@param size2 Input size of image2.
@param keypoints1 Input keypoints of image1.
@param keypoints2 Input keypoints of image2.
@param matches1to2 Input 1-nearest neighbor matches.
@param matchesGMS Matches returned by the GMS matching strategy.
@param withRotation Take rotation transformation into account.
@param withScale Take scale transformation into account.
@param thresholdFactor The higher, the less matches.
@note
Since GMS works well when the number of features is large, we recommend to use the ORB feature and set FastThreshold to 0 to get as many as possible features quickly.
If matching results are not satisfying, please add more features. (We use 10000 for images with 640 X 480).
If your images have big rotation and scale changes, please set withRotation or withScale to true.
```

<a id="sym-718397"></a>

## cv::xfeatures2d::matchLOGOS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d.hpp, строка 1083 · prototype

```
CV_EXPORTS_W void cv::xfeatures2d::matchLOGOS(const std::vector<KeyPoint> & keypoints1,const std::vector<KeyPoint> & keypoints2,const std::vector<int> & nn1,const std::vector<int> & nn2,std::vector<DMatch> & matches1to2)
```

Комментарий исходника

```
@brief LOGOS (Local geometric support for high-outlier spatial verification) feature matching strategy described in @cite Lowry2018LOGOSLG .
@param keypoints1 Input keypoints of image1.
@param keypoints2 Input keypoints of image2.
@param nn1 Index to the closest BoW centroid for each descriptors of image1.
@param nn2 Index to the closest BoW centroid for each descriptors of image2.
@param matches1to2 Matches returned by the LOGOS matching strategy.
@note
This matching strategy is suitable for features matching against large scale database.
First step consists in constructing the bag-of-words (BoW) from a representative image database.
Image descriptors are then represented by their closest codevector (nearest BoW centroid).
```

<a id="sym-718398"></a>

## cv::cuda::SURF_CUDA::SURF_CUDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 102 · prototype

```
cv::cuda::SURF_CUDA::SURF_CUDA()
```

Комментарий исходника

```
! the default constructor
```

<a id="sym-718399"></a>

## cv::cuda::SURF_CUDA::SURF_CUDA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 104 · prototype

```
cv::cuda::SURF_CUDA::SURF_CUDA(double _hessianThreshold,int _nOctaves=4,int _nOctaveLayers=2,bool _extended=false,float _keypointsRatio=0.01f,bool _upright=false)
```

Комментарий исходника

```
! the full constructor taking all the necessary parameters
```

<a id="sym-718400"></a>

## cv::cuda::SURF_CUDA::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 117 · prototype

```
CV_WRAP Ptr<SURF_CUDA> cv::cuda::SURF_CUDA::create(double _hessianThreshold,int _nOctaves=4,int _nOctaveLayers=2,bool _extended=false,float _keypointsRatio=0.01f,bool _upright=false)
```

Комментарий исходника

```
@param _hessianThreshold Threshold for hessian keypoint detector used in SURF.
@param _nOctaves Number of pyramid octaves the keypoint detector will use.
@param _nOctaveLayers Number of octave layers within each octave.
@param _extended Extended descriptor flag (true - use extended 128-element descriptors; false - use
64-element descriptors).
@param _keypointsRatio
@param _upright Up-right or rotated features flag (true - do not compute orientation of features;
false - compute orientation).
```

<a id="sym-718401"></a>

## cv::cuda::SURF_CUDA::descriptorSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 121 · prototype

```
CV_WRAP int cv::cuda::SURF_CUDA::descriptorSize() const
```

Комментарий исходника

```
! returns the descriptor size in float's (64 or 128)
```

<a id="sym-718402"></a>

## cv::cuda::SURF_CUDA::defaultNorm

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 123 · prototype

```
CV_WRAP int cv::cuda::SURF_CUDA::defaultNorm() const
```

Комментарий исходника

```
! returns the default norm type
```

<a id="sym-718403"></a>

## cv::cuda::SURF_CUDA::uploadKeypoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 126 · prototype

```
void cv::cuda::SURF_CUDA::uploadKeypoints(const std::vector<KeyPoint> & keypoints,GpuMat & keypointsGPU)
```

Комментарий исходника

```
! upload host keypoints to device memory
```

<a id="sym-718404"></a>

## cv::cuda::SURF_CUDA::downloadKeypoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 128 · prototype

```
CV_WRAP void cv::cuda::SURF_CUDA::downloadKeypoints(const GpuMat & keypointsGPU,CV_OUT std::vector<KeyPoint> & keypoints)
```

Комментарий исходника

```
! download keypoints from device to host memory
```

<a id="sym-718405"></a>

## cv::cuda::SURF_CUDA::downloadDescriptors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 131 · prototype

```
void cv::cuda::SURF_CUDA::downloadDescriptors(const GpuMat & descriptorsGPU,std::vector<float> & descriptors)
```

Комментарий исходника

```
! download descriptors from device to host memory
```

<a id="sym-718406"></a>

## cv::cuda::SURF_CUDA::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 143 · prototype

```
void cv::cuda::SURF_CUDA::operator ()(const GpuMat & img,const GpuMat & mask,GpuMat & keypoints)
```

Комментарий исходника

```
! finds the keypoints using fast hessian detector used in SURF
! supports CV_8UC1 images
! keypoints will have nFeature cols and 6 rows
! keypoints.ptr<float>(X_ROW)[i] will contain x coordinate of i'th feature
! keypoints.ptr<float>(Y_ROW)[i] will contain y coordinate of i'th feature
! keypoints.ptr<float>(LAPLACIAN_ROW)[i] will contain laplacian sign of i'th feature
! keypoints.ptr<float>(OCTAVE_ROW)[i] will contain octave of i'th feature
! keypoints.ptr<float>(SIZE_ROW)[i] will contain size of i'th feature
! keypoints.ptr<float>(ANGLE_ROW)[i] will contain orientation of i'th feature
! keypoints.ptr<float>(HESSIAN_ROW)[i] will contain response of i'th feature
```

<a id="sym-718407"></a>

## cv::cuda::SURF_CUDA::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 146 · prototype

```
void cv::cuda::SURF_CUDA::operator ()(const GpuMat & img,const GpuMat & mask,GpuMat & keypoints,GpuMat & descriptors,bool useProvidedKeypoints=false)
```

Комментарий исходника

```
! finds the keypoints and computes their descriptors.
! Optionally it can compute descriptors for the user-provided keypoints and recompute keypoints direction
```

<a id="sym-718408"></a>

## cv::cuda::SURF_CUDA::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 155 · function

```
CV_WRAP void cv::cuda::SURF_CUDA::detect(const GpuMat & img,const GpuMat & mask,CV_OUT GpuMat & keypoints)
```

AST · строки 155–157

```
156 Вызывает (*this)(img, mask, keypoints)
```

<a id="sym-718409"></a>

## cv::cuda::SURF_CUDA::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 159 · prototype

```
void cv::cuda::SURF_CUDA::operator ()(const GpuMat & img,const GpuMat & mask,std::vector<KeyPoint> & keypoints)
```

Реализация для этой записи пока не установлена.

<a id="sym-718410"></a>

## cv::cuda::SURF_CUDA::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 160 · prototype

```
void cv::cuda::SURF_CUDA::operator ()(const GpuMat & img,const GpuMat & mask,std::vector<KeyPoint> & keypoints,GpuMat & descriptors,bool useProvidedKeypoints=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-718411"></a>

## cv::cuda::SURF_CUDA::detectWithDescriptors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 171 · function

```
CV_WRAP void cv::cuda::SURF_CUDA::detectWithDescriptors(const GpuMat & img,const GpuMat & mask,CV_OUT GpuMat & keypoints,CV_OUT GpuMat & descriptors,bool useProvidedKeypoints=false)
```

AST · строки 171–174

```
173 Вызывает (*this)(img, mask, keypoints, descriptors, useProvidedKeypoints)
```

<a id="sym-718412"></a>

## cv::cuda::SURF_CUDA::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 176 · prototype

```
void cv::cuda::SURF_CUDA::operator ()(const GpuMat & img,const GpuMat & mask,std::vector<KeyPoint> & keypoints,std::vector<float> & descriptors,bool useProvidedKeypoints=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-718413"></a>

## cv::cuda::SURF_CUDA::releaseMemory

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/cuda.hpp, строка 179 · prototype

```
void cv::cuda::SURF_CUDA::releaseMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-718414"></a>

## cv::xfeatures2d::SURF::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/nonfree.hpp, строка 94 · prototype

```
CV_WRAP Ptr<SURF> cv::xfeatures2d::SURF::create(double hessianThreshold=100,int nOctaves=4,int nOctaveLayers=3,bool extended=false,bool upright=false)
```

Комментарий исходника

```
@param hessianThreshold Threshold for hessian keypoint detector used in SURF.
@param nOctaves Number of pyramid octaves the keypoint detector will use.
@param nOctaveLayers Number of octave layers within each octave.
@param extended Extended descriptor flag (true - use extended 128-element descriptors; false - use
64-element descriptors).
@param upright Up-right or rotated features flag (true - do not compute orientation of features;
false - compute orientation).
```

<a id="sym-718415"></a>

## cv::xfeatures2d::SURF::setHessianThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/nonfree.hpp, строка 98 · prototype

```
CV_WRAP void cv::xfeatures2d::SURF::setHessianThreshold(double hessianThreshold)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718416"></a>

## cv::xfeatures2d::SURF::getHessianThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/nonfree.hpp, строка 99 · prototype

```
CV_WRAP double cv::xfeatures2d::SURF::getHessianThreshold() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718417"></a>

## cv::xfeatures2d::SURF::setNOctaves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/nonfree.hpp, строка 101 · prototype

```
CV_WRAP void cv::xfeatures2d::SURF::setNOctaves(int nOctaves)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718418"></a>

## cv::xfeatures2d::SURF::getNOctaves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/nonfree.hpp, строка 102 · prototype

```
CV_WRAP int cv::xfeatures2d::SURF::getNOctaves() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718419"></a>

## cv::xfeatures2d::SURF::setNOctaveLayers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/nonfree.hpp, строка 104 · prototype

```
CV_WRAP void cv::xfeatures2d::SURF::setNOctaveLayers(int nOctaveLayers)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718420"></a>

## cv::xfeatures2d::SURF::getNOctaveLayers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/nonfree.hpp, строка 105 · prototype

```
CV_WRAP int cv::xfeatures2d::SURF::getNOctaveLayers() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718421"></a>

## cv::xfeatures2d::SURF::setExtended

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/nonfree.hpp, строка 107 · prototype

```
CV_WRAP void cv::xfeatures2d::SURF::setExtended(bool extended)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718422"></a>

## cv::xfeatures2d::SURF::getExtended

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/nonfree.hpp, строка 108 · prototype

```
CV_WRAP bool cv::xfeatures2d::SURF::getExtended() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718423"></a>

## cv::xfeatures2d::SURF::setUpright

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/nonfree.hpp, строка 110 · prototype

```
CV_WRAP void cv::xfeatures2d::SURF::setUpright(bool upright)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718424"></a>

## cv::xfeatures2d::SURF::getUpright

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xfeatures2d/nonfree.hpp, строка 111 · prototype

```
CV_WRAP bool cv::xfeatures2d::SURF::getUpright() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718425"></a>

## cv::ximgproc::niBlackThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc.hpp, строка 176 · prototype

```
CV_EXPORTS_W void cv::ximgproc::niBlackThreshold(InputArray _src,OutputArray _dst,double maxValue,int type,int blockSize,double k,int binarizationMethod=BINARIZATION_NIBLACK,double r=128)
```

Комментарий исходника

```
@brief Performs thresholding on input images using Niblack's technique or some of the
popular variations it inspired.

The function transforms a grayscale image to a binary image according to the formulae:
-   **THRESH_BINARY**
\f[dst(x,y) =  \fork{\texttt{maxValue}}{if \(src(x,y) > T(x,y)\)}{0}{otherwise}\f]
-   **THRESH_BINARY_INV**
\f[dst(x,y) =  \fork{0}{if \(src(x,y) > T(x,y)\)}{\texttt{maxValue}}{otherwise}\f]
where \f$T(x,y)\f$ is a threshold calculated individually for each pixel.

The threshold value \f$T(x, y)\f$ is determined based on the binarization method chosen. For
classic Niblack, it is the mean minus \f$ k \f$ times standard deviation of
\f$\texttt{blockSize} \times\texttt{blockSize}\f$ neighborhood of \f$(x, y)\f$.

The function can't process the image in-place.

@param _src Source 8-bit single-channel image.
@param _dst Destination image of the same size and the same type as src.
@param maxValue Non-zero value assigned to the pixels for which the condition is satisfied,
used with the THRESH_BINARY and THRESH_BINARY_INV thresholding types.
@param type Thresholding type, see cv::ThresholdTypes.
@param blockSize Size of a pixel neighborhood that is used to calculate a threshold value
for the pixel: 3, 5, 7, and so on.
@param k The user-adjustable parameter used by Niblack and inspired techniques. For Niblack, this is
normally a value between 0 and 1 that is multiplied with the standard deviation and subtracted from
the mean.
@param binarizationMethod Binarization method to use. By default, Niblack's technique is used.
Other techniques can be specified, see cv::ximgproc::LocalBinarizationMethods.
@param r The user-adjustable parameter used by Sauvola's technique. This is the dynamic range
of standard deviation.
@sa  threshold, adaptiveThreshold
```

<a id="sym-718426"></a>

## cv::ximgproc::thinning

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc.hpp, строка 189 · prototype

```
CV_EXPORTS_W void cv::ximgproc::thinning(InputArray src,OutputArray dst,int thinningType=THINNING_ZHANGSUEN)
```

Комментарий исходника

```
@brief Applies a binary blob thinning operation, to achieve a skeletization of the input image.

The function transforms a binary blob image into a skeletized form using the technique of Zhang-Suen.

@param src Source 8-bit single-channel image, containing binary blobs, with blobs having 255 pixel values.
@param dst Destination image of the same size and the same type as src. The function can work in-place.
@param thinningType Value that defines which thinning algorithm should be used. See cv::ximgproc::ThinningTypes
```

<a id="sym-718427"></a>

## cv::ximgproc::anisotropicDiffusion

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc.hpp, строка 211 · prototype

```
CV_EXPORTS_W void cv::ximgproc::anisotropicDiffusion(InputArray src,OutputArray dst,float alpha,float K,int niters)
```

Комментарий исходника

```
@brief Performs anisotropic diffusion on an image.

The function applies Perona-Malik anisotropic diffusion to an image. This is the solution to the partial differential equation:

\f[{\frac  {\partial I}{\partial t}}={\mathrm  {div}}\left(c(x,y,t)\nabla I\right)=\nabla c\cdot \nabla I+c(x,y,t)\Delta I\f]

Suggested functions for c(x,y,t) are:

\f[c\left(\|\nabla I\|\right)=e^{{-\left(\|\nabla I\|/K\right)^{2}}}\f]

or

\f[ c\left(\|\nabla I\|\right)={\frac {1}{1+\left({\frac  {\|\nabla I\|}{K}}\right)^{2}}} \f]

@param src Source image with 3 channels.
@param dst Destination image of the same size and the same number of channels as src .
@param alpha The amount of time to step forward by on each iteration (normally, it's between 0 and 1).
@param K sensitivity to the edges
@param niters The number of iterations
```

<a id="sym-718428"></a>

## cv::ximgproc::BrightEdges

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/brightedges.hpp, строка 48 · prototype

```
CV_EXPORTS_W void cv::ximgproc::BrightEdges(Mat & _original,Mat & _edgeview,int contrast=1,int shortrange=3,int longrange=9)
```

Реализация для этой записи пока не установлена.

<a id="sym-718429"></a>

## cv::ximgproc::createQuaternionImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/color_match.hpp, строка 22 · prototype

```
CV_EXPORTS_W void cv::ximgproc::createQuaternionImage(InputArray img,OutputArray qimg)
```

Комментарий исходника

```
@brief   creates a quaternion image.

@param   img         Source 8-bit, 32-bit or 64-bit image, with 3-channel image.
@param   qimg        result CV_64FC4 a quaternion image( 4 chanels zero channel and B,G,R).
```

<a id="sym-718430"></a>

## cv::ximgproc::qconj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/color_match.hpp, строка 30 · prototype

```
CV_EXPORTS_W void cv::ximgproc::qconj(InputArray qimg,OutputArray qcimg)
```

Комментарий исходника

```
@brief   calculates conjugate of a quaternion image.

@param   qimg         quaternion image.
@param   qcimg        conjugate of qimg
```

<a id="sym-718431"></a>

## cv::ximgproc::qunitary

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/color_match.hpp, строка 37 · prototype

```
CV_EXPORTS_W void cv::ximgproc::qunitary(InputArray qimg,OutputArray qnimg)
```

Комментарий исходника

```
@brief   divides each element by its modulus.

@param   qimg         quaternion image.
@param   qnimg        conjugate of qimg
```

<a id="sym-718432"></a>

## cv::ximgproc::qmultiply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/color_match.hpp, строка 45 · prototype

```
CV_EXPORTS_W void cv::ximgproc::qmultiply(InputArray src1,InputArray src2,OutputArray dst)
```

Комментарий исходника

```
@brief   Calculates the per-element quaternion product of two arrays

@param   src1         quaternion image.
@param   src2         quaternion image.
@param   dst        product dst(I)=src1(I) . src2(I)
```

<a id="sym-718433"></a>

## cv::ximgproc::qdft

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/color_match.hpp, строка 54 · prototype

```
CV_EXPORTS_W void cv::ximgproc::qdft(InputArray img,OutputArray qimg,int flags,bool sideLeft)
```

Комментарий исходника

```
@brief    Performs a forward or inverse Discrete quaternion Fourier transform of a 2D quaternion array.

@param   img        quaternion image.
@param   qimg       quaternion image in dual space.
@param   flags      quaternion image in dual space. only DFT_INVERSE flags is supported
@param   sideLeft   true the hypercomplex exponential is to be multiplied on the left (false on the right ).
```

<a id="sym-718434"></a>

## cv::ximgproc::colorMatchTemplate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/color_match.hpp, строка 62 · prototype

```
CV_EXPORTS_W void cv::ximgproc::colorMatchTemplate(InputArray img,InputArray templ,OutputArray result)
```

Комментарий исходника

```
@brief    Compares a color template against overlapped color image regions.

@param   img        Image where the search is running. It must be 3 channels image
@param   templ       Searched template. It must be not greater than the source image and have 3 channels
@param   result     Map of comparison results. It must be single-channel 64-bit floating-point
```

<a id="sym-718435"></a>

## cv::ximgproc::GradientDericheY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/deriche_filter.hpp, строка 60 · prototype

```
CV_EXPORTS_W void cv::ximgproc::GradientDericheY(InputArray op,OutputArray dst,double alpha,double omega)
```

Комментарий исходника

```
@brief   Applies Y Deriche filter to an image.

For more details about this implementation, please see http://citeseerx.ist.psu.edu/viewdoc/download?doi=10.1.1.476.5736&rep=rep1&type=pdf

@param   op         Source 8-bit or 16bit image, 1-channel or 3-channel image.
@param   dst        result CV_32FC image with same number of channel than _op.
@param   alpha double see paper
@param   omega   double see paper
```

<a id="sym-718436"></a>

## cv::ximgproc::GradientDericheX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/deriche_filter.hpp, строка 72 · prototype

```
CV_EXPORTS_W void cv::ximgproc::GradientDericheX(InputArray op,OutputArray dst,double alpha,double omega)
```

Комментарий исходника

```
@brief   Applies X Deriche filter to an image.

For more details about this implementation, please see http://citeseerx.ist.psu.edu/viewdoc/download?doi=10.1.1.476.5736&rep=rep1&type=pdf

@param   op         Source 8-bit or 16bit image, 1-channel or 3-channel image.
@param   dst        result CV_32FC image with same number of channel than _op.
@param   alpha double see paper
@param   omega   double see paper
```

<a id="sym-718437"></a>

## cv::ximgproc::DisparityFilter::filter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 75 · prototype

```
CV_WRAP void cv::ximgproc::DisparityFilter::filter(InputArray disparity_map_left,InputArray left_view,OutputArray filtered_disparity_map,InputArray disparity_map_right=Mat (),Rect ROI=Rect (),InputArray right_view=Mat ())
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718438"></a>

## cv::ximgproc::DisparityWLSFilter::getLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 90 · prototype

```
CV_WRAP double cv::ximgproc::DisparityWLSFilter::getLambda()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718439"></a>

## cv::ximgproc::DisparityWLSFilter::setLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 92 · prototype

```
CV_WRAP void cv::ximgproc::DisparityWLSFilter::setLambda(double _lambda)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718440"></a>

## cv::ximgproc::DisparityWLSFilter::getSigmaColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 97 · prototype

```
CV_WRAP double cv::ximgproc::DisparityWLSFilter::getSigmaColor()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718441"></a>

## cv::ximgproc::DisparityWLSFilter::setSigmaColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 99 · prototype

```
CV_WRAP void cv::ximgproc::DisparityWLSFilter::setSigmaColor(double _sigma_color)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718442"></a>

## cv::ximgproc::DisparityWLSFilter::getLRCthresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 106 · prototype

```
CV_WRAP int cv::ximgproc::DisparityWLSFilter::getLRCthresh()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718443"></a>

## cv::ximgproc::DisparityWLSFilter::setLRCthresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 108 · prototype

```
CV_WRAP void cv::ximgproc::DisparityWLSFilter::setLRCthresh(int _LRC_thresh)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718444"></a>

## cv::ximgproc::DisparityWLSFilter::getDepthDiscontinuityRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 112 · prototype

```
CV_WRAP int cv::ximgproc::DisparityWLSFilter::getDepthDiscontinuityRadius()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718445"></a>

## cv::ximgproc::DisparityWLSFilter::setDepthDiscontinuityRadius

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 114 · prototype

```
CV_WRAP void cv::ximgproc::DisparityWLSFilter::setDepthDiscontinuityRadius(int _disc_radius)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718446"></a>

## cv::ximgproc::DisparityWLSFilter::getConfidenceMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 119 · prototype

```
CV_WRAP Mat cv::ximgproc::DisparityWLSFilter::getConfidenceMap()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718447"></a>

## cv::ximgproc::DisparityWLSFilter::getROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 122 · prototype

```
CV_WRAP Rect cv::ximgproc::DisparityWLSFilter::getROI()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718448"></a>

## cv::ximgproc::createDisparityWLSFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 131 · prototype

```
CV_EXPORTS_W Ptr<DisparityWLSFilter> cv::ximgproc::createDisparityWLSFilter(Ptr<StereoMatcher> matcher_left)
```

Реализация для этой записи пока не установлена.

<a id="sym-718449"></a>

## cv::ximgproc::createRightMatcher

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 139 · prototype

```
CV_EXPORTS_W Ptr<StereoMatcher> cv::ximgproc::createRightMatcher(Ptr<StereoMatcher> matcher_left)
```

Реализация для этой записи пока не установлена.

<a id="sym-718450"></a>

## cv::ximgproc::createDisparityWLSFilterGeneric

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 149 · prototype

```
CV_EXPORTS_W Ptr<DisparityWLSFilter> cv::ximgproc::createDisparityWLSFilterGeneric(bool use_confidence)
```

Реализация для этой записи пока не установлена.

<a id="sym-718451"></a>

## cv::ximgproc::readGT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 164 · prototype

```
CV_EXPORTS_W int cv::ximgproc::readGT(String src_path,OutputArray dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-718452"></a>

## cv::ximgproc::computeMSE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 177 · prototype

```
CV_EXPORTS_W double cv::ximgproc::computeMSE(InputArray GT,InputArray src,Rect ROI)
```

Реализация для этой записи пока не установлена.

<a id="sym-718453"></a>

## cv::ximgproc::computeBadPixelPercent

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 193 · prototype

```
CV_EXPORTS_W double cv::ximgproc::computeBadPixelPercent(InputArray GT,InputArray src,Rect ROI,int thresh=24)
```

Реализация для этой записи пока не установлена.

<a id="sym-718454"></a>

## cv::ximgproc::getDisparityVis

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/disparity_filter.hpp, строка 204 · prototype

```
CV_EXPORTS_W void cv::ximgproc::getDisparityVis(InputArray src,OutputArray dst,double scale=1.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-718455"></a>

## cv::ximgproc::EdgeDrawing::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 35 · prototype

```
CV_WRAP cv::ximgproc::EdgeDrawing::Params::Params()
```

Реализация для этой записи пока не установлена.

<a id="sym-718456"></a>

## cv::ximgproc::EdgeDrawing::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 58 · prototype

```
void cv::ximgproc::EdgeDrawing::Params::read(const FileNode & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-718457"></a>

## cv::ximgproc::EdgeDrawing::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 59 · prototype

```
void cv::ximgproc::EdgeDrawing::Params::write(FileStorage & fs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-718458"></a>

## cv::ximgproc::EdgeDrawing::detectEdges

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 66 · prototype

```
CV_WRAP void cv::ximgproc::EdgeDrawing::detectEdges(InputArray src)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718459"></a>

## cv::ximgproc::EdgeDrawing::getEdgeImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 67 · prototype

```
CV_WRAP void cv::ximgproc::EdgeDrawing::getEdgeImage(OutputArray dst)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718460"></a>

## cv::ximgproc::EdgeDrawing::getGradientImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 68 · prototype

```
CV_WRAP void cv::ximgproc::EdgeDrawing::getGradientImage(OutputArray dst)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718461"></a>

## cv::ximgproc::EdgeDrawing::getSegments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 72 · prototype

```
CV_WRAP std::vector<std::vector<Point>> cv::ximgproc::EdgeDrawing::getSegments()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718462"></a>

## cv::ximgproc::EdgeDrawing::getSegmentIndicesOfLines

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 76 · prototype

```
CV_WRAP std::vector<int> cv::ximgproc::EdgeDrawing::getSegmentIndicesOfLines() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718463"></a>

## cv::ximgproc::EdgeDrawing::detectLines

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 83 · prototype

```
CV_WRAP void cv::ximgproc::EdgeDrawing::detectLines(OutputArray lines)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718464"></a>

## cv::ximgproc::EdgeDrawing::detectEllipses

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 90 · prototype

```
CV_WRAP void cv::ximgproc::EdgeDrawing::detectEllipses(OutputArray ellipses)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718465"></a>

## cv::ximgproc::EdgeDrawing::setParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 98 · prototype

```
CV_WRAP void cv::ximgproc::EdgeDrawing::setParams(const EdgeDrawing::Params & parameters)
```

Комментарий исходника

```
@brief sets parameters.

this function is meant to be used for parameter setting in other languages than c++.
```

<a id="sym-718466"></a>

## cv::ximgproc::EdgeDrawing::~EdgeDrawing

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 99 · function

```
cv::ximgproc::EdgeDrawing::~EdgeDrawing()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-718467"></a>

## cv::ximgproc::createEdgeDrawing

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_drawing.hpp, строка 104 · prototype

```
CV_EXPORTS_W Ptr<EdgeDrawing> cv::ximgproc::createEdgeDrawing()
```

Комментарий исходника

```
@brief Creates a smart pointer to a EdgeDrawing object and initializes it
```

<a id="sym-718468"></a>

## cv::ximgproc::DTFilter::filter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 79 · prototype

```
CV_WRAP void cv::ximgproc::DTFilter::filter(InputArray src,OutputArray dst,int dDepth=-1)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718469"></a>

## cv::ximgproc::createDTFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 102 · prototype

```
CV_EXPORTS_W Ptr<DTFilter> cv::ximgproc::createDTFilter(InputArray guide,double sigmaSpatial,double sigmaColor,int mode=DTF_NC,int numIters=3)
```

Реализация для этой записи пока не установлена.

<a id="sym-718470"></a>

## cv::ximgproc::dtFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 121 · prototype

```
CV_EXPORTS_W void cv::ximgproc::dtFilter(InputArray guide,InputArray src,OutputArray dst,double sigmaSpatial,double sigmaColor,int mode=DTF_NC,int numIters=3)
```

Реализация для этой записи пока не установлена.

<a id="sym-718471"></a>

## cv::ximgproc::GuidedFilter::filter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 143 · prototype

```
CV_WRAP void cv::ximgproc::GuidedFilter::filter(InputArray src,OutputArray dst,int dDepth=-1)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718472"></a>

## cv::ximgproc::createGuidedFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 158 · prototype

```
CV_EXPORTS_W Ptr<GuidedFilter> cv::ximgproc::createGuidedFilter(InputArray guide,int radius,double eps)
```

Комментарий исходника

```
@brief Factory method, create instance of GuidedFilter and produce initialization routines.

@param guide guided image (or array of images) with up to 3 channels, if it have more then 3
channels then only first 3 channels will be used.

@param radius radius of Guided Filter.

@param eps regularization term of Guided Filter. \f${eps}^2\f$ is similar to the sigma in the color
space into bilateralFilter.

For more details about Guided Filter parameters, see the original article @cite Kaiming10 .
```

<a id="sym-718473"></a>

## cv::ximgproc::guidedFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 180 · prototype

```
CV_EXPORTS_W void cv::ximgproc::guidedFilter(InputArray guide,InputArray src,OutputArray dst,int radius,double eps,int dDepth=-1)
```

Комментарий исходника

```
@brief Simple one-line Guided Filter call.

If you have multiple images to filter with the same guided image then use GuidedFilter interface to
avoid extra computations on initialization stage.

@param guide guided image (or array of images) with up to 3 channels, if it have more then 3
channels then only first 3 channels will be used.

@param src filtering image with any numbers of channels.

@param dst output image.

@param radius radius of Guided Filter.

@param eps regularization term of Guided Filter. \f${eps}^2\f$ is similar to the sigma in the color
space into bilateralFilter.

@param dDepth optional depth of the output image.

@sa bilateralFilter, dtFilter, amFilter
```

<a id="sym-718474"></a>

## cv::ximgproc::AdaptiveManifoldFilter::filter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 214 · prototype

```
CV_WRAP void cv::ximgproc::AdaptiveManifoldFilter::filter(InputArray src,OutputArray dst,InputArray joint=noArray ())
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718475"></a>

## cv::ximgproc::AdaptiveManifoldFilter::collectGarbage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 216 · prototype

```
CV_WRAP void cv::ximgproc::AdaptiveManifoldFilter::collectGarbage()
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718476"></a>

## cv::ximgproc::AdaptiveManifoldFilter::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 218 · prototype

```
CV_WRAP Ptr<AdaptiveManifoldFilter> cv::ximgproc::AdaptiveManifoldFilter::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-718477"></a>

## cv::ximgproc::AdaptiveManifoldFilter::getSigmaS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 221 · prototype

```
double cv::ximgproc::AdaptiveManifoldFilter::getSigmaS() const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718478"></a>

## cv::ximgproc::AdaptiveManifoldFilter::setSigmaS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 223 · prototype

```
void cv::ximgproc::AdaptiveManifoldFilter::setSigmaS(double val)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718479"></a>

## cv::ximgproc::AdaptiveManifoldFilter::getSigmaR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 225 · prototype

```
double cv::ximgproc::AdaptiveManifoldFilter::getSigmaR() const
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718480"></a>

## cv::ximgproc::AdaptiveManifoldFilter::setSigmaR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 227 · prototype

```
void cv::ximgproc::AdaptiveManifoldFilter::setSigmaR(double val)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718481"></a>

## cv::ximgproc::AdaptiveManifoldFilter::getTreeHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 229 · prototype

```
int cv::ximgproc::AdaptiveManifoldFilter::getTreeHeight() const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718482"></a>

## cv::ximgproc::AdaptiveManifoldFilter::setTreeHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 231 · prototype

```
void cv::ximgproc::AdaptiveManifoldFilter::setTreeHeight(int val)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718483"></a>

## cv::ximgproc::AdaptiveManifoldFilter::getPCAIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 233 · prototype

```
int cv::ximgproc::AdaptiveManifoldFilter::getPCAIterations() const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718484"></a>

## cv::ximgproc::AdaptiveManifoldFilter::setPCAIterations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 235 · prototype

```
void cv::ximgproc::AdaptiveManifoldFilter::setPCAIterations(int val)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718485"></a>

## cv::ximgproc::AdaptiveManifoldFilter::getAdjustOutliers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 237 · prototype

```
bool cv::ximgproc::AdaptiveManifoldFilter::getAdjustOutliers() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718486"></a>

## cv::ximgproc::AdaptiveManifoldFilter::setAdjustOutliers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 239 · prototype

```
void cv::ximgproc::AdaptiveManifoldFilter::setAdjustOutliers(bool val)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718487"></a>

## cv::ximgproc::AdaptiveManifoldFilter::getUseRNG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 241 · prototype

```
bool cv::ximgproc::AdaptiveManifoldFilter::getUseRNG() const
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718488"></a>

## cv::ximgproc::AdaptiveManifoldFilter::setUseRNG

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 243 · prototype

```
void cv::ximgproc::AdaptiveManifoldFilter::setUseRNG(bool val)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718489"></a>

## cv::ximgproc::createAMFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 262 · prototype

```
CV_EXPORTS_W Ptr<AdaptiveManifoldFilter> cv::ximgproc::createAMFilter(double sigma_s,double sigma_r,bool adjust_outliers=false)
```

Комментарий исходника

```
@brief Factory method, create instance of AdaptiveManifoldFilter and produce some initialization routines.

@param sigma_s spatial standard deviation.

@param sigma_r color space standard deviation, it is similar to the sigma in the color space into
bilateralFilter.

@param adjust_outliers optional, specify perform outliers adjust operation or not, (Eq. 9) in the
original paper.

For more details about Adaptive Manifold Filter parameters, see the original article @cite Gastal12 .

@note Joint images with CV_8U and CV_16U depth converted to images with CV_32F depth and [0; 1]
color range before processing. Hence color space sigma sigma_r must be in [0; 1] range, unlike same
sigmas in bilateralFilter and dtFilter functions.
```

<a id="sym-718490"></a>

## cv::ximgproc::amFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 284 · prototype

```
CV_EXPORTS_W void cv::ximgproc::amFilter(InputArray joint,InputArray src,OutputArray dst,double sigma_s,double sigma_r,bool adjust_outliers=false)
```

Комментарий исходника

```
@brief Simple one-line Adaptive Manifold Filter call.

@param joint joint (also called as guided) image or array of images with any numbers of channels.

@param src filtering image with any numbers of channels.

@param dst output image.

@param sigma_s spatial standard deviation.

@param sigma_r color space standard deviation, it is similar to the sigma in the color space into
bilateralFilter.

@param adjust_outliers optional, specify perform outliers adjust operation or not, (Eq. 9) in the
original paper.

@note Joint images with CV_8U and CV_16U depth converted to images with CV_32F depth and [0; 1]
color range before processing. Hence color space sigma sigma_r must be in [0; 1] range, unlike same
sigmas in bilateralFilter and dtFilter functions. @sa bilateralFilter, dtFilter, guidedFilter
```

<a id="sym-718491"></a>

## cv::ximgproc::jointBilateralFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 317 · prototype

```
CV_EXPORTS_W void cv::ximgproc::jointBilateralFilter(InputArray joint,InputArray src,OutputArray dst,int d,double sigmaColor,double sigmaSpace,int borderType=BORDER_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-718492"></a>

## cv::ximgproc::bilateralTextureFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 339 · prototype

```
CV_EXPORTS_W void cv::ximgproc::bilateralTextureFilter(InputArray src,OutputArray dst,int fr=3,int numIter=1,double sigmaAlpha=-1.,double sigmaAvg=-1.)
```

Реализация для этой записи пока не установлена.

<a id="sym-718493"></a>

## cv::ximgproc::rollingGuidanceFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 373 · prototype

```
CV_EXPORTS_W void cv::ximgproc::rollingGuidanceFilter(InputArray src,OutputArray dst,int d=-1,double sigmaColor=25,double sigmaSpace=3,int numOfIter=4,int borderType=BORDER_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-718494"></a>

## cv::ximgproc::FastBilateralSolverFilter::filter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 395 · prototype

```
CV_WRAP void cv::ximgproc::FastBilateralSolverFilter::filter(InputArray src,InputArray confidence,OutputArray dst)
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718495"></a>

## cv::ximgproc::createFastBilateralSolverFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 417 · prototype

```
CV_EXPORTS_W Ptr<FastBilateralSolverFilter> cv::ximgproc::createFastBilateralSolverFilter(InputArray guide,double sigma_spatial,double sigma_luma,double sigma_chroma,double lambda=128.0,int num_iter=25,double max_tol=1e-5)
```

Комментарий исходника

```
@brief Factory method, create instance of FastBilateralSolverFilter and execute the initialization routines.

@param guide image serving as guide for filtering. It should have 8-bit depth and either 1 or 3 channels.

@param sigma_spatial parameter, that is similar to spatial space sigma (bandwidth) in bilateralFilter.

@param sigma_luma parameter, that is similar to luma space sigma (bandwidth) in bilateralFilter.

@param sigma_chroma parameter, that is similar to chroma space sigma (bandwidth) in bilateralFilter.

@param lambda smoothness strength parameter for solver.

@param num_iter number of iterations used for solver, 25 is usually enough.

@param max_tol convergence tolerance used for solver.

For more details about the Fast Bilateral Solver parameters, see the original paper @cite BarronPoole2016.
```

<a id="sym-718496"></a>

## cv::ximgproc::fastBilateralSolverFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 448 · prototype

```
CV_EXPORTS_W void cv::ximgproc::fastBilateralSolverFilter(InputArray guide,InputArray src,InputArray confidence,OutputArray dst,double sigma_spatial=8,double sigma_luma=8,double sigma_chroma=8,double lambda=128.0,int num_iter=25,double max_tol=1e-5)
```

Комментарий исходника

```
@brief Simple one-line Fast Bilateral Solver filter call. If you have multiple images to filter with the same
guide then use FastBilateralSolverFilter interface to avoid extra computations.

@param guide image serving as guide for filtering. It should have 8-bit depth and either 1 or 3 channels.

@param src source image for filtering with unsigned 8-bit or signed 16-bit or floating-point 32-bit depth and up to 4 channels.

@param confidence confidence image with unsigned 8-bit or floating-point 32-bit confidence and 1 channel.

@param dst destination image.

@param sigma_spatial parameter, that is similar to spatial space sigma (bandwidth) in bilateralFilter.

@param sigma_luma parameter, that is similar to luma space sigma (bandwidth) in bilateralFilter.

@param sigma_chroma parameter, that is similar to chroma space sigma (bandwidth) in bilateralFilter.

@param lambda smoothness strength parameter for solver.

@param num_iter number of iterations used for solver, 25 is usually enough.

@param max_tol convergence tolerance used for solver.

For more details about the Fast Bilateral Solver parameters, see the original paper @cite BarronPoole2016.

@note Confidence images with CV_8U depth are expected to in [0, 255] and CV_32F in [0, 1] range.
```

<a id="sym-718497"></a>

## cv::ximgproc::FastGlobalSmootherFilter::filter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 466 · prototype

```
CV_WRAP void cv::ximgproc::FastGlobalSmootherFilter::filter(InputArray src,OutputArray dst)
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718498"></a>

## cv::ximgproc::createFastGlobalSmootherFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 489 · prototype

```
CV_EXPORTS_W Ptr<FastGlobalSmootherFilter> cv::ximgproc::createFastGlobalSmootherFilter(InputArray guide,double lambda,double sigma_color,double lambda_attenuation=0.25,int num_iter=3)
```

Комментарий исходника

```
@brief Factory method, create instance of FastGlobalSmootherFilter and execute the initialization routines.

@param guide image serving as guide for filtering. It should have 8-bit depth and either 1 or 3 channels.

@param lambda parameter defining the amount of regularization

@param sigma_color parameter, that is similar to color space sigma in bilateralFilter.

@param lambda_attenuation internal parameter, defining how much lambda decreases after each iteration. Normally,
it should be 0.25. Setting it to 1.0 may lead to streaking artifacts.

@param num_iter number of iterations used for filtering, 3 is usually enough.

For more details about Fast Global Smoother parameters, see the original paper @cite Min2014. However, please note that
there are several differences. Lambda attenuation described in the paper is implemented a bit differently so do not
expect the results to be identical to those from the paper; sigma_color values from the paper should be multiplied by 255.0 to
achieve the same effect. Also, in case of image filtering where source and guide image are the same, authors
propose to dynamically update the guide image after each iteration. To maximize the performance this feature
was not implemented here.
```

<a id="sym-718499"></a>

## cv::ximgproc::fastGlobalSmootherFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 509 · prototype

```
CV_EXPORTS_W void cv::ximgproc::fastGlobalSmootherFilter(InputArray guide,InputArray src,OutputArray dst,double lambda,double sigma_color,double lambda_attenuation=0.25,int num_iter=3)
```

Комментарий исходника

```
@brief Simple one-line Fast Global Smoother filter call. If you have multiple images to filter with the same
guide then use FastGlobalSmootherFilter interface to avoid extra computations.

@param guide image serving as guide for filtering. It should have 8-bit depth and either 1 or 3 channels.

@param src source image for filtering with unsigned 8-bit or signed 16-bit or floating-point 32-bit depth and up to 4 channels.

@param dst destination image.

@param lambda parameter defining the amount of regularization

@param sigma_color parameter, that is similar to color space sigma in bilateralFilter.

@param lambda_attenuation internal parameter, defining how much lambda decreases after each iteration. Normally,
it should be 0.25. Setting it to 1.0 may lead to streaking artifacts.

@param num_iter number of iterations used for filtering, 3 is usually enough.
```

<a id="sym-718500"></a>

## cv::ximgproc::l0Smooth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edge_filter.hpp, строка 523 · prototype

```
CV_EXPORTS_W void cv::ximgproc::l0Smooth(InputArray src,OutputArray dst,double lambda=0.02,double kappa=2.0)
```

Комментарий исходника

```
@brief Global image smoothing via L0 gradient minimization.

@param src source image for filtering with unsigned 8-bit or signed 16-bit or floating-point depth.

@param dst destination image.

@param lambda parameter defining the smooth term weight.

@param kappa parameter defining the increasing factor of the weight of the gradient data term.

For more details about L0 Smoother, see the original paper @cite xu2011image.
```

<a id="sym-718501"></a>

## cv::ximgproc::EdgeBoxes::getBoundingBoxes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 79 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::getBoundingBoxes(InputArray edge_map,InputArray orientation_map,CV_OUT std::vector<Rect> & boxes,OutputArray scores=noArray ())
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718502"></a>

## cv::ximgproc::EdgeBoxes::getAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 83 · prototype

```
CV_WRAP float cv::ximgproc::EdgeBoxes::getAlpha() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718503"></a>

## cv::ximgproc::EdgeBoxes::setAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 86 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setAlpha(float value)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718504"></a>

## cv::ximgproc::EdgeBoxes::getBeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 90 · prototype

```
CV_WRAP float cv::ximgproc::EdgeBoxes::getBeta() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718505"></a>

## cv::ximgproc::EdgeBoxes::setBeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 93 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setBeta(float value)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718506"></a>

## cv::ximgproc::EdgeBoxes::getEta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 97 · prototype

```
CV_WRAP float cv::ximgproc::EdgeBoxes::getEta() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718507"></a>

## cv::ximgproc::EdgeBoxes::setEta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 100 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setEta(float value)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718508"></a>

## cv::ximgproc::EdgeBoxes::getMinScore

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 104 · prototype

```
CV_WRAP float cv::ximgproc::EdgeBoxes::getMinScore() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718509"></a>

## cv::ximgproc::EdgeBoxes::setMinScore

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 107 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setMinScore(float value)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718510"></a>

## cv::ximgproc::EdgeBoxes::getMaxBoxes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 111 · prototype

```
CV_WRAP int cv::ximgproc::EdgeBoxes::getMaxBoxes() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718511"></a>

## cv::ximgproc::EdgeBoxes::setMaxBoxes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 114 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setMaxBoxes(int value)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718512"></a>

## cv::ximgproc::EdgeBoxes::getEdgeMinMag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 118 · prototype

```
CV_WRAP float cv::ximgproc::EdgeBoxes::getEdgeMinMag() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718513"></a>

## cv::ximgproc::EdgeBoxes::setEdgeMinMag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 121 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setEdgeMinMag(float value)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718514"></a>

## cv::ximgproc::EdgeBoxes::getEdgeMergeThr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 125 · prototype

```
CV_WRAP float cv::ximgproc::EdgeBoxes::getEdgeMergeThr() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718515"></a>

## cv::ximgproc::EdgeBoxes::setEdgeMergeThr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 128 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setEdgeMergeThr(float value)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718516"></a>

## cv::ximgproc::EdgeBoxes::getClusterMinMag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 132 · prototype

```
CV_WRAP float cv::ximgproc::EdgeBoxes::getClusterMinMag() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718517"></a>

## cv::ximgproc::EdgeBoxes::setClusterMinMag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 135 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setClusterMinMag(float value)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718518"></a>

## cv::ximgproc::EdgeBoxes::getMaxAspectRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 139 · prototype

```
CV_WRAP float cv::ximgproc::EdgeBoxes::getMaxAspectRatio() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718519"></a>

## cv::ximgproc::EdgeBoxes::setMaxAspectRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 142 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setMaxAspectRatio(float value)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718520"></a>

## cv::ximgproc::EdgeBoxes::getMinBoxArea

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 146 · prototype

```
CV_WRAP float cv::ximgproc::EdgeBoxes::getMinBoxArea() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718521"></a>

## cv::ximgproc::EdgeBoxes::setMinBoxArea

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 149 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setMinBoxArea(float value)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718522"></a>

## cv::ximgproc::EdgeBoxes::getGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 153 · prototype

```
CV_WRAP float cv::ximgproc::EdgeBoxes::getGamma() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718523"></a>

## cv::ximgproc::EdgeBoxes::setGamma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 156 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setGamma(float value)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718524"></a>

## cv::ximgproc::EdgeBoxes::getKappa

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 160 · prototype

```
CV_WRAP float cv::ximgproc::EdgeBoxes::getKappa() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718525"></a>

## cv::ximgproc::EdgeBoxes::setKappa

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 163 · prototype

```
CV_WRAP void cv::ximgproc::EdgeBoxes::setKappa(float value)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718526"></a>

## cv::ximgproc::createEdgeBoxes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgeboxes.hpp, строка 183 · prototype

```
CV_EXPORTS_W Ptr<EdgeBoxes> cv::ximgproc::createEdgeBoxes(float alpha=0.65f,float beta=0.75f,float eta=1,float minScore=0.01f,int maxBoxes=10000,float edgeMinMag=0.1f,float edgeMergeThr=0.5f,float clusterMinMag=0.5f,float maxAspectRatio=3,float minBoxArea=1000,float gamma=2,float kappa=1.5f)
```

Реализация для этой записи пока не установлена.

<a id="sym-718527"></a>

## cv::ximgproc::edgePreservingFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/edgepreserving_filter.hpp, строка 27 · prototype

```
CV_EXPORTS_W void cv::ximgproc::edgePreservingFilter(InputArray src,OutputArray dst,int d,double threshold)
```

Комментарий исходника

```
@brief Smoothes an image using the Edge-Preserving filter.

The function smoothes Gaussian noise as well as salt & pepper noise.
For more details about this implementation, please see
[ReiWoe18]  Reich, S. and Wörgötter, F. and Dellen, B. (2018). A Real-Time Edge-Preserving Denoising Filter. Proceedings of the 13th International Joint Conference on Computer Vision, Imaging and Computer Graphics Theory and Applications (VISIGRAPP): Visapp, 85-94, 4. DOI: 10.5220/0006509000850094.

@param src Source 8-bit 3-channel image.
@param dst Destination image of the same size and type as src.
@param d Diameter of each pixel neighborhood that is used during filtering. Must be greater or equal 3.
@param threshold Threshold, which distinguishes between noise, outliers, and data.
```

<a id="sym-718528"></a>

## cv::ximgproc::covarianceEstimation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/estimated_covariance.hpp, строка 77 · prototype

```
CV_EXPORTS_W void cv::ximgproc::covarianceEstimation(InputArray src,OutputArray dst,int windowRows,int windowCols)
```

Реализация для этой записи пока не установлена.

<a id="sym-718529"></a>

## cv::ximgproc::FastHoughTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fast_hough_transform.hpp, строка 133 · prototype

```
CV_EXPORTS_W void cv::ximgproc::FastHoughTransform(InputArray src,OutputArray dst,int dstMatDepth,int angleRange=ARO_315_135,int op=FHT_ADD,int makeSkew=HDO_DESKEW)
```

Комментарий исходника

```
@brief   Calculates 2D Fast Hough transform of an image.
@param   dst         The destination image, result of transformation.
@param   src         The source (input) image.
@param   dstMatDepth The depth of destination image
@param   op          The operation to be applied, see cv::HoughOp
@param   angleRange  The part of Hough space to calculate, see cv::AngleRangeOption
@param   makeSkew    Specifies to do or not to do image skewing, see cv::HoughDeskewOption

The function calculates the fast Hough transform for full, half or quarter
range of angles.
```

<a id="sym-718530"></a>

## cv::ximgproc::HoughPoint2Line

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fast_hough_transform.hpp, строка 155 · prototype

```
CV_EXPORTS_W Vec4i cv::ximgproc::HoughPoint2Line(const Point & houghPoint,InputArray srcImgInfo,int angleRange=ARO_315_135,int makeSkew=HDO_DESKEW,int rules=RO_IGNORE_BORDERS)
```

Комментарий исходника

```
@brief   Calculates coordinates of line segment corresponded by point in Hough space.
@param   houghPoint  Point in Hough space.
@param   srcImgInfo The source (input) image of Hough transform.
@param   angleRange  The part of Hough space where point is situated, see cv::AngleRangeOption
@param   makeSkew    Specifies to do or not to do image skewing, see cv::HoughDeskewOption
@param   rules       Specifies strictness of line segment calculating, see cv::RulesOption
@retval  [Vec4i]     Coordinates of line segment corresponded by point in Hough space.
@remarks If rules parameter set to RO_STRICT
then returned line cut along the border of source image.
@remarks If rules parameter set to RO_WEAK then in case of point, which belongs
the incorrect part of Hough image, returned line will not intersect source image.

The function calculates coordinates of line segment corresponded by point in Hough space.
```

<a id="sym-718531"></a>

## cv::ximgproc::FastLineDetector::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fast_line_detector.hpp, строка 44 · prototype

```
CV_WRAP void cv::ximgproc::FastLineDetector::detect(InputArray image,OutputArray lines)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718532"></a>

## cv::ximgproc::FastLineDetector::drawSegments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fast_line_detector.hpp, строка 54 · prototype

```
CV_WRAP void cv::ximgproc::FastLineDetector::drawSegments(InputOutputArray image,InputArray lines,bool draw_arrow=false,Scalar linecolor=Scalar (0,0,255),int linethickness=1)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718533"></a>

## cv::ximgproc::FastLineDetector::~FastLineDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fast_line_detector.hpp, строка 57 · function

```
cv::ximgproc::FastLineDetector::~FastLineDetector()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-718534"></a>

## cv::ximgproc::createFastLineDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fast_line_detector.hpp, строка 71 · prototype

```
CV_EXPORTS_W Ptr<FastLineDetector> cv::ximgproc::createFastLineDetector(int length_threshold=10,float distance_threshold=1.414213562f,double canny_th1=50.0,double canny_th2=50.0,int canny_aperture_size=3,bool do_merge=false)
```

Комментарий исходника

```
@brief Creates a smart pointer to a FastLineDetector object and initializes it

@param length_threshold    Segment shorter than this will be discarded
@param distance_threshold  A point placed from a hypothesis line
segment farther than this will be regarded as an outlier
@param canny_th1           First threshold for hysteresis procedure in Canny()
@param canny_th2           Second threshold for hysteresis procedure in Canny()
@param canny_aperture_size Aperturesize for the sobel operator in Canny().
If zero, Canny() is not applied and the input image is taken as an edge image.
@param do_merge            If true, incremental merging of segments will be performed
```

<a id="sym-718535"></a>

## cv::ximgproc::ContourFitting::frequencyInit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 28 · prototype

```
void cv::ximgproc::ContourFitting::frequencyInit()
```

Реализация для этой записи пока не установлена.

<a id="sym-718536"></a>

## cv::ximgproc::ContourFitting::fAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 29 · prototype

```
void cv::ximgproc::ContourFitting::fAlpha(double x,double & fn,double & df)
```

Реализация для этой записи пока не установлена.

<a id="sym-718537"></a>

## cv::ximgproc::ContourFitting::distance

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 30 · prototype

```
double cv::ximgproc::ContourFitting::distance(std::complex<double> r,double alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-718538"></a>

## cv::ximgproc::ContourFitting::newtonRaphson

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 31 · prototype

```
double cv::ximgproc::ContourFitting::newtonRaphson(double x1,double x2)
```

Реализация для этой записи пока не установлена.

<a id="sym-718539"></a>

## cv::ximgproc::ContourFitting::ContourFitting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 38 · function

```
cv::ximgproc::ContourFitting::ContourFitting(int ctr=1024,int fd=16)
```

AST · строки 38–38

```
38 Инициализирует — :ctrSize(ctr),fdSize(fd)
38 Пустое тело функции.
```

<a id="sym-718540"></a>

## cv::ximgproc::ContourFitting::estimateTransformation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 47 · prototype

```
void cv::ximgproc::ContourFitting::estimateTransformation(InputArray src,InputArray dst,OutputArray alphaPhiST,double * dist=0,bool fdContour=false)
```

Комментарий исходника

```
@brief Fit two closed curves using fourier descriptors. More details in @cite PersoonFu1977 and @cite BergerRaghunathan1998

@param src Contour defining first shape.
@param dst Contour defining second shape (Target).
@param alphaPhiST : \f$ \alpha \f$=alphaPhiST(0,0), \f$ \phi \f$=alphaPhiST(0,1) (in radian), s=alphaPhiST(0,2), Tx=alphaPhiST(0,3), Ty=alphaPhiST(0,4) rotation center
@param dist distance between src and dst after matching.
@param fdContour false then src and dst are contours and true src and dst are fourier descriptors.
```

<a id="sym-718541"></a>

## cv::ximgproc::ContourFitting::estimateTransformation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 56 · prototype

```
CV_WRAP void cv::ximgproc::ContourFitting::estimateTransformation(InputArray src,InputArray dst,OutputArray alphaPhiST,CV_OUT double & dist,bool fdContour=false)
```

Комментарий исходника

```
@brief Fit two closed curves using fourier descriptors. More details in @cite PersoonFu1977 and @cite BergerRaghunathan1998

@param src Contour defining first shape.
@param dst Contour defining second shape (Target).
@param alphaPhiST : \f$ \alpha \f$=alphaPhiST(0,0), \f$ \phi \f$=alphaPhiST(0,1) (in radian), s=alphaPhiST(0,2), Tx=alphaPhiST(0,3), Ty=alphaPhiST(0,4) rotation center
@param dist distance between src and dst after matching.
@param fdContour false then src and dst are contours and true src and dst are fourier descriptors.
```

<a id="sym-718542"></a>

## cv::ximgproc::ContourFitting::setCtrSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 61 · prototype

```
CV_WRAP void cv::ximgproc::ContourFitting::setCtrSize(int n)
```

Комментарий исходника

```
@brief set number of Fourier descriptors used in estimateTransformation

@param n number of Fourier descriptors equal to number of contour points after resampling.
```

<a id="sym-718543"></a>

## cv::ximgproc::ContourFitting::setFDSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 66 · prototype

```
CV_WRAP void cv::ximgproc::ContourFitting::setFDSize(int n)
```

Комментарий исходника

```
@brief set number of Fourier descriptors when estimateTransformation used vector<Point>

@param n number of fourier descriptors used for optimal curve matching.
```

<a id="sym-718544"></a>

## cv::ximgproc::ContourFitting::getCtrSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 70 · function

```
CV_WRAP int cv::ximgproc::ContourFitting::getCtrSize()
```

AST · строки 70–70

```
70 Возвращает ctrSize
```

<a id="sym-718545"></a>

## cv::ximgproc::ContourFitting::getFDSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 74 · function

```
CV_WRAP int cv::ximgproc::ContourFitting::getFDSize()
```

AST · строки 74–74

```
74 Возвращает fdSize
```

<a id="sym-718546"></a>

## cv::ximgproc::fourierDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 87 · prototype

```
CV_EXPORTS_W void cv::ximgproc::fourierDescriptor(InputArray src,OutputArray dst,int nbElt=-1,int nbFD=-1)
```

Комментарий исходника

```
@brief   Fourier descriptors for planed closed curves

For more details about this implementation, please see @cite PersoonFu1977

@param   src   contour type vector<Point> , vector<Point2f>  or vector<Point2d>
@param   dst   Mat of type CV_64FC2 and nbElt rows A VERIFIER
@param   nbElt number of rows in dst or getOptimalDFTSize rows if nbElt=-1
@param   nbFD number of FD return in dst dst = [FD(1...nbFD/2) FD(nbFD/2-nbElt+1...:nbElt)]
```

<a id="sym-718547"></a>

## cv::ximgproc::transformFD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 97 · prototype

```
CV_EXPORTS_W void cv::ximgproc::transformFD(InputArray src,InputArray t,OutputArray dst,bool fdContour=true)
```

Комментарий исходника

```
@brief   transform a contour

@param   src   contour or Fourier Descriptors if fd is true
@param   t   transform Mat given by estimateTransformation
@param   dst   Mat of type CV_64FC2 and nbElt rows
@param   fdContour true src are Fourier Descriptors. fdContour false src is a contour
```

<a id="sym-718548"></a>

## cv::ximgproc::contourSampling

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 106 · prototype

```
CV_EXPORTS_W void cv::ximgproc::contourSampling(InputArray src,OutputArray out,int nbElt)
```

Комментарий исходника

```
@brief   Contour sampling .

@param   src   contour type vector<Point> , vector<Point2f>  or vector<Point2d>
@param   out   Mat of type CV_64FC2 and nbElt rows
@param   nbElt number of points in out contour
```

<a id="sym-718549"></a>

## cv::ximgproc::createContourFitting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/fourier_descriptors.hpp, строка 114 · prototype

```
CV_EXPORTS_W Ptr<ContourFitting> cv::ximgproc::createContourFitting(int ctr=1024,int fd=16)
```

Комментарий исходника

```
@brief create ContourFitting algorithm object

@param ctr number of Fourier descriptors equal to number of contour points after resampling.
@param fd Contour defining second shape (Target).
```

<a id="sym-718550"></a>

## cv::ximgproc::SuperpixelLSC::getNumberOfSuperpixels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/lsc.hpp, строка 78 · prototype

```
CV_WRAP int cv::ximgproc::SuperpixelLSC::getNumberOfSuperpixels() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718551"></a>

## cv::ximgproc::SuperpixelLSC::iterate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/lsc.hpp, строка 94 · prototype

```
CV_WRAP void cv::ximgproc::SuperpixelLSC::iterate(int num_iterations=10)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718552"></a>

## cv::ximgproc::SuperpixelLSC::getLabels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/lsc.hpp, строка 106 · prototype

```
CV_WRAP void cv::ximgproc::SuperpixelLSC::getLabels(OutputArray labels_out) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718553"></a>

## cv::ximgproc::SuperpixelLSC::getLabelContourMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/lsc.hpp, строка 118 · prototype

```
CV_WRAP void cv::ximgproc::SuperpixelLSC::getLabelContourMask(OutputArray image,bool thick_line=true) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718554"></a>

## cv::ximgproc::SuperpixelLSC::enforceLabelConnectivity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/lsc.hpp, строка 129 · prototype

```
CV_WRAP void cv::ximgproc::SuperpixelLSC::enforceLabelConnectivity(int min_element_size=25)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718555"></a>

## cv::ximgproc::createSuperpixelLSC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/lsc.hpp, строка 150 · prototype

```
CV_EXPORTS_W Ptr<SuperpixelLSC> cv::ximgproc::createSuperpixelLSC(InputArray image,int region_size=10,float ratio=0.075f)
```

Реализация для этой записи пока не установлена.

<a id="sym-718556"></a>

## cv::ximgproc::GradientPaillouY

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/paillou_filter.hpp, строка 61 · prototype

```
CV_EXPORTS void cv::ximgproc::GradientPaillouY(InputArray op,OutputArray _dst,double alpha,double omega)
```

Комментарий исходника

```
@brief   Applies Paillou filter to an image.

For more details about this implementation, please see @cite paillou1997detecting

@param   op          Source CV_8U(S) or CV_16U(S), 1-channel or 3-channels image.
@param   _dst        result CV_32F image with same number of channel than op.
@param   omega double see paper
@param   alpha double see paper

@sa GradientPaillouX, GradientPaillouY
```

<a id="sym-718557"></a>

## cv::ximgproc::GradientPaillouX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/paillou_filter.hpp, строка 62 · prototype

```
CV_EXPORTS void cv::ximgproc::GradientPaillouX(InputArray op,OutputArray _dst,double alpha,double omega)
```

Реализация для этой записи пока не установлена.

<a id="sym-718558"></a>

## cv::ximgproc::PeiLinNormalization

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/peilin.hpp, строка 26 · prototype

```
CV_EXPORTS Matx23d cv::ximgproc::PeiLinNormalization(InputArray I)
```

Комментарий исходника

```
@brief   Calculates an affine transformation that normalize given image using Pei&Lin Normalization.

Assume given image \f$I=T(\bar{I})\f$ where \f$\bar{I}\f$ is a normalized image and \f$T\f$ is an affine transformation distorting this image by translation, rotation, scaling and skew.
The function returns an affine transformation matrix corresponding to the transformation \f$T^{-1}\f$ described in [PeiLin95].
For more details about this implementation, please see
[PeiLin95] Soo-Chang Pei and Chao-Nan Lin. Image normalization for pattern recognition. Image and Vision Computing, Vol. 13, N.10, pp. 711-723, 1995.

@param I Given transformed image.
@return Transformation matrix corresponding to inversed image transformation
```

<a id="sym-718559"></a>

## cv::ximgproc::PeiLinNormalization

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/peilin.hpp, строка 28 · prototype

```
CV_EXPORTS_W void cv::ximgproc::PeiLinNormalization(InputArray I,OutputArray T)
```

Комментарий исходника

```
@overload
```

<a id="sym-718560"></a>

## cv::ximgproc::RadonTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/radon_transform.hpp, строка 31 · prototype

```
CV_EXPORTS_W void cv::ximgproc::RadonTransform(InputArray src,OutputArray dst,double theta=1,double start_angle=0,double end_angle=180,bool crop=false,bool norm=false)
```

Комментарий исходника

```
@brief   Calculate Radon Transform of an image.
@param   src         The source (input) image.
@param   dst         The destination image, result of transformation.
@param   theta       Angle resolution of the transform in degrees.
@param   start_angle Start angle of the transform in degrees.
@param   end_angle   End angle of the transform in degrees.
@param   crop        Crop the source image into a circle.
@param   norm        Normalize the output Mat to grayscale and convert type to CV_8U

This function calculates the Radon Transform of a given image in any range.
See https://engineering.purdue.edu/~malcolm/pct/CTI_Ch03.pdf for detail.
If the input type is CV_8U, the output will be CV_32S.
If the input type is CV_32F or CV_64F, the output will be CV_64F
The output size will be num_of_integral x src_diagonal_length.
If crop is selected, the input image will be crop into square then circle,
and output size will be num_of_integral x min_edge.
```

<a id="sym-718561"></a>

## cv::ximgproc::RidgeDetectionFilter::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/ridgefilter.hpp, строка 42 · prototype

```
CV_WRAP Ptr<RidgeDetectionFilter> cv::ximgproc::RidgeDetectionFilter::create(int ddepth=CV_32FC1,int dx=1,int dy=1,int ksize=3,int out_dtype=CV_8UC1,double scale=1,double delta=0,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Create pointer to the Ridge detection filter.
@param ddepth  Specifies output image depth. Defualt is CV_32FC1
@param dx Order of derivative x, default is 1
@param dy  Order of derivative y, default is 1
@param ksize Sobel kernel size , default is 3
@param out_dtype Converted format for output, default is CV_8UC1
@param scale Optional scale value for derivative values, default is 1
@param delta  Optional bias added to output, default is 0
@param borderType Pixel extrapolation method, default is BORDER_DEFAULT
@see Sobel, threshold, getStructuringElement, morphologyEx.( for additional refinement)
```

<a id="sym-718562"></a>

## cv::ximgproc::RidgeDetectionFilter::getRidgeFilteredImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/ridgefilter.hpp, строка 48 · prototype

```
CV_WRAP void cv::ximgproc::RidgeDetectionFilter::getRidgeFilteredImage(InputArray _img,OutputArray out)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718563"></a>

## cv::ximgproc::rl::threshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/run_length_morphology.hpp, строка 28 · prototype

```
CV_EXPORTS void cv::ximgproc::rl::threshold(InputArray src,OutputArray rlDest,double thresh,int type)
```

Комментарий исходника

```
@brief   Applies a fixed-level threshold to each array element.


@param   src         input array (single-channel).
@param   rlDest      resulting run length encoded image.
@param   thresh      threshold value.
@param   type        thresholding type (only cv::THRESH_BINARY and cv::THRESH_BINARY_INV are supported)
```

<a id="sym-718564"></a>

## cv::ximgproc::rl::dilate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/run_length_morphology.hpp, строка 42 · prototype

```
CV_EXPORTS void cv::ximgproc::rl::dilate(InputArray rlSrc,OutputArray rlDest,InputArray rlKernel,Point anchor=Point (0,0))
```

Комментарий исходника

```
@brief   Dilates an run-length encoded binary image by using a specific structuring element.


@param   rlSrc       input image
@param   rlDest      result
@param   rlKernel    kernel
@param   anchor      position of the anchor within the element; default value (0, 0)
                     is usually the element center.
```

<a id="sym-718565"></a>

## cv::ximgproc::rl::erode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/run_length_morphology.hpp, строка 57 · prototype

```
CV_EXPORTS void cv::ximgproc::rl::erode(InputArray rlSrc,OutputArray rlDest,InputArray rlKernel,bool bBoundaryOn=true,Point anchor=Point (0,0))
```

Комментарий исходника

```
@brief   Erodes an run-length encoded binary image by using a specific structuring element.


@param   rlSrc       input image
@param   rlDest      result
@param   rlKernel    kernel
@param   bBoundaryOn indicates whether pixel outside the image boundary are assumed to be on
(True: works in the same way as the default of cv::erode, False: is a little faster)
@param   anchor      position of the anchor within the element; default value (0, 0)
                     is usually the element center.
```

<a id="sym-718566"></a>

## cv::ximgproc::rl::getStructuringElement

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/run_length_morphology.hpp, строка 68 · prototype

```
CV_EXPORTS cv::Mat cv::ximgproc::rl::getStructuringElement(int shape,Size ksize)
```

Комментарий исходника

```
@brief   Returns a run length encoded structuring element of the specified size and shape.


@param   shape	Element shape that can be one of cv::MorphShapes
@param   ksize	Size of the structuring element.
```

<a id="sym-718567"></a>

## cv::ximgproc::rl::paint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/run_length_morphology.hpp, строка 79 · prototype

```
CV_EXPORTS void cv::ximgproc::rl::paint(InputOutputArray image,InputArray rlSrc,const cv::Scalar & value)
```

Комментарий исходника

```
@brief   Paint run length encoded binary image into an image.


@param   image       image to paint into (currently only single channel images).
@param   rlSrc       run length encoded image
@param   value      all foreground pixel of the binary image are set to this value
```

<a id="sym-718568"></a>

## cv::ximgproc::rl::isRLMorphologyPossible

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/run_length_morphology.hpp, строка 87 · prototype

```
CV_EXPORTS bool cv::ximgproc::rl::isRLMorphologyPossible(InputArray rlStructuringElement)
```

Комментарий исходника

```
@brief   Check whether a custom made structuring element can be used with run length morphological operations.
         (It must consist of a continuous array of single runs per row)

@param   rlStructuringElement   mask to be tested
```

<a id="sym-718569"></a>

## cv::ximgproc::rl::createRLEImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/run_length_morphology.hpp, строка 97 · prototype

```
CV_EXPORTS void cv::ximgproc::rl::createRLEImage(const std::vector<cv::Point3i> & runs,OutputArray res,Size size=Size (0,0))
```

Комментарий исходника

```
@brief   Creates a run-length encoded image from a vector of runs (column begin, column end, row)

@param   runs   vector of runs
@param   res    result
@param   size   image size (to be used if an "on" boundary should be used in erosion, using the default
                 means that the size is computed from the extension of the input)
```

<a id="sym-718570"></a>

## cv::ximgproc::rl::morphologyEx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/run_length_morphology.hpp, строка 113 · prototype

```
CV_EXPORTS void cv::ximgproc::rl::morphologyEx(InputArray rlSrc,OutputArray rlDest,int op,InputArray rlKernel,bool bBoundaryOnForErosion=true,Point anchor=Point (0,0))
```

Комментарий исходника

```
@brief   Applies a morphological operation to a run-length encoded binary image.


@param   rlSrc       input image
@param   rlDest      result
@param   op          all operations supported by cv::morphologyEx (except cv::MORPH_HITMISS)
@param   rlKernel    kernel
@param   bBoundaryOnForErosion indicates whether pixel outside the image boundary are assumed
         to be on for erosion operations (True: works in the same way as the default of cv::erode,
         False: is a little faster)
@param   anchor      position of the anchor within the element; default value (0, 0) is usually the element center.
```

<a id="sym-718571"></a>

## cv::ximgproc::ScanSegment::~ScanSegment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/scansegment.hpp, строка 26 · prototype

```
cv::ximgproc::ScanSegment::~ScanSegment()
```

Реализация для этой записи пока не установлена.

<a id="sym-718572"></a>

## cv::ximgproc::ScanSegment::getNumberOfSuperpixels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/scansegment.hpp, строка 32 · prototype

```
CV_WRAP int cv::ximgproc::ScanSegment::getNumberOfSuperpixels()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718573"></a>

## cv::ximgproc::ScanSegment::iterate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/scansegment.hpp, строка 43 · prototype

```
CV_WRAP void cv::ximgproc::ScanSegment::iterate(InputArray img)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718574"></a>

## cv::ximgproc::ScanSegment::getLabels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/scansegment.hpp, строка 52 · prototype

```
CV_WRAP void cv::ximgproc::ScanSegment::getLabels(OutputArray labels_out)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718575"></a>

## cv::ximgproc::ScanSegment::getLabelContourMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/scansegment.hpp, строка 61 · prototype

```
CV_WRAP void cv::ximgproc::ScanSegment::getLabelContourMask(OutputArray image,bool thick_line=false)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718576"></a>

## cv::ximgproc::createScanSegment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/scansegment.hpp, строка 80 · prototype

```
CV_EXPORTS_W cv::Ptr<ScanSegment> cv::ximgproc::createScanSegment(int image_width,int image_height,int num_superpixels,int slices=8,bool merge_small=true)
```

Комментарий исходника

```
@brief Initializes a ScanSegment object.

The function initializes a ScanSegment object for the input image. It stores the parameters of
the image: image_width and image_height. It also sets the parameters of the F-DBSCAN superpixel
algorithm, which are: num_superpixels, threads, and merge_small.

@param image_width Image width.
@param image_height Image height.
@param num_superpixels Desired number of superpixels. Note that the actual number may be smaller
due to restrictions (depending on the image size). Use getNumberOfSuperpixels() to
get the actual number.
@param slices Number of processing threads for parallelisation. Setting -1 uses the maximum number
of threads. In practice, four threads is enough for smaller images and eight threads for larger ones.
@param merge_small merge small segments to give the desired number of superpixels. Processing is
much faster without merging, but many small segments will be left in the image.
```

<a id="sym-718577"></a>

## cv::ximgproc::SuperpixelSEEDS::getNumberOfSuperpixels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/seeds.hpp, строка 75 · prototype

```
CV_WRAP int cv::ximgproc::SuperpixelSEEDS::getNumberOfSuperpixels()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718578"></a>

## cv::ximgproc::SuperpixelSEEDS::iterate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/seeds.hpp, строка 99 · prototype

```
CV_WRAP void cv::ximgproc::SuperpixelSEEDS::iterate(InputArray img,int num_iterations=4)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718579"></a>

## cv::ximgproc::SuperpixelSEEDS::getLabels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/seeds.hpp, строка 111 · prototype

```
CV_WRAP void cv::ximgproc::SuperpixelSEEDS::getLabels(OutputArray labels_out)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718580"></a>

## cv::ximgproc::SuperpixelSEEDS::getLabelContourMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/seeds.hpp, строка 139 · prototype

```
CV_WRAP void cv::ximgproc::SuperpixelSEEDS::getLabelContourMask(OutputArray image,bool thick_line=false)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718581"></a>

## cv::ximgproc::SuperpixelSEEDS::~SuperpixelSEEDS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/seeds.hpp, строка 141 · function

```
cv::ximgproc::SuperpixelSEEDS::~SuperpixelSEEDS()
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-718582"></a>

## cv::ximgproc::createSuperpixelSEEDS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/seeds.hpp, строка 173 · prototype

```
CV_EXPORTS_W Ptr<SuperpixelSEEDS> cv::ximgproc::createSuperpixelSEEDS(int image_width,int image_height,int image_channels,int num_superpixels,int num_levels,int prior=2,int histogram_bins=5,bool double_step=false)
```

Комментарий исходника

```
@brief Initializes a SuperpixelSEEDS object.

@param image_width Image width.
@param image_height Image height.
@param image_channels Number of channels of the image.
@param num_superpixels Desired number of superpixels. Note that the actual number may be smaller
due to restrictions (depending on the image size and num_levels). Use getNumberOfSuperpixels() to
get the actual number.
@param num_levels Number of block levels. The more levels, the more accurate is the segmentation,
but needs more memory and CPU time.
@param prior enable 3x3 shape smoothing term if \>0. A larger value leads to smoother shapes. prior
must be in the range [0, 5].
@param histogram_bins Number of histogram bins.
@param double_step If true, iterate each block level twice for higher accuracy.

The function initializes a SuperpixelSEEDS object for the input image. It stores the parameters of
the image: image_width, image_height and image_channels. It also sets the parameters of the SEEDS
superpixel algorithm, which are: num_superpixels, num_levels, use_prior, histogram_bins and
double_step.

The number of levels in num_levels defines the amount of block levels that the algorithm use in the
optimization. The initialization is a grid, in which the superpixels are equally distributed through
the width and the height of the image. The larger blocks correspond to the superpixel size, and the
levels with smaller blocks are formed by dividing the larger blocks into 2 x 2 blocks of pixels,
recursively until the smaller block level. An example of initialization of 4 block levels is
illustrated in the following figure.

![image](pics/superpixels_blocks.png)
```

<a id="sym-718583"></a>

## cv::ximgproc::segmentation::GraphSegmentation::processImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 52 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::GraphSegmentation::processImage(InputArray src,OutputArray dst)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718584"></a>

## cv::ximgproc::segmentation::GraphSegmentation::setSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 54 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::GraphSegmentation::setSigma(double sigma)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718585"></a>

## cv::ximgproc::segmentation::GraphSegmentation::getSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 55 · prototype

```
CV_WRAP double cv::ximgproc::segmentation::GraphSegmentation::getSigma()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718586"></a>

## cv::ximgproc::segmentation::GraphSegmentation::setK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 57 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::GraphSegmentation::setK(float k)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718587"></a>

## cv::ximgproc::segmentation::GraphSegmentation::getK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 58 · prototype

```
CV_WRAP float cv::ximgproc::segmentation::GraphSegmentation::getK()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718588"></a>

## cv::ximgproc::segmentation::GraphSegmentation::setMinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 60 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::GraphSegmentation::setMinSize(int min_size)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718589"></a>

## cv::ximgproc::segmentation::GraphSegmentation::getMinSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 61 · prototype

```
CV_WRAP int cv::ximgproc::segmentation::GraphSegmentation::getMinSize()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718590"></a>

## cv::ximgproc::segmentation::createGraphSegmentation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 69 · prototype

```
CV_EXPORTS_W Ptr<GraphSegmentation> cv::ximgproc::segmentation::createGraphSegmentation(double sigma=0.5,float k=300,int min_size=100)
```

Комментарий исходника

```
@brief Creates a graph based segmentor
@param sigma The sigma parameter, used to smooth image
@param k The k parameter of the algorythm
@param min_size The minimum size of segments
```

<a id="sym-718591"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentationStrategy::setImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 82 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentationStrategy::setImage(InputArray img,InputArray regions,InputArray sizes,int image_id=-1)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718592"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentationStrategy::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 88 · prototype

```
CV_WRAP float cv::ximgproc::segmentation::SelectiveSearchSegmentationStrategy::get(int r1,int r2)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718593"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentationStrategy::merge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 94 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentationStrategy::merge(int r1,int r2)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718594"></a>

## cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 104 · prototype

```
CV_EXPORTS_W Ptr<SelectiveSearchSegmentationStrategyColor> cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyColor()
```

Комментарий исходника

```
@brief Create a new color-based strategy
```

<a id="sym-718595"></a>

## cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategySize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 113 · prototype

```
CV_EXPORTS_W Ptr<SelectiveSearchSegmentationStrategySize> cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategySize()
```

Комментарий исходника

```
@brief Create a new size-based strategy
```

<a id="sym-718596"></a>

## cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyTexture

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 122 · prototype

```
CV_EXPORTS_W Ptr<SelectiveSearchSegmentationStrategyTexture> cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyTexture()
```

Комментарий исходника

```
@brief Create a new size-based strategy
```

<a id="sym-718597"></a>

## cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyFill

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 131 · prototype

```
CV_EXPORTS_W Ptr<SelectiveSearchSegmentationStrategyFill> cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyFill()
```

Комментарий исходника

```
@brief Create a new fill-based strategy
```

<a id="sym-718598"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentationStrategyMultiple::addStrategy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 142 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentationStrategyMultiple::addStrategy(Ptr<SelectiveSearchSegmentationStrategy> g,float weight)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718599"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentationStrategyMultiple::clearStrategies

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 145 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentationStrategyMultiple::clearStrategies()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718600"></a>

## cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyMultiple

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 149 · prototype

```
CV_EXPORTS_W Ptr<SelectiveSearchSegmentationStrategyMultiple> cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyMultiple()
```

Комментарий исходника

```
@brief Create a new multiple strategy
```

<a id="sym-718601"></a>

## cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyMultiple

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 154 · prototype

```
CV_EXPORTS_W Ptr<SelectiveSearchSegmentationStrategyMultiple> cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyMultiple(Ptr<SelectiveSearchSegmentationStrategy> s1)
```

Комментарий исходника

```
@brief Create a new multiple strategy and set one subtrategy
@param s1 The first strategy
```

<a id="sym-718602"></a>

## cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyMultiple

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 160 · prototype

```
CV_EXPORTS_W Ptr<SelectiveSearchSegmentationStrategyMultiple> cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyMultiple(Ptr<SelectiveSearchSegmentationStrategy> s1,Ptr<SelectiveSearchSegmentationStrategy> s2)
```

Комментарий исходника

```
@brief Create a new multiple strategy and set two subtrategies, with equal weights
@param s1 The first strategy
@param s2 The second strategy
```

<a id="sym-718603"></a>

## cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyMultiple

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 168 · prototype

```
CV_EXPORTS_W Ptr<SelectiveSearchSegmentationStrategyMultiple> cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyMultiple(Ptr<SelectiveSearchSegmentationStrategy> s1,Ptr<SelectiveSearchSegmentationStrategy> s2,Ptr<SelectiveSearchSegmentationStrategy> s3)
```

Комментарий исходника

```
@brief Create a new multiple strategy and set three subtrategies, with equal weights
@param s1 The first strategy
@param s2 The second strategy
@param s3 The third strategy
```

<a id="sym-718604"></a>

## cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyMultiple

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 176 · prototype

```
CV_EXPORTS_W Ptr<SelectiveSearchSegmentationStrategyMultiple> cv::ximgproc::segmentation::createSelectiveSearchSegmentationStrategyMultiple(Ptr<SelectiveSearchSegmentationStrategy> s1,Ptr<SelectiveSearchSegmentationStrategy> s2,Ptr<SelectiveSearchSegmentationStrategy> s3,Ptr<SelectiveSearchSegmentationStrategy> s4)
```

Комментарий исходника

```
@brief Create a new multiple strategy and set four subtrategies, with equal weights
@param s1 The first strategy
@param s2 The second strategy
@param s3 The third strategy
@param s4 The forth strategy
```

<a id="sym-718605"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentation::setBaseImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 187 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentation::setBaseImage(InputArray img)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718606"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentation::switchToSingleStrategy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 193 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentation::switchToSingleStrategy(int k=200,float sigma=0.8f)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718607"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentation::switchToSelectiveSearchFast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 200 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentation::switchToSelectiveSearchFast(int base_k=150,int inc_k=150,float sigma=0.8f)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718608"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentation::switchToSelectiveSearchQuality

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 207 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentation::switchToSelectiveSearchQuality(int base_k=150,int inc_k=150,float sigma=0.8f)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718609"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentation::addImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 212 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentation::addImage(InputArray img)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718610"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentation::clearImages

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 216 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentation::clearImages()
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718611"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentation::addGraphSegmentation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 221 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentation::addGraphSegmentation(Ptr<GraphSegmentation> g)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718612"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentation::clearGraphSegmentations

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 225 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentation::clearGraphSegmentations()
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718613"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentation::addStrategy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 230 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentation::addStrategy(Ptr<SelectiveSearchSegmentationStrategy> s)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718614"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentation::clearStrategies

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 234 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentation::clearStrategies()
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718615"></a>

## cv::ximgproc::segmentation::SelectiveSearchSegmentation::process

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 239 · prototype

```
CV_WRAP void cv::ximgproc::segmentation::SelectiveSearchSegmentation::process(CV_OUT std::vector<Rect> & rects)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718616"></a>

## cv::ximgproc::segmentation::createSelectiveSearchSegmentation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/segmentation.hpp, строка 244 · prototype

```
CV_EXPORTS_W Ptr<SelectiveSearchSegmentation> cv::ximgproc::segmentation::createSelectiveSearchSegmentation()
```

Комментарий исходника

```
@brief Create a new SelectiveSearchSegmentation class.
```

<a id="sym-718617"></a>

## cv::ximgproc::SuperpixelSLIC::getNumberOfSuperpixels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/slic.hpp, строка 85 · prototype

```
CV_WRAP int cv::ximgproc::SuperpixelSLIC::getNumberOfSuperpixels() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718618"></a>

## cv::ximgproc::SuperpixelSLIC::iterate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/slic.hpp, строка 101 · prototype

```
CV_WRAP void cv::ximgproc::SuperpixelSLIC::iterate(int num_iterations=10)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718619"></a>

## cv::ximgproc::SuperpixelSLIC::getLabels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/slic.hpp, строка 113 · prototype

```
CV_WRAP void cv::ximgproc::SuperpixelSLIC::getLabels(OutputArray labels_out) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718620"></a>

## cv::ximgproc::SuperpixelSLIC::getLabelContourMask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/slic.hpp, строка 125 · prototype

```
CV_WRAP void cv::ximgproc::SuperpixelSLIC::getLabelContourMask(OutputArray image,bool thick_line=true) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718621"></a>

## cv::ximgproc::SuperpixelSLIC::enforceLabelConnectivity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/slic.hpp, строка 136 · prototype

```
CV_WRAP void cv::ximgproc::SuperpixelSLIC::enforceLabelConnectivity(int min_element_size=25)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718622"></a>

## cv::ximgproc::createSuperpixelSLIC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/slic.hpp, строка 160 · prototype

```
CV_EXPORTS_W Ptr<SuperpixelSLIC> cv::ximgproc::createSuperpixelSLIC(InputArray image,int algorithm=SLICO,int region_size=10,float ruler=10.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-718623"></a>

## cv::ximgproc::SparseMatchInterpolator::interpolate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 69 · prototype

```
CV_WRAP void cv::ximgproc::SparseMatchInterpolator::interpolate(InputArray from_image,InputArray from_points,InputArray to_image,InputArray to_points,OutputArray dense_flow)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718624"></a>

## cv::ximgproc::EdgeAwareInterpolator::setCostMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 88 · prototype

```
CV_WRAP void cv::ximgproc::EdgeAwareInterpolator::setCostMap(const Mat & _costMap)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718625"></a>

## cv::ximgproc::EdgeAwareInterpolator::setK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 96 · prototype

```
CV_WRAP void cv::ximgproc::EdgeAwareInterpolator::setK(int _k)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718626"></a>

## cv::ximgproc::EdgeAwareInterpolator::getK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 98 · prototype

```
CV_WRAP int cv::ximgproc::EdgeAwareInterpolator::getK()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718627"></a>

## cv::ximgproc::EdgeAwareInterpolator::setSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 104 · prototype

```
CV_WRAP void cv::ximgproc::EdgeAwareInterpolator::setSigma(float _sigma)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718628"></a>

## cv::ximgproc::EdgeAwareInterpolator::getSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 106 · prototype

```
CV_WRAP float cv::ximgproc::EdgeAwareInterpolator::getSigma()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718629"></a>

## cv::ximgproc::EdgeAwareInterpolator::setLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 111 · prototype

```
CV_WRAP void cv::ximgproc::EdgeAwareInterpolator::setLambda(float _lambda)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718630"></a>

## cv::ximgproc::EdgeAwareInterpolator::getLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 113 · prototype

```
CV_WRAP float cv::ximgproc::EdgeAwareInterpolator::getLambda()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718631"></a>

## cv::ximgproc::EdgeAwareInterpolator::setUsePostProcessing

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 118 · prototype

```
CV_WRAP void cv::ximgproc::EdgeAwareInterpolator::setUsePostProcessing(bool _use_post_proc)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718632"></a>

## cv::ximgproc::EdgeAwareInterpolator::getUsePostProcessing

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 120 · prototype

```
CV_WRAP bool cv::ximgproc::EdgeAwareInterpolator::getUsePostProcessing()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718633"></a>

## cv::ximgproc::EdgeAwareInterpolator::setFGSLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 124 · prototype

```
CV_WRAP void cv::ximgproc::EdgeAwareInterpolator::setFGSLambda(float _lambda)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718634"></a>

## cv::ximgproc::EdgeAwareInterpolator::getFGSLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 126 · prototype

```
CV_WRAP float cv::ximgproc::EdgeAwareInterpolator::getFGSLambda()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718635"></a>

## cv::ximgproc::EdgeAwareInterpolator::setFGSSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 129 · prototype

```
CV_WRAP void cv::ximgproc::EdgeAwareInterpolator::setFGSSigma(float _sigma)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718636"></a>

## cv::ximgproc::EdgeAwareInterpolator::getFGSSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 131 · prototype

```
CV_WRAP float cv::ximgproc::EdgeAwareInterpolator::getFGSSigma()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718637"></a>

## cv::ximgproc::createEdgeAwareInterpolator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 138 · prototype

```
CV_EXPORTS_W Ptr<EdgeAwareInterpolator> cv::ximgproc::createEdgeAwareInterpolator()
```

Реализация для этой записи пока не установлена.

<a id="sym-718638"></a>

## cv::ximgproc::RICInterpolator::setK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 153 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setK(int k=32)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718639"></a>

## cv::ximgproc::RICInterpolator::getK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 157 · prototype

```
CV_WRAP int cv::ximgproc::RICInterpolator::getK() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718640"></a>

## cv::ximgproc::RICInterpolator::setCostMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 166 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setCostMap(const Mat & costMap)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718641"></a>

## cv::ximgproc::RICInterpolator::setSuperpixelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 170 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setSuperpixelSize(int spSize=15)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718642"></a>

## cv::ximgproc::RICInterpolator::getSuperpixelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 174 · prototype

```
CV_WRAP int cv::ximgproc::RICInterpolator::getSuperpixelSize() const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718643"></a>

## cv::ximgproc::RICInterpolator::setSuperpixelNNCnt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 178 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setSuperpixelNNCnt(int spNN=150)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718644"></a>

## cv::ximgproc::RICInterpolator::getSuperpixelNNCnt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 182 · prototype

```
CV_WRAP int cv::ximgproc::RICInterpolator::getSuperpixelNNCnt() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718645"></a>

## cv::ximgproc::RICInterpolator::setSuperpixelRuler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 186 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setSuperpixelRuler(float ruler=15.f)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718646"></a>

## cv::ximgproc::RICInterpolator::getSuperpixelRuler

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 190 · prototype

```
CV_WRAP float cv::ximgproc::RICInterpolator::getSuperpixelRuler() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718647"></a>

## cv::ximgproc::RICInterpolator::setSuperpixelMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 197 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setSuperpixelMode(int mode=100)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718648"></a>

## cv::ximgproc::RICInterpolator::getSuperpixelMode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 201 · prototype

```
CV_WRAP int cv::ximgproc::RICInterpolator::getSuperpixelMode() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718649"></a>

## cv::ximgproc::RICInterpolator::setAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 204 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setAlpha(float alpha=0.7f)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718650"></a>

## cv::ximgproc::RICInterpolator::getAlpha

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 208 · prototype

```
CV_WRAP float cv::ximgproc::RICInterpolator::getAlpha() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718651"></a>

## cv::ximgproc::RICInterpolator::setModelIter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 211 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setModelIter(int modelIter=4)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718652"></a>

## cv::ximgproc::RICInterpolator::getModelIter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 215 · prototype

```
CV_WRAP int cv::ximgproc::RICInterpolator::getModelIter() const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718653"></a>

## cv::ximgproc::RICInterpolator::setRefineModels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 218 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setRefineModels(bool refineModles=true)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718654"></a>

## cv::ximgproc::RICInterpolator::getRefineModels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 222 · prototype

```
CV_WRAP bool cv::ximgproc::RICInterpolator::getRefineModels() const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718655"></a>

## cv::ximgproc::RICInterpolator::setMaxFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 226 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setMaxFlow(float maxFlow=250.f)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718656"></a>

## cv::ximgproc::RICInterpolator::getMaxFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 230 · prototype

```
CV_WRAP float cv::ximgproc::RICInterpolator::getMaxFlow() const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718657"></a>

## cv::ximgproc::RICInterpolator::setUseVariationalRefinement

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 233 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setUseVariationalRefinement(bool use_variational_refinement=false)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718658"></a>

## cv::ximgproc::RICInterpolator::getUseVariationalRefinement

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 237 · prototype

```
CV_WRAP bool cv::ximgproc::RICInterpolator::getUseVariationalRefinement() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718659"></a>

## cv::ximgproc::RICInterpolator::setUseGlobalSmootherFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 240 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setUseGlobalSmootherFilter(bool use_FGS=true)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718660"></a>

## cv::ximgproc::RICInterpolator::getUseGlobalSmootherFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 244 · prototype

```
CV_WRAP bool cv::ximgproc::RICInterpolator::getUseGlobalSmootherFilter() const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718661"></a>

## cv::ximgproc::RICInterpolator::setFGSLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 247 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setFGSLambda(float lambda=500.f)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718662"></a>

## cv::ximgproc::RICInterpolator::getFGSLambda

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 251 · prototype

```
CV_WRAP float cv::ximgproc::RICInterpolator::getFGSLambda() const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718663"></a>

## cv::ximgproc::RICInterpolator::setFGSSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 254 · prototype

```
CV_WRAP void cv::ximgproc::RICInterpolator::setFGSSigma(float sigma=1.5f)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718664"></a>

## cv::ximgproc::RICInterpolator::getFGSSigma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 258 · prototype

```
CV_WRAP float cv::ximgproc::RICInterpolator::getFGSSigma() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718665"></a>

## cv::ximgproc::createRICInterpolator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/sparse_match_interpolator.hpp, строка 265 · prototype

```
CV_EXPORTS_W Ptr<RICInterpolator> cv::ximgproc::createRICInterpolator()
```

Реализация для этой записи пока не установлена.

<a id="sym-718666"></a>

## cv::ximgproc::RFFeatureGetter::getFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/structured_edge_detection.hpp, строка 83 · prototype

```
CV_WRAP void cv::ximgproc::RFFeatureGetter::getFeatures(const Mat & src,Mat & features,const int gnrmRad,const int gsmthRad,const int shrink,const int outNum,const int gradNum) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718667"></a>

## cv::ximgproc::createRFFeatureGetter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/structured_edge_detection.hpp, строка 91 · prototype

```
CV_EXPORTS_W Ptr<RFFeatureGetter> cv::ximgproc::createRFFeatureGetter()
```

Реализация для этой записи пока не установлена.

<a id="sym-718668"></a>

## cv::ximgproc::StructuredEdgeDetection::detectEdges

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/structured_edge_detection.hpp, строка 109 · prototype

```
CV_WRAP void cv::ximgproc::StructuredEdgeDetection::detectEdges(cv::InputArray src,cv::OutputArray dst) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718669"></a>

## cv::ximgproc::StructuredEdgeDetection::computeOrientation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/structured_edge_detection.hpp, строка 116 · prototype

```
CV_WRAP void cv::ximgproc::StructuredEdgeDetection::computeOrientation(cv::InputArray src,cv::OutputArray dst) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718670"></a>

## cv::ximgproc::StructuredEdgeDetection::edgesNms

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/structured_edge_detection.hpp, строка 129 · prototype

```
CV_WRAP void cv::ximgproc::StructuredEdgeDetection::edgesNms(cv::InputArray edge_image,cv::InputArray orientation_image,cv::OutputArray dst,int r=2,int s=0,float m=1,bool isParallel=true) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718671"></a>

## cv::ximgproc::createStructuredEdgeDetection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/structured_edge_detection.hpp, строка 140 · prototype

```
CV_EXPORTS_W Ptr<StructuredEdgeDetection> cv::ximgproc::createStructuredEdgeDetection(const String & model,Ptr<const RFFeatureGetter> howToGetFeatures=Ptr<RFFeatureGetter> ())
```

Комментарий исходника

```
!
The only constructor

\param model : name of the file where the model is stored
\param howToGetFeatures : optional object inheriting from RFFeatureGetter.
                          You need it only if you would like to train your
                          own forest, pass NULL otherwise
```

<a id="sym-718672"></a>

## cv::ximgproc::weightedMedianFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/ximgproc/weighted_median_filter.hpp, строка 90 · prototype

```
CV_EXPORTS_W void cv::ximgproc::weightedMedianFilter(InputArray joint,InputArray src,OutputArray dst,int r,double sigma=25.5,int weightType=WMF_EXP,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief   Applies weighted median filter to an image.

For more details about this implementation, please see @cite zhang2014100+

@param   joint       Joint 8-bit, 1-channel or 3-channel image.
@param   src         Source 8-bit or floating-point, 1-channel or 3-channel image.
@param   dst         Destination image.
@param   r           Radius of filtering kernel, should be a positive integer.
@param   sigma       Filter range standard deviation for the joint image.
@param   weightType  weightType The type of weight definition, see WMFWeightType
@param   mask        A 0-1 mask that has the same size with I. This mask is used to ignore the effect of some pixels. If the pixel value on mask is 0,
                          the pixel will be ignored when maintaining the joint-histogram. This is useful for applications like optical flow occlusion handling.

@sa medianBlur, jointBilateralFilter
```

<a id="sym-718673"></a>

## cv::xobjdetect::WBDetector::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xobjdetect.hpp, строка 66 · prototype

```
void cv::xobjdetect::WBDetector::read(const FileNode & node)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718674"></a>

## cv::xobjdetect::WBDetector::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xobjdetect.hpp, строка 71 · prototype

```
void cv::xobjdetect::WBDetector::write(FileStorage & fs) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718675"></a>

## cv::xobjdetect::WBDetector::train

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xobjdetect.hpp, строка 77 · prototype

```
void cv::xobjdetect::WBDetector::train(const std::string & pos_samples,const std::string & neg_imgs)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718676"></a>

## cv::xobjdetect::WBDetector::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xobjdetect.hpp, строка 86 · prototype

```
void cv::xobjdetect::WBDetector::detect(const Mat & img,std::vector<Rect> & bboxes,std::vector<double> & confidences)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718677"></a>

## cv::xobjdetect::WBDetector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xobjdetect.hpp, строка 93 · prototype

```
Ptr<WBDetector> cv::xobjdetect::WBDetector::create()
```

Комментарий исходника

```
@brief Create instance of WBDetector
```

<a id="sym-718678"></a>

## cv::xobjdetect::WBDetector::~WBDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xobjdetect.hpp, строка 95 · function

```
cv::xobjdetect::WBDetector::~WBDetector()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-718679"></a>

## cv::xphoto::bm3dDenoising

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/bm3d_image_denoising.hpp, строка 115 · prototype

```
CV_EXPORTS_W void cv::xphoto::bm3dDenoising(InputArray src,InputOutputArray dstStep1,OutputArray dstStep2,float h=1,int templateWindowSize=4,int searchWindowSize=16,int blockMatchingStep1=2500,int blockMatchingStep2=400,int groupSize=8,int slidingStep=1,float beta=2.0f,int normType=cv::NORM_L2,int step=cv::xphoto::BM3D_STEPALL,int transformType=cv::xphoto::HAAR)
```

Комментарий исходника

```
@brief Performs image denoising using the Block-Matching and 3D-filtering algorithm
<http://www.cs.tut.fi/~foi/GCF-BM3D/BM3D_TIP_2007.pdf> with several computational
optimizations. Noise expected to be a gaussian white noise.

@param src Input 8-bit or 16-bit 1-channel image.
@param dstStep1 Output image of the first step of BM3D with the same size and type as src.
@param dstStep2 Output image of the second step of BM3D with the same size and type as src.
@param h Parameter regulating filter strength. Big h value perfectly removes noise but also
removes image details, smaller h value preserves details but also preserves some noise.
@param templateWindowSize Size in pixels of the template patch that is used for block-matching.
Should be power of 2.
@param searchWindowSize Size in pixels of the window that is used to perform block-matching.
Affect performance linearly: greater searchWindowsSize - greater denoising time.
Must be larger than templateWindowSize.
@param blockMatchingStep1 Block matching threshold for the first step of BM3D (hard thresholding),
i.e. maximum distance for which two blocks are considered similar.
Value expressed in euclidean distance.
@param blockMatchingStep2 Block matching threshold for the second step of BM3D (Wiener filtering),
i.e. maximum distance for which two blocks are considered similar.
Value expressed in euclidean distance.
@param groupSize Maximum size of the 3D group for collaborative filtering.
@param slidingStep Sliding step to process every next reference block.
@param beta Kaiser window parameter that affects the sidelobe attenuation of the transform of the
window. Kaiser window is used in order to reduce border effects. To prevent usage of the window,
set beta to zero.
@param normType Norm used to calculate distance between blocks. L2 is slower than L1
but yields more accurate results.
@param step Step of BM3D to be executed. Possible variants are: step 1, step 2, both steps.
@param transformType Type of the orthogonal transform used in collaborative filtering step.
Currently only Haar transform is supported.

This function expected to be applied to grayscale images. Advanced usage of this function
can be manual denoising of colored image in different colorspaces.

@sa
fastNlMeansDenoising
```

<a id="sym-718680"></a>

## cv::xphoto::bm3dDenoising

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/bm3d_image_denoising.hpp, строка 168 · prototype

```
CV_EXPORTS_W void cv::xphoto::bm3dDenoising(InputArray src,OutputArray dst,float h=1,int templateWindowSize=4,int searchWindowSize=16,int blockMatchingStep1=2500,int blockMatchingStep2=400,int groupSize=8,int slidingStep=1,float beta=2.0f,int normType=cv::NORM_L2,int step=cv::xphoto::BM3D_STEPALL,int transformType=cv::xphoto::HAAR)
```

Комментарий исходника

```
@brief Performs image denoising using the Block-Matching and 3D-filtering algorithm
<http://www.cs.tut.fi/~foi/GCF-BM3D/BM3D_TIP_2007.pdf> with several computational
optimizations. Noise expected to be a gaussian white noise.

@param src Input 8-bit or 16-bit 1-channel image.
@param dst Output image with the same size and type as src.
@param h Parameter regulating filter strength. Big h value perfectly removes noise but also
removes image details, smaller h value preserves details but also preserves some noise.
@param templateWindowSize Size in pixels of the template patch that is used for block-matching.
Should be power of 2.
@param searchWindowSize Size in pixels of the window that is used to perform block-matching.
Affect performance linearly: greater searchWindowsSize - greater denoising time.
Must be larger than templateWindowSize.
@param blockMatchingStep1 Block matching threshold for the first step of BM3D (hard thresholding),
i.e. maximum distance for which two blocks are considered similar.
Value expressed in euclidean distance.
@param blockMatchingStep2 Block matching threshold for the second step of BM3D (Wiener filtering),
i.e. maximum distance for which two blocks are considered similar.
Value expressed in euclidean distance.
@param groupSize Maximum size of the 3D group for collaborative filtering.
@param slidingStep Sliding step to process every next reference block.
@param beta Kaiser window parameter that affects the sidelobe attenuation of the transform of the
window. Kaiser window is used in order to reduce border effects. To prevent usage of the window,
set beta to zero.
@param normType Norm used to calculate distance between blocks. L2 is slower than L1
but yields more accurate results.
@param step Step of BM3D to be executed. Allowed are only BM3D_STEP1 and BM3D_STEPALL.
BM3D_STEP2 is not allowed as it requires basic estimate to be present.
@param transformType Type of the orthogonal transform used in collaborative filtering step.
Currently only Haar transform is supported.

This function expected to be applied to grayscale images. Advanced usage of this function
can be manual denoising of colored image in different colorspaces.

@sa
fastNlMeansDenoising
```

<a id="sym-718681"></a>

## cv::xphoto::dctDenoising

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/dct_image_denoising.hpp, строка 72 · prototype

```
CV_EXPORTS_W void cv::xphoto::dctDenoising(const Mat & src,Mat & dst,const double sigma,const int psize=16)
```

Комментарий исходника

```
@brief The function implements simple dct-based denoising

<http://www.ipol.im/pub/art/2011/ys-dct/>.
@param src source image
@param dst destination image
@param sigma expected noise standard deviation
@param psize size of block side where dct is computed

@sa
fastNlMeansDenoising
```

<a id="sym-718682"></a>

## cv::xphoto::inpaint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/inpainting.hpp, строка 113 · prototype

```
CV_EXPORTS_W void cv::xphoto::inpaint(const Mat & src,const Mat & mask,Mat & dst,const int algorithmType)
```

Комментарий исходника

```
@brief The function implements different single-image inpainting algorithms.

See the original papers @cite He2012 (Shiftmap) or @cite GenserPCS2018 and @cite SeilerTIP2015 (FSR) for details.

@param src source image
- #INPAINT_SHIFTMAP: it could be of any type and any number of channels from 1 to 4. In case of
3- and 4-channels images the function expect them in CIELab colorspace or similar one, where first
color component shows intensity, while second and third shows colors. Nonetheless you can try any
colorspaces.
- #INPAINT_FSR_BEST or #INPAINT_FSR_FAST: 1-channel grayscale or 3-channel BGR image.
@param mask mask (#CV_8UC1), where non-zero pixels indicate valid image area, while zero pixels
indicate area to be inpainted
@param dst destination image
@param algorithmType see xphoto::InpaintTypes
```

<a id="sym-718683"></a>

## cv::xphoto::oilPainting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/oilpainting.hpp, строка 28 · prototype

```
CV_EXPORTS_W void cv::xphoto::oilPainting(InputArray src,OutputArray dst,int size,int dynRatio,int code)
```

Комментарий исходника

```
@brief oilPainting
See the book @cite Holzmann1988 for details.
@param src Input three-channel or one channel image (either CV_8UC3 or CV_8UC1)
@param dst Output image of the same size and type as src.
@param size neighbouring size is 2-size+1
@param dynRatio image is divided by dynRatio before histogram processing
@param code	color space conversion code(see ColorConversionCodes). Histogram will used only first plane
```

<a id="sym-718684"></a>

## cv::xphoto::oilPainting

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/oilpainting.hpp, строка 36 · prototype

```
CV_EXPORTS_W void cv::xphoto::oilPainting(InputArray src,OutputArray dst,int size,int dynRatio)
```

Комментарий исходника

```
@brief oilPainting
See the book @cite Holzmann1988 for details.
@param src Input three-channel or one channel image (either CV_8UC3 or CV_8UC1)
@param dst Output image of the same size and type as src.
@param size neighbouring size is 2-size+1
@param dynRatio image is divided by dynRatio before histogram processing
```

<a id="sym-718685"></a>

## cv::xphoto::TonemapDurand::getSaturation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/tonemap.hpp, строка 28 · prototype

```
CV_WRAP float cv::xphoto::TonemapDurand::getSaturation() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718686"></a>

## cv::xphoto::TonemapDurand::setSaturation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/tonemap.hpp, строка 29 · prototype

```
CV_WRAP void cv::xphoto::TonemapDurand::setSaturation(float saturation)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718687"></a>

## cv::xphoto::TonemapDurand::getContrast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/tonemap.hpp, строка 31 · prototype

```
CV_WRAP float cv::xphoto::TonemapDurand::getContrast() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718688"></a>

## cv::xphoto::TonemapDurand::setContrast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/tonemap.hpp, строка 32 · prototype

```
CV_WRAP void cv::xphoto::TonemapDurand::setContrast(float contrast)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718689"></a>

## cv::xphoto::TonemapDurand::getSigmaSpace

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/tonemap.hpp, строка 34 · prototype

```
CV_WRAP float cv::xphoto::TonemapDurand::getSigmaSpace() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718690"></a>

## cv::xphoto::TonemapDurand::setSigmaSpace

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/tonemap.hpp, строка 35 · prototype

```
CV_WRAP void cv::xphoto::TonemapDurand::setSigmaSpace(float sigma_space)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718691"></a>

## cv::xphoto::TonemapDurand::getSigmaColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/tonemap.hpp, строка 37 · prototype

```
CV_WRAP float cv::xphoto::TonemapDurand::getSigmaColor() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718692"></a>

## cv::xphoto::TonemapDurand::setSigmaColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/tonemap.hpp, строка 38 · prototype

```
CV_WRAP void cv::xphoto::TonemapDurand::setSigmaColor(float sigma_color)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718693"></a>

## cv::xphoto::createTonemapDurand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/tonemap.hpp, строка 53 · prototype

```
CV_EXPORTS_W Ptr<TonemapDurand> cv::xphoto::createTonemapDurand(float gamma=1.0f,float contrast=4.0f,float saturation=1.0f,float sigma_color=2.0f,float sigma_space=2.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-718694"></a>

## cv::xphoto::WhiteBalancer::balanceWhite

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 72 · prototype

```
CV_WRAP void cv::xphoto::WhiteBalancer::balanceWhite(InputArray src,OutputArray dst)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718695"></a>

## cv::xphoto::SimpleWB::getInputMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 84 · prototype

```
CV_WRAP float cv::xphoto::SimpleWB::getInputMin() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718696"></a>

## cv::xphoto::SimpleWB::setInputMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 86 · prototype

```
CV_WRAP void cv::xphoto::SimpleWB::setInputMin(float val)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718697"></a>

## cv::xphoto::SimpleWB::getInputMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 90 · prototype

```
CV_WRAP float cv::xphoto::SimpleWB::getInputMax() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718698"></a>

## cv::xphoto::SimpleWB::setInputMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 92 · prototype

```
CV_WRAP void cv::xphoto::SimpleWB::setInputMax(float val)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718699"></a>

## cv::xphoto::SimpleWB::getOutputMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 96 · prototype

```
CV_WRAP float cv::xphoto::SimpleWB::getOutputMin() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718700"></a>

## cv::xphoto::SimpleWB::setOutputMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 98 · prototype

```
CV_WRAP void cv::xphoto::SimpleWB::setOutputMin(float val)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718701"></a>

## cv::xphoto::SimpleWB::getOutputMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 102 · prototype

```
CV_WRAP float cv::xphoto::SimpleWB::getOutputMax() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718702"></a>

## cv::xphoto::SimpleWB::setOutputMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 104 · prototype

```
CV_WRAP void cv::xphoto::SimpleWB::setOutputMax(float val)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718703"></a>

## cv::xphoto::SimpleWB::getP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 108 · prototype

```
CV_WRAP float cv::xphoto::SimpleWB::getP() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718704"></a>

## cv::xphoto::SimpleWB::setP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 110 · prototype

```
CV_WRAP void cv::xphoto::SimpleWB::setP(float val)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718705"></a>

## cv::xphoto::createSimpleWB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 115 · prototype

```
CV_EXPORTS_W Ptr<SimpleWB> cv::xphoto::createSimpleWB()
```

Комментарий исходника

```
@brief Creates an instance of SimpleWB
```

<a id="sym-718706"></a>

## cv::xphoto::GrayworldWB::getSaturationThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 145 · prototype

```
CV_WRAP float cv::xphoto::GrayworldWB::getSaturationThreshold() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718707"></a>

## cv::xphoto::GrayworldWB::setSaturationThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 147 · prototype

```
CV_WRAP void cv::xphoto::GrayworldWB::setSaturationThreshold(float val)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718708"></a>

## cv::xphoto::createGrayworldWB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 152 · prototype

```
CV_EXPORTS_W Ptr<GrayworldWB> cv::xphoto::createGrayworldWB()
```

Комментарий исходника

```
@brief Creates an instance of GrayworldWB
```

<a id="sym-718709"></a>

## cv::xphoto::LearningBasedWB::extractSimpleFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 185 · prototype

```
CV_WRAP void cv::xphoto::LearningBasedWB::extractSimpleFeatures(InputArray src,OutputArray dst)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718710"></a>

## cv::xphoto::LearningBasedWB::getRangeMaxVal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 190 · prototype

```
CV_WRAP int cv::xphoto::LearningBasedWB::getRangeMaxVal() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718711"></a>

## cv::xphoto::LearningBasedWB::setRangeMaxVal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 192 · prototype

```
CV_WRAP void cv::xphoto::LearningBasedWB::setRangeMaxVal(int val)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718712"></a>

## cv::xphoto::LearningBasedWB::getSaturationThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 197 · prototype

```
CV_WRAP float cv::xphoto::LearningBasedWB::getSaturationThreshold() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718713"></a>

## cv::xphoto::LearningBasedWB::setSaturationThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 199 · prototype

```
CV_WRAP void cv::xphoto::LearningBasedWB::setSaturationThreshold(float val)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718714"></a>

## cv::xphoto::LearningBasedWB::getHistBinNum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 205 · prototype

```
CV_WRAP int cv::xphoto::LearningBasedWB::getHistBinNum() const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718715"></a>

## cv::xphoto::LearningBasedWB::setHistBinNum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 207 · prototype

```
CV_WRAP void cv::xphoto::LearningBasedWB::setHistBinNum(int val)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718716"></a>

## cv::xphoto::createLearningBasedWB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 214 · prototype

```
CV_EXPORTS_W Ptr<LearningBasedWB> cv::xphoto::createLearningBasedWB(const String & path_to_model=String ())
```

Комментарий исходника

```
@brief Creates an instance of LearningBasedWB

@param path_to_model Path to a .yml file with the model. If not specified, the default model is used
```

<a id="sym-718717"></a>

## cv::xphoto::applyChannelGains

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/xphoto/white_balance.hpp, строка 225 · prototype

```
CV_EXPORTS_W void cv::xphoto::applyChannelGains(InputArray src,OutputArray dst,float gainB,float gainG,float gainR)
```

Комментарий исходника

```
@brief Implements an efficient fixed-point approximation for applying channel gains, which is
the last step of multiple white balance algorithms.

@param src Input three-channel image in the BGR color space (either CV_8UC3 or CV_16UC3)
@param dst Output image of the same size and type as src.
@param gainB gain for the B channel
@param gainG gain for the G channel
@param gainR gain for the R channel
```

<a id="sym-718718"></a>

## FOpenXRARSystem::FOpenXRARSystem

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 26 · function

```
FOpenXRARSystem::FOpenXRARSystem()
```

AST · строки 26–31

```
28 Записывает в SpawnARActorDelegateHandle значение UARLifeCycleComponent::OnSpawnARActorDelegate.AddRaw(this, &FOpenXRARSystem::OnSpawnARActor)
30 Вызывает IModularFeatures::Get().RegisterModularFeature(IOpenXRARTrackedGeometryHolder::GetModularFeatureName(), this)
```

<a id="sym-718719"></a>

## FOpenXRARSystem::~FOpenXRARSystem

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 33 · function

```
FOpenXRARSystem::~FOpenXRARSystem()
```

AST · строки 33–38

```
35 Вызывает IModularFeatures::Get().UnregisterModularFeature(IOpenXRARTrackedGeometryHolder::GetModularFeatureName(), this)
37 Вызывает UARLifeCycleComponent::OnSpawnARActorDelegate.Remove(SpawnARActorDelegateHandle)
```

<a id="sym-718720"></a>

## FOpenXRARSystem::SetTrackingSystem

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 40 · function

```
void FOpenXRARSystem::SetTrackingSystem(IXRTrackingSystem & InTrackingSystem)
```

AST · строки 40–100

```
42 Записывает в TrackingSystem значение &InTrackingSystem
43 Вызывает check(TrackingSystem)
44 Записывает в OpenXRHMD значение TrackingSystem->GetIOpenXRHMD()
45 Вызывает check(OpenXRHMD)
47 Перебор — for (auto Plugin : OpenXRHMD->GetExtensionPlugins())
49   Если (CustomAnchorSupport == nullptr)
51     Записывает в CustomAnchorSupport значение Plugin->GetCustomAnchorSupport()
54   Если (QRCapture == nullptr)
56     Записывает в QRCapture значение Plugin->GetCustomCaptureSupport(EARCaptureType::QRCode)
57     Если (QRCapture != nullptr)
59       Вызывает CustomCaptureSupports.Emplace(QRCapture)
63   Если (CamCapture == nullptr)
65     Записывает в CamCapture значение Plugin->GetCustomCaptureSupport(EARCaptureType::Camera)
66     Если (CamCapture != nullptr)
68       Вызывает CustomCaptureSupports.Emplace(CamCapture)
72   Если (SpatialMappingCapture == nullptr)
74     Записывает в SpatialMappingCapture значение Plugin->GetCustomCaptureSupport(EARCaptureType::SpatialMapping)
75     Если (SpatialMappingCapture != nullptr)
77       Вызывает CustomCaptureSupports.Emplace(SpatialMappingCapture)
81   Если (SceneUnderstandingCapture == nullptr)
83     Записывает в SceneUnderstandingCapture значение Plugin->GetCustomCaptureSupport(EARCaptureType::SceneUnderstanding)
84     Если (SceneUnderstandingCapture != nullptr)
86       Вызывает CustomCaptureSupports.Emplace(SceneUnderstandingCapture)
90   Если (HandMeshCapture == nullptr)
92     Записывает в HandMeshCapture значение Plugin->GetCustomCaptureSupport(EARCaptureType::HandMesh)
93     Если (HandMeshCapture != nullptr)
95       Вызывает CustomCaptureSupports.Emplace(HandMeshCapture)
```

<a id="sym-718721"></a>

## FOpenXRARSystem::OnStartARSession

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 103 · function

```
void FOpenXRARSystem::OnStartARSession(UARSessionConfig * InSessionConfig)
```

AST · строки 103–113

```
105 Записывает в SessionConfig значение InSessionConfig
107 Записывает в SessionStatus.Status значение EARSessionStatus::Running
109 Перебор — for (auto Plugin : OpenXRHMD->GetExtensionPlugins())
111   Вызывает Plugin->OnStartARSession(InSessionConfig)
```

<a id="sym-718722"></a>

## FOpenXRARSystem::OnStopARSession

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 115 · function

```
void FOpenXRARSystem::OnStopARSession()
```

AST · строки 115–128

```
117 Перебор — for (auto Plugin : OpenXRHMD->GetExtensionPlugins())
119   Вызывает Plugin->OnStopARSession()
122 Записывает в SessionStatus.Status значение EARSessionStatus::NotStarted
124 Записывает в SessionConfig значение nullptr
126 Вызывает ClearAnchors()
127 Вызывает ClearTrackedGeometries()
```

<a id="sym-718723"></a>

## FOpenXRARSystem::OnPauseARSession

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 130 · function

```
void FOpenXRARSystem::OnPauseARSession()
```

AST · строки 130–136

```
132 Перебор — for (auto Plugin : OpenXRHMD->GetExtensionPlugins())
134   Вызывает Plugin->OnPauseARSession()
```

<a id="sym-718724"></a>

## FOpenXRARSystem::OnSetAlignmentTransform

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 138 · function

```
void FOpenXRARSystem::OnSetAlignmentTransform(const FTransform & InAlignmentTransform)
```

AST · строки 138–153

```
140 Объявляет — const FTransform& NewAlignmentTransform = InAlignmentTransform;
142 Объявляет — TArray<UARTrackedGeometry*> AllTrackedGeometries = OnGetAllTrackedGeometries();
143 Перебор — for (UARTrackedGeometry* TrackedGeometry : AllTrackedGeometries)
145   Вызывает TrackedGeometry->UpdateAlignmentTransform(NewAlignmentTransform)
148 Объявляет — TArray<UARPin*> AllARPins = OnGetAllPins();
149 Перебор — for (UARPin* SomePin : AllARPins)
151   Вызывает SomePin->UpdateAlignmentTransform(NewAlignmentTransform)
```

<a id="sym-718725"></a>

## FOpenXRARSystem::OnGetARSessionStatus

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 158 · function

```
FARSessionStatus FOpenXRARSystem::OnGetARSessionStatus() const
```

AST · строки 158–161

```
160 Возвращает SessionStatus
```

<a id="sym-718726"></a>

## FOpenXRARSystem::IsARAvailable

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 164 · function

```
bool FOpenXRARSystem::IsARAvailable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 164–167

```
166 Возвращает true
```

<a id="sym-718727"></a>

## FOpenXRARSystem::OnIsTrackingTypeSupported

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 170 · function

```
bool FOpenXRARSystem::OnIsTrackingTypeSupported(EARSessionType SessionType) const
```

AST · строки 170–185

```
172 Выбор ветви — switch (SessionType)
174   Ветка EARSessionType::World
175     Возвращает true
177   Ветка EARSessionType::Orientation
178   Ветка EARSessionType::Face
179   Ветка EARSessionType::Image
180   Ветка EARSessionType::ObjectScanning
181   Ветка default
182     Выходит из ближайшего цикла или switch — break;
184 Возвращает false
```

<a id="sym-718728"></a>

## FOpenXRARSystem::OnGetAllPins

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 190 · function

```
TArray<UARPin * > FOpenXRARSystem::OnGetAllPins() const
```

Возвращает результат ObjectPtrDecay с аргументами Pins. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает ObjectPtrDecay(Pins)
```

<a id="sym-718729"></a>

## FOpenXRARSystem::FindARPinByComponent

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 198 · function

```
UARPin * FOpenXRARSystem::FindARPinByComponent(const USceneComponent * Component) const
```

AST · строки 198–209

```
200 Перебор — for (UARPin* Pin : Pins)
202   Если (Pin->GetPinnedComponent() == Component)
204     Возвращает Pin
208 Возвращает nullptr
```

<a id="sym-718730"></a>

## FOpenXRARSystem::OnPinComponent

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 217 · function

```
UARPin * FOpenXRARSystem::OnPinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry,const FName DebugName)
```

AST · строки 217–265

```
219 Если (!ensureMsgf(ComponentToPin != nullptr, TEXT("Cannot pin component.")))
221   Возвращает nullptr
224 Если (UARPin* FindResult = FindARPinByComponent(ComponentToPin))
226   Вызывает UE_LOGF(LogOpenXRAR, Warning, "Component %ls is already pinned. Unpinning it first.", *ComponentToPin->GetReadableName())
227   Вызывает OnRemovePin(FindResult)
229 Объявляет — TSharedPtr<FARSupportInterface, ESPMode::ThreadSafe> ARSupportInterface = TrackingSystem->GetARCompositionComponent();
234 Объявляет — const FTransform& TrackingToAlignedTracking = ARSupportInterface->GetAlignmentTransform();
235 Объявляет — const FTransform PinToTrackingTransform = PinToWorldTransform.GetRelativeTransform(TrackingSystem->GetTrackingToWorldTransform()).GetRelativeTransform(TrackingToAlignedTracking);
238 Объявляет — UARPin* NewPin = NewObject<UARPin>();
239 Вызывает NewPin->InitARPin(ARSupportInterface.ToSharedRef(), ComponentToPin, PinToTrackingTransform, TrackedGeometry, DebugName)
242 Если (TrackedGeometry == nullptr)
244   Если (CustomAnchorSupport != nullptr)
246     Объявляет — XrSession Session = OpenXRHMD->GetSession();
247     Объявляет — XrTime DisplayTime = 0;
248     Если (OpenXRHMD->IsFocused())
252       Записывает в DisplayTime значение OpenXRHMD->GetDisplayTime()
254     Объявляет — XrSpace TrackingSpace = OpenXRHMD->GetTrackingSpace();
255     Объявляет — float WorldToMetersScale = TrackingSystem->GetWorldToMetersScale();
256     Если (!CustomAnchorSupport->OnPinComponent(NewPin, Session, TrackingSpace, DisplayTime, WorldToMetersScale))
258       Вызывает UE_LOGF(LogOpenXRAR, Error, "Component %ls failed to pin.", *ComponentToPin->GetReadableName())
263 Вызывает Pins.Add(NewPin)
264 Возвращает NewPin
```

<a id="sym-718731"></a>

## FOpenXRARSystem::OnRemovePin

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 272 · function

```
void FOpenXRARSystem::OnRemovePin(UARPin * PinToRemove)
```

AST · строки 272–285

```
274 Если (PinToRemove == nullptr)
276   Завершает вызов без значения
279 Вызывает Pins.RemoveSingleSwap(PinToRemove)
281 Если (CustomAnchorSupport != nullptr)
283   Вызывает CustomAnchorSupport->OnRemovePin(PinToRemove)
```

<a id="sym-718732"></a>

## FOpenXRARSystem::UpdateAnchors

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 287 · function

```
void FOpenXRARSystem::UpdateAnchors()
```

AST · строки 287–305

```
289 Если (SessionStatus.Status != EARSessionStatus::Running)
289   Завершает вызов без значения
291 Если (CustomAnchorSupport != nullptr)
293   Если (OpenXRHMD->IsFocused())
295     Объявляет — XrSession Session = OpenXRHMD->GetSession();
296     Объявляет — XrTime DisplayTime = OpenXRHMD->GetDisplayTime();
297     Объявляет — XrSpace TrackingSpace = OpenXRHMD->GetTrackingSpace();
298     Объявляет — float WorldToMetersScale = TrackingSystem->GetWorldToMetersScale();
299     Перебор — for (UARPin* Pin : Pins)
301       Вызывает CustomAnchorSupport->OnUpdatePin(Pin, Session, TrackingSpace, DisplayTime, WorldToMetersScale)
```

<a id="sym-718733"></a>

## FOpenXRARSystem::IsLocalPinSaveSupported

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 307 · function

```
bool FOpenXRARSystem::IsLocalPinSaveSupported() const
```

AST · строки 307–310

```
309 Возвращает CustomAnchorSupport != nullptr && CustomAnchorSupport->IsLocalPinSaveSupported()
```

<a id="sym-718734"></a>

## FOpenXRARSystem::ArePinsReadyToLoad

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 312 · function

```
bool FOpenXRARSystem::ArePinsReadyToLoad()
```

AST · строки 312–317

```
314 Если (!IsLocalPinSaveSupported())
314   Возвращает false
316 Возвращает CustomAnchorSupport->ArePinsReadyToLoad()
```

<a id="sym-718735"></a>

## FOpenXRARSystem::LoadARPins

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 319 · function

```
void FOpenXRARSystem::LoadARPins(TMap<FName,UARPin * > & LoadedPins)
```

AST · строки 319–344

```
321 Если (!IsLocalPinSaveSupported())
321   Завершает вызов без значения
323 Вызывает CustomAnchorSupport->LoadARPins(OpenXRHMD->GetSession(), [&, this](FName Name) { check(IsInGameThread()); for (auto Pin: Pins) { if (Pin->GetFName().ToString().ToLower() == Name.ToString().ToLower()) { LoadedPins.Add(Name, Pin); return (UARPin*)nullptr; } } TSharedPtr<FARSupportInterface, ESPMode::ThreadSafe> ARSupportInterface = TrackingSystem->GetARCompositionComponent(); UARPin* NewPin = NewObject<UARPin>(); NewPin->InitARPin(ARSupportInterface.ToSharedRef(), nullptr, FTransform::Identity, nullptr, Name); Pins.Add(NewPin); LoadedPins.Add(Name, NewPin); return NewPin; })
```

<a id="sym-718736"></a>

## FOpenXRARSystem::LoadARPins::__anonfa71b87c0102

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 325 · function

```
FOpenXRARSystem::LoadARPins::__anonfa71b87c0102(FName Name)
```

Лямбда AST · строки 325–343

```
324 Захват лямбды — [&, this]
326 Вызывает check(IsInGameThread())
327 Перебор — for (auto Pin: Pins)
329   Если (Pin->GetFName().ToString().ToLower() == Name.ToString().ToLower())
331     Вызывает LoadedPins.Add(Name, Pin)
332     Возвращает (UARPin*)nullptr
335 Объявляет — TSharedPtr<FARSupportInterface, ESPMode::ThreadSafe> ARSupportInterface = TrackingSystem->GetARCompositionComponent();
337 Объявляет — UARPin* NewPin = NewObject<UARPin>();
338 Вызывает NewPin->InitARPin(ARSupportInterface.ToSharedRef(), nullptr, FTransform::Identity, nullptr, Name)
340 Вызывает Pins.Add(NewPin)
341 Вызывает LoadedPins.Add(Name, NewPin)
342 Возвращает NewPin
```

<a id="sym-718737"></a>

## FOpenXRARSystem::SaveARPin

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 346 · function

```
bool FOpenXRARSystem::SaveARPin(FName InName,UARPin * InPin)
```

AST · строки 346–351

```
348 Если (!IsLocalPinSaveSupported())
348   Возвращает false
350 Возвращает CustomAnchorSupport->SaveARPin(OpenXRHMD->GetSession(), InName, InPin)
```

<a id="sym-718738"></a>

## FOpenXRARSystem::RemoveSavedARPin

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 353 · function

```
void FOpenXRARSystem::RemoveSavedARPin(FName InName)
```

AST · строки 353–358

```
355 Если (!IsLocalPinSaveSupported())
355   Завершает вызов без значения
357 Вызывает CustomAnchorSupport->RemoveSavedARPin(OpenXRHMD->GetSession(), InName)
```

<a id="sym-718739"></a>

## FOpenXRARSystem::RemoveAllSavedARPins

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 360 · function

```
void FOpenXRARSystem::RemoveAllSavedARPins()
```

AST · строки 360–365

```
362 Если (!IsLocalPinSaveSupported())
362   Завершает вызов без значения
364 Вызывает CustomAnchorSupport->RemoveAllSavedARPins(OpenXRHMD->GetSession())
```

<a id="sym-718740"></a>

## FOpenXRARSystem::ClearAnchors

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 369 · function

```
void FOpenXRARSystem::ClearAnchors()
```

AST · строки 369–381

```
371 Объявляет — TArray<UARPin*> TempPins;
372 Перебор — for (UARPin* Pin : Pins)
374   Вызывает TempPins.Add(Pin)
377 Перебор — for (UARPin* PinToRemove : TempPins)
379   Вызывает OnRemovePin(PinToRemove)
```

<a id="sym-718741"></a>

## FOpenXRARSystem::OnLineTraceTrackedObjects

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 388 · function

```
TArray<FARTraceResult> FOpenXRARSystem::OnLineTraceTrackedObjects(const FVector2D ScreenCoord,EARLineTraceChannels TraceChannels)
```

AST · строки 388–391

```
390 Возвращает {}
```

<a id="sym-718742"></a>

## FOpenXRARSystem::OnLineTraceTrackedObjects

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 393 · function

```
TArray<FARTraceResult> FOpenXRARSystem::OnLineTraceTrackedObjects(const FVector Start,const FVector End,EARLineTraceChannels TraceChannels)
```

AST · строки 393–413

```
395 Если (!TrackingSystem)
397   Возвращает {}
400 Объявляет — TArray<FARTraceResult> Results;
402 Перебор — for (auto CustomCapture : CustomCaptureSupports)
404   Обновляет Results операцией += с CustomCapture->OnLineTraceTrackedObjects(TrackingSystem->GetARCompositionComponent(), Start, End, TraceChannels)
407 Вызывает Results.Sort([](const FARTraceResult& A, const FARTraceResult& B) { return A.GetDistanceFromCamera() < B.GetDistanceFromCamera(); })
412 Возвращает Results
```

<a id="sym-718743"></a>

## FOpenXRARSystem::OnLineTraceTrackedObjects::__anonfa71b87c0202

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 408 · function

```
FOpenXRARSystem::OnLineTraceTrackedObjects::__anonfa71b87c0202(const FARTraceResult& A, const FARTraceResult& B)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — []
409 Возвращает A.GetDistanceFromCamera() < B.GetDistanceFromCamera()
```

<a id="sym-718744"></a>

## FOpenXRARSystem::OnGetAllTrackedGeometries

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 415 · function

```
TArray<UARTrackedGeometry * > FOpenXRARSystem::OnGetAllTrackedGeometries() const
```

AST · строки 415–424

```
417 Объявляет — TArray<UARTrackedGeometry*> Geometries;
419 Цикл — for (auto GeoIt = TrackedGeometryGroups.CreateConstIterator(); GeoIt; ++GeoIt)
421   Вызывает Geometries.Add(GeoIt.Value().TrackedGeometry)
423 Возвращает Geometries
```

<a id="sym-718745"></a>

## FOpenXRARSystem::StartMeshUpdates

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 426 · function

```
void FOpenXRARSystem::StartMeshUpdates()
```

AST · строки 426–431

```
428 Вызывает CurrentUpdateSync.Lock()
429 Записывает в CurrentUpdate значение new FMeshUpdateSet()
430 Записывает в SUCurrentPlaneUpdate значение new FPlaneUpdateSet()
```

<a id="sym-718746"></a>

## FOpenXRARSystem::AllocateMeshUpdate

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 433 · function

```
FOpenXRMeshUpdate * FOpenXRARSystem::AllocateMeshUpdate(FGuid InGuidMeshUpdate)
```

AST · строки 433–440

```
435 Объявляет — FOpenXRMeshUpdate* MeshUpdate = new FOpenXRMeshUpdate();
436 Записывает в MeshUpdate->Id значение InGuidMeshUpdate
438 Вызывает CurrentUpdate->GuidToMeshUpdateList.Add(MeshUpdate->Id, MeshUpdate)
439 Возвращает MeshUpdate
```

<a id="sym-718747"></a>

## FOpenXRARSystem::RemoveMesh

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 442 · function

```
void FOpenXRARSystem::RemoveMesh(FGuid InGuidMeshUpdate)
```

AST · строки 442–446

```
444 Объявляет — auto GTTask = FSimpleDelegateGraphTask::FDelegate::CreateThreadSafeSP(this, &FOpenXRARSystem::RemoveMesh_GameThread, InGuidMeshUpdate);
445 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(GTTask, GET_STATID(STAT_FOpenXRARSystem_ProcessMeshUpdates), nullptr, ENamedThreads::GameThread)
```

<a id="sym-718748"></a>

## FOpenXRARSystem::AllocatePlaneUpdate

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 448 · function

```
FOpenXRPlaneUpdate * FOpenXRARSystem::AllocatePlaneUpdate(FGuid InGuidPlaneUpdate)
```

AST · строки 448–455

```
450 Объявляет — FOpenXRPlaneUpdate* PlaneUpdate = new FOpenXRPlaneUpdate();
451 Записывает в PlaneUpdate->Id значение InGuidPlaneUpdate
453 Вызывает SUCurrentPlaneUpdate->GuidToPlaneUpdateList.Add(PlaneUpdate->Id, PlaneUpdate)
454 Возвращает PlaneUpdate
```

<a id="sym-718749"></a>

## FOpenXRARSystem::RemovePlane

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 457 · function

```
void FOpenXRARSystem::RemovePlane(FGuid InGuidPlaneUpdate)
```

AST · строки 457–462

```
460 Объявляет — auto GTTask = FSimpleDelegateGraphTask::FDelegate::CreateThreadSafeSP(this, &FOpenXRARSystem::RemoveMesh_GameThread, InGuidPlaneUpdate);
461 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(GTTask, GET_STATID(STAT_FOpenXRARSystem_ProcessPlaneUpdates), nullptr, ENamedThreads::GameThread)
```

<a id="sym-718750"></a>

## FOpenXRARSystem::EndMeshUpdates

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 464 · function

```
void FOpenXRARSystem::EndMeshUpdates()
```

AST · строки 464–499

```
466 Объявляет — bool bNeedsThreadQueueing = true;
469 Объявляет — FScopeLock sl(&MeshUpdateListSync);
470 Вызывает MeshUpdateList.Add(CurrentUpdate)
471 Записывает в bNeedsThreadQueueing значение MeshUpdateList.Num() == 1
473 Записывает в CurrentUpdate значение nullptr
476 Если (bNeedsThreadQueueing)
479   Объявляет — auto MeshProcessTask = FSimpleDelegateGraphTask::FDelegate::CreateThreadSafeSP(this, &FOpenXRARSystem::ProcessMeshUpdates_GameThread);
480   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(MeshProcessTask, GET_STATID(STAT_FOpenXRARSystem_ProcessMeshUpdates), nullptr, ENamedThreads::GameThread)
483 Записывает в bNeedsThreadQueueing значение true
485 Объявляет — FScopeLock sl(&SUPlaneUpdateListSync);
486 Вызывает SUPlaneUpdateList.Add(SUCurrentPlaneUpdate)
487 Записывает в bNeedsThreadQueueing значение SUPlaneUpdateList.Num() == 1
489 Записывает в SUCurrentPlaneUpdate значение nullptr
491 Если (bNeedsThreadQueueing)
494   Объявляет — auto MeshProcessTask = FSimpleDelegateGraphTask::FDelegate::CreateThreadSafeSP(this, &FOpenXRARSystem::ProcessSUPlaneUpdates_GameThread);
495   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(MeshProcessTask, GET_STATID(STAT_FOpenXRARSystem_ProcessPlaneUpdates), nullptr, ENamedThreads::GameThread)
498 Вызывает CurrentUpdateSync.Unlock()
```

<a id="sym-718751"></a>

## FOpenXRARSystem::ObjectUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 501 · function

```
void FOpenXRARSystem::ObjectUpdated(FOpenXRARTrackedGeometryData * InUpdate)
```

AST · строки 501–506

```
504 Объявляет — TSharedPtr<FOpenXRARTrackedGeometryData> SharedUpdate = MakeShareable(InUpdate);
505 Вызывает ObjectUpdated(SharedUpdate)
```

<a id="sym-718752"></a>

## FOpenXRARSystem::ObjectUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 508 · function

```
void FOpenXRARSystem::ObjectUpdated(TSharedPtr<FOpenXRARTrackedGeometryData> InUpdate)
```

AST · строки 508–512

```
510 Объявляет — auto Task = FSimpleDelegateGraphTask::FDelegate::CreateThreadSafeSP(this, &FOpenXRARSystem::OnObjectUpdated_GameThread, InUpdate);
511 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(Task, GET_STATID(STAT_FOpenXRARSystem_ProcessPlaneUpdates), nullptr, ENamedThreads::GameThread)
```

<a id="sym-718753"></a>

## FOpenXRARSystem::RemoveMesh_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 514 · function

```
void FOpenXRARSystem::RemoveMesh_GameThread(FGuid InGuidMeshUpdate)
```

AST · строки 514–544

```
516 Объявляет — FTrackedGeometryGroup* FoundTrackedGeometryGroup = TrackedGeometryGroups.Find(InGuidMeshUpdate);
517 Если (FoundTrackedGeometryGroup != nullptr)
519   Объявляет — UARTrackedGeometry* TrackedGeometry = FoundTrackedGeometryGroup->TrackedGeometry;
520   Объявляет — UARComponent* ARComponent = FoundTrackedGeometryGroup->ARComponent;
521   Объявляет — AARActor* ARActor = FoundTrackedGeometryGroup->ARActor;
523   Вызывает check(TrackedGeometry != nullptr)
526   Если (ARComponent)
528     Вызывает ARComponent->Remove(TrackedGeometry)
529     Вызывает AARActor::RequestDestroyARActor(ARActor)
531   Вызывает TrackedGeometry->SetTrackingState(EARTrackingState::NotTracking)
534   Объявляет — UMRMeshComponent* MRMesh = TrackedGeometry->GetUnderlyingMesh();
535   Если (MRMesh != nullptr)
537     Вызывает MRMesh->UnregisterComponent()
538     Вызывает TrackedGeometry->SetUnderlyingMesh(nullptr)
541   Вызывает TrackedGeometryGroups.Remove(InGuidMeshUpdate)
542   Вызывает TriggerOnTrackableRemovedDelegates(TrackedGeometry)
```

<a id="sym-718754"></a>

## FOpenXRARSystem::ProcessMeshUpdates_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 546 · function

```
void FOpenXRARSystem::ProcessMeshUpdates_GameThread()
```

AST · строки 546–581

```
548 Объявляет — FMeshUpdateSet* UpdateToProcess = nullptr;
549 Объявляет — bool bIsDone = false;
550 Цикл с условием — while (!bIsDone)
554   Объявляет — FScopeLock sl(&MeshUpdateListSync);
555   Если (MeshUpdateList.Num() > 0)
557     Записывает в UpdateToProcess значение MeshUpdateList[0]
558     Вызывает MeshUpdateList.RemoveAt(0)
560   Иначе
562     Записывает в bIsDone значение true
566   Если (UpdateToProcess != nullptr)
569     Цикл — for (TMap<FGuid, FOpenXRMeshUpdate*>::TConstIterator Iter(UpdateToProcess->GuidToMeshUpdateList); Iter; ++Iter)
571       Объявляет — FOpenXRMeshUpdate* CurrentMeshUpdate = Iter.Value();
572       Вызывает AddOrUpdateMesh_GameThread(CurrentMeshUpdate)
573       Операция — delete CurrentMeshUpdate
577     Операция — delete UpdateToProcess
578     Записывает в UpdateToProcess значение nullptr
```

<a id="sym-718755"></a>

## FOpenXRARSystem::AddOrUpdateMesh_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 583 · function

```
void FOpenXRARSystem::AddOrUpdateMesh_GameThread(FOpenXRMeshUpdate * CurrentMesh)
```

AST · строки 583–630

```
585 Объявляет — bool bIsAdd = false;
587 Объявляет — FTrackedGeometryGroup* FoundTrackedGeometryGroup = TrackedGeometryGroups.Find(CurrentMesh->Id);
588 Если (FoundTrackedGeometryGroup == nullptr)
591   Объявляет — UARTrackedGeometry* NewARTrackedGeometery = CurrentMesh->ConstructNewTrackedGeometry(nullptr);
592   Объявляет — FTrackedGeometryGroup TrackedGeometryGroup(NewARTrackedGeometery);
593   Вызывает TrackedGeometryGroups.Add(CurrentMesh->Id, TrackedGeometryGroup)
595   Записывает в FoundTrackedGeometryGroup значение TrackedGeometryGroups.Find(CurrentMesh->Id)
596   Вызывает check(FoundTrackedGeometryGroup)
598   Записывает в bIsAdd значение true
601 Объявляет — UARTrackedGeometry* NewUpdatedGeometry = FoundTrackedGeometryGroup->TrackedGeometry;
603 Если (!CurrentMesh->HasSpatialMeshUsageFlag(EARSpatialMeshUsageFlags::Collision) && NewUpdatedGeometry != nullptr && NewUpdatedGeometry->GetUnderlyingMesh() != nullptr)
607   Вызывает NewUpdatedGeometry->GetUnderlyingMesh()->SetNeverCreateCollisionMesh(true)
611 Вызывает CurrentMesh->UpdateTrackedGeometry(NewUpdatedGeometry, TrackingSystem->GetARCompositionComponent())
614 Если (bIsAdd)
616   Если (SessionConfig != nullptr)
618     Вызывает AARActor::RequestSpawnARActor(CurrentMesh->Id, SessionConfig->GetMeshComponentClass())
621 Иначе
623   Объявляет — UARComponent* NewUpdatedARComponent = FoundTrackedGeometryGroup->ARComponent;
624   Если (NewUpdatedARComponent)
626     Вызывает NewUpdatedARComponent->Update(NewUpdatedGeometry)
627     Вызывает TriggerOnTrackableUpdatedDelegates(NewUpdatedGeometry)
```

<a id="sym-718756"></a>

## FOpenXRARSystem::ProcessSUPlaneUpdates_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 632 · function

```
void FOpenXRARSystem::ProcessSUPlaneUpdates_GameThread()
```

AST · строки 632–667

```
634 Объявляет — FPlaneUpdateSet* UpdateToProcess = nullptr;
635 Объявляет — bool bIsDone = false;
636 Цикл с условием — while (!bIsDone)
640   Объявляет — FScopeLock sl(&SUPlaneUpdateListSync);
641   Если (SUPlaneUpdateList.Num() > 0)
643     Записывает в UpdateToProcess значение SUPlaneUpdateList[0]
644     Вызывает SUPlaneUpdateList.RemoveAt(0)
646   Иначе
648     Записывает в bIsDone значение true
652   Если (UpdateToProcess != nullptr)
655     Цикл — for (TMap<FGuid, FOpenXRPlaneUpdate*>::TConstIterator Iter(UpdateToProcess->GuidToPlaneUpdateList); Iter; ++Iter)
657       Объявляет — FOpenXRPlaneUpdate* CurrentPlaneUpdate = Iter.Value();
658       Вызывает AddOrUpdatePlane_GameThread(CurrentPlaneUpdate)
659       Операция — delete CurrentPlaneUpdate
663     Операция — delete UpdateToProcess
664     Записывает в UpdateToProcess значение nullptr
```

<a id="sym-718757"></a>

## FOpenXRARSystem::AddOrUpdatePlane_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 669 · function

```
void FOpenXRARSystem::AddOrUpdatePlane_GameThread(FOpenXRPlaneUpdate * CurrentPlaneUpdate)
```

AST · строки 669–715

```
671 Объявляет — bool bIsAdd = false;
673 Объявляет — FTrackedGeometryGroup* FoundTrackedGeometryGroup = TrackedGeometryGroups.Find(CurrentPlaneUpdate->Id);
674 Если (FoundTrackedGeometryGroup == nullptr)
677   Объявляет — UARTrackedGeometry* NewARTrackedGeometery = CurrentPlaneUpdate->ConstructNewTrackedGeometry(nullptr);
678   Объявляет — FTrackedGeometryGroup TrackedGeometryGroup(NewARTrackedGeometery);
679   Вызывает TrackedGeometryGroups.Add(CurrentPlaneUpdate->Id, TrackedGeometryGroup)
681   Записывает в FoundTrackedGeometryGroup значение TrackedGeometryGroups.Find(CurrentPlaneUpdate->Id)
682   Вызывает check(FoundTrackedGeometryGroup)
684   Записывает в bIsAdd значение true
687 Объявляет — UARTrackedGeometry* NewUpdatedGeometry = FoundTrackedGeometryGroup->TrackedGeometry;
689 Если (!CurrentPlaneUpdate->HasSpatialMeshUsageFlag(EARSpatialMeshUsageFlags::Collision) && NewUpdatedGeometry != nullptr && NewUpdatedGeometry->GetUnderlyingMesh() != nullptr)
693   Вызывает NewUpdatedGeometry->GetUnderlyingMesh()->SetNeverCreateCollisionMesh(true)
696 Вызывает CurrentPlaneUpdate->UpdateTrackedGeometry(NewUpdatedGeometry, TrackingSystem->GetARCompositionComponent())
699 Если (bIsAdd)
701   Если (SessionConfig != nullptr)
703     Вызывает AARActor::RequestSpawnARActor(CurrentPlaneUpdate->Id, SessionConfig->GetPlaneComponentClass())
706 Иначе
708   Объявляет — UARComponent* NewUpdatedARComponent = FoundTrackedGeometryGroup->ARComponent;
709   Если (NewUpdatedARComponent)
711     Вызывает NewUpdatedARComponent->Update(NewUpdatedGeometry)
712     Вызывает TriggerOnTrackableUpdatedDelegates(NewUpdatedGeometry)
```

<a id="sym-718758"></a>

## FOpenXRARSystem::OnObjectUpdated_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 717 · function

```
void FOpenXRARSystem::OnObjectUpdated_GameThread(TSharedPtr<FOpenXRARTrackedGeometryData> InUpdate)
```

AST · строки 717–753

```
719 Если (InUpdate == nullptr)
721   Завершает вызов без значения
724 Объявляет — FTrackedGeometryGroup* FoundTrackedGeometryGroup = TrackedGeometryGroups.Find(InUpdate->Id);
725 Если (FoundTrackedGeometryGroup == nullptr)
727   Завершает вызов без значения
730 Объявляет — UARTrackedGeometry* NewUpdatedGeometry = FoundTrackedGeometryGroup->TrackedGeometry;
731 Объявляет — UARComponent* NewUpdatedARComponent = FoundTrackedGeometryGroup->ARComponent;
733 Если (NewUpdatedGeometry == nullptr)
735   Завершает вызов без значения
739 Вызывает NewUpdatedGeometry->UpdateTrackedGeometry(TrackingSystem->GetARCompositionComponent().ToSharedRef(), GFrameCounter, FPlatformTime::Seconds(), InUpdate->LocalToTrackingTransform, TrackingSystem->GetARCompositionComponent()->GetAlignmentTransform())
745 Вызывает NewUpdatedGeometry->SetTrackingState(InUpdate->TrackingState)
748 Если (NewUpdatedARComponent)
750   Вызывает NewUpdatedARComponent->Update(NewUpdatedGeometry)
751   Вызывает TriggerOnTrackableUpdatedDelegates(NewUpdatedGeometry)
```

<a id="sym-718759"></a>

## FOpenXRARSystem::ClearTrackedGeometries

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 755 · function

```
void FOpenXRARSystem::ClearTrackedGeometries()
```

AST · строки 755–775

```
757 Цикл — for (auto GeoIt = TrackedGeometryGroups.CreateIterator(); GeoIt; ++GeoIt)
759   Объявляет — FTrackedGeometryGroup& TrackedGeometryGroup = GeoIt.Value();
760   Если (TrackedGeometryGroup.ARActor)
762     Вызывает AARActor::RequestDestroyARActor(TrackedGeometryGroup.ARActor)
765   Объявляет — UARTrackedGeometry* TrackedGeometryBeingRemoved = TrackedGeometryGroup.TrackedGeometry;
766   Вызывает check(TrackedGeometryBeingRemoved)
767   Объявляет — UMRMeshComponent* MRMesh = TrackedGeometryBeingRemoved->GetUnderlyingMesh();
768   Если (MRMesh != nullptr)
770     Вызывает MRMesh->DestroyComponent()
771     Вызывает TrackedGeometryBeingRemoved->SetUnderlyingMesh(nullptr)
774 Вызывает TrackedGeometryGroups.Empty()
```

<a id="sym-718760"></a>

## FOpenXRARSystem::OnSpawnARActor

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 778 · function

```
void FOpenXRARSystem::OnSpawnARActor(AARActor * NewARActor,UARComponent * NewARComponent,FGuid NativeID)
```

AST · строки 778–801

```
780 Объявляет — FTrackedGeometryGroup* TrackedGeometryGroup = TrackedGeometryGroups.Find(NativeID);
781 Если (TrackedGeometryGroup != nullptr)
784   Вызывает check(TrackedGeometryGroup->ARActor == nullptr)
785   Вызывает check(TrackedGeometryGroup->ARComponent == nullptr)
787   Вызывает check(NewARActor)
788   Вызывает check(NewARComponent)
790   Записывает в TrackedGeometryGroup->ARActor значение NewARActor
791   Записывает в TrackedGeometryGroup->ARComponent значение NewARComponent
794   Вызывает TrackedGeometryGroup->ARComponent->Update(TrackedGeometryGroup->TrackedGeometry)
795   Вызывает TriggerOnTrackableAddedDelegates(TrackedGeometryGroup->TrackedGeometry)
797 Иначе
799   Вызывает UE_LOGF(LogOpenXRAR, Warning, "AR NativeID not found.  Make sure to set this on the ARComponent!")
```

<a id="sym-718761"></a>

## FOpenXRARSystem::ARTrackedGeometryAdded

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 803 · function

```
void FOpenXRARSystem::ARTrackedGeometryAdded(FOpenXRARTrackedGeometryData * InData)
```

AST · строки 803–807

```
805 Объявляет — TSharedPtr<FOpenXRARTrackedGeometryData> SharedData = MakeShareable(InData);
806 Вызывает ARTrackedGeometryAdded(SharedData)
```

<a id="sym-718762"></a>

## FOpenXRARSystem::ARTrackedGeometryUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 809 · function

```
void FOpenXRARSystem::ARTrackedGeometryUpdated(FOpenXRARTrackedGeometryData * InData)
```

AST · строки 809–813

```
811 Объявляет — TSharedPtr<FOpenXRARTrackedGeometryData> SharedData = MakeShareable(InData);
812 Вызывает ARTrackedGeometryUpdated(SharedData)
```

<a id="sym-718763"></a>

## FOpenXRARSystem::ARTrackedGeometryRemoved

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 815 · function

```
void FOpenXRARSystem::ARTrackedGeometryRemoved(FOpenXRARTrackedGeometryData * InData)
```

AST · строки 815–819

```
817 Объявляет — TSharedPtr<FOpenXRARTrackedGeometryData> SharedData = MakeShareable(InData);
818 Вызывает ARTrackedGeometryRemoved(SharedData)
```

<a id="sym-718764"></a>

## FOpenXRARSystem::ARTrackedGeometryAdded

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 821 · function

```
void FOpenXRARSystem::ARTrackedGeometryAdded(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

AST · строки 821–825

```
823 Объявляет — auto Task = FSimpleDelegateGraphTask::FDelegate::CreateThreadSafeSP(this, &FOpenXRARSystem::ARTrackedGeometryAdded_GameThread, InData);
824 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(Task, GET_STATID(STAT_FOpenXRARSystem_ARTrackedGeometryAdded_GameThread), nullptr, ENamedThreads::GameThread)
```

<a id="sym-718765"></a>

## FOpenXRARSystem::ARTrackedGeometryUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 827 · function

```
void FOpenXRARSystem::ARTrackedGeometryUpdated(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

AST · строки 827–832

```
829 Объявляет — auto Task = FSimpleDelegateGraphTask::FDelegate::CreateThreadSafeSP(this, &FOpenXRARSystem::ARTrackedGeometryUpdated_GameThread, InData);
830 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(Task, GET_STATID(STAT_FOpenXRARSystem_ARTrackedGeometryUpdated_GameThread), nullptr, ENamedThreads::GameThread)
```

<a id="sym-718766"></a>

## FOpenXRARSystem::ARTrackedGeometryRemoved

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 834 · function

```
void FOpenXRARSystem::ARTrackedGeometryRemoved(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

AST · строки 834–838

```
836 Объявляет — auto Task = FSimpleDelegateGraphTask::FDelegate::CreateThreadSafeSP(this, &FOpenXRARSystem::ARTrackedGeometryRemoved_GameThread, InData);
837 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(Task, GET_STATID(STAT_FOpenXRARSystem_ARTrackedGeometryRemoved_GameThread), nullptr, ENamedThreads::GameThread)
```

<a id="sym-718767"></a>

## FOpenXRARSystem::ARTrackedGeometryAdded_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 841 · function

```
void FOpenXRARSystem::ARTrackedGeometryAdded_GameThread(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

AST · строки 841–858

```
843 Если (InData == nullptr)
845   Завершает вызов без значения
849 Объявляет — FTrackedGeometryGroup TrackedGeometryGroup(InData->ConstructNewTrackedGeometry(TrackingSystem->GetARCompositionComponent()));
850 Вызывает TrackedGeometryGroups.Add(InData->Id, TrackedGeometryGroup)
852 Вызывает InData->UpdateTrackedGeometry(TrackedGeometryGroup.TrackedGeometry, TrackingSystem->GetARCompositionComponent())
854 Если (SessionConfig != nullptr)
856   Вызывает AARActor::RequestSpawnARActor(InData->Id, SessionConfig->GetQRCodeComponentClass())
```

<a id="sym-718768"></a>

## FOpenXRARSystem::ARTrackedGeometryUpdated_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 860 · function

```
void FOpenXRARSystem::ARTrackedGeometryUpdated_GameThread(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

AST · строки 860–882

```
862 Если (InData == nullptr)
864   Завершает вызов без значения
867 Объявляет — FTrackedGeometryGroup* TrackedGeometryGroup = TrackedGeometryGroups.Find(InData->Id);
868 Если (TrackedGeometryGroup != nullptr)
870   Объявляет — UARTrackedGeometry* FoundGeometry = TrackedGeometryGroup->TrackedGeometry;
871   Объявляет — UARTrackedQRCode* UpdatedQRCode = Cast<UARTrackedQRCode>(FoundGeometry);
872   Вызывает check(UpdatedQRCode != nullptr)
874   Вызывает InData->UpdateTrackedGeometry(UpdatedQRCode, TrackingSystem->GetARCompositionComponent())
876   Если (TrackedGeometryGroup->ARComponent != nullptr)
878     Вызывает TrackedGeometryGroup->ARComponent->Update(UpdatedQRCode)
879     Вызывает TriggerOnTrackableUpdatedDelegates(UpdatedQRCode)
```

<a id="sym-718769"></a>

## FOpenXRARSystem::ARTrackedGeometryRemoved_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 884 · function

```
void FOpenXRARSystem::ARTrackedGeometryRemoved_GameThread(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

AST · строки 884–908

```
886 Если (InData == nullptr)
888   Завершает вызов без значения
891 Объявляет — FTrackedGeometryGroup* TrackedGeometryGroup = TrackedGeometryGroups.Find(InData->Id);
892 Если (TrackedGeometryGroup != nullptr)
894   Если (TrackedGeometryGroup->ARComponent)
896     Вызывает check(TrackedGeometryGroup->ARActor)
898     Вызывает TrackedGeometryGroup->ARComponent->Remove(TrackedGeometryGroup->TrackedGeometry)
899     Вызывает AARActor::RequestDestroyARActor(TrackedGeometryGroup->ARActor)
902   Вызывает check(TrackedGeometryGroup->TrackedGeometry)
903   Вызывает TrackedGeometryGroup->TrackedGeometry->SetTrackingState(EARTrackingState::NotTracking)
905   Вызывает TrackedGeometryGroups.Remove(InData->Id)
906   Вызывает TriggerOnTrackableRemovedDelegates(TrackedGeometryGroup->TrackedGeometry)
```

<a id="sym-718770"></a>

## FOpenXRARSystem::OnGetARTexture

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 916 · function

```
UARTexture * FOpenXRARSystem::OnGetARTexture(EARTextureType TextureType) const
```

AST · строки 916–923

```
918 Если (CamCapture)
920   Возвращает CamCapture->OnGetARTexture(TextureType)
922 Возвращает nullptr
```

<a id="sym-718771"></a>

## FOpenXRARSystem::OnToggleARCapture

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 925 · function

```
bool FOpenXRARSystem::OnToggleARCapture(const bool bOnOff,const EARCaptureType CaptureType)
```

AST · строки 925–962

```
927 Выбор ветви — switch (CaptureType)
929   Ветка EARCaptureType::Camera
930     Если (CamCapture)
932       Возвращает CamCapture->OnToggleARCapture(bOnOff)
934     Выходит из ближайшего цикла или switch — break;
935   Ветка EARCaptureType::QRCode
936     Если (QRCapture)
938       Возвращает QRCapture->OnToggleARCapture(bOnOff)
940     Выходит из ближайшего цикла или switch — break;
941   Ветка EARCaptureType::SpatialMapping
942     Если (SpatialMappingCapture)
944       Возвращает SpatialMappingCapture->OnToggleARCapture(bOnOff)
946     Выходит из ближайшего цикла или switch — break;
947   Ветка EARCaptureType::SceneUnderstanding
948     Если (SceneUnderstandingCapture)
950       Возвращает SceneUnderstandingCapture->OnToggleARCapture(bOnOff)
952     Выходит из ближайшего цикла или switch — break;
953   Ветка EARCaptureType::HandMesh
954     Если (HandMeshCapture)
956       Возвращает HandMeshCapture->OnToggleARCapture(bOnOff)
958     Выходит из ближайшего цикла или switch — break;
961 Возвращает false
```

<a id="sym-718772"></a>

## FOpenXRARSystem::OnGetCameraIntrinsics

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 964 · function

```
bool FOpenXRARSystem::OnGetCameraIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

AST · строки 964–971

```
966 Если (CamCapture)
968   Возвращает CamCapture->OnGetCameraIntrinsics(OutCameraIntrinsics)
970 Возвращает false
```

<a id="sym-718773"></a>

## FOpenXRARSystem::OnStartARGameFrame

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 976 · function

```
bool FOpenXRARSystem::OnStartARGameFrame(FWorldContext & WorldContext)
```

AST · строки 976–981

```
978 Вызывает UpdateAnchors()
980 Возвращает true
```

<a id="sym-718774"></a>

## FOpenXRARSystem::AddReferencedObjects

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 989 · function

```
void FOpenXRARSystem::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 989–1003

```
991 Вызывает Collector.AddReferencedObject(SessionConfig)
992 Вызывает Collector.AddReferencedObjects(Pins)
995 Цикл — for (auto GeoIt = TrackedGeometryGroups.CreateIterator(); GeoIt; ++GeoIt)
997   Объявляет — FTrackedGeometryGroup& TrackedGeometryGroup = GeoIt.Value();
999   Вызывает Collector.AddReferencedObject(TrackedGeometryGroup.TrackedGeometry)
1000   Вызывает Collector.AddReferencedObject(TrackedGeometryGroup.ARActor)
1001   Вызывает Collector.AddReferencedObject(TrackedGeometryGroup.ARComponent)
```

<a id="sym-718775"></a>

## OpenXRARModuleImpl::CreateARSystem

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 1008 · function

```
IARSystemSupport * OpenXRARModuleImpl::CreateARSystem()
```

AST · строки 1008–1017

```
1010 Объявляет — IARSystemSupport* ARSystemPtr = nullptr;
1011 Если (!ARSystem.IsValid())
1013   Записывает в ARSystem значение MakeShareable(new FOpenXRARSystem())
1015 Записывает в ARSystemPtr значение ARSystem.Get()
1016 Возвращает ARSystemPtr
```

<a id="sym-718776"></a>

## OpenXRARModuleImpl::SetTrackingSystem

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 1019 · function

```
void OpenXRARModuleImpl::SetTrackingSystem(IXRTrackingSystem & InTrackingSystem)
```

Передаёт управление ARSystem->SetTrackingSystem с аргументами InTrackingSystem. Сам вызов записан как отдельная инструкция.

AST · строки 1019–1022

```
1021 Вызывает ARSystem->SetTrackingSystem(InTrackingSystem)
```

<a id="sym-718777"></a>

## OpenXRARModuleImpl::StartupModule

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 1024 · function

```
void OpenXRARModuleImpl::StartupModule()
```

AST · строки 1024–1027

```
1026 Вызывает ensureMsgf(FModuleManager::Get().LoadModule("AugmentedReality"), TEXT("OpenXR depends on the AugmentedReality module."))
```

<a id="sym-718778"></a>

## OpenXRARModuleImpl::ShutdownModule

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 1029 · function

```
void OpenXRARModuleImpl::ShutdownModule()
```

Выполняет присваивание ARSystem из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1029–1032

```
1031 Записывает в ARSystem значение nullptr
```

<a id="sym-718779"></a>

## OpenXRARModuleImpl::GetExtensions

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 1034 · function

```
bool OpenXRARModuleImpl::GetExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1034–1037

```
1036 Возвращает true
```

<a id="sym-718780"></a>

## OpenXRARModuleImpl::GetTrackedMeshHolder

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.cpp, строка 1039 · function

```
IOpenXRARTrackedMeshHolder * OpenXRARModuleImpl::GetTrackedMeshHolder()
```

Возвращает результат ARSystem.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1039–1042

```
1041 Возвращает ARSystem.Get()
```

<a id="sym-718781"></a>

## FOpenXRARSystem::FMeshUpdateSet::FMeshUpdateSet

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 32 · function

```
FOpenXRARSystem::FMeshUpdateSet::FMeshUpdateSet()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-718782"></a>

## FOpenXRARSystem::FMeshUpdateSet::~FMeshUpdateSet

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 35 · function

```
FOpenXRARSystem::FMeshUpdateSet::~FMeshUpdateSet()
```

Передаёт управление GuidToMeshUpdateList.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает GuidToMeshUpdateList.Empty()
```

<a id="sym-718783"></a>

## FOpenXRARSystem::FPlaneUpdateSet::FPlaneUpdateSet

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 45 · function

```
FOpenXRARSystem::FPlaneUpdateSet::FPlaneUpdateSet()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-718784"></a>

## FOpenXRARSystem::FPlaneUpdateSet::~FPlaneUpdateSet

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 48 · function

```
FOpenXRARSystem::FPlaneUpdateSet::~FPlaneUpdateSet()
```

Передаёт управление GuidToPlaneUpdateList.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает GuidToPlaneUpdateList.Empty()
```

<a id="sym-718785"></a>

## FOpenXRARSystem::FOpenXRARSystem

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 56 · prototype

```
FOpenXRARSystem::FOpenXRARSystem()
```

[Разбор связанной реализации](symbols-0719.md#sym-718718)

<a id="sym-718786"></a>

## FOpenXRARSystem::~FOpenXRARSystem

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 57 · prototype

```
FOpenXRARSystem::~FOpenXRARSystem()
```

[Разбор связанной реализации](symbols-0719.md#sym-718719)

<a id="sym-718787"></a>

## FOpenXRARSystem::SetTrackingSystem

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 59 · prototype

```
void FOpenXRARSystem::SetTrackingSystem(IXRTrackingSystem & InTrackingSystem)
```

[Разбор связанной реализации](symbols-0719.md#sym-718720)

<a id="sym-718788"></a>

## FOpenXRARSystem::OnARSystemInitialized

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 62 · function

```
void FOpenXRARSystem::OnARSystemInitialized()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-718789"></a>

## FOpenXRARSystem::OnStartARGameFrame

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 64 · prototype

```
bool FOpenXRARSystem::OnStartARGameFrame(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-0719.md#sym-718773)

<a id="sym-718790"></a>

## FOpenXRARSystem::OnGetTrackingQuality

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 67 · function

```
EARTrackingQuality FOpenXRARSystem::OnGetTrackingQuality() const
```

AST · строки 67–67

```
67 Возвращает EARTrackingQuality::NotTracking
```

<a id="sym-718791"></a>

## FOpenXRARSystem::OnGetTrackingQualityReason

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 70 · function

```
EARTrackingQualityReason FOpenXRARSystem::OnGetTrackingQualityReason() const
```

AST · строки 70–70

```
70 Возвращает EARTrackingQualityReason::None
```

<a id="sym-718792"></a>

## FOpenXRARSystem::OnStartARSession

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 79 · prototype

```
void FOpenXRARSystem::OnStartARSession(UARSessionConfig * SessionConfig)
```

[Разбор связанной реализации](symbols-0719.md#sym-718721)

Комментарий исходника

```
Start the AR system.

@param SessionType The type of AR session to create

@return true if the system was successfully started
```

<a id="sym-718793"></a>

## FOpenXRARSystem::OnPauseARSession

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 82 · prototype

```
void FOpenXRARSystem::OnPauseARSession()
```

[Разбор связанной реализации](symbols-0719.md#sym-718723)

Комментарий исходника

```
Stop the AR system but leave its internal state intact.
```

<a id="sym-718794"></a>

## FOpenXRARSystem::OnStopARSession

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 85 · prototype

```
void FOpenXRARSystem::OnStopARSession()
```

[Разбор связанной реализации](symbols-0719.md#sym-718722)

Комментарий исходника

```
Stop the AR system and reset its internal state; this task must succeed.
```

<a id="sym-718795"></a>

## FOpenXRARSystem::OnGetARSessionStatus

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 88 · prototype

```
FARSessionStatus FOpenXRARSystem::OnGetARSessionStatus() const
```

[Разбор связанной реализации](symbols-0719.md#sym-718725)

Комментарий исходника

```
@return the info about whether the session is running normally or encountered some kind of error.
```

<a id="sym-718796"></a>

## FOpenXRARSystem::IsARAvailable

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 91 · prototype

```
bool FOpenXRARSystem::IsARAvailable() const
```

[Разбор связанной реализации](symbols-0719.md#sym-718726)

Комментарий исходника

```
Returns true/false based on whether AR features are available
```

<a id="sym-718797"></a>

## FOpenXRARSystem::OnSetAlignmentTransform

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 99 · prototype

```
void FOpenXRARSystem::OnSetAlignmentTransform(const FTransform & InAlignmentTransform)
```

[Разбор связанной реализации](symbols-0719.md#sym-718724)

Комментарий исходника

```
Set a transform that will align the Tracking Space origin to the World Space origin.
This is useful for supporting static geometry and static lighting in AR.
Note: Usually, an app will ask the user to select an appropriate location for some
experience. This allows us to choose an appropriate alignment transform.
```

<a id="sym-718798"></a>

## FOpenXRARSystem::OnLineTraceTrackedObjects

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 107 · prototype

```
TArray<FARTraceResult> FOpenXRARSystem::OnLineTraceTrackedObjects(const FVector2D ScreenCoord,EARLineTraceChannels TraceChannels)
```

[Разбор связанной реализации](symbols-0719.md#sym-718741)

Комментарий исходника

```
Trace all the tracked geometries and determine which have been hit by a ray cast from `ScreenCoord`.
Only geometries specified in `TraceChannels` are considered.

@return a list of all the geometries that were hit, sorted by distance
```

<a id="sym-718799"></a>

## FOpenXRARSystem::OnLineTraceTrackedObjects

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 109 · prototype

```
TArray<FARTraceResult> FOpenXRARSystem::OnLineTraceTrackedObjects(const FVector Start,const FVector End,EARLineTraceChannels TraceChannels)
```

[Разбор связанной реализации](symbols-0719.md#sym-718742)

<a id="sym-718800"></a>

## FOpenXRARSystem::OnGetAllTrackedGeometries

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 112 · prototype

```
TArray<UARTrackedGeometry * > FOpenXRARSystem::OnGetAllTrackedGeometries() const
```

[Разбор связанной реализации](symbols-0719.md#sym-718744)

Комментарий исходника

```
@return a TArray of all the tracked geometries known to your ar system
```

<a id="sym-718801"></a>

## FOpenXRARSystem::OnGetAllPins

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 115 · prototype

```
TArray<UARPin * > FOpenXRARSystem::OnGetAllPins() const
```

[Разбор связанной реализации](symbols-0719.md#sym-718728)

Комментарий исходника

```
@return a TArray of all the pins that attach components to TrackedGeometries
```

<a id="sym-718802"></a>

## FOpenXRARSystem::OnIsTrackingTypeSupported

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 118 · prototype

```
bool FOpenXRARSystem::OnIsTrackingTypeSupported(EARSessionType SessionType) const
```

[Разбор связанной реализации](symbols-0719.md#sym-718727)

Комментарий исходника

```
@return whether the specified tracking type is supported by this device
```

<a id="sym-718803"></a>

## FOpenXRARSystem::OnGetCurrentLightEstimate

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 121 · function

```
UARLightEstimate * FOpenXRARSystem::OnGetCurrentLightEstimate() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 121–121

```
121 Возвращает nullptr
```

<a id="sym-718804"></a>

## FOpenXRARSystem::FindARPinByComponent

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 126 · prototype

```
UARPin * FOpenXRARSystem::FindARPinByComponent(const USceneComponent * Component) const
```

[Разбор связанной реализации](symbols-0719.md#sym-718729)

Комментарий исходника

```
Given a scene component find the ARPin which it is pinned by, if any.
```

<a id="sym-718805"></a>

## FOpenXRARSystem::OnPinComponent

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 133 · prototype

```
UARPin * FOpenXRARSystem::OnPinComponent(USceneComponent * ComponentToPin,const FTransform & PinToWorldTransform,UARTrackedGeometry * TrackedGeometry=nullptr,const FName DebugName=NAME_None)
```

[Разбор связанной реализации](symbols-0719.md#sym-718730)

Комментарий исходника

```
Pin an Unreal Component to a location in the world.
Optionally, associate with a TrackedGeometry to receive transform updates that effectively attach the component to the geometry.

@return the UARPin object that is pinning the component to the world and (optionally) a TrackedGeometry
```

<a id="sym-718806"></a>

## FOpenXRARSystem::OnRemovePin

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 139 · prototype

```
void FOpenXRARSystem::OnRemovePin(UARPin * PinToRemove)
```

[Разбор связанной реализации](symbols-0719.md#sym-718731)

Комментарий исходника

```
Given a pin, remove it and stop updating the associated component based on the tracked geometry.
The component in question will continue to track with the world, but will not get updates specific to a TrackedGeometry.
```

<a id="sym-718807"></a>

## FOpenXRARSystem::OnAddManualEnvironmentCaptureProbe

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 142 · function

```
bool FOpenXRARSystem::OnAddManualEnvironmentCaptureProbe(FVector Location,FVector Extent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–142

```
142 Возвращает false
```

<a id="sym-718808"></a>

## FOpenXRARSystem::OnGetCandidateObject

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 145 · function

```
TSharedPtr<FARGetCandidateObjectAsyncTask,ESPMode::ThreadSafe> FOpenXRARSystem::OnGetCandidateObject(FVector Location,FVector Extent) const
```

AST · строки 145–145

```
145 Возвращает {}
```

<a id="sym-718809"></a>

## FOpenXRARSystem::OnSaveWorld

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 148 · function

```
TSharedPtr<FARSaveWorldAsyncTask,ESPMode::ThreadSafe> FOpenXRARSystem::OnSaveWorld() const
```

AST · строки 148–148

```
148 Возвращает {}
```

<a id="sym-718810"></a>

## FOpenXRARSystem::OnGetWorldMappingStatus

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 151 · function

```
EARWorldMappingState FOpenXRARSystem::OnGetWorldMappingStatus() const
```

AST · строки 151–151

```
151 Возвращает EARWorldMappingState::NotAvailable
```

<a id="sym-718811"></a>

## FOpenXRARSystem::OnGetSupportedVideoFormats

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 154 · function

```
TArray<FARVideoFormat> FOpenXRARSystem::OnGetSupportedVideoFormats(EARSessionType SessionType) const
```

AST · строки 154–154

```
154 Возвращает {}
```

<a id="sym-718812"></a>

## FOpenXRARSystem::OnGetPointCloud

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 157 · function

```
TArray<FVector> FOpenXRARSystem::OnGetPointCloud() const
```

AST · строки 157–157

```
157 Возвращает {}
```

<a id="sym-718813"></a>

## FOpenXRARSystem::OnAddRuntimeCandidateImage

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 160 · function

```
bool FOpenXRARSystem::OnAddRuntimeCandidateImage(UARSessionConfig * InSessionConfig,UTexture2D * CandidateTexture,FString FriendlyName,float PhysicalWidth)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–160

```
160 Возвращает false
```

<a id="sym-718814"></a>

## FOpenXRARSystem::GetARSessionRawPointer

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 162 · function

```
void * FOpenXRARSystem::GetARSessionRawPointer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 162–162

```
162 Возвращает nullptr
```

<a id="sym-718815"></a>

## FOpenXRARSystem::GetGameThreadARFrameRawPointer

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 163 · function

```
void * FOpenXRARSystem::GetGameThreadARFrameRawPointer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 163–163

```
163 Возвращает nullptr
```

<a id="sym-718816"></a>

## FOpenXRARSystem::OnIsSessionTrackingFeatureSupported

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 166 · function

```
bool FOpenXRARSystem::OnIsSessionTrackingFeatureSupported(EARSessionType SessionType,EARSessionTrackingFeature SessionTrackingFeature) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-718817"></a>

## FOpenXRARSystem::OnGetTracked2DPose

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 169 · function

```
TArray<FARPose2D> FOpenXRARSystem::OnGetTracked2DPose() const
```

AST · строки 169–169

```
169 Возвращает {}
```

<a id="sym-718818"></a>

## FOpenXRARSystem::OnIsSceneReconstructionSupported

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 172 · function

```
bool FOpenXRARSystem::OnIsSceneReconstructionSupported(EARSessionType SessionType,EARSceneReconstruction SceneReconstructionMethod) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–172

```
172 Возвращает false
```

<a id="sym-718819"></a>

## FOpenXRARSystem::OnAddTrackedPointWithName

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 174 · function

```
bool FOpenXRARSystem::OnAddTrackedPointWithName(const FTransform & WorldTransform,const FString & PointName,bool bDeletePointsWithSameName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 174–174

```
174 Возвращает false
```

<a id="sym-718820"></a>

## FOpenXRARSystem::OnGetNumberOfTrackedFacesSupported

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 177 · function

```
int32 FOpenXRARSystem::OnGetNumberOfTrackedFacesSupported() const
```

AST · строки 177–177

```
177 Возвращает 1
```

<a id="sym-718821"></a>

## FOpenXRARSystem::OnGetARTexture

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 180 · prototype

```
UARTexture * FOpenXRARSystem::OnGetARTexture(EARTextureType TextureType) const
```

[Разбор связанной реализации](symbols-0719.md#sym-718770)

Комментарий исходника

```
@return the AR texture for the specified type
```

<a id="sym-718822"></a>

## FOpenXRARSystem::OnToggleARCapture

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 182 · prototype

```
bool FOpenXRARSystem::OnToggleARCapture(const bool bOnOff,const EARCaptureType CaptureType)
```

[Разбор связанной реализации](symbols-0719.md#sym-718771)

<a id="sym-718823"></a>

## FOpenXRARSystem::OnGetCameraIntrinsics

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 183 · prototype

```
bool FOpenXRARSystem::OnGetCameraIntrinsics(FARCameraIntrinsics & OutCameraIntrinsics) const
```

[Разбор связанной реализации](symbols-0719.md#sym-718772)

<a id="sym-718824"></a>

## FOpenXRARSystem::IsLocalPinSaveSupported

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 189 · prototype

```
bool FOpenXRARSystem::IsLocalPinSaveSupported() const
```

[Разбор связанной реализации](symbols-0719.md#sym-718733)

<a id="sym-718825"></a>

## FOpenXRARSystem::ArePinsReadyToLoad

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 191 · prototype

```
bool FOpenXRARSystem::ArePinsReadyToLoad()
```

[Разбор связанной реализации](symbols-0719.md#sym-718734)

<a id="sym-718826"></a>

## FOpenXRARSystem::LoadARPins

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 193 · prototype

```
void FOpenXRARSystem::LoadARPins(TMap<FName,UARPin * > & LoadedPins)
```

[Разбор связанной реализации](symbols-0719.md#sym-718735)

<a id="sym-718827"></a>

## FOpenXRARSystem::SaveARPin

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 195 · prototype

```
bool FOpenXRARSystem::SaveARPin(FName InName,UARPin * InPin)
```

[Разбор связанной реализации](symbols-0719.md#sym-718737)

<a id="sym-718828"></a>

## FOpenXRARSystem::RemoveSavedARPin

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 197 · prototype

```
void FOpenXRARSystem::RemoveSavedARPin(FName InName)
```

[Разбор связанной реализации](symbols-0719.md#sym-718738)

<a id="sym-718829"></a>

## FOpenXRARSystem::RemoveAllSavedARPins

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 199 · prototype

```
void FOpenXRARSystem::RemoveAllSavedARPins()
```

[Разбор связанной реализации](symbols-0719.md#sym-718739)

<a id="sym-718830"></a>

## FOpenXRARSystem::AddReferencedObjects

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 207 · prototype

```
void FOpenXRARSystem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0719.md#sym-718774)

Комментарий исходника

```
Pure virtual that must be overloaded by the inheriting class. Use this
method to serialize any UObjects contained that you wish to keep around.

@param Collector The collector of referenced objects.
```

<a id="sym-718831"></a>

## FOpenXRARSystem::GetReferencerName

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 208 · function

```
FString FOpenXRARSystem::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FOpenXRARSystem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает TEXT("FOpenXRARSystem")
```

<a id="sym-718832"></a>

## FOpenXRARSystem::UpdateAnchors

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 221 · prototype

```
void FOpenXRARSystem::UpdateAnchors()
```

[Разбор связанной реализации](symbols-0719.md#sym-718732)

<a id="sym-718833"></a>

## FOpenXRARSystem::ClearAnchors

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 222 · prototype

```
void FOpenXRARSystem::ClearAnchors()
```

[Разбор связанной реализации](symbols-0719.md#sym-718740)

<a id="sym-718834"></a>

## FOpenXRARSystem::StartMeshUpdates

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 236 · prototype

```
void FOpenXRARSystem::StartMeshUpdates()
```

[Разбор связанной реализации](symbols-0719.md#sym-718745)

Комментарий исходника

```
IOpenXRARTrackedMeshHolder
```

<a id="sym-718835"></a>

## FOpenXRARSystem::AllocateMeshUpdate

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 237 · prototype

```
FOpenXRMeshUpdate * FOpenXRARSystem::AllocateMeshUpdate(FGuid InGuidMeshUpdate)
```

[Разбор связанной реализации](symbols-0719.md#sym-718746)

<a id="sym-718836"></a>

## FOpenXRARSystem::RemoveMesh

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 238 · prototype

```
void FOpenXRARSystem::RemoveMesh(FGuid InGuidMeshUpdate)
```

[Разбор связанной реализации](symbols-0719.md#sym-718747)

<a id="sym-718837"></a>

## FOpenXRARSystem::AllocatePlaneUpdate

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 239 · prototype

```
FOpenXRPlaneUpdate * FOpenXRARSystem::AllocatePlaneUpdate(FGuid InGuidPlaneUpdate)
```

[Разбор связанной реализации](symbols-0719.md#sym-718748)

<a id="sym-718838"></a>

## FOpenXRARSystem::RemovePlane

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 240 · prototype

```
void FOpenXRARSystem::RemovePlane(FGuid InGuidPlaneUpdate)
```

[Разбор связанной реализации](symbols-0719.md#sym-718749)

<a id="sym-718839"></a>

## FOpenXRARSystem::EndMeshUpdates

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 241 · prototype

```
void FOpenXRARSystem::EndMeshUpdates()
```

[Разбор связанной реализации](symbols-0719.md#sym-718750)

<a id="sym-718840"></a>

## FOpenXRARSystem::ObjectUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 242 · prototype

```
void FOpenXRARSystem::ObjectUpdated(FOpenXRARTrackedGeometryData * InUpdate)
```

[Разбор связанной реализации](symbols-0719.md#sym-718751)

<a id="sym-718841"></a>

## FOpenXRARSystem::ObjectUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 243 · prototype

```
void FOpenXRARSystem::ObjectUpdated(TSharedPtr<FOpenXRARTrackedGeometryData> InUpdate)
```

[Разбор связанной реализации](symbols-0719.md#sym-718752)

<a id="sym-718842"></a>

## FOpenXRARSystem::RemoveMesh_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 245 · prototype

```
void FOpenXRARSystem::RemoveMesh_GameThread(FGuid InGuidMeshUpdate)
```

[Разбор связанной реализации](symbols-0719.md#sym-718753)

<a id="sym-718843"></a>

## FOpenXRARSystem::ProcessMeshUpdates_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 246 · prototype

```
void FOpenXRARSystem::ProcessMeshUpdates_GameThread()
```

[Разбор связанной реализации](symbols-0719.md#sym-718754)

<a id="sym-718844"></a>

## FOpenXRARSystem::AddOrUpdateMesh_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 247 · prototype

```
void FOpenXRARSystem::AddOrUpdateMesh_GameThread(FOpenXRMeshUpdate * CurrentMesh)
```

[Разбор связанной реализации](symbols-0719.md#sym-718755)

<a id="sym-718845"></a>

## FOpenXRARSystem::ProcessSUPlaneUpdates_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 248 · prototype

```
void FOpenXRARSystem::ProcessSUPlaneUpdates_GameThread()
```

[Разбор связанной реализации](symbols-0719.md#sym-718756)

<a id="sym-718846"></a>

## FOpenXRARSystem::AddOrUpdatePlane_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 249 · prototype

```
void FOpenXRARSystem::AddOrUpdatePlane_GameThread(FOpenXRPlaneUpdate * CurrentPlane)
```

[Разбор связанной реализации](symbols-0719.md#sym-718757)

<a id="sym-718847"></a>

## FOpenXRARSystem::OnSpawnARActor

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 250 · prototype

```
void FOpenXRARSystem::OnSpawnARActor(AARActor * NewARActor,UARComponent * NewARComponent,FGuid NativeID)
```

[Разбор связанной реализации](symbols-0719.md#sym-718760)

<a id="sym-718848"></a>

## FOpenXRARSystem::OnObjectUpdated_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 251 · prototype

```
void FOpenXRARSystem::OnObjectUpdated_GameThread(TSharedPtr<FOpenXRARTrackedGeometryData> InUpdate)
```

[Разбор связанной реализации](symbols-0719.md#sym-718758)

<a id="sym-718849"></a>

## FOpenXRARSystem::ClearTrackedGeometries

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 254 · prototype

```
void FOpenXRARSystem::ClearTrackedGeometries()
```

[Разбор связанной реализации](symbols-0719.md#sym-718759)

Комментарий исходника

```
Removes all tracked geometries, marking them as not tracked and sending the delegate event
```

<a id="sym-718850"></a>

## FOpenXRARSystem::ARTrackedGeometryAdded

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 278 · prototype

```
void FOpenXRARSystem::ARTrackedGeometryAdded(FOpenXRARTrackedGeometryData * InData)
```

[Разбор связанной реализации](symbols-0719.md#sym-718761)

Комментарий исходника

```
IOpenXRARTrackedGeometryHolder
```

<a id="sym-718851"></a>

## FOpenXRARSystem::ARTrackedGeometryUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 279 · prototype

```
void FOpenXRARSystem::ARTrackedGeometryUpdated(FOpenXRARTrackedGeometryData * InData)
```

[Разбор связанной реализации](symbols-0719.md#sym-718762)

<a id="sym-718852"></a>

## FOpenXRARSystem::ARTrackedGeometryRemoved

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 280 · prototype

```
void FOpenXRARSystem::ARTrackedGeometryRemoved(FOpenXRARTrackedGeometryData * InData)
```

[Разбор связанной реализации](symbols-0719.md#sym-718763)

<a id="sym-718853"></a>

## FOpenXRARSystem::ARTrackedGeometryAdded

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 282 · prototype

```
void FOpenXRARSystem::ARTrackedGeometryAdded(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

[Разбор связанной реализации](symbols-0719.md#sym-718764)

<a id="sym-718854"></a>

## FOpenXRARSystem::ARTrackedGeometryUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 283 · prototype

```
void FOpenXRARSystem::ARTrackedGeometryUpdated(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

[Разбор связанной реализации](symbols-0719.md#sym-718765)

<a id="sym-718855"></a>

## FOpenXRARSystem::ARTrackedGeometryRemoved

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 284 · prototype

```
void FOpenXRARSystem::ARTrackedGeometryRemoved(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

[Разбор связанной реализации](symbols-0719.md#sym-718766)

<a id="sym-718856"></a>

## FOpenXRARSystem::ARTrackedGeometryAdded_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 286 · prototype

```
void FOpenXRARSystem::ARTrackedGeometryAdded_GameThread(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

[Разбор связанной реализации](symbols-0719.md#sym-718767)

<a id="sym-718857"></a>

## FOpenXRARSystem::ARTrackedGeometryUpdated_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 287 · prototype

```
void FOpenXRARSystem::ARTrackedGeometryUpdated_GameThread(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

[Разбор связанной реализации](symbols-0719.md#sym-718768)

<a id="sym-718858"></a>

## FOpenXRARSystem::ARTrackedGeometryRemoved_GameThread

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 288 · prototype

```
void FOpenXRARSystem::ARTrackedGeometryRemoved_GameThread(TSharedPtr<FOpenXRARTrackedGeometryData> InData)
```

[Разбор связанной реализации](symbols-0719.md#sym-718769)

<a id="sym-718859"></a>

## OpenXRARModuleImpl::CreateARSystem

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 305 · prototype

```
IARSystemSupport * OpenXRARModuleImpl::CreateARSystem()
```

[Разбор связанной реализации](symbols-0719.md#sym-718775)

Комментарий исходника

```
Used to init our AR system
```

<a id="sym-718860"></a>

## OpenXRARModuleImpl::SetTrackingSystem

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 306 · prototype

```
void OpenXRARModuleImpl::SetTrackingSystem(IXRTrackingSystem & InTrackingSystem)
```

[Разбор связанной реализации](symbols-0719.md#sym-718776)

<a id="sym-718861"></a>

## OpenXRARModuleImpl::StartupModule

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 308 · prototype

```
void OpenXRARModuleImpl::StartupModule()
```

[Разбор связанной реализации](symbols-0719.md#sym-718777)

<a id="sym-718862"></a>

## OpenXRARModuleImpl::ShutdownModule

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 310 · prototype

```
void OpenXRARModuleImpl::ShutdownModule()
```

[Разбор связанной реализации](symbols-0719.md#sym-718778)

<a id="sym-718863"></a>

## OpenXRARModuleImpl::GetExtensions

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 312 · prototype

```
bool OpenXRARModuleImpl::GetExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0719.md#sym-718779)

<a id="sym-718864"></a>

## OpenXRARModuleImpl::GetTrackedMeshHolder

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 314 · prototype

```
class:IOpenXRARTrackedMeshHolder * OpenXRARModuleImpl::GetTrackedMeshHolder()
```

[Разбор связанной реализации](symbols-0719.md#sym-718780)

<a id="sym-718865"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRAR.h, строка 321 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOpenXRAR,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-718866"></a>

## FOpenXRQRCodeData::ConstructNewTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRARTrackedGeometryDataHolder.cpp, строка 8 · function

```
UARTrackedGeometry * FOpenXRQRCodeData::ConstructNewTrackedGeometry(TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

AST · строки 8–15

```
10 Вызывает check(IsInGameThread())
12 Объявляет — UARTrackedQRCode* NewQRCode = NewObject<UARTrackedQRCode>();
13 Записывает в NewQRCode->UniqueId значение Id
14 Возвращает NewQRCode
```

<a id="sym-718867"></a>

## FOpenXRQRCodeData::UpdateTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRARTrackedGeometryDataHolder.cpp, строка 17 · function

```
void FOpenXRQRCodeData::UpdateTrackedGeometry(UARTrackedGeometry * TrackedGeometry,TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

AST · строки 17–33

```
19 Вызывает check(IsInGameThread())
21 Объявляет — UARTrackedQRCode* UpdatedQRCode = Cast<UARTrackedQRCode>(TrackedGeometry);
22 Вызывает check(UpdatedQRCode != nullptr)
24 Вызывает UpdatedQRCode->UpdateTrackedGeometry(ARSupportInterface.ToSharedRef(), GFrameCounter, Timestamp, LocalToTrackingTransform, ARSupportInterface->GetAlignmentTransform(), Size, QRCode, Version)
32 Вызывает UpdatedQRCode->SetTrackingState(TrackingState)
```

<a id="sym-718868"></a>

## FOpenXRMeshUpdate::ConstructNewTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRARTrackedGeometryDataHolder.cpp, строка 36 · function

```
UARTrackedGeometry * FOpenXRMeshUpdate::ConstructNewTrackedGeometry(TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

AST · строки 36–43

```
38 Вызывает check(IsInGameThread())
40 Объявляет — UARMeshGeometry* NewMesh = NewObject<UARMeshGeometry>();
41 Записывает в NewMesh->UniqueId значение Id
42 Возвращает NewMesh
```

<a id="sym-718869"></a>

## FOpenXRMeshUpdate::UpdateTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRARTrackedGeometryDataHolder.cpp, строка 45 · function

```
void FOpenXRMeshUpdate::UpdateTrackedGeometry(UARTrackedGeometry * TrackedGeometry,TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

AST · строки 45–75

```
47 Вызывает check(IsInGameThread())
49 Объявляет — UARTrackedGeometry* UpdatedGeometry = Cast<UARTrackedGeometry>(TrackedGeometry);
50 Вызывает check(UpdatedGeometry != nullptr)
52 Если (Vertices.Num() > 0)
55   Если (auto MRMesh = UpdatedGeometry->GetUnderlyingMesh())
57     Объявляет — IXRTrackingSystem* XRTrackingSystem = GEngine->XRSystem.Get();
58     Объявляет — FTransform MeshTransform = LocalToTrackingTransform * XRTrackingSystem->GetTrackingToWorldTransform();
61     Вызывает MRMesh->UpdateMesh(MeshTransform.GetLocation(), MeshTransform.GetRotation(), MeshTransform.GetScale3D(), Vertices, Indices)
66 Вызывает UpdatedGeometry->UpdateTrackedGeometry(ARSupportInterface.ToSharedRef(), GFrameCounter, FPlatformTime::Seconds(), LocalToTrackingTransform, ARSupportInterface->GetAlignmentTransform())
72 Вызывает UpdatedGeometry->SetObjectClassification(Type)
73 Вызывает UpdatedGeometry->SetSpatialMeshUsageFlags(SpatialMeshUsageFlags)
74 Вызывает UpdatedGeometry->SetTrackingState(TrackingState)
```

<a id="sym-718870"></a>

## FOpenXRPlaneUpdate::ConstructNewTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRARTrackedGeometryDataHolder.cpp, строка 77 · function

```
UARTrackedGeometry * FOpenXRPlaneUpdate::ConstructNewTrackedGeometry(TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

AST · строки 77–84

```
79 Вызывает check(IsInGameThread())
81 Объявляет — UARPlaneGeometry* NewPlane = NewObject<UARPlaneGeometry>();
82 Записывает в NewPlane->UniqueId значение Id
83 Возвращает NewPlane
```

<a id="sym-718871"></a>

## FOpenXRPlaneUpdate::UpdateTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Private/OpenXRARTrackedGeometryDataHolder.cpp, строка 86 · function

```
void FOpenXRPlaneUpdate::UpdateTrackedGeometry(UARTrackedGeometry * TrackedGeometry,TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

AST · строки 86–148

```
89 Если (ARSupportInterface->GetSessionConfig().bGenerateMeshDataFromTrackedGeometry)
91   Если (auto MRMesh = TrackedGeometry->GetUnderlyingMesh())
94     Объявляет — TArray<FVector> Vertices;
95     Вызывает Vertices.Reset(4)
96     Вызывает Vertices.Add(Extent)
97     Вызывает Vertices.Add(FVector(Extent.X, -Extent.Y, Extent.Z))
98     Вызывает Vertices.Add(FVector(-Extent.X, -Extent.Y, Extent.Z))
99     Вызывает Vertices.Add(FVector(-Extent.X, Extent.Y, Extent.Z))
102     Объявляет — TArray<MRMESH_INDEX_TYPE> Indices;
103     Вызывает Indices.Reset(6)
104     Вызывает Indices.Add(0)
105     Вызывает Indices.Add(1)
106     Вызывает Indices.Add(2)
107     Вызывает Indices.Add(2)
108     Вызывает Indices.Add(3)
109     Вызывает Indices.Add(0)
111     Объявляет — IXRTrackingSystem* XRTrackingSystem = GEngine->XRSystem.Get();
112     Объявляет — FTransform MeshTransform = LocalToTrackingTransform * XRTrackingSystem->GetTrackingToWorldTransform();
115     Вызывает MRMesh->UpdateMesh(MeshTransform.GetLocation(), MeshTransform.GetRotation(), MeshTransform.GetScale3D(), Vertices, Indices)
119 Объявляет — UARPlaneGeometry* NewPlane = Cast<UARPlaneGeometry>(TrackedGeometry);
122 Если (NewPlane)
124   Вызывает NewPlane->UpdateTrackedGeometry(ARSupportInterface.ToSharedRef(), GFrameCounter, FPlatformTime::Seconds(), LocalToTrackingTransform, ARSupportInterface->GetAlignmentTransform(), FVector::ZeroVector, Extent)
133 Иначе
135   Вызывает TrackedGeometry->UpdateTrackedGeometry(ARSupportInterface.ToSharedRef(), GFrameCounter, FPlatformTime::Seconds(), LocalToTrackingTransform, ARSupportInterface->GetAlignmentTransform())
144 Вызывает TrackedGeometry->SetObjectClassification(Type)
145 Вызывает TrackedGeometry->SetSpatialMeshUsageFlags(SpatialMeshUsageFlags)
147 Вызывает TrackedGeometry->SetTrackingState(TrackingState)
```

<a id="sym-718872"></a>

## IOpenXRARTrackedGeometryHolder::GetModularFeatureName

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 11 · function

```
FName IOpenXRARTrackedGeometryHolder::GetModularFeatureName()
```

AST · строки 11–15

```
13 Объявляет — static FName FeatureName = FName(TEXT("OpenXRARTrackedGeometryHolder"));
14 Возвращает FeatureName
```

<a id="sym-718873"></a>

## IOpenXRARTrackedGeometryHolder::~IOpenXRARTrackedGeometryHolder

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 17 · function

```
IOpenXRARTrackedGeometryHolder::~IOpenXRARTrackedGeometryHolder()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-718874"></a>

## IOpenXRARTrackedGeometryHolder::ARTrackedGeometryAdded

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 21 · prototype

```
void IOpenXRARTrackedGeometryHolder::ARTrackedGeometryAdded(struct FOpenXRARTrackedGeometryData * InData)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718875"></a>

## IOpenXRARTrackedGeometryHolder::ARTrackedGeometryUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 23 · prototype

```
void IOpenXRARTrackedGeometryHolder::ARTrackedGeometryUpdated(struct FOpenXRARTrackedGeometryData * InData)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718876"></a>

## IOpenXRARTrackedGeometryHolder::ARTrackedGeometryRemoved

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 25 · prototype

```
void IOpenXRARTrackedGeometryHolder::ARTrackedGeometryRemoved(struct FOpenXRARTrackedGeometryData * InData)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718877"></a>

## IOpenXRARTrackedGeometryHolder::ARTrackedGeometryAdded

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 27 · prototype

```
void IOpenXRARTrackedGeometryHolder::ARTrackedGeometryAdded(TSharedPtr<struct FOpenXRARTrackedGeometryData> InData)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718878"></a>

## IOpenXRARTrackedGeometryHolder::ARTrackedGeometryUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 28 · prototype

```
void IOpenXRARTrackedGeometryHolder::ARTrackedGeometryUpdated(TSharedPtr<struct FOpenXRARTrackedGeometryData> InData)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718879"></a>

## IOpenXRARTrackedGeometryHolder::ARTrackedGeometryRemoved

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 29 · prototype

```
void IOpenXRARTrackedGeometryHolder::ARTrackedGeometryRemoved(TSharedPtr<struct FOpenXRARTrackedGeometryData> InData)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718880"></a>

## IOpenXRARTrackedMeshHolder::~IOpenXRARTrackedMeshHolder

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 35 · function

```
IOpenXRARTrackedMeshHolder::~IOpenXRARTrackedMeshHolder()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-718881"></a>

## IOpenXRARTrackedMeshHolder::StartMeshUpdates

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 37 · prototype

```
void IOpenXRARTrackedMeshHolder::StartMeshUpdates()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718882"></a>

## IOpenXRARTrackedMeshHolder::AllocateMeshUpdate

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 38 · prototype

```
struct:FOpenXRMeshUpdate * IOpenXRARTrackedMeshHolder::AllocateMeshUpdate(FGuid InGuidMeshUpdate)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718883"></a>

## IOpenXRARTrackedMeshHolder::RemoveMesh

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 39 · prototype

```
void IOpenXRARTrackedMeshHolder::RemoveMesh(FGuid InGuidMeshUpdate)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718884"></a>

## IOpenXRARTrackedMeshHolder::AllocatePlaneUpdate

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 40 · prototype

```
struct:FOpenXRPlaneUpdate * IOpenXRARTrackedMeshHolder::AllocatePlaneUpdate(FGuid InGuidPlaneUpdate)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718885"></a>

## IOpenXRARTrackedMeshHolder::RemovePlane

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 41 · prototype

```
void IOpenXRARTrackedMeshHolder::RemovePlane(FGuid InGuidPlaneUpdate)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718886"></a>

## IOpenXRARTrackedMeshHolder::EndMeshUpdates

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 42 · prototype

```
void IOpenXRARTrackedMeshHolder::EndMeshUpdates()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718887"></a>

## IOpenXRARTrackedMeshHolder::ObjectUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 44 · prototype

```
void IOpenXRARTrackedMeshHolder::ObjectUpdated(FOpenXRARTrackedGeometryData * InUpdate)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718888"></a>

## IOpenXRARTrackedMeshHolder::ObjectUpdated

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 45 · prototype

```
void IOpenXRARTrackedMeshHolder::ObjectUpdated(TSharedPtr<struct FOpenXRARTrackedGeometryData>)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718889"></a>

## FOpenXRARTrackedGeometryData::FOpenXRARTrackedGeometryData

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 67 · function

```
FOpenXRARTrackedGeometryData::FOpenXRARTrackedGeometryData(EDataType InDataType)
```

AST · строки 67–70

```
67 Инициализирует — : DataType(InDataType)
69 Пустое тело функции.
```

<a id="sym-718890"></a>

## FOpenXRARTrackedGeometryData::~FOpenXRARTrackedGeometryData

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 73 · function

```
FOpenXRARTrackedGeometryData::~FOpenXRARTrackedGeometryData()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-718891"></a>

## FOpenXRARTrackedGeometryData::ConstructNewTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 75 · prototype

```
UARTrackedGeometry * FOpenXRARTrackedGeometryData::ConstructNewTrackedGeometry(TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718892"></a>

## FOpenXRARTrackedGeometryData::UpdateTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 76 · prototype

```
void FOpenXRARTrackedGeometryData::UpdateTrackedGeometry(UARTrackedGeometry * TrackedGeometry,TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718893"></a>

## FOpenXRQRCodeData::FOpenXRQRCodeData

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 87 · function

```
FOpenXRQRCodeData::FOpenXRQRCodeData()
```

AST · строки 87–90

```
87 Инициализирует — : FOpenXRARTrackedGeometryData(EDataType::QRCode)
89 Пустое тело функции.
```

<a id="sym-718894"></a>

## FOpenXRQRCodeData::ConstructNewTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 92 · prototype

```
UARTrackedGeometry * FOpenXRQRCodeData::ConstructNewTrackedGeometry(TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

[Разбор связанной реализации](symbols-0719.md#sym-718866)

<a id="sym-718895"></a>

## FOpenXRQRCodeData::UpdateTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 93 · prototype

```
void FOpenXRQRCodeData::UpdateTrackedGeometry(UARTrackedGeometry * TrackedGeometry,TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

[Разбор связанной реализации](symbols-0719.md#sym-718867)

<a id="sym-718896"></a>

## FOpenXRMeshUpdate::FOpenXRMeshUpdate

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 103 · function

```
FOpenXRMeshUpdate::FOpenXRMeshUpdate()
```

AST · строки 103–106

```
103 Инициализирует — : FOpenXRARTrackedGeometryData(EDataType::Mesh)
105 Пустое тело функции.
```

<a id="sym-718897"></a>

## FOpenXRMeshUpdate::ConstructNewTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 108 · prototype

```
UARTrackedGeometry * FOpenXRMeshUpdate::ConstructNewTrackedGeometry(TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

[Разбор связанной реализации](symbols-0719.md#sym-718868)

<a id="sym-718898"></a>

## FOpenXRMeshUpdate::UpdateTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 109 · prototype

```
void FOpenXRMeshUpdate::UpdateTrackedGeometry(UARTrackedGeometry * TrackedGeometry,TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

[Разбор связанной реализации](symbols-0719.md#sym-718869)

<a id="sym-718899"></a>

## FOpenXRMeshUpdate::HasSpatialMeshUsageFlag

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 111 · function

```
bool FOpenXRMeshUpdate::HasSpatialMeshUsageFlag(const EARSpatialMeshUsageFlags & InFlag)
```

AST · строки 111–114

```
113 Возвращает ((int32)SpatialMeshUsageFlags & (int32)InFlag) != 0
```

<a id="sym-718900"></a>

## FOpenXRPlaneUpdate::FOpenXRPlaneUpdate

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 123 · function

```
FOpenXRPlaneUpdate::FOpenXRPlaneUpdate()
```

AST · строки 123–126

```
123 Инициализирует — : FOpenXRARTrackedGeometryData(EDataType::Plane)
125 Пустое тело функции.
```

<a id="sym-718901"></a>

## FOpenXRPlaneUpdate::ConstructNewTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 128 · prototype

```
UARTrackedGeometry * FOpenXRPlaneUpdate::ConstructNewTrackedGeometry(TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

[Разбор связанной реализации](symbols-0719.md#sym-718870)

<a id="sym-718902"></a>

## FOpenXRPlaneUpdate::UpdateTrackedGeometry

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 129 · prototype

```
void FOpenXRPlaneUpdate::UpdateTrackedGeometry(UARTrackedGeometry * TrackedGeometry,TSharedPtr<FARSupportInterface,ESPMode::ThreadSafe> ARSupportInterface)
```

[Разбор связанной реализации](symbols-0719.md#sym-718871)

<a id="sym-718903"></a>

## FOpenXRPlaneUpdate::HasSpatialMeshUsageFlag

Plugins/Runtime/OpenXR/Source/OpenXRAR/Public/IOpenXRARTrackedGeometryHolder.h, строка 131 · function

```
bool FOpenXRPlaneUpdate::HasSpatialMeshUsageFlag(const EARSpatialMeshUsageFlags & InFlag)
```

AST · строки 131–134

```
133 Возвращает ((int32)SpatialMeshUsageFlags & (int32)InFlag) != 0
```

<a id="sym-718904"></a>

## FOpenXREditorModule::StartupModule

Plugins/Runtime/OpenXR/Source/OpenXREditor/Private/OpenXREditorModule.cpp, строка 14 · function

```
void FOpenXREditorModule::StartupModule()
```

AST · строки 14–30

```
16 Вызывает FOpenXRAssetDirectory::LoadForCook()
18 Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
19 Если (EditorPerformanceSettings->bOverrideMaxViewportRenderingResolution)
21   Вызывает UE_LOGF(LogTemp, Warning, "Existing value for UEditorPerformanceSettings::MaxViewportRenderingResolution will be overriden for OpenXR.")
24 Вызывает UE_LOGF(LogTemp, Log, "OpenXR ignores max viewport resolution in editor to support full HMD resolutions.")
25 Записывает в EditorPerformanceSettings->bOverrideMaxViewportRenderingResolution значение true
26 Записывает в EditorPerformanceSettings->MaxViewportRenderingResolution значение 0
28 Объявляет — FPropertyChangedEvent DisabledMaxResolutionEvent(EditorPerformanceSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UEditorPerformanceSettings, MaxViewportRenderingResolution)), EPropertyChangeType::ValueSet);
29 Вызывает EditorPerformanceSettings->PostEditChangeProperty(DisabledMaxResolutionEvent)
```

<a id="sym-718905"></a>

## FOpenXREditorModule::ShutdownModule

Plugins/Runtime/OpenXR/Source/OpenXREditor/Private/OpenXREditorModule.cpp, строка 32 · function

```
void FOpenXREditorModule::ShutdownModule()
```

AST · строки 32–44

```
34 Вызывает FOpenXRAssetDirectory::ReleaseAll()
37 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
39 Если (SettingsModule != nullptr)
41   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "OpenXR")
42   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "OpenXRHMD")
```

<a id="sym-718906"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/OpenXR/Source/OpenXREditor/Private/OpenXREditorModule.cpp, строка 46 · prototype

```
IMPLEMENT_MODULE(FOpenXREditorModule,OpenXREditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-718907"></a>

## FOpenXREditorModule::FOpenXREditorModule

Plugins/Runtime/OpenXR/Source/OpenXREditor/Private/OpenXREditorModule.h, строка 14 · function

```
FOpenXREditorModule::FOpenXREditorModule()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-718908"></a>

## FOpenXREditorModule::StartupModule

Plugins/Runtime/OpenXR/Source/OpenXREditor/Private/OpenXREditorModule.h, строка 17 · prototype

```
void FOpenXREditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0719.md#sym-718904)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-718909"></a>

## FOpenXREditorModule::ShutdownModule

Plugins/Runtime/OpenXR/Source/OpenXREditor/Private/OpenXREditorModule.h, строка 18 · prototype

```
void FOpenXREditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0719.md#sym-718905)

<a id="sym-718910"></a>

## FOpenXRRenderBridge::FOpenXRRenderBridge

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 19 · function

```
FOpenXRRenderBridge::FOpenXRRenderBridge(XrInstance InInstance)
```

AST · строки 19–22

```
20 Инициализирует — : Instance(InInstance) , OpenXRHMD(nullptr)
22 Пустое тело функции.
```

<a id="sym-718911"></a>

## FOpenXRRenderBridge::SetOpenXRHMD

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 24 · function

```
void FOpenXRRenderBridge::SetOpenXRHMD(FOpenXRHMD * InHMD)
```

Выполняет присваивание OpenXRHMD из InHMD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в OpenXRHMD значение InHMD
```

<a id="sym-718912"></a>

## FOpenXRRenderBridge::GetGraphicsAdapterLuid

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 25 · function

```
uint64 FOpenXRRenderBridge::GetGraphicsAdapterLuid(XrSystemId InSystem)
```

AST · строки 25–25

```
25 Возвращает 0
```

<a id="sym-718913"></a>

## FOpenXRRenderBridge::GetGraphicsBinding

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 26 · prototype

```
void * FOpenXRRenderBridge::GetGraphicsBinding(XrSystemId InSystem)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718914"></a>

## FOpenXRRenderBridge::CreateSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 27 · prototype

```
FXRSwapChainPtr FOpenXRRenderBridge::CreateSwapchain(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags=ETextureCreateFlags::None)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-718915"></a>

## FOpenXRRenderBridge::CreateSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 28 · function

```
FXRSwapChainPtr FOpenXRRenderBridge::CreateSwapchain(XrSession InSession,FRHITexture * Template,ETextureCreateFlags CreateFlags)
```

AST · строки 28–47

```
30 Если (!Template)
32   Возвращает nullptr
35 Объявляет — uint8 UnusedOutFormat = 0;
36 Возвращает CreateSwapchain(InSession, Template->GetFormat(), UnusedOutFormat, Template->GetSizeX(), Template->GetSizeY(), Template->GetDesc().Dimension == ETextureDimension::Texture3D ? 1 : Template->GetSizeZ(), Template->GetNumMips(), Template->GetNumSamples(), Template->GetDesc().Dimension, Template->GetFlags() | CreateFlags, Template->GetClearBinding())
```

<a id="sym-718916"></a>

## FOpenXRRenderBridge::RunOnRHISubmissionThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 57 · function

```
void FOpenXRRenderBridge::RunOnRHISubmissionThread(TFunction<void ()> && CodeToRun)
```

AST · строки 57–61

```
59 Вызывает ensure(IsInRenderingThread() || IsInRHIThread())
60 Вызывает CodeToRun()
```

<a id="sym-718917"></a>

## FOpenXRRenderBridge::Present

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 64 · prototype

```
bool FOpenXRRenderBridge::Present(FRHIViewport * Viewport,IRHICommandContext & RHICmdContext,int32 & InOutSyncInterval)
```

[Разбор связанной реализации](symbols-0720.md#sym-719466)

Комментарий исходника

```
FRHICustomPresent
```

<a id="sym-718918"></a>

## FOpenXRRenderBridge::PresentOnSubmissionThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 65 · prototype

```
bool FOpenXRRenderBridge::PresentOnSubmissionThread(int32 & InOutSyncInterval)
```

[Разбор связанной реализации](symbols-0720.md#sym-719467)

<a id="sym-718919"></a>

## FOpenXRRenderBridge::Support10BitSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 67 · function

```
bool FOpenXRRenderBridge::Support10BitSwapchain() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-718920"></a>

## FOpenXRRenderBridge::HDRGetMetaDataForStereo

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 69 · function

```
bool FOpenXRRenderBridge::HDRGetMetaDataForStereo(EDisplayOutputFormat & OutDisplayOutputFormat,EDisplayColorGamut & OutDisplayColorGamut,bool & OutbHDRSupported)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-718921"></a>

## FOpenXRRenderBridge::SetSkipRate

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 71 · function

```
void FOpenXRRenderBridge::SetSkipRate(uint32 SkipRate)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-718922"></a>

## FOpenXRRenderBridge::HMDOnFinishRendering_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 73 · prototype

```
void FOpenXRRenderBridge::HMDOnFinishRendering_RHIThread(IRHICommandContext & RHICmdContext)
```

[Разбор связанной реализации](symbols-0720.md#sym-719468)

<a id="sym-718923"></a>

## FOpenXRRenderBridge::HMDOnFinishRendering_SubmissionThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 74 · prototype

```
void FOpenXRRenderBridge::HMDOnFinishRendering_SubmissionThread()
```

[Разбор связанной реализации](symbols-0720.md#sym-719469)

<a id="sym-718924"></a>

## CreateRenderBridge_D3D11

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 84 · prototype

```
FOpenXRRenderBridge * CreateRenderBridge_D3D11(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0720.md#sym-719474)

<a id="sym-718925"></a>

## CreateRenderBridge_D3D12

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 87 · prototype

```
FOpenXRRenderBridge * CreateRenderBridge_D3D12(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0720.md#sym-719481)

<a id="sym-718926"></a>

## CreateRenderBridge_OpenGLES

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 90 · prototype

```
FOpenXRRenderBridge * CreateRenderBridge_OpenGLES(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0720.md#sym-719489)

<a id="sym-718927"></a>

## CreateRenderBridge_OpenGL

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 93 · prototype

```
FOpenXRRenderBridge * CreateRenderBridge_OpenGL(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0720.md#sym-719485)

<a id="sym-718928"></a>

## CreateRenderBridge_Vulkan

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_RenderBridge.h, строка 96 · prototype

```
FOpenXRRenderBridge * CreateRenderBridge_Vulkan(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0720.md#sym-719496)

<a id="sym-718929"></a>

## FOpenXRSwapchain::FOpenXRSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 15 · prototype

```
FOpenXRSwapchain::FOpenXRSwapchain(TArray<FTextureRHIRef> && InRHITextureSwapChain,const FTextureRHIRef & InRHITexture,XrSwapchain InHandle)
```

[Разбор связанной реализации](symbols-0720.md#sym-719497)

<a id="sym-718930"></a>

## FOpenXRSwapchain::~FOpenXRSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 16 · prototype

```
FOpenXRSwapchain::~FOpenXRSwapchain()
```

[Разбор связанной реализации](symbols-0720.md#sym-719498)

<a id="sym-718931"></a>

## FOpenXRSwapchain::IncrementSwapChainIndex_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 18 · prototype

```
void FOpenXRSwapchain::IncrementSwapChainIndex_RHIThread()
```

[Разбор связанной реализации](symbols-0720.md#sym-719499)

<a id="sym-718932"></a>

## FOpenXRSwapchain::WaitCurrentImage_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 19 · prototype

```
void FOpenXRSwapchain::WaitCurrentImage_RHIThread(int64 Timeout)
```

[Разбор связанной реализации](symbols-0720.md#sym-719500)

<a id="sym-718933"></a>

## FOpenXRSwapchain::ReleaseCurrentImage_RHIThread

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 20 · prototype

```
void FOpenXRSwapchain::ReleaseCurrentImage_RHIThread(IRHICommandContext * RHICmdContext)
```

[Разбор связанной реализации](symbols-0720.md#sym-719501)

<a id="sym-718934"></a>

## FOpenXRSwapchain::GetHandle

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 22 · function

```
XrSwapchain FOpenXRSwapchain::GetHandle()
```

AST · строки 22–22

```
22 Возвращает Handle
```

<a id="sym-718935"></a>

## FOpenXRSwapchain::CreateSwapchain

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 23 · prototype

```
XrSwapchain FOpenXRSwapchain::CreateSwapchain(XrSession InSession,uint32 PlatformFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,void * Next=nullptr)
```

[Разбор связанной реализации](symbols-0720.md#sym-719504)

<a id="sym-718936"></a>

## FOpenXRSwapchain::GetNearestSupportedSwapchainFormat

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 24 · prototype

```
uint8 FOpenXRSwapchain::GetNearestSupportedSwapchainFormat(XrSession InSession,uint8 RequestedFormat,TFunction<uint32 (uint8)> ToPlatformFormat=nullptr)
```

[Разбор связанной реализации](symbols-0720.md#sym-719502)

<a id="sym-718937"></a>

## FOpenXRSwapchain::GetFragmentDensityMaps

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 25 · prototype

```
void FOpenXRSwapchain::GetFragmentDensityMaps(TArray<FTextureRHIRef> & OutTextureChain,const bool bIsMobileMultiViewEnabled)
```

[Разбор связанной реализации](symbols-0720.md#sym-719507)

<a id="sym-718938"></a>

## CreateSwapchain_D3D11

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 38 · prototype

```
FXRSwapChainPtr CreateSwapchain_D3D11(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags=ETextureCreateFlags::None)
```

[Разбор связанной реализации](symbols-0720.md#sym-719508)

<a id="sym-718939"></a>

## CreateSwapchain_D3D12

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 41 · prototype

```
FXRSwapChainPtr CreateSwapchain_D3D12(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags=ETextureCreateFlags::None)
```

[Разбор связанной реализации](symbols-0720.md#sym-719510)

<a id="sym-718940"></a>

## CreateSwapchain_OpenGL

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 44 · prototype

```
FXRSwapChainPtr CreateSwapchain_OpenGL(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags=ETextureCreateFlags::None)
```

[Разбор связанной реализации](symbols-0720.md#sym-719512)

<a id="sym-718941"></a>

## CreateSwapchain_OpenGLES

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 47 · prototype

```
FXRSwapChainPtr CreateSwapchain_OpenGLES(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags=ETextureCreateFlags::None)
```

[Разбор связанной реализации](symbols-0720.md#sym-719513)

<a id="sym-718942"></a>

## CreateSwapchain_Vulkan

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Internal/OpenXRHMD_Swapchain.h, строка 50 · prototype

```
FXRSwapChainPtr CreateSwapchain_Vulkan(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags=ETextureCreateFlags::None)
```

[Разбор связанной реализации](symbols-0720.md#sym-719514)

<a id="sym-718943"></a>

## FFBFoveationImageGenerator::FFBFoveationImageGenerator

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.cpp, строка 35 · function

```
FFBFoveationImageGenerator::FFBFoveationImageGenerator(bool bIsFoveationExtensionSupported,XrInstance InInstance,FOpenXRHMD * HMD,bool bMobileMultiViewEnabled)
```

AST · строки 35–56

```
36 Инициализирует — : bIsMobileMultiViewEnabled(bMobileMultiViewEnabled) , CurrentFrameSwapchainIndex(0) , bFoveationExtensionSupported(bIsFoveationExtensionSupported)
40 Если (bFoveationExtensionSupported)
42   Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrCreateFoveationProfileFB", (PFN_xrVoidFunction*)&xrCreateFoveationProfileFB))
43   Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrUpdateSwapchainFB", (PFN_xrVoidFunction*)&xrUpdateSwapchainFB))
44   Вызывает XR_ENSURE(xrGetInstanceProcAddr(InInstance, "xrDestroyFoveationProfileFB", (PFN_xrVoidFunction*)&xrDestroyFoveationProfileFB))
46   Объявляет — int32 SanitisedFoveationLevel = FMath::Clamp(CVarOpenXRFBFoveationLevel->GetInt(), XrFoveationLevelFB::XR_FOVEATION_LEVEL_NONE_FB, XrFoveationLevelFB::XR_FOVEATION_LEVEL_HIGH_FB);
47   Объявляет — bool bFoveationDynamic = CVarOpenXRFBFoveationDynamic->GetBool();
49   Записывает в FoveationLevel значение static_cast<XrFoveationLevelFB>(SanitisedFoveationLevel)
51   Записывает в VerticalOffset значение CVarOpenXRFBFoveationVerticalOffset->GetFloat()
52   Записывает в FoveationDynamic значение bFoveationDynamic ? XR_FOVEATION_DYNAMIC_LEVEL_ENABLED_FB : XR_FOVEATION_DYNAMIC_DISABLED_FB
55 Записывает в OpenXRHMD значение HMD
```

<a id="sym-718944"></a>

## FFBFoveationImageGenerator::GetImage

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.cpp, строка 58 · function

```
FRDGTextureRef FFBFoveationImageGenerator::GetImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage)
```

AST · строки 58–76

```
60 Если (!bFoveationExtensionSupported || !OpenXRHMD || FoveationImages.IsEmpty() || bGetSoftwareImage)
62   Возвращает nullptr
64 Если (FoveationImages.IsValidIndex(CurrentFrameSwapchainIndex))
66   Объявляет — FTextureRHIRef SwapchainTexture = FoveationImages[CurrentFrameSwapchainIndex];
67   Объявляет — TRefCountPtr<IPooledRenderTarget> PooledRenderTarget = CreateRenderTarget(SwapchainTexture, *SwapchainTexture->GetName().ToString());
69   Возвращает GraphBuilder.RegisterExternalTexture(PooledRenderTarget, *SwapchainTexture->GetName().ToString(), ERDGTextureFlags::SkipTracking)
71 Иначе
73   Вызывает UE_LOGF(LogHMD, Error, "No valid color swapchain to get foveation images from.")
74   Возвращает nullptr
```

<a id="sym-718945"></a>

## FFBFoveationImageGenerator::PrepareImages

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.cpp, строка 78 · function

```
void FFBFoveationImageGenerator::PrepareImages(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const FMinimalSceneTextures & SceneTextures,bool bPrepareHardwareImages,bool bPrepareSoftwareImages)
```

AST · строки 78–83

```
82 Завершает вызов без значения
```

<a id="sym-718946"></a>

## FFBFoveationImageGenerator::IsEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.cpp, строка 85 · function

```
bool FFBFoveationImageGenerator::IsEnabled() const
```

AST · строки 85–92

```
87 Если (OpenXRHMD)
89   Возвращает OpenXRHMD->IsStereoEnabled() && bFoveationExtensionSupported
91 Возвращает false
```

<a id="sym-718947"></a>

## FFBFoveationImageGenerator::IsSupportedByView

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.cpp, строка 94 · function

```
bool FFBFoveationImageGenerator::IsSupportedByView(const FSceneView & View) const
```

Возвращает результат IStereoRendering::IsStereoEyeView с аргументами View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–98

```
97 Возвращает IStereoRendering::IsStereoEyeView(View)
```

<a id="sym-718948"></a>

## FFBFoveationImageGenerator::GetDebugImage

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.cpp, строка 101 · function

```
FRDGTextureRef FFBFoveationImageGenerator::GetDebugImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 101–104

```
103 Возвращает nullptr
```

<a id="sym-718949"></a>

## FFBFoveationImageGenerator::UpdateFoveationImages

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.cpp, строка 106 · function

```
void FFBFoveationImageGenerator::UpdateFoveationImages(bool bReallocatedSwapchain)
```

AST · строки 106–179

```
108 Если (!OpenXRHMD)
110   Завершает вызов без значения
112 Объявляет — int32 SanitisedFoveationLevel = FMath::Clamp(CVarOpenXRFBFoveationLevel->GetInt(), XrFoveationLevelFB::XR_FOVEATION_LEVEL_NONE_FB, XrFoveationLevelFB::XR_FOVEATION_LEVEL_HIGH_FB);
113 Объявляет — bool bFoveationDynamic = CVarOpenXRFBFoveationDynamic->GetBool();
114 Объявляет — float SanitisedVerticalOffset = CVarOpenXRFBFoveationVerticalOffset->GetFloat();
117 Объявляет — static int32 LastSanitisedFoveationLevel = -1;
118 Объявляет — static bool bLastFoveationDynamic = false;
119 Объявляет — static float LastSanitisedVerticalOffset = 0.0f;
121 Объявляет — bool bUpdateFoveationImages = false;
122 Если (LastSanitisedFoveationLevel != SanitisedFoveationLevel)
124   Записывает в LastSanitisedFoveationLevel значение SanitisedFoveationLevel
125   Записывает в bUpdateFoveationImages значение true
127 Если (bLastFoveationDynamic != bFoveationDynamic)
129   Записывает в bLastFoveationDynamic значение bFoveationDynamic
130   Записывает в bUpdateFoveationImages значение true
132 Если (LastSanitisedVerticalOffset != SanitisedVerticalOffset)
134   Записывает в LastSanitisedVerticalOffset значение SanitisedVerticalOffset
135   Записывает в bUpdateFoveationImages значение true
139 Обновляет bUpdateFoveationImages операцией |= с bReallocatedSwapchain
141 Если (!bUpdateFoveationImages)
143   Завершает вызов без значения
146 Записывает в FoveationLevel значение static_cast<XrFoveationLevelFB>(SanitisedFoveationLevel)
147 Записывает в VerticalOffset значение SanitisedVerticalOffset
148 Записывает в FoveationDynamic значение bFoveationDynamic ? XR_FOVEATION_DYNAMIC_LEVEL_ENABLED_FB : XR_FOVEATION_DYNAMIC_DISABLED_FB
150 Объявляет — XrFoveationLevelProfileCreateInfoFB FoveationLevelProfileInfo{ XR_TYPE_FOVEATION_LEVEL_PROFILE_CREATE_INFO_FB };
151 Записывает в FoveationLevelProfileInfo.next значение nullptr
152 Записывает в FoveationLevelProfileInfo.level значение FoveationLevel
153 Записывает в FoveationLevelProfileInfo.verticalOffset значение VerticalOffset
154 Записывает в FoveationLevelProfileInfo.dynamic значение FoveationDynamic
156 Объявляет — XrFoveationProfileCreateInfoFB FoveationCreateInfo{ XR_TYPE_FOVEATION_PROFILE_CREATE_INFO_FB };
157 Записывает в FoveationCreateInfo.next значение &FoveationLevelProfileInfo
159 Объявляет — XrFoveationProfileFB FoveationProfile = XR_NULL_HANDLE;
161 Объявляет — XrSession Session = OpenXRHMD->GetSession();
162 Объявляет — FOpenXRSwapchain* ColorSwapchain = OpenXRHMD->GetColorSwapchain_RenderThread();
164 Если (Session && ColorSwapchain != nullptr)
166   Вызывает XR_ENSURE(xrCreateFoveationProfileFB(Session, &FoveationCreateInfo, &FoveationProfile))
168   Объявляет — XrSwapchainStateFoveationFB SwapchainFoveationState{ XR_TYPE_SWAPCHAIN_STATE_FOVEATION_FB };
169   Записывает в SwapchainFoveationState.flags значение 0
170   Записывает в SwapchainFoveationState.next значение nullptr
171   Записывает в SwapchainFoveationState.profile значение FoveationProfile
173   Вызывает XR_ENSURE(xrUpdateSwapchainFB(ColorSwapchain->GetHandle(), reinterpret_cast<const XrSwapchainStateBaseHeaderFB*>(&SwapchainFoveationState)))
175   Вызывает XR_ENSURE(xrDestroyFoveationProfileFB(FoveationProfile))
177   Вызывает ColorSwapchain->GetFragmentDensityMaps(FoveationImages, bIsMobileMultiViewEnabled)
```

<a id="sym-718950"></a>

## FFBFoveationImageGenerator::SetCurrentFrameSwapchainIndex

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.cpp, строка 181 · function

```
void FFBFoveationImageGenerator::SetCurrentFrameSwapchainIndex(int32 InCurrentFrameSwapchainIndex)
```

Выполняет присваивание CurrentFrameSwapchainIndex из InCurrentFrameSwapchainIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–184

```
183 Записывает в CurrentFrameSwapchainIndex значение InCurrentFrameSwapchainIndex
```

<a id="sym-718951"></a>

## FFBFoveationImageGenerator::FFBFoveationImageGenerator

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.h, строка 16 · prototype

```
FFBFoveationImageGenerator::FFBFoveationImageGenerator(bool bIsFoveationExtensionSupported,XrInstance InInstance,FOpenXRHMD * HMD,bool bMobileMultiViewEnabled)
```

[Разбор связанной реализации](symbols-0719.md#sym-718943)

<a id="sym-718952"></a>

## FFBFoveationImageGenerator::~FFBFoveationImageGenerator

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.h, строка 17 · function

```
FFBFoveationImageGenerator::~FFBFoveationImageGenerator()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-718953"></a>

## FFBFoveationImageGenerator::IsFoveationExtensionEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.h, строка 19 · function

```
bool FFBFoveationImageGenerator::IsFoveationExtensionEnabled()
```

AST · строки 19–19

```
19 Возвращает bFoveationExtensionSupported
```

<a id="sym-718954"></a>

## FFBFoveationImageGenerator::UpdateFoveationImages

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.h, строка 21 · prototype

```
void FFBFoveationImageGenerator::UpdateFoveationImages(bool bReallocatedSwapchain=false)
```

[Разбор связанной реализации](symbols-0719.md#sym-718949)

Комментарий исходника

```
bReallocatedSwapchain forces foveation images to update even if the foveation params haven't changed.
```

<a id="sym-718955"></a>

## FFBFoveationImageGenerator::SetCurrentFrameSwapchainIndex

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.h, строка 22 · prototype

```
void FFBFoveationImageGenerator::SetCurrentFrameSwapchainIndex(int32 CurrentFrameSwapchainIndex)
```

[Разбор связанной реализации](symbols-0719.md#sym-718950)

<a id="sym-718956"></a>

## FFBFoveationImageGenerator::GetImage

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.h, строка 25 · prototype

```
FRDGTextureRef FFBFoveationImageGenerator::GetImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage=false)
```

[Разбор связанной реализации](symbols-0719.md#sym-718944)

Комментарий исходника

```
IVariableRateShadingImageGenerator interface
```

<a id="sym-718957"></a>

## FFBFoveationImageGenerator::PrepareImages

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.h, строка 26 · prototype

```
void FFBFoveationImageGenerator::PrepareImages(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const FMinimalSceneTextures & SceneTextures,bool bPrepareHardwareImages,bool bPrepareSoftwareImages)
```

[Разбор связанной реализации](symbols-0719.md#sym-718945)

<a id="sym-718958"></a>

## FFBFoveationImageGenerator::IsEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.h, строка 27 · prototype

```
bool FFBFoveationImageGenerator::IsEnabled() const
```

[Разбор связанной реализации](symbols-0719.md#sym-718946)

<a id="sym-718959"></a>

## FFBFoveationImageGenerator::IsSupportedByView

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.h, строка 28 · prototype

```
bool FFBFoveationImageGenerator::IsSupportedByView(const FSceneView & View) const
```

[Разбор связанной реализации](symbols-0719.md#sym-718947)

<a id="sym-718960"></a>

## FFBFoveationImageGenerator::GetDebugImage

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.h, строка 29 · prototype

```
FRDGTextureRef FFBFoveationImageGenerator::GetDebugImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage=false)
```

[Разбор связанной реализации](symbols-0719.md#sym-718948)

<a id="sym-718961"></a>

## FFBFoveationImageGenerator::GetType

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/FBFoveationImageGenerator.h, строка 30 · function

```
FVariableRateShadingImageManager::EVRSSourceType FFBFoveationImageGenerator::GetType() const
```

AST · строки 30–33

```
32 Возвращает FVariableRateShadingImageManager::EVRSSourceType::FixedFoveation
```

<a id="sym-718962"></a>

## FOpenXRAssetRepo::Get

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.cpp, строка 76 · function

```
FOpenXRAssetRepo & FOpenXRAssetRepo::Get()
```

Границы Ctags · строки 76–80

```
78 Объявляет — static FOpenXRAssetRepo AssetRepository;
79 Возвращает AssetRepository
```

<a id="sym-718963"></a>

## FOpenXRAssetRepo::LoadAndAdd

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.cpp, строка 82 · function

```
UObject * FOpenXRAssetRepo::LoadAndAdd(const FSoftObjectPath & AssetPath)
```

AST · строки 82–90

```
84 Объявляет — UObject* AssetObj = AssetPath.TryLoad();
85 Если (AssetObj != nullptr)
87   Вызывает AddUnique(AssetObj)
89 Возвращает AssetObj
```

<a id="sym-718964"></a>

## FOpenXRAssetRepo::AddReferencedObjects

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.cpp, строка 94 · function

```
void FOpenXRAssetRepo::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Collector.AddReferencedObjects(*this)
```

<a id="sym-718965"></a>

## FOpenXRAssetRepo::GetReferencerName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.cpp, строка 98 · function

```
FString FOpenXRAssetRepo::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FOpenXRAssetRepo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает TEXT("FOpenXRAssetRepo")
```

<a id="sym-718966"></a>

## FOpenXRAssetDirectory::LoadForCook

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.cpp, строка 104 · function

```
void FOpenXRAssetDirectory::LoadForCook()
```

AST · строки 104–129

```
106 Объявляет — FOpenXRAssetRepo& AssetRepo = FOpenXRAssetRepo::Get();
107 Перебор — for (const OpenXRAssetManager_Impl::FRenderableDevice& RenderableDevice : OpenXRAssetManager_Impl::RenderableDevices)
109   Вызывает AssetRepo.LoadAndAdd(RenderableDevice.MeshAssetRef)
113 Объявляет — TArray<IOpenXRExtensionPlugin*> ExtModules = IModularFeatures::Get().GetModularFeatureImplementations<IOpenXRExtensionPlugin>(IOpenXRExtensionPlugin::GetModularFeatureName());
114 Перебор — for (IOpenXRExtensionPlugin* Plugin : ExtModules)
116   Объявляет — TArray<FSoftObjectPath> Paths;
117   Вызывает Plugin->GetControllerModelsForCooking(Paths)
118   Перебор — for (const FSoftObjectPath& AssetPath : Paths)
120     Вызывает AssetRepo.LoadAndAdd(AssetPath)
125 Вызывает AssetRepo.LoadAndAdd(FOpenXRAssetDirectory::OculusTouchV2Left)
126 Вызывает AssetRepo.LoadAndAdd(FOpenXRAssetDirectory::OculusTouchV2Right)
127 Вызывает AssetRepo.LoadAndAdd(FOpenXRAssetDirectory::OculusTouchV3Left)
128 Вызывает AssetRepo.LoadAndAdd(FOpenXRAssetDirectory::OculusTouchV3Right)
```

<a id="sym-718967"></a>

## FOpenXRAssetDirectory::ReleaseAll

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.cpp, строка 131 · function

```
void FOpenXRAssetDirectory::ReleaseAll()
```

AST · строки 131–134

```
133 Вызывает FOpenXRAssetRepo::Get().Empty()
```

<a id="sym-718968"></a>

## FOpenXRAssetManager::FOpenXRAssetManager

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.cpp, строка 141 · function

```
FOpenXRAssetManager::FOpenXRAssetManager(XrInstance Instance,FOpenXRHMD * InHMD)
```

AST · строки 141–165

```
142 Инициализирует — : OpenXRHMD(InHMD) , Quest1(TEXT("Oculus Quest")) , Quest2(TEXT("Oculus Quest2"))
146 Вызывает IModularFeatures::Get().RegisterModularFeature(IXRSystemAssets::GetModularFeatureName(), this)
148 Вызывает XR_ENSURE(xrStringToPath(Instance, "/user/hand/left", &LeftHand))
149 Вызывает XR_ENSURE(xrStringToPath(Instance, "/user/hand/right", &RightHand))
151 Перебор — for (const OpenXRAssetManager_Impl::FRenderableDevice& RenderableDevice : OpenXRAssetManager_Impl::RenderableDevices)
153   Объявляет — TPair<XrPath, XrPath> ProfileDevicePair;
154   Вызывает XR_ENSURE(xrStringToPath(Instance, RenderableDevice.InteractionProfile, &ProfileDevicePair.Key))
155   Вызывает XR_ENSURE(xrStringToPath(Instance, RenderableDevice.UserPath, &ProfileDevicePair.Value))
157   Вызывает DeviceMeshes.Add(ProfileDevicePair, RenderableDevice.MeshAssetRef)
161 Вызывает Quest1Meshes.Add(LeftHand, FOpenXRAssetDirectory::OculusTouchV2Left)
162 Вызывает Quest1Meshes.Add(RightHand, FOpenXRAssetDirectory::OculusTouchV2Right)
163 Вызывает Quest2Meshes.Add(LeftHand, FOpenXRAssetDirectory::OculusTouchV3Left)
164 Вызывает Quest2Meshes.Add(RightHand, FOpenXRAssetDirectory::OculusTouchV3Right)
```

<a id="sym-718969"></a>

## FOpenXRAssetManager::~FOpenXRAssetManager

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.cpp, строка 167 · function

```
FOpenXRAssetManager::~FOpenXRAssetManager()
```

AST · строки 167–170

```
169 Вызывает IModularFeatures::Get().UnregisterModularFeature(IXRSystemAssets::GetModularFeatureName(), this)
```

<a id="sym-718970"></a>

## FOpenXRAssetManager::EnumerateRenderableDevices

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.cpp, строка 172 · function

```
bool FOpenXRAssetManager::EnumerateRenderableDevices(TArray<int32> & DeviceListOut)
```

Возвращает результат OpenXRHMD->EnumerateTrackedDevices с аргументами DeviceListOut, EXRTrackedDeviceType::Controller. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает OpenXRHMD->EnumerateTrackedDevices(DeviceListOut, EXRTrackedDeviceType::Controller)
```

<a id="sym-718971"></a>

## FOpenXRAssetManager::GetDeviceId

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.cpp, строка 177 · function

```
int32 FOpenXRAssetManager::GetDeviceId(EControllerHand ControllerHand)
```

AST · строки 177–198

```
179 Объявляет — XrPath Target = (ControllerHand == EControllerHand::Right) ? RightHand : LeftHand;
181 Объявляет — TArray<int32> DeviceList;
182 Если (OpenXRHMD->EnumerateTrackedDevices(DeviceList, EXRTrackedDeviceType::Controller))
184   Если (ControllerHand == EControllerHand::AnyHand)
186     Возвращает DeviceList[0]
189   Цикл — for (int32 i = 0; i < DeviceList.Num(); i++)
191     Если (OpenXRHMD->GetTrackedDevicePath(i) == Target)
193       Возвращает i
197 Возвращает INDEX_NONE
```

<a id="sym-718972"></a>

## FOpenXRAssetManager::CreateRenderComponent

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.cpp, строка 200 · function

```
UPrimitiveComponent * FOpenXRAssetManager::CreateRenderComponent(const int32 DeviceId,AActor * Owner,EObjectFlags Flags,const bool,const FXRComponentLoadComplete & OnLoadComplete)
```

AST · строки 200–271

```
202 Объявляет — UPrimitiveComponent* NewRenderComponent = nullptr;
204 Объявляет — XrInstance Instance = OpenXRHMD->GetInstance();
205 Объявляет — XrSession Session = OpenXRHMD->GetSession();
206 Объявляет — XrPath DevicePath = OpenXRHMD->GetTrackedDevicePath(DeviceId);
207 Если (Session && DevicePath && OpenXRHMD->IsRunning())
209   Объявляет — XrInteractionProfileState Profile;
210   Записывает в Profile.type значение XR_TYPE_INTERACTION_PROFILE_STATE
211   Записывает в Profile.next значение nullptr
212   Если (XR_FAILED(xrGetCurrentInteractionProfile(Session, DevicePath, &Profile)))
216     Возвращает nullptr
219   Объявляет — FSoftObjectPath DeviceMeshPath;
220   Перебор — for (IOpenXRExtensionPlugin* Plugin : OpenXRHMD->GetExtensionPlugins())
222     Если (Plugin->GetControllerModel(Instance, Profile.interactionProfile, DevicePath, DeviceMeshPath))
224       Выходит из ближайшего цикла или switch — break;
228     Вызывает DeviceMeshPath.Reset()
231   Если (DeviceMeshPath.IsNull())
233     Объявляет — FSoftObjectPath* DeviceMeshPtr = nullptr;
234     Объявляет — FName System = OpenXRHMD->GetHMDName();
235     Если (System == Quest1)
237       Записывает в DeviceMeshPtr значение Quest1Meshes.Find(DevicePath)
239     Иначе
239       Если (System == Quest2)
241         Записывает в DeviceMeshPtr значение Quest2Meshes.Find(DevicePath)
243       Иначе
245         Объявляет — TPair<XrPath, XrPath> Key(Profile.interactionProfile, DevicePath);
246         Записывает в DeviceMeshPtr значение DeviceMeshes.Find(Key)
249     Если (!DeviceMeshPtr)
251       Возвращает nullptr
253     Записывает в DeviceMeshPath значение *DeviceMeshPtr
256   Если (UObject* DeviceMesh = DeviceMeshPath.TryLoad())
258     Если (UStaticMesh* AsStaticMesh = Cast<UStaticMesh>(DeviceMesh))
260       Объявляет — const FName ComponentName = MakeUniqueObjectName(Owner, UStaticMeshComponent::StaticClass(), *FString::Printf(TEXT("%s_Device%d"), TEXT("OpenXR"), DeviceId));
261       Объявляет — UStaticMeshComponent* MeshComponent = NewObject<UStaticMeshComponent>(Owner, ComponentName, Flags);
263       Вызывает MeshComponent->SetStaticMesh(AsStaticMesh)
264       Записывает в NewRenderComponent значение MeshComponent
269 Вызывает OnLoadComplete.ExecuteIfBound(NewRenderComponent)
270 Возвращает NewRenderComponent
```

<a id="sym-718973"></a>

## FOpenXRAssetManager::FOpenXRAssetManager

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.h, строка 18 · prototype

```
FOpenXRAssetManager::FOpenXRAssetManager(XrInstance Instance,FOpenXRHMD * InHMD)
```

[Разбор связанной реализации](symbols-0719.md#sym-718968)

<a id="sym-718974"></a>

## FOpenXRAssetManager::~FOpenXRAssetManager

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.h, строка 19 · prototype

```
FOpenXRAssetManager::~FOpenXRAssetManager()
```

[Разбор связанной реализации](symbols-0719.md#sym-718969)

<a id="sym-718975"></a>

## FOpenXRAssetManager::EnumerateRenderableDevices

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.h, строка 24 · prototype

```
bool FOpenXRAssetManager::EnumerateRenderableDevices(TArray<int32> & DeviceListOut)
```

[Разбор связанной реализации](symbols-0719.md#sym-718970)

<a id="sym-718976"></a>

## FOpenXRAssetManager::GetDeviceId

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.h, строка 25 · prototype

```
int32 FOpenXRAssetManager::GetDeviceId(EControllerHand ControllerHand)
```

[Разбор связанной реализации](symbols-0719.md#sym-718971)

<a id="sym-718977"></a>

## FOpenXRAssetManager::CreateRenderComponent

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRAssetManager.h, строка 26 · prototype

```
UPrimitiveComponent * FOpenXRAssetManager::CreateRenderComponent(const int32 DeviceId,AActor * Owner,EObjectFlags Flags,const bool bForceSynchronous,const FXRComponentLoadComplete & OnLoadComplete)
```

[Разбор связанной реализации](symbols-0719.md#sym-718972)

<a id="sym-718978"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRBlueprintFunctionLibrary.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUOpenXRBlueprintFunctionLibrary,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-718979"></a>

## UOpenXRBlueprintFunctionLibrary::UOpenXRBlueprintFunctionLibrary

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRBlueprintFunctionLibrary.cpp, строка 10 · function

```
UOpenXRBlueprintFunctionLibrary::UOpenXRBlueprintFunctionLibrary(FObjectInitializer const & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-718980"></a>

## UOpenXRBlueprintFunctionLibrary::SetEnvironmentBlendMode

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRBlueprintFunctionLibrary.cpp, строка 15 · function

```
void UOpenXRBlueprintFunctionLibrary::SetEnvironmentBlendMode(EOpenXREnvironmentBlendMode NewBlendMode)
```

AST · строки 15–28

```
17 Если (NewBlendMode == EOpenXREnvironmentBlendMode::None)
19   Вызывает UE_LOGF(LogUOpenXRBlueprintFunctionLibrary, Warning, "Attempted to set environment blend mode to EOpenXREnvironmentBlendMode::None. No blend mode will be set and the runtime will continue to use its current blend mode.")
20   Завершает вызов без значения
23 Объявляет — FOpenXRHMD* OpenXRHMD = GetOpenXRHMD();
24 Если (OpenXRHMD)
26   Вызывает OpenXRHMD->SetEnvironmentBlendMode(static_cast<XrEnvironmentBlendMode>(NewBlendMode))
```

<a id="sym-718981"></a>

## UOpenXRBlueprintFunctionLibrary::GetEnvironmentBlendMode

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRBlueprintFunctionLibrary.cpp, строка 30 · function

```
EOpenXREnvironmentBlendMode UOpenXRBlueprintFunctionLibrary::GetEnvironmentBlendMode()
```

AST · строки 30–54

```
32 Объявляет — XrEnvironmentBlendMode CurrentBlendMode = XR_ENVIRONMENT_BLEND_MODE_MAX_ENUM;
34 Объявляет — FOpenXRHMD* OpenXRHMD = GetOpenXRHMD();
35 Если (OpenXRHMD)
37   Записывает в CurrentBlendMode значение OpenXRHMD->GetEnvironmentBlendMode()
40 Выбор ветви — switch (CurrentBlendMode)
42   Ветка XR_ENVIRONMENT_BLEND_MODE_OPAQUE
43   Ветка XR_ENVIRONMENT_BLEND_MODE_ADDITIVE
44   Ветка XR_ENVIRONMENT_BLEND_MODE_ALPHA_BLEND
45     Возвращает static_cast<EOpenXREnvironmentBlendMode>(CurrentBlendMode)
47   Ветка XR_ENVIRONMENT_BLEND_MODE_MAX_ENUM
48     Возвращает EOpenXREnvironmentBlendMode::None
50   Ветка default
51     Вызывает checkNoEntry()
52     Возвращает EOpenXREnvironmentBlendMode::None
```

<a id="sym-718982"></a>

## UOpenXRBlueprintFunctionLibrary::GetSupportedEnvironmentBlendModes

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRBlueprintFunctionLibrary.cpp, строка 56 · function

```
TArray<EOpenXREnvironmentBlendMode> UOpenXRBlueprintFunctionLibrary::GetSupportedEnvironmentBlendModes()
```

AST · строки 56–85

```
58 Объявляет — TArray<XrEnvironmentBlendMode> SupportedBlendModes = {};
59 Объявляет — TArray<EOpenXREnvironmentBlendMode> OutputSupportedBlendModes = {};
61 Объявляет — FOpenXRHMD* OpenXRHMD = GetOpenXRHMD();
62 Если (OpenXRHMD)
64   Записывает в SupportedBlendModes значение OpenXRHMD->GetSupportedEnvironmentBlendModes()
67 Перебор — for (XrEnvironmentBlendMode BlendMode : SupportedBlendModes)
69   Выбор ветви — switch (BlendMode)
71     Ветка XR_ENVIRONMENT_BLEND_MODE_OPAQUE
72     Ветка XR_ENVIRONMENT_BLEND_MODE_ADDITIVE
73     Ветка XR_ENVIRONMENT_BLEND_MODE_ALPHA_BLEND
74       Вызывает OutputSupportedBlendModes.Add(static_cast<EOpenXREnvironmentBlendMode>(BlendMode))
75       Выходит из ближайшего цикла или switch — break;
77     Ветка XR_ENVIRONMENT_BLEND_MODE_MAX_ENUM
78     Ветка default
79       Вызывает checkNoEntry()
80       Выходит из ближайшего цикла или switch — break;
84 Возвращает OutputSupportedBlendModes
```

<a id="sym-718983"></a>

## UOpenXRBlueprintFunctionLibrary::IsCompositionLayerInvertedAlphaEnabled

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRBlueprintFunctionLibrary.cpp, строка 87 · function

```
bool UOpenXRBlueprintFunctionLibrary::IsCompositionLayerInvertedAlphaEnabled()
```

AST · строки 87–100

```
89 Объявляет — FOpenXRHMD* OpenXRHMD = GetOpenXRHMD();
90 Если (OpenXRHMD)
92   Объявляет — static const TConsoleVariableData<bool>* OpenXRInvertAlphaCVar = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("xr.OpenXRInvertAlpha"));
93   Объявляет — const bool bEXTExtensionEnabled = OpenXRHMD->IsExtensionEnabled(XR_EXT_COMPOSITION_LAYER_INVERTED_ALPHA_EXTENSION_NAME);
94   Объявляет — const bool bFBExtensionEnabled = OpenXRHMD->IsExtensionEnabled(XR_FB_COMPOSITION_LAYER_ALPHA_BLEND_EXTENSION_NAME);
96   Возвращает OpenXRInvertAlphaCVar->GetValueOnGameThread() && (bEXTExtensionEnabled || bFBExtensionEnabled)
99 Возвращает false
```

<a id="sym-718984"></a>

## UOpenXRBlueprintFunctionLibrary::GetOpenXRHMD

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRBlueprintFunctionLibrary.cpp, строка 102 · function

```
FOpenXRHMD * UOpenXRBlueprintFunctionLibrary::GetOpenXRHMD()
```

AST · строки 102–111

```
104 Объявляет — static FName SystemName(TEXT("OpenXR"));
105 Если (GEngine->XRSystem.IsValid() && (GEngine->XRSystem->GetSystemName() == SystemName))
107   Возвращает static_cast<FOpenXRHMD*>(GEngine->XRSystem.Get())
110 Возвращает nullptr
```

<a id="sym-718985"></a>

## FOpenXRPath::FOpenXRPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 7 · function

```
FOpenXRPath::FOpenXRPath(XrPath InPath)
```

AST · строки 7–10

```
8 Инициализирует — : Path(InPath)
9 Пустое тело функции.
```

<a id="sym-718986"></a>

## FOpenXRPath::FOpenXRPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 12 · function

```
FOpenXRPath::FOpenXRPath(FName InName)
```

AST · строки 12–15

```
13 Инициализирует — : Path(IOpenXRHMDModule::Get().ResolveNameToPath(InName))
14 Пустое тело функции.
```

<a id="sym-718987"></a>

## FOpenXRPath::FOpenXRPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 17 · function

```
FOpenXRPath::FOpenXRPath(const char * PathString)
```

AST · строки 17–25

```
18 Инициализирует — : Path(XR_NULL_PATH)
20 Объявляет — XrInstance Instance = IOpenXRHMDModule::Get().GetInstance();
21 Если (ensure(Instance != XR_NULL_HANDLE))
23   Вызывает XR_ENSURE(xrStringToPath(Instance, PathString, &Path))
```

<a id="sym-718988"></a>

## FOpenXRPath::FOpenXRPath

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 27 · function

```
FOpenXRPath::FOpenXRPath(const FString & PathString)
```

AST · строки 27–30

```
28 Инициализирует — : FOpenXRPath((ANSICHAR*)StringCast<ANSICHAR>(*PathString).Get())
29 Пустое тело функции.
```

<a id="sym-718989"></a>

## FOpenXRPath::ToString

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 32 · function

```
FString FOpenXRPath::ToString() const
```

AST · строки 32–45

```
34 Объявляет — XrInstance Instance = IOpenXRHMDModule::Get().GetInstance();
35 Если (!ensure(Instance != XR_NULL_HANDLE))
37   Возвращает FString()
40 Объявляет — uint32 PathCount = 0;
41 Объявляет — char PathChars[XR_MAX_PATH_LENGTH];
42 Объявляет — XrResult Result = xrPathToString(Instance, Path, XR_MAX_PATH_LENGTH, &PathCount, PathChars);
43 Вызывает ensure(XR_SUCCEEDED(Result))
44 Возвращает XR_SUCCEEDED(Result) ? FString::ConstructFromPtrSize(PathChars, PathCount - 1) : FString()
```

<a id="sym-718990"></a>

## FOpenXRPath::GetStringLength

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 47 · function

```
uint32 FOpenXRPath::GetStringLength() const
```

AST · строки 47–59

```
49 Объявляет — XrInstance Instance = IOpenXRHMDModule::Get().GetInstance();
50 Если (!ensure(Instance != XR_NULL_HANDLE))
52   Возвращает 0
55 Объявляет — uint32 PathCount = 0;
56 Объявляет — XrResult Result = xrPathToString(Instance, Path, 0, &PathCount, nullptr);
57 Вызывает check(XR_SUCCEEDED(Result))
58 Возвращает PathCount - 1
```

<a id="sym-718991"></a>

## FOpenXRPath::ToName

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 61 · function

```
FName FOpenXRPath::ToName() const
```

AST · строки 61–64

```
63 Возвращает IOpenXRHMDModule::Get().ResolvePathToName(Path)
```

<a id="sym-718992"></a>

## ENUM_XR_ENTRYPOINTS_GLOBAL

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 67 · prototype

```
ENUM_XR_ENTRYPOINTS_GLOBAL(DEFINE_XR_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-518)

Употребления имени в той же области · [строка 83](symbols-0719.md#sym-718995)

<a id="sym-718993"></a>

## ENUM_XR_ENTRYPOINTS

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 68 · prototype

```
ENUM_XR_ENTRYPOINTS(DEFINE_XR_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-517)

Употребления имени в той же области · [строка 94](symbols-0719.md#sym-718996)

<a id="sym-718994"></a>

## DEFINE_XR_ENTRYPOINTS

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 69 · prototype

```
DEFINE_XR_ENTRYPOINTS(PFN_xrGetInstanceProcAddr,xrGetInstanceProcAddr)
```

[Одноимённые определения макроса](macros.md#macro-454)

<a id="sym-718995"></a>

## PreInitOpenXRCore

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 74 · function

```
bool PreInitOpenXRCore(PFN_xrGetInstanceProcAddr InGetProcAddr)
```

AST · строки 74–85

```
76 Если (!InGetProcAddr)
78   Возвращает false
80 Записывает в xrGetInstanceProcAddr значение InGetProcAddr
82 Объявляет — XrInstance Instance = XR_NULL_HANDLE;
83 Вызывает ENUM_XR_ENTRYPOINTS_GLOBAL(GET_XR_ENTRYPOINTS)
84 Возвращает true
```

<a id="sym-718996"></a>

## InitOpenXRCore

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 87 · function

```
bool InitOpenXRCore(XrInstance Instance)
```

AST · строки 87–96

```
89 Если (!Instance)
91   Возвращает false
94 Вызывает ENUM_XR_ENTRYPOINTS(GET_XR_ENTRYPOINTS)
95 Возвращает true
```

<a id="sym-718997"></a>

## EnumerateOpenXRApiLayers

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRCore.cpp, строка 98 · function

```
void EnumerateOpenXRApiLayers(TArray<XrApiLayerProperties> & OutProperties)
```

AST · строки 98–108

```
100 Объявляет — uint32_t Count = 0;
101 Вызывает XR_ENSURE(xrEnumerateApiLayerProperties(0, &Count, nullptr))
102 Вызывает OutProperties.SetNum(Count)
103 Перебор — for (auto& Prop : OutProperties)
105   Записывает в Prop значение XrApiLayerProperties{ XR_TYPE_API_LAYER_PROPERTIES }
107 Вызывает XR_ENSURE(xrEnumerateApiLayerProperties(Count, &Count, OutProperties.GetData()))
```

<a id="sym-718998"></a>

## HMDThreadString

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 51 · function

```
const TCHAR * HMDThreadString()
```

AST · строки 51–69

```
53 Если (IsInGameThread())
55   Возвращает TEXT("T~G")
57 Иначе
57   Если (IsInRenderingThread())
59     Возвращает TEXT("T~R")
61   Иначе
61     Если (IsInRHIThread())
63       Возвращает TEXT("T~I")
65     Иначе
67       Возвращает TEXT("T~?")
```

<a id="sym-718999"></a>

## __anonb3c264880111::FindSceneViewport

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 199 · function

```
FSceneViewport * __anonb3c264880111::FindSceneViewport()
```

AST с фрагментами · строки 199–229

```
201 Если (!GIsEditor)
203   Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
204   Возвращает GameEngine->SceneViewport.Get()
206 Ветка препроцессора — #if WITH_EDITOR
207   Операция — else { UEditorEngine* EditorEngine = CastChecked<UEditorEngine>(GEngine)
210   Объявляет — FSceneViewport* PIEViewport = (FSceneViewport*)EditorEngine->GetPIEViewport();
211   Если (PIEViewport != nullptr && PIEViewport->IsStereoRenderingAllowed())
214     Возвращает PIEViewport
216   Иначе
220     Объявляет — FSceneViewport* EditorViewport = (FSceneViewport*)EditorEngine->GetActiveViewport();
221     Если (EditorViewport != nullptr && EditorViewport->IsStereoRenderingAllowed())
223       Возвращает EditorViewport
226   Фрагмент с неоднозначным синтаксисом — }
228 Возвращает nullptr
```

<a id="sym-719000"></a>

## FOpenXRHMD::FVulkanExtensions::GetVulkanInstanceExtensionsRequired

Plugins/Runtime/OpenXR/Source/OpenXRHMD/Private/OpenXRHMD.cpp, строка 236 · function

```
bool FOpenXRHMD::FVulkanExtensions::GetVulkanInstanceExtensionsRequired(TArray<const ANSICHAR * > & Out)
```

Границы Ctags · строки 236–257

```
238 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_VULKAN
239   Если (Extensions.IsEmpty())
241     Объявляет — PFN_xrGetVulkanInstanceExtensionsKHR GetVulkanInstanceExtensionsKHR;
242     Вызывает XR_ENSURE(xrGetInstanceProcAddr(Instance, "xrGetVulkanInstanceExtensionsKHR", (PFN_xrVoidFunction*)&GetVulkanInstanceExtensionsKHR))
244     Объявляет — uint32 ExtensionCount = 0;
245     Вызывает XR_ENSURE(GetVulkanInstanceExtensionsKHR(Instance, System, 0, &ExtensionCount, nullptr))
246     Вызывает Extensions.SetNum(ExtensionCount)
247     Вызывает XR_ENSURE(GetVulkanInstanceExtensionsKHR(Instance, System, ExtensionCount, &ExtensionCount, Extensions.GetData()))
250   Объявляет — ANSICHAR* Context = nullptr;
251   Цикл — for (ANSICHAR* Tok = FCStringAnsi::Strtok(Extensions.GetData(), " ", &Context); Tok != nullptr; Tok = FCStringAnsi::Strtok(nullptr, " ", &Context))
253     Вызывает Out.Add(Tok)
256 Возвращает true
```

