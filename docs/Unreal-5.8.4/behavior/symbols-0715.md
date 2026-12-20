# Записи 714001–715000

[По модулям](README.md) · [Предыдущий том](symbols-0714.md) · [Следующий том](symbols-0716.md)

<a id="sym-714001"></a>

## cv::gapi::own::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 334 · function

```
uchar * cv::gapi::own::Mat::ptr(int row,int col=0)
```

AST · строки 334–337

```
336 Возвращает const_cast<uchar*>(const_cast<const Mat*>(this)->ptr(row,col))
```

<a id="sym-714002"></a>

## cv::gapi::own::Mat::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/mat.hpp, строка 339 · function

```
const uchar * cv::gapi::own::Mat::ptr(int row,int col=0) const
```

AST · строки 339–342

```
341 Возвращает data + step * row + CV_ELEM_SIZE(type()) * col
```

<a id="sym-714003"></a>

## cv::gapi::own::saturate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/saturate.hpp, строка 29 · function

```
CV_ALWAYS_INLINE DST cv::gapi::own::saturate(SRC x)
```

AST · строки 29–42

```
31 Если (sizeof(DST) > sizeof(SRC))
32   Возвращает static_cast<DST>(x)
37 Возвращает x < std::numeric_limits<DST>::min()? std::numeric_limits<DST>::min(): x > std::numeric_limits<DST>::max()? std::numeric_limits<DST>::max(): static_cast<DST>(x)
```

<a id="sym-714004"></a>

## cv::gapi::own::saturate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/saturate.hpp, строка 44 · function

```
CV_ALWAYS_INLINE T cv::gapi::own::saturate(T x)
```

AST · строки 44–47

```
46 Возвращает x
```

<a id="sym-714005"></a>

## cv::gapi::own::saturate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/saturate.hpp, строка 51 · function

```
CV_ALWAYS_INLINE DST cv::gapi::own::saturate(SRC x,R)
```

AST · строки 51–54

```
53 Возвращает static_cast<DST>(x)
```

<a id="sym-714006"></a>

## cv::gapi::own::saturate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/saturate.hpp, строка 58 · function

```
CV_ALWAYS_INLINE DST cv::gapi::own::saturate(SRC x,R)
```

AST · строки 58–61

```
60 Возвращает saturate<DST>(x)
```

<a id="sym-714007"></a>

## cv::gapi::own::saturate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/saturate.hpp, строка 68 · function

```
CV_ALWAYS_INLINE DST cv::gapi::own::saturate(SRC x,R round)
```

AST · строки 68–72

```
70 Объявляет — int ix = static_cast<int>(round(x));
71 Возвращает saturate<DST>(ix)
```

<a id="sym-714008"></a>

## cv::gapi::own::ceild

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/saturate.hpp, строка 75 · function

```
double cv::gapi::own::ceild(double x)
```

Возвращает результат ceil с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает ceil(x)
```

<a id="sym-714009"></a>

## cv::gapi::own::floord

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/saturate.hpp, строка 76 · function

```
double cv::gapi::own::floord(double x)
```

Возвращает результат floor с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает floor(x)
```

<a id="sym-714010"></a>

## cv::gapi::own::roundd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/saturate.hpp, строка 77 · function

```
double cv::gapi::own::roundd(double x)
```

Возвращает результат round с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает round(x)
```

<a id="sym-714011"></a>

## cv::gapi::own::rintd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/saturate.hpp, строка 78 · function

```
double cv::gapi::own::rintd(double x)
```

Возвращает результат rint с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает rint(x)
```

<a id="sym-714012"></a>

## cv::gapi::own::Scalar::Scalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/scalar.hpp, строка 23 · prototype

```
cv::gapi::own::Scalar::Scalar()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714013"></a>

## cv::gapi::own::Scalar::Scalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/scalar.hpp, строка 24 · function

```
cv::gapi::own::Scalar::Scalar(double v0)
```

AST · строки 24–24

```
24 Записывает в val[0] значение v0
```

<a id="sym-714014"></a>

## cv::gapi::own::Scalar::Scalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/scalar.hpp, строка 25 · function

```
cv::gapi::own::Scalar::Scalar(double v0,double v1,double v2=0,double v3=0)
```

AST · строки 25–28

```
26 Инициализирует — : val{v0, v1, v2, v3}
27 Пустое тело функции.
```

<a id="sym-714015"></a>

## cv::gapi::own::Scalar::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/scalar.hpp, строка 30 · function

```
const double & cv::gapi::own::Scalar::operator [](int i) const
```

Возвращает результат индексирования val значением i. Проверка допустимости индекса внутри оператора [] зависит от типа val.

Границы Ctags · строки 30–30

```
30 Возвращает val[i]
```

<a id="sym-714016"></a>

## cv::gapi::own::Scalar::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/scalar.hpp, строка 31 · function

```
double & cv::gapi::own::Scalar::operator [](int i)
```

Возвращает результат индексирования val значением i. Проверка допустимости индекса внутри оператора [] зависит от типа val.

Границы Ctags · строки 31–31

```
31 Возвращает val[i]
```

<a id="sym-714017"></a>

## cv::gapi::own::Scalar::all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/scalar.hpp, строка 33 · function

```
Scalar cv::gapi::own::Scalar::all(double v0)
```

Возвращает результат Scalar с аргументами v0, v0, v0, v0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Scalar(v0, v0, v0, v0)
```

<a id="sym-714018"></a>

## cv::gapi::own::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/scalar.hpp, строка 38 · function

```
bool cv::gapi::own::operator ==(const Scalar & lhs,const Scalar & rhs)
```

AST · строки 38–41

```
40 Возвращает std::equal(std::begin(lhs.val), std::end(lhs.val), std::begin(rhs.val))
```

<a id="sym-714019"></a>

## cv::gapi::own::Point::Point

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 29 · prototype

```
cv::gapi::own::Point::Point()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714020"></a>

## cv::gapi::own::Point::Point

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 30 · function

```
cv::gapi::own::Point::Point(int _x,int _y)
```

AST · строки 30–30

```
30 Инициализирует — : x(_x), y(_y)
30 Пустое тело функции.
```

<a id="sym-714021"></a>

## cv::gapi::own::Point2f::Point2f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 39 · prototype

```
cv::gapi::own::Point2f::Point2f()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714022"></a>

## cv::gapi::own::Point2f::Point2f

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 40 · function

```
cv::gapi::own::Point2f::Point2f(float _x,float _y)
```

AST · строки 40–40

```
40 Инициализирует — : x(_x), y(_y)
40 Пустое тело функции.
```

<a id="sym-714023"></a>

## cv::gapi::own::Rect::Rect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 49 · prototype

```
cv::gapi::own::Rect::Rect()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714024"></a>

## cv::gapi::own::Rect::Rect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 50 · function

```
cv::gapi::own::Rect::Rect(int _x,int _y,int _width,int _height)
```

AST · строки 50–50

```
50 Инициализирует — : x(_x), y(_y), width(_width), height(_height)
50 Пустое тело функции.
```

<a id="sym-714025"></a>

## cv::gapi::own::Rect::Rect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 52 · function

```
cv::gapi::own::Rect::Rect(const cv::Rect & other)
```

AST · строки 52–52

```
52 Инициализирует — : x(other.x), y(other.y), width(other.width), height(other.height)
52 Пустое тело функции.
```

<a id="sym-714026"></a>

## cv::gapi::own::Rect::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 53 · function

```
Rect & cv::gapi::own::Rect::operator =(const cv::Rect & other)
```

Границы Ctags · строки 53–60

```
55 Записывает в x значение other.x
56 Записывает в y значение other.x
57 Записывает в width значение other.width
58 Записывает в height значение other.height
59 Возвращает *this
```

<a id="sym-714027"></a>

## cv::gapi::own::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 69 · function

```
bool cv::gapi::own::operator ==(const Rect & lhs,const Rect & rhs)
```

AST · строки 69–72

```
71 Возвращает lhs.x == rhs.x && lhs.y == rhs.y && lhs.width == rhs.width && lhs.height == rhs.height
```

<a id="sym-714028"></a>

## cv::gapi::own::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 74 · function

```
bool cv::gapi::own::operator !=(const Rect & lhs,const Rect & rhs)
```

AST · строки 74–77

```
76 Возвращает !(lhs == rhs)
```

<a id="sym-714029"></a>

## cv::gapi::own::operator &=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 79 · function

```
Rect & cv::gapi::own::operator &=(Rect & lhs,const Rect & rhs)
```

Границы Ctags · строки 79–90

```
81 Объявляет — int x1 = std::max(lhs.x, rhs.x);
82 Объявляет — int y1 = std::max(lhs.y, rhs.y);
83 Записывает в lhs.width значение std::min(lhs.x + lhs.width, rhs.x + rhs.width) - x1
84 Записывает в lhs.height значение std::min(lhs.y + lhs.height, rhs.y + rhs.height) - y1
85 Записывает в lhs.x значение x1
86 Записывает в lhs.y значение y1
87 Если ( lhs.width <= 0 || lhs.height <= 0 )
88   Записывает в lhs значение Rect()
89 Возвращает lhs
```

<a id="sym-714030"></a>

## cv::gapi::own::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 92 · function

```
const Rect cv::gapi::own::operator &(const Rect & lhs,const Rect & rhs)
```

AST · строки 92–96

```
94 Объявляет — Rect result = lhs;
95 Возвращает result &= rhs
```

<a id="sym-714031"></a>

## cv::gapi::own::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 98 · function

```
std::ostream & cv::gapi::own::operator <<(std::ostream & o,const Rect & rect)
```

Границы Ctags · строки 98–101

```
100 Возвращает o << "[" << rect.width << " x " << rect.height << " from (" << rect.x << ", " << rect.y << ")]"
```

<a id="sym-714032"></a>

## cv::gapi::own::Size::Size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 106 · prototype

```
cv::gapi::own::Size::Size()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714033"></a>

## cv::gapi::own::Size::Size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 107 · function

```
cv::gapi::own::Size::Size(int _width,int _height)
```

AST · строки 107–107

```
107 Инициализирует — : width(_width), height(_height)
107 Пустое тело функции.
```

<a id="sym-714034"></a>

## cv::gapi::own::Size::Size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 109 · function

```
cv::gapi::own::Size::Size(const cv::Size & other)
```

AST · строки 109–109

```
109 Инициализирует — : width(other.width), height(other.height)
109 Пустое тело функции.
```

<a id="sym-714035"></a>

## cv::gapi::own::Size::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 110 · function

```
Size & cv::gapi::own::Size::operator =(const cv::Size & rhs)
```

Границы Ctags · строки 110–115

```
112 Записывает в width значение rhs.width
113 Записывает в height значение rhs.height
114 Возвращает *this
```

<a id="sym-714036"></a>

## cv::gapi::own::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 122 · function

```
Size & cv::gapi::own::operator +=(Size & lhs,const Size & rhs)
```

Границы Ctags · строки 122–127

```
124 Обновляет lhs.width операцией += с rhs.width
125 Обновляет lhs.height операцией += с rhs.height
126 Возвращает lhs
```

<a id="sym-714037"></a>

## cv::gapi::own::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 129 · function

```
bool cv::gapi::own::operator ==(const Size & lhs,const Size & rhs)
```

AST · строки 129–132

```
131 Возвращает lhs.width == rhs.width && lhs.height == rhs.height
```

<a id="sym-714038"></a>

## cv::gapi::own::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 134 · function

```
bool cv::gapi::own::operator !=(const Size & lhs,const Size & rhs)
```

AST · строки 134–137

```
136 Возвращает !(lhs == rhs)
```

<a id="sym-714039"></a>

## cv::gapi::own::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/own/types.hpp, строка 140 · function

```
std::ostream & cv::gapi::own::operator <<(std::ostream & o,const Size & s)
```

Границы Ctags · строки 140–144

```
142 Операция — o << "[" << s.width << " x " << s.height << "]"
143 Возвращает o
```

<a id="sym-714040"></a>

## cv::gapi::core::plaidml::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/core.hpp, строка 16 · prototype

```
GAPI_EXPORTS cv::gapi::GKernelPackage cv::gapi::core::plaidml::kernels()
```

Реализация для этой записи пока не установлена.

<a id="sym-714041"></a>

## cv::gapi::plaidml::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 30 · prototype

```
GAPI_EXPORTS cv::gapi::GBackend cv::gapi::plaidml::backend()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 132](symbols-0715.md#sym-714053)

<a id="sym-714042"></a>

## cv::GPlaidMLContext::inArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 39 · function

```
const T & cv::GPlaidMLContext::inArg(int input)
```

Границы Ctags · строки 39–39

```
39 Возвращает m_args.at(input).get<T>()
```

<a id="sym-714043"></a>

## cv::GPlaidMLContext::inTensor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 42 · function

```
const plaidml::edsl::Tensor & cv::GPlaidMLContext::inTensor(int input)
```

Границы Ctags · строки 42–45

```
44 Возвращает inArg<plaidml::edsl::Tensor>(input)
```

<a id="sym-714044"></a>

## cv::GPlaidMLContext::outTensor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 47 · function

```
plaidml::edsl::Tensor & cv::GPlaidMLContext::outTensor(int output)
```

Границы Ctags · строки 47–50

```
49 Возвращает *(m_results.at(output).get<plaidml::edsl::Tensor*>())
```

<a id="sym-714045"></a>

## cv::GPlaidMLKernel::GPlaidMLKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 61 · prototype

```
cv::GPlaidMLKernel::GPlaidMLKernel()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714046"></a>

## cv::GPlaidMLKernel::GPlaidMLKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 62 · function

```
cv::GPlaidMLKernel::GPlaidMLKernel(const F & f)
```

AST · строки 62–62

```
62 Инициализирует — : m_f(f)
62 Пустое тело функции.
```

<a id="sym-714047"></a>

## cv::GPlaidMLKernel::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 64 · function

```
void cv::GPlaidMLKernel::apply(GPlaidMLContext & ctx) const
```

AST · строки 64–68

```
66 Вызывает GAPI_Assert(m_f)
67 Вызывает m_f(ctx)
```

<a id="sym-714048"></a>

## cv::detail::plaidml_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 81 · function

```
const plaidml::edsl::Tensor & cv::detail::plaidml_get_in::get(GPlaidMLContext & ctx,int idx)
```

Возвращает результат ctx.inTensor с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–84

```
83 Возвращает ctx.inTensor(idx)
```

<a id="sym-714049"></a>

## cv::detail::plaidml_get_in::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 89 · function

```
T cv::detail::plaidml_get_in::get(GPlaidMLContext & ctx,int idx)
```

AST · строки 89–89

```
89 Возвращает ctx.inArg<T>(idx)
```

<a id="sym-714050"></a>

## cv::detail::plaidml_get_out::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 95 · function

```
plaidml::edsl::Tensor & cv::detail::plaidml_get_out::get(GPlaidMLContext & ctx,int idx)
```

Возвращает результат ctx.outTensor с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95–98

```
97 Возвращает ctx.outTensor(idx)
```

<a id="sym-714051"></a>

## cv::detail::PlaidMLCallHelper::call_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 108 · function

```
void cv::detail::PlaidMLCallHelper::call_impl(GPlaidMLContext & ctx,detail::Seq<IIs...>,detail::Seq<OIs...>)
```

AST · строки 108–111

```
110 Вызывает Impl::run(plaidml_get_in<Ins>::get(ctx, IIs)..., plaidml_get_out<Outs>::get(ctx, OIs)...)
```

<a id="sym-714052"></a>

## cv::detail::PlaidMLCallHelper::call

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 113 · function

```
void cv::detail::PlaidMLCallHelper::call(GPlaidMLContext & ctx)
```

AST с фрагментами · строки 113–118

```
115 Фрагмент с неоднозначным синтаксисом — call_impl(ctx, typename detail::MkSeq<sizeof...(Ins)>::type(), typename detail::MkSeq<sizeof...(Outs)>::type())
117 Операция — ;
```

<a id="sym-714053"></a>

## cv::GPlaidMLKernelImpl::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 132 · function

```
cv::gapi::GBackend cv::GPlaidMLKernelImpl::backend()
```

Возвращает результат cv::gapi::plaidml::backend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает cv::gapi::plaidml::backend()
```

<a id="sym-714054"></a>

## cv::GPlaidMLKernelImpl::kernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/gplaidmlkernel.hpp, строка 133 · function

```
cv::GPlaidMLKernel cv::GPlaidMLKernelImpl::kernel()
```

Возвращает результат GPlaidMLKernel с аргументами &P::call. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает GPlaidMLKernel(&P::call)
```

<a id="sym-714055"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/plaidml/plaidml.hpp, строка 47 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 47–47

```
47 Возвращает "gapi.plaidml.config"
```

<a id="sym-714056"></a>

## cv::gapi::python::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/python/python.hpp, строка 27 · prototype

```
GAPI_EXPORTS cv::gapi::GBackend cv::gapi::python::backend()
```

Реализация для этой записи пока не установлена.

<a id="sym-714057"></a>

## cv::gapi::python::GPythonKernel::GPythonKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/python/python.hpp, строка 41 · prototype

```
cv::gapi::python::GPythonKernel::GPythonKernel()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714058"></a>

## cv::gapi::python::GPythonKernel::GPythonKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/python/python.hpp, строка 42 · prototype

```
cv::gapi::python::GPythonKernel::GPythonKernel(Impl run)
```

Реализация для этой записи пока не установлена.

<a id="sym-714059"></a>

## cv::gapi::python::GPythonKernel::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/python/python.hpp, строка 44 · prototype

```
cv::GRunArgs cv::gapi::python::GPythonKernel::operator ()(const GPythonContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-714060"></a>

## cv::gapi::python::GPythonFunctor::GPythonFunctor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/python/python.hpp, строка 54 · prototype

```
cv::gapi::python::GPythonFunctor::GPythonFunctor(const char * id,const Meta & meta,const Impl & impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-714061"></a>

## cv::gapi::python::GPythonFunctor::impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/python/python.hpp, строка 56 · prototype

```
GKernelImpl cv::gapi::python::GPythonFunctor::impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714062"></a>

## cv::gapi::python::GPythonFunctor::backend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/python/python.hpp, строка 57 · prototype

```
gapi::GBackend cv::gapi::python::GPythonFunctor::backend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714063"></a>

## cv::gapi::wip::draw::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render.hpp, строка 84 · prototype

```
void GAPI_EXPORTS_W cv::gapi::wip::draw::render(cv::Mat & bgr,const Prims & prims,cv::GCompileArgs && args={})
```

Комментарий исходника

```
@brief The function renders on the input image passed drawing primitivies

@param bgr input image: 8-bit unsigned 3-channel image @ref CV_8UC3.
@param prims vector of drawing primitivies
@param args graph compile time parameters
```

<a id="sym-714064"></a>

## cv::gapi::wip::draw::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render.hpp, строка 95 · prototype

```
void GAPI_EXPORTS_W cv::gapi::wip::draw::render(cv::Mat & y_plane,cv::Mat & uv_plane,const Prims & prims,cv::GCompileArgs && args={})
```

Комментарий исходника

```
@brief The function renders on two NV12 planes passed drawing primitivies

@param y_plane input image: 8-bit unsigned 1-channel image @ref CV_8UC1.
@param uv_plane input image: 8-bit unsigned 2-channel image @ref CV_8UC2.
@param prims vector of drawing primitivies
@param args graph compile time parameters
```

<a id="sym-714065"></a>

## cv::gapi::wip::draw::render

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render.hpp, строка 106 · prototype

```
void GAPI_EXPORTS cv::gapi::wip::draw::render(cv::MediaFrame & frame,const Prims & prims,cv::GCompileArgs && args={})
```

Комментарий исходника

```
@brief The function renders on the input media frame passed drawing primitivies

@param frame input Media Frame :  @ref cv::MediaFrame.
@param prims vector of drawing primitivies
@param args graph compile time parameters
```

<a id="sym-714066"></a>

## cv::gapi::wip::draw::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render.hpp, строка 113 · function

```
GMatDesc2 cv::gapi::wip::draw::outMeta(GMatDesc y_plane,GMatDesc uv_plane,GArrayDesc)
```

Возвращает результат std::make_tuple с аргументами y_plane, uv_plane. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает std::make_tuple(y_plane, uv_plane)
```

<a id="sym-714067"></a>

## cv::gapi::wip::draw::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render.hpp, строка 121 · function

```
GMatDesc cv::gapi::wip::draw::outMeta(GMatDesc bgr,GArrayDesc)
```

AST · строки 121–124

```
123 Возвращает bgr
```

<a id="sym-714068"></a>

## cv::gapi::wip::draw::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render.hpp, строка 129 · function

```
GFrameDesc cv::gapi::wip::draw::outMeta(GFrameDesc desc,GArrayDesc)
```

AST · строки 129–132

```
131 Возвращает desc
```

<a id="sym-714069"></a>

## cv::gapi::wip::draw::render3ch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render.hpp, строка 142 · prototype

```
GAPI_EXPORTS_W GMat cv::gapi::wip::draw::render3ch(const GMat & src,const GArray<Prim> & prims)
```

Комментарий исходника

```
@brief Renders on 3 channels input

Output image must be 8-bit unsigned planar 3-channel image

@param src input image: 8-bit unsigned 3-channel image @ref CV_8UC3
@param prims draw primitives
```

<a id="sym-714070"></a>

## cv::gapi::wip::draw::renderNV12

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render.hpp, строка 153 · prototype

```
GAPI_EXPORTS_W GMat2 cv::gapi::wip::draw::renderNV12(const GMat & y,const GMat & uv,const GArray<Prim> & prims)
```

Комментарий исходника

```
@brief Renders on two planes

Output y image must be 8-bit unsigned planar 1-channel image @ref CV_8UC1
uv image must be 8-bit unsigned planar 2-channel image @ref CV_8UC2

@param y  input image: 8-bit unsigned 1-channel image @ref CV_8UC1
@param uv input image: 8-bit unsigned 2-channel image @ref CV_8UC2
@param prims draw primitives
```

<a id="sym-714071"></a>

## cv::gapi::wip::draw::renderFrame

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render.hpp, строка 164 · prototype

```
GAPI_EXPORTS GFrame cv::gapi::wip::draw::renderFrame(const GFrame & m_frame,const GArray<Prim> & prims)
```

Комментарий исходника

```
@brief Renders Media Frame

Output media frame frame cv::MediaFrame

@param m_frame input image: cv::MediaFrame @ref cv::MediaFrame
@param prims draw primitives
```

<a id="sym-714072"></a>

## cv::gapi::render::ocv::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render.hpp, строка 180 · prototype

```
GAPI_EXPORTS_W cv::gapi::GKernelPackage cv::gapi::render::ocv::kernels()
```

Реализация для этой записи пока не установлена.

<a id="sym-714073"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render.hpp, строка 190 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 190–190

```
190 Возвращает "gapi.freetype_font"
```

<a id="sym-714074"></a>

## cv::gapi::wip::draw::Text::Text

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 59 · function

```
GAPI_WRAP cv::gapi::wip::draw::Text::Text(const std::string & text_,const cv::Point & org_,int ff_,double fs_,const cv::Scalar & color_,int thick_=1,int lt_=8,bool bottom_left_origin_=false)
```

AST · строки 59–70

```
66 Инициализирует — : text(text_), org(org_), ff(ff_), fs(fs_), color(color_), thick(thick_), lt(lt_), bottom_left_origin(bottom_left_origin_)
69 Пустое тело функции.
```

<a id="sym-714075"></a>

## cv::gapi::wip::draw::Text::Text

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 73 · prototype

```
GAPI_WRAP cv::gapi::wip::draw::Text::Text()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714076"></a>

## cv::gapi::wip::draw::FText::FText

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 104 · function

```
cv::gapi::wip::draw::FText::FText(const std::wstring & text_,const cv::Point & org_,int fh_,const cv::Scalar & color_)
```

AST · строки 104–110

```
107 Инициализирует — : text(text_), org(org_), fh(fh_), color(color_)
109 Пустое тело функции.
```

<a id="sym-714077"></a>

## cv::gapi::wip::draw::FText::FText

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 112 · prototype

```
cv::gapi::wip::draw::FText::FText()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714078"></a>

## cv::gapi::wip::draw::Rect::Rect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 138 · function

```
cv::gapi::wip::draw::Rect::Rect(const cv::Rect & rect_,const cv::Scalar & color_,int thick_=1,int lt_=8,int shift_=0)
```

AST · строки 138–145

```
142 Инициализирует — : rect(rect_), color(color_), thick(thick_), lt(lt_), shift(shift_)
144 Пустое тело функции.
```

<a id="sym-714079"></a>

## cv::gapi::wip::draw::Rect::Rect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 148 · prototype

```
GAPI_WRAP cv::gapi::wip::draw::Rect::Rect()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714080"></a>

## cv::gapi::wip::draw::Circle::Circle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 177 · function

```
GAPI_WRAP cv::gapi::wip::draw::Circle::Circle(const cv::Point & center_,int radius_,const cv::Scalar & color_,int thick_=1,int lt_=8,int shift_=0)
```

AST · строки 177–185

```
182 Инициализирует — : center(center_), radius(radius_), color(color_), thick(thick_), lt(lt_), shift(shift_)
184 Пустое тело функции.
```

<a id="sym-714081"></a>

## cv::gapi::wip::draw::Circle::Circle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 188 · prototype

```
GAPI_WRAP cv::gapi::wip::draw::Circle::Circle()
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714082"></a>

## cv::gapi::wip::draw::Line::Line

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 218 · function

```
GAPI_WRAP cv::gapi::wip::draw::Line::Line(const cv::Point & pt1_,const cv::Point & pt2_,const cv::Scalar & color_,int thick_=1,int lt_=8,int shift_=0)
```

AST · строки 218–226

```
223 Инициализирует — : pt1(pt1_), pt2(pt2_), color(color_), thick(thick_), lt(lt_), shift(shift_)
225 Пустое тело функции.
```

<a id="sym-714083"></a>

## cv::gapi::wip::draw::Line::Line

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 229 · prototype

```
GAPI_WRAP cv::gapi::wip::draw::Line::Line()
```

Явное объявление · строки 229–229

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714084"></a>

## cv::gapi::wip::draw::Mosaic::Mosaic

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 255 · function

```
cv::gapi::wip::draw::Mosaic::Mosaic(const cv::Rect & mos_,int cellSz_,int decim_)
```

AST · строки 255–260

```
257 Инициализирует — : mos(mos_), cellSz(cellSz_), decim(decim_)
259 Пустое тело функции.
```

<a id="sym-714085"></a>

## cv::gapi::wip::draw::Mosaic::Mosaic

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 263 · function

```
GAPI_WRAP cv::gapi::wip::draw::Mosaic::Mosaic()
```

AST · строки 263–263

```
263 Инициализирует — : cellSz(0), decim(0)
263 Пустое тело функции.
```

<a id="sym-714086"></a>

## cv::gapi::wip::draw::Image::Image

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 287 · function

```
GAPI_WRAP cv::gapi::wip::draw::Image::Image(const cv::Point & org_,const cv::Mat & img_,const cv::Mat & alpha_)
```

AST · строки 287–292

```
289 Инициализирует — : org(org_), img(img_), alpha(alpha_)
291 Пустое тело функции.
```

<a id="sym-714087"></a>

## cv::gapi::wip::draw::Image::Image

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 295 · prototype

```
GAPI_WRAP cv::gapi::wip::draw::Image::Image()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714088"></a>

## cv::gapi::wip::draw::Poly::Poly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 319 · function

```
GAPI_WRAP cv::gapi::wip::draw::Poly::Poly(const std::vector<cv::Point> & points_,const cv::Scalar & color_,int thick_=1,int lt_=8,int shift_=0)
```

AST · строки 319–326

```
323 Инициализирует — : points(points_), color(color_), thick(thick_), lt(lt_), shift(shift_)
325 Пустое тело функции.
```

<a id="sym-714089"></a>

## cv::gapi::wip::draw::Poly::Poly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/render/render_types.hpp, строка 329 · prototype

```
GAPI_WRAP cv::gapi::wip::draw::Poly::Poly()
```

Явное объявление · строки 329–329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714090"></a>

## cv::RMat::View::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 62 · prototype

```
cv::RMat::View::View()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714091"></a>

## cv::RMat::View::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 63 · prototype

```
cv::RMat::View::View(const GMatDesc & desc,uchar * data,const stepsT & steps={},DestroyCallback && cb=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714092"></a>

## cv::RMat::View::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 64 · prototype

```
cv::RMat::View::View(const GMatDesc & desc,uchar * data,size_t step,DestroyCallback && cb=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714093"></a>

## cv::RMat::View::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 66 · prototype

```
cv::RMat::View::View(const View &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-714094"></a>

## cv::RMat::View::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 67 · prototype

```
View & cv::RMat::View::operator =(const View &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-714095"></a>

## cv::RMat::View::View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 68 · prototype

```
cv::RMat::View::View(View &&)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714096"></a>

## cv::RMat::View::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 69 · prototype

```
View & cv::RMat::View::operator =(View && v)
```

Реализация для этой записи пока не установлена.

<a id="sym-714097"></a>

## cv::RMat::View::~View

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 70 · function

```
cv::RMat::View::~View()
```

AST · строки 70–70

```
70 Если (m_cb)
70   Вызывает m_cb()
```

<a id="sym-714098"></a>

## cv::RMat::View::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 72 · function

```
cv::Size cv::RMat::View::size() const
```

AST · строки 72–72

```
72 Возвращает m_desc.size
```

<a id="sym-714099"></a>

## cv::RMat::View::dims

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 73 · function

```
const std::vector<int> & cv::RMat::View::dims() const
```

Границы Ctags · строки 73–73

```
73 Возвращает m_desc.dims
```

<a id="sym-714100"></a>

## cv::RMat::View::cols

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 74 · function

```
int cv::RMat::View::cols() const
```

AST · строки 74–74

```
74 Возвращает m_desc.size.width
```

<a id="sym-714101"></a>

## cv::RMat::View::rows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 75 · function

```
int cv::RMat::View::rows() const
```

AST · строки 75–75

```
75 Возвращает m_desc.size.height
```

<a id="sym-714102"></a>

## cv::RMat::View::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 76 · prototype

```
int cv::RMat::View::type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714103"></a>

## cv::RMat::View::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 77 · function

```
int cv::RMat::View::depth() const
```

AST · строки 77–77

```
77 Возвращает m_desc.depth
```

<a id="sym-714104"></a>

## cv::RMat::View::chan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 78 · function

```
int cv::RMat::View::chan() const
```

AST · строки 78–78

```
78 Возвращает m_desc.chan
```

<a id="sym-714105"></a>

## cv::RMat::View::elemSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 79 · function

```
size_t cv::RMat::View::elemSize() const
```

AST · строки 79–79

```
79 Возвращает CV_ELEM_SIZE(type())
```

<a id="sym-714106"></a>

## cv::RMat::View::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 81 · function

```
T * cv::RMat::View::ptr(int y=0)
```

AST · строки 81–83

```
82 Возвращает reinterpret_cast<T*>(m_data + step()*y)
```

<a id="sym-714107"></a>

## cv::RMat::View::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 84 · function

```
const T * cv::RMat::View::ptr(int y=0) const
```

AST · строки 84–86

```
85 Возвращает reinterpret_cast<T*>(m_data + step()*y)
```

<a id="sym-714108"></a>

## cv::RMat::View::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 87 · function

```
T * cv::RMat::View::ptr(int y,int x)
```

AST · строки 87–89

```
88 Возвращает reinterpret_cast<T*>(m_data + step()*y + step(1)*x)
```

<a id="sym-714109"></a>

## cv::RMat::View::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 90 · function

```
const T * cv::RMat::View::ptr(int y,int x) const
```

AST · строки 90–92

```
91 Возвращает reinterpret_cast<const T*>(m_data + step()*y + step(1)*x)
```

<a id="sym-714110"></a>

## cv::RMat::View::step

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 93 · function

```
size_t cv::RMat::View::step(size_t i=0) const
```

AST · строки 93–93

```
93 Вызывает GAPI_DbgAssert(i<m_steps.size())
93 Возвращает m_steps[i]
```

<a id="sym-714111"></a>

## cv::RMat::View::steps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 94 · function

```
const stepsT & cv::RMat::View::steps() const
```

Границы Ctags · строки 94–94

```
94 Возвращает m_steps
```

<a id="sym-714112"></a>

## cv::RMat::IAdapter::~IAdapter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 108 · prototype

```
cv::RMat::IAdapter::~IAdapter()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714113"></a>

## cv::RMat::IAdapter::desc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 109 · prototype

```
GMatDesc cv::RMat::IAdapter::desc() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714114"></a>

## cv::RMat::IAdapter::access

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 113 · prototype

```
View cv::RMat::IAdapter::access(Access)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714115"></a>

## cv::RMat::IAdapter::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 114 · function

```
void cv::RMat::IAdapter::serialize(cv::gapi::s11n::IOStream &)
```

Передаёт управление GAPI_Assert с аргументами false && "Generic serialize method of RMat::IAdapter does nothing by default. " "Please, implement it in derived class to properly serialize the object.". Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
115 Вызывает GAPI_Assert(false && "Generic serialize method of RMat::IAdapter does nothing by default. " "Please, implement it in derived class to properly serialize the object.")
```

<a id="sym-714116"></a>

## cv::RMat::IAdapter::deserialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 118 · function

```
void cv::RMat::IAdapter::deserialize(cv::gapi::s11n::IIStream &)
```

Передаёт управление GAPI_Assert с аргументами false && "Generic deserialize method of RMat::IAdapter does nothing by default. " "Please, implement it in derived class to properly deserialize the object.". Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
119 Вызывает GAPI_Assert(false && "Generic deserialize method of RMat::IAdapter does nothing by default. " "Please, implement it in derived class to properly deserialize the object.")
```

<a id="sym-714117"></a>

## cv::RMat::RMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 126 · prototype

```
cv::RMat::RMat()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714118"></a>

## cv::RMat::RMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 127 · function

```
cv::RMat::RMat(AdapterP && a)
```

AST · строки 127–127

```
127 Инициализирует — : m_adapter(std::move(a))
127 Пустое тело функции.
```

<a id="sym-714119"></a>

## cv::RMat::desc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 128 · function

```
GMatDesc cv::RMat::desc() const
```

Возвращает результат m_adapter->desc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает m_adapter->desc()
```

<a id="sym-714120"></a>

## cv::RMat::access

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 135 · function

```
View cv::RMat::access(Access a) const
```

Возвращает результат m_adapter->access с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает m_adapter->access(a)
```

<a id="sym-714121"></a>

## cv::RMat::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 139 · function

```
T * cv::RMat::get() const
```

AST · строки 139–144

```
141 Операция — static_assert(std::is_base_of<IAdapter, T>::value, "T is not derived from IAdapter!");
142 Вызывает GAPI_Assert(m_adapter != nullptr)
143 Возвращает dynamic_cast<T*>(m_adapter.get())
```

<a id="sym-714122"></a>

## cv::RMat::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 146 · function

```
void cv::RMat::serialize(cv::gapi::s11n::IOStream & os) const
```

Передаёт управление m_adapter->serialize с аргументами os. Сам вызов записан как отдельная инструкция.

AST · строки 146–148

```
147 Вызывает m_adapter->serialize(os)
```

<a id="sym-714123"></a>

## cv::make_rmat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/rmat.hpp, строка 155 · function

```
RMat cv::make_rmat(Ts &&...args)
```

AST · строки 155–155

```
155 Возвращает { std::make_shared<T>(std::forward<Ts>(args)...) }
```

<a id="sym-714124"></a>

## cv::gapi::detail::getGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 33 · prototype

```
GAPI_EXPORTS cv::GComputation cv::gapi::detail::getGraph(const std::vector<char> & bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-714125"></a>

## cv::gapi::detail::getMetaArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 35 · prototype

```
GAPI_EXPORTS cv::GMetaArgs cv::gapi::detail::getMetaArgs(const std::vector<char> & bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-714126"></a>

## cv::gapi::detail::getRunArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 37 · prototype

```
GAPI_EXPORTS cv::GRunArgs cv::gapi::detail::getRunArgs(const std::vector<char> & bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-714127"></a>

## cv::gapi::detail::getVectorOfStrings

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 39 · prototype

```
GAPI_EXPORTS std::vector<std::string> cv::gapi::detail::getVectorOfStrings(const std::vector<char> & bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-714128"></a>

## cv::gapi::detail::getCompileArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 42 · prototype

```
cv::GCompileArgs cv::gapi::detail::getCompileArgs(const std::vector<char> & bytes)
```

[Разбор связанной реализации](symbols-0715.md#sym-714210)

<a id="sym-714129"></a>

## cv::gapi::detail::getRunArgsWithAdapters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 45 · prototype

```
cv::GRunArgs cv::gapi::detail::getRunArgsWithAdapters(const std::vector<char> & bytes)
```

[Разбор связанной реализации](symbols-0715.md#sym-714211)

<a id="sym-714130"></a>

## cv::gapi::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 54 · prototype

```
GAPI_EXPORTS std::vector<char> cv::gapi::serialize(const cv::GComputation & c)
```

Комментарий исходника

```
@brief Serialize a graph represented by GComputation into an array of bytes.

Check different overloads for more examples.
@param c GComputation to serialize.
@return serialized vector of bytes.
```

<a id="sym-714131"></a>

## cv::gapi::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 59 · prototype

```
GAPI_EXPORTS std::vector<char> cv::gapi::serialize(const cv::GCompileArgs & ca)
```

Комментарий исходника

```
@overload
@param ca GCompileArgs to serialize.
```

<a id="sym-714132"></a>

## cv::gapi::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 64 · prototype

```
GAPI_EXPORTS std::vector<char> cv::gapi::serialize(const cv::GMetaArgs & ma)
```

Комментарий исходника

```
@overload
@param ma GMetaArgs to serialize.
```

<a id="sym-714133"></a>

## cv::gapi::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 69 · prototype

```
GAPI_EXPORTS std::vector<char> cv::gapi::serialize(const cv::GRunArgs & ra)
```

Комментарий исходника

```
@overload
@param ra GRunArgs to serialize.
```

<a id="sym-714134"></a>

## cv::gapi::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 74 · prototype

```
GAPI_EXPORTS std::vector<char> cv::gapi::serialize(const std::vector<std::string> & vs)
```

Комментарий исходника

```
@overload
@param vs std::vector<std::string> to serialize.
```

<a id="sym-714135"></a>

## cv::gapi::deserialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 80 · prototype

```
T cv::gapi::deserialize(const std::vector<char> & bytes)
```

Комментарий исходника

```
@private
```

<a id="sym-714136"></a>

## cv::gapi::deserialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 89 · function

```
cv::GComputation cv::gapi::deserialize(const std::vector<char> & bytes)
```

Возвращает результат detail::getGraph с аргументами bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–91

```
90 Возвращает detail::getGraph(bytes)
```

<a id="sym-714137"></a>

## cv::gapi::deserialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 100 · function

```
cv::GMetaArgs cv::gapi::deserialize(const std::vector<char> & bytes)
```

Возвращает результат detail::getMetaArgs с аргументами bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–102

```
101 Возвращает detail::getMetaArgs(bytes)
```

<a id="sym-714138"></a>

## cv::gapi::deserialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 111 · function

```
cv::GRunArgs cv::gapi::deserialize(const std::vector<char> & bytes)
```

Возвращает результат detail::getRunArgs с аргументами bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–113

```
112 Возвращает detail::getRunArgs(bytes)
```

<a id="sym-714139"></a>

## cv::gapi::deserialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 122 · function

```
std::vector<std::string> cv::gapi::deserialize(const std::vector<char> & bytes)
```

Возвращает результат detail::getVectorOfStrings с аргументами bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–124

```
123 Возвращает detail::getVectorOfStrings(bytes)
```

<a id="sym-714140"></a>

## cv::gapi::deserialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 138 · function

```
std::enable_if<std::is_same<T,GCompileArgs>::value,GCompileArgs>::type cv::gapi::deserialize(const std::vector<char> & bytes)
```

AST · строки 138–140

```
139 Возвращает detail::getCompileArgs<Types...>(bytes)
```

<a id="sym-714141"></a>

## cv::gapi::deserialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 153 · function

```
std::enable_if<std::is_same<T,GRunArgs>::value,GRunArgs>::type cv::gapi::deserialize(const std::vector<char> & bytes)
```

AST · строки 153–155

```
154 Возвращает detail::getRunArgsWithAdapters<AtLeastOneAdapterT, AdapterTypes...>(bytes)
```

<a id="sym-714142"></a>

## cv::gapi::s11n::IOStream::~IOStream

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 174 · prototype

```
cv::gapi::s11n::IOStream::~IOStream()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714143"></a>

## cv::gapi::s11n::IOStream::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 176 · prototype

```
IOStream & cv::gapi::s11n::IOStream::operator <<(bool)
```

Явное объявление · строки 176–176

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714144"></a>

## cv::gapi::s11n::IOStream::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 177 · prototype

```
IOStream & cv::gapi::s11n::IOStream::operator <<(char)
```

Явное объявление · строки 177–177

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714145"></a>

## cv::gapi::s11n::IOStream::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 178 · prototype

```
IOStream & cv::gapi::s11n::IOStream::operator <<(unsigned char)
```

Явное объявление · строки 178–178

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714146"></a>

## cv::gapi::s11n::IOStream::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 179 · prototype

```
IOStream & cv::gapi::s11n::IOStream::operator <<(short)
```

Явное объявление · строки 179–179

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714147"></a>

## cv::gapi::s11n::IOStream::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 180 · prototype

```
IOStream & cv::gapi::s11n::IOStream::operator <<(unsigned short)
```

Явное объявление · строки 180–180

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714148"></a>

## cv::gapi::s11n::IOStream::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 181 · prototype

```
IOStream & cv::gapi::s11n::IOStream::operator <<(int)
```

Явное объявление · строки 181–181

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714149"></a>

## cv::gapi::s11n::IOStream::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 182 · prototype

```
IOStream & cv::gapi::s11n::IOStream::operator <<(uint32_t)
```

Явное объявление · строки 182–182

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714150"></a>

## cv::gapi::s11n::IOStream::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 183 · prototype

```
IOStream & cv::gapi::s11n::IOStream::operator <<(uint64_t)
```

Явное объявление · строки 183–183

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714151"></a>

## cv::gapi::s11n::IOStream::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 184 · prototype

```
IOStream & cv::gapi::s11n::IOStream::operator <<(float)
```

Явное объявление · строки 184–184

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714152"></a>

## cv::gapi::s11n::IOStream::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 185 · prototype

```
IOStream & cv::gapi::s11n::IOStream::operator <<(double)
```

Явное объявление · строки 185–185

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714153"></a>

## cv::gapi::s11n::IOStream::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 186 · prototype

```
IOStream & cv::gapi::s11n::IOStream::operator <<(const std::string &)
```

Явное объявление · строки 186–186

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714154"></a>

## cv::gapi::s11n::IIStream::~IIStream

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 200 · prototype

```
cv::gapi::s11n::IIStream::~IIStream()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714155"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 201 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(bool &)
```

Явное объявление · строки 201–201

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714156"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 202 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(std::vector<bool>::reference)
```

Явное объявление · строки 202–202

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714157"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 203 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(char &)
```

Явное объявление · строки 203–203

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714158"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 204 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(unsigned char &)
```

Явное объявление · строки 204–204

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714159"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 205 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(short &)
```

Явное объявление · строки 205–205

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714160"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 206 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(unsigned short &)
```

Явное объявление · строки 206–206

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714161"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 207 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(int &)
```

Явное объявление · строки 207–207

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714162"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 208 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(float &)
```

Явное объявление · строки 208–208

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714163"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 209 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(double &)
```

Явное объявление · строки 209–209

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714164"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 210 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(uint32_t &)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714165"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 211 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(uint64_t &)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714166"></a>

## cv::gapi::s11n::IIStream::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 212 · prototype

```
IIStream & cv::gapi::s11n::IIStream::operator >>(std::string &)
```

Явное объявление · строки 212–212

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-714167"></a>

## cv::gapi::s11n::detail::getInStream

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 216 · prototype

```
GAPI_EXPORTS std::unique_ptr<IIStream> cv::gapi::s11n::detail::getInStream(const std::vector<char> & bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-714168"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 226 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::Point & pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-714169"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 227 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::Point & pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-714170"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 229 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::Point2f & pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-714171"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 230 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::Point2f & pt)
```

Реализация для этой записи пока не установлена.

<a id="sym-714172"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 232 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::Size & sz)
```

Реализация для этой записи пока не установлена.

<a id="sym-714173"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 233 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::Size & sz)
```

Реализация для этой записи пока не установлена.

<a id="sym-714174"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 235 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::Rect & rc)
```

Реализация для этой записи пока не установлена.

<a id="sym-714175"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 236 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::Rect & rc)
```

Реализация для этой записи пока не установлена.

<a id="sym-714176"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 238 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::Scalar & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-714177"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 239 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::Scalar & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-714178"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 241 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-714179"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 242 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::Mat & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-714180"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 246 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::UMat & um)
```

Реализация для этой записи пока не установлена.

<a id="sym-714181"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 247 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::UMat & um)
```

Реализация для этой записи пока не установлена.

<a id="sym-714182"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 250 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::RMat & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-714183"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 251 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::RMat & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-714184"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 253 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::gapi::wip::IStreamSource::Ptr & issptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714185"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 254 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::gapi::wip::IStreamSource::Ptr & issptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714186"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 256 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::detail::VectorRef & vr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714187"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 257 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::detail::VectorRef & vr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714188"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 259 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::detail::OpaqueRef & opr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714189"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 260 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::detail::OpaqueRef & opr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714190"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 263 · prototype

```
GAPI_EXPORTS IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::MediaFrame & mf)
```

Комментарий исходника

```
@private -- Exclude this function from OpenCV documentation
```

<a id="sym-714191"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 265 · prototype

```
GAPI_EXPORTS IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::MediaFrame & mf)
```

Комментарий исходника

```
@private -- Exclude this function from OpenCV documentation
```

<a id="sym-714192"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 269 · function

```
IOStream & cv::gapi::s11n::operator <<(IOStream & os,const std::map<K,V> & m)
```

Границы Ctags · строки 269–274

```
270 Объявляет — const uint32_t sz = static_cast<uint32_t>(m.size());
271 Операция — os << sz
272 Перебор — for (const auto& it : m)
272   Операция — os << it.first << it.second
273 Возвращает os
```

<a id="sym-714193"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 276 · function

```
IIStream & cv::gapi::s11n::operator >>(IIStream & is,std::map<K,V> & m)
```

Границы Ctags · строки 276–287

```
277 Вызывает m.clear()
278 Объявляет — uint32_t sz = 0u;
279 Операция — is >> sz
280 Цикл — for (std::size_t i = 0; i < sz; ++i)
281   Объявляет — K k{};
282   Объявляет — V v{};
283   Операция — is >> k >> v
284   Записывает в m[k] значение v
286 Возвращает is
```

<a id="sym-714194"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 290 · function

```
IOStream & cv::gapi::s11n::operator <<(IOStream & os,const std::unordered_map<K,V> & m)
```

Границы Ctags · строки 290–295

```
291 Объявляет — const uint32_t sz = static_cast<uint32_t>(m.size());
292 Операция — os << sz
293 Перебор — for (auto &&it : m)
293   Операция — os << it.first << it.second
294 Возвращает os
```

<a id="sym-714195"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 297 · function

```
IIStream & cv::gapi::s11n::operator >>(IIStream & is,std::unordered_map<K,V> & m)
```

Границы Ctags · строки 297–308

```
298 Вызывает m.clear()
299 Объявляет — uint32_t sz = 0u;
300 Операция — is >> sz
301 Цикл — for (std::size_t i = 0; i < sz; ++i)
302   Объявляет — K k{};
303   Объявляет — V v{};
304   Операция — is >> k >> v
305   Записывает в m[k] значение v
307 Возвращает is
```

<a id="sym-714196"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 311 · function

```
IOStream & cv::gapi::s11n::operator <<(IOStream & os,const std::vector<T> & ts)
```

Границы Ctags · строки 311–316

```
312 Объявляет — const uint32_t sz = static_cast<uint32_t>(ts.size());
313 Операция — os << sz
314 Перебор — for (auto &&v : ts)
314   Операция — os << v
315 Возвращает os
```

<a id="sym-714197"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 318 · function

```
IIStream & cv::gapi::s11n::operator >>(IIStream & is,std::vector<T> & ts)
```

Границы Ctags · строки 318–329

```
319 Объявляет — uint32_t sz = 0u;
320 Операция — is >> sz
321 Если (sz == 0u)
322   Вызывает ts.clear()
324 Иначе
325   Вызывает ts.resize(sz)
326   Цикл — for (std::size_t i = 0; i < sz; ++i)
326     Операция — is >> ts[i]
328 Возвращает is
```

<a id="sym-714198"></a>

## cv::gapi::s11n::detail::put_v

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 334 · function

```
IOStream & cv::gapi::s11n::detail::put_v(IOStream &,const V &,std::size_t)
```

Передаёт управление GAPI_Assert с аргументами false && "variant>>: requested index is invalid". Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 334–336

```
335 Вызывает GAPI_Assert(false && "variant>>: requested index is invalid")
```

<a id="sym-714199"></a>

## cv::gapi::s11n::detail::put_v

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 339 · function

```
IOStream & cv::gapi::s11n::detail::put_v(IOStream & os,const V & v,std::size_t x)
```

Границы Ctags · строки 339–343

```
340 Возвращает (x == 0u) ? os << cv::util::get<X>(v) : put_v<V, Xs...>(os, v, x-1)
```

<a id="sym-714200"></a>

## cv::gapi::s11n::detail::get_v

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 346 · function

```
IIStream & cv::gapi::s11n::detail::get_v(IIStream &,V &,std::size_t,std::size_t)
```

Передаёт управление GAPI_Assert с аргументами false && "variant<<: requested index is invalid". Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 346–348

```
347 Вызывает GAPI_Assert(false && "variant<<: requested index is invalid")
```

<a id="sym-714201"></a>

## cv::gapi::s11n::detail::get_v

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 351 · function

```
IIStream & cv::gapi::s11n::detail::get_v(IIStream & is,V & v,std::size_t i,std::size_t gi)
```

Границы Ctags · строки 351–358

```
352 Если (i == gi)
353   Объявляет — X x{};
354   Операция — is >> x
355   Записывает в v значение V{std::move(x)}
356   Возвращает is
357 Иначе
357   Возвращает get_v<V, Xs...>(is, v, i+1, gi)
```

<a id="sym-714202"></a>

## cv::gapi::s11n::operator <<

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 363 · function

```
IOStream & cv::gapi::s11n::operator <<(IOStream & os,const cv::util::variant<Ts...> & v)
```

Границы Ctags · строки 363–366

```
364 Операция — os << static_cast<uint32_t>(v.index())
365 Возвращает detail::put_v<cv::util::variant<Ts...>, Ts...>(os, v, v.index())
```

<a id="sym-714203"></a>

## cv::gapi::s11n::operator >>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 369 · function

```
IIStream & cv::gapi::s11n::operator >>(IIStream & is,cv::util::variant<Ts...> & v)
```

Границы Ctags · строки 369–374

```
370 Объявляет — int idx = -1;
371 Операция — is >> idx
372 Вызывает GAPI_Assert(idx >= 0 && idx < (int)sizeof...(Ts))
373 Возвращает detail::get_v<cv::util::variant<Ts...>, Ts...>(is, v, 0u, idx)
```

<a id="sym-714204"></a>

## cv::gapi::s11n::getRunArgByIdx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 379 · function

```
void cv::gapi::s11n::getRunArgByIdx(IIStream & is,cv::util::variant<Ts...> & v,uint32_t idx)
```

AST · строки 379–381

```
380 Записывает в is значение detail::get_v<cv::util::variant<Ts...>, Ts...>(is, v, 0u, idx)
```

<a id="sym-714205"></a>

## cv::gapi::detail::try_deserialize_comparg::exec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 396 · function

```
cv::util::optional<GCompileArg> cv::gapi::detail::try_deserialize_comparg::exec(const std::string & tag,cv::gapi::s11n::IIStream & is)
```

AST · строки 396–405

```
397 Если (tag == cv::detail::CompileArgTag<T>::tag())
398   Операция — static_assert(cv::gapi::s11n::detail::has_S11N_spec<T>::value, "cv::gapi::deserialize<GCompileArgs, Types...> expects Types to have S11N " "specializations with deserialization callbacks!");
401   Возвращает cv::util::optional<GCompileArg>( GCompileArg { cv::gapi::s11n::detail::S11N<T>::deserialize(is) })
404 Возвращает try_deserialize_comparg<std::tuple<Types...>>::exec(tag, is)
```

<a id="sym-714206"></a>

## cv::gapi::detail::deserialize_arg_with_adapter::exec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 413 · function

```
GRunArg cv::gapi::detail::deserialize_arg_with_adapter::exec(cv::gapi::s11n::IIStream & is)
```

AST · строки 413–417

```
414 Объявляет — std::unique_ptr<TA> ptr(new TA);
415 Вызывает ptr->deserialize(is)
416 Возвращает GRunArg { RA(std::move(ptr)) }
```

<a id="sym-714207"></a>

## cv::gapi::detail::deserialize_arg_with_adapter::exec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 422 · function

```
GRunArg cv::gapi::detail::deserialize_arg_with_adapter::exec(cv::gapi::s11n::IIStream &)
```

AST · строки 422–426

```
423 Вызывает GAPI_Assert(false && "No suitable adapter class found during RMat/MediaFrame deserialization. " "Please, make sure you've passed them in cv::gapi::deserialize() template")
425 Возвращает GRunArg{}
```

<a id="sym-714208"></a>

## cv::gapi::detail::deserialize_runarg::exec

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 431 · function

```
GRunArg cv::gapi::detail::deserialize_runarg::exec(cv::gapi::s11n::IIStream & is,uint32_t idx)
```

AST · строки 431–445

```
432 Если (idx == GRunArg::index_of<RMat>())
434   Операция — using TA = typename cv::util::find_adapter_impl<RMat::IAdapter, Types...>::type;
435   Возвращает deserialize_arg_with_adapter<RMat, TA>::exec(is)
436 Иначе
436   Если (idx == GRunArg::index_of<MediaFrame>())
438     Операция — using TA = typename cv::util::find_adapter_impl<MediaFrame::IAdapter, Types...>::type;
439     Возвращает deserialize_arg_with_adapter<MediaFrame, TA>::exec(is)
440   Иначе
441     Объявляет — GRunArg arg;
442     Вызывает getRunArgByIdx(is, arg, idx)
443     Возвращает arg
```

<a id="sym-714209"></a>

## cv::gapi::detail::tryDeserializeCompArg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 449 · function

```
cv::util::optional<GCompileArg> cv::gapi::detail::tryDeserializeCompArg(const std::string & tag,const std::vector<char> & sArg)
```

AST · строки 449–453

```
451 Объявляет — std::unique_ptr<cv::gapi::s11n::IIStream> pArgIs = cv::gapi::s11n::detail::getInStream(sArg);
452 Возвращает try_deserialize_comparg<std::tuple<Types...>>::exec(tag, *pArgIs)
```

<a id="sym-714210"></a>

## cv::gapi::detail::getCompileArgs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 456 · function

```
cv::GCompileArgs cv::gapi::detail::getCompileArgs(const std::vector<char> & sArgs)
```

AST · строки 456–481

```
457 Объявляет — cv::GCompileArgs args;
459 Объявляет — std::unique_ptr<cv::gapi::s11n::IIStream> pIs = cv::gapi::s11n::detail::getInStream(sArgs);
460 Объявляет — cv::gapi::s11n::IIStream& is = *pIs;
462 Объявляет — uint32_t sz = 0;
463 Операция — is >> sz
464 Цикл — for (uint32_t i = 0; i < sz; ++i)
465   Объявляет — std::string tag;
466   Операция — is >> tag
468   Объявляет — std::vector<char> sArg;
469   Операция — is >> sArg
471   Объявляет — cv::util::optional<GCompileArg> dArg = cv::gapi::detail::tryDeserializeCompArg<Types...>(tag, sArg);
474   Если (dArg.has_value())
476     Вызывает args.push_back(dArg.value())
480 Возвращает args
```

<a id="sym-714211"></a>

## cv::gapi::detail::getRunArgsWithAdapters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n.hpp, строка 484 · function

```
cv::GRunArgs cv::gapi::detail::getRunArgsWithAdapters(const std::vector<char> & bytes)
```

AST · строки 484–498

```
485 Объявляет — std::unique_ptr<cv::gapi::s11n::IIStream> pIs = cv::gapi::s11n::detail::getInStream(bytes);
486 Объявляет — cv::gapi::s11n::IIStream& is = *pIs;
487 Объявляет — cv::GRunArgs args;
489 Объявляет — uint32_t sz = 0;
490 Операция — is >> sz
491 Цикл — for (uint32_t i = 0; i < sz; ++i)
492   Объявляет — uint32_t idx = 0;
493   Операция — is >> idx
494   Вызывает args.push_back(cv::gapi::detail::deserialize_runarg<AdapterTypes...>::exec(is, idx))
497 Возвращает args
```

<a id="sym-714212"></a>

## cv::gapi::s11n::detail::S11N::serialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n/base.hpp, строка 54 · function

```
void cv::gapi::s11n::detail::S11N::serialize(IOStream &,const T &)
```

Передаёт управление GAPI_Assert с аргументами false && "No serialization routine is provided!". Сам вызов записан как отдельная инструкция.

AST · строки 54–56

```
55 Вызывает GAPI_Assert(false && "No serialization routine is provided!")
```

<a id="sym-714213"></a>

## cv::gapi::s11n::detail::S11N::deserialize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/s11n/base.hpp, строка 63 · function

```
T cv::gapi::s11n::detail::S11N::deserialize(IIStream &)
```

Передаёт управление GAPI_Assert с аргументами false && "No deserialization routine is provided!". Сам вызов записан как отдельная инструкция.

AST · строки 63–65

```
64 Вызывает GAPI_Assert(false && "No deserialization routine is provided!")
```

<a id="sym-714214"></a>

## cv::gapi::calib3d::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/stereo.hpp, строка 49 · function

```
GMatDesc cv::gapi::calib3d::outMeta(const GMatDesc & left,const GMatDesc & right,const StereoOutputFormat of)
```

AST · строки 49–67

```
50 Вызывает GAPI_Assert(left.chan == 1)
51 Вызывает GAPI_Assert(left.depth == CV_8U)
53 Вызывает GAPI_Assert(right.chan == 1)
54 Вызывает GAPI_Assert(right.depth == CV_8U)
56 Выбор ветви — switch(of)
57   Ветка StereoOutputFormat::DEPTH_FLOAT16
58     Возвращает left.withDepth(CV_16FC1)
59   Ветка StereoOutputFormat::DEPTH_FLOAT32
60     Возвращает left.withDepth(CV_32FC1)
61   Ветка StereoOutputFormat::DISPARITY_FIXED16_11_5
62   Ветка StereoOutputFormat::DISPARITY_FIXED16_12_4
63     Возвращает left.withDepth(CV_16SC1)
64   Ветка default
65     Вызывает GAPI_Assert(false && "Unknown output format!")
```

<a id="sym-714215"></a>

## cv::gapi::stereo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/stereo.hpp, строка 79 · prototype

```
GAPI_EXPORTS GMat cv::gapi::stereo(const GMat & left,const GMat & right,const StereoOutputFormat of=StereoOutputFormat::DEPTH_FLOAT32)
```

Комментарий исходника

```
@brief Computes disparity/depth map for the specified stereo-pair.
The function computes disparity or depth map depending on passed StereoOutputFormat argument.

@param left 8-bit single-channel left image of @ref CV_8UC1 type.
@param right 8-bit single-channel right image of @ref CV_8UC1 type.
@param of enum to specified output kind: depth or disparity and corresponding type
```

<a id="sym-714216"></a>

## cv::gapi::wip::GCaptureSource::GCaptureSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/cap.hpp, строка 50 · function

```
cv::gapi::wip::GCaptureSource::GCaptureSource(int id)
```

AST · строки 50–50

```
50 Инициализирует — : cap(id)
50 Вызывает prep()
```

<a id="sym-714217"></a>

## cv::gapi::wip::GCaptureSource::GCaptureSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/cap.hpp, строка 51 · function

```
cv::gapi::wip::GCaptureSource::GCaptureSource(const std::string & path)
```

AST · строки 51–51

```
51 Инициализирует — : cap(path)
51 Вызывает prep()
```

<a id="sym-714218"></a>

## cv::gapi::wip::GCaptureSource::prep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/cap.hpp, строка 62 · function

```
void cv::gapi::wip::GCaptureSource::prep()
```

AST · строки 62–77

```
66 Вызывает GAPI_Assert(first.empty())
67 Объявляет — cv::Mat tmp;
68 Если (!cap.read(tmp))
70   Вызывает GAPI_Assert(false && "Couldn't grab the very first frame")
76 Записывает в first значение tmp.clone()
```

<a id="sym-714219"></a>

## cv::gapi::wip::GCaptureSource::pull

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/cap.hpp, строка 79 · function

```
bool cv::gapi::wip::GCaptureSource::pull(cv::gapi::wip::Data & data)
```

AST · строки 79–107

```
81 Если (!first_pulled)
83   Вызывает GAPI_Assert(!first.empty())
84   Записывает в first_pulled значение true
85   Записывает в data значение first
87 Иначе
89   Если (!cap.isOpened())
89     Возвращает false
91   Объявляет — cv::Mat frame;
92   Если (!cap.read(frame))
95     Возвращает false
98   Записывает в data значение frame.clone()
101 Объявляет — const auto now = std::chrono::system_clock::now();
102 Объявляет — const auto dur = std::chrono::duration_cast<std::chrono::microseconds> (now.time_since_epoch());
104 Записывает в data.meta[cv::gapi::streaming::meta_tag::timestamp] значение int64_t{dur.count()}
105 Записывает в data.meta[cv::gapi::streaming::meta_tag::seq_id] значение int64_t{counter++}
106 Возвращает true
```

<a id="sym-714220"></a>

## cv::gapi::wip::GCaptureSource::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/cap.hpp, строка 109 · function

```
GMetaArg cv::gapi::wip::GCaptureSource::descr_of() const
```

AST · строки 109–113

```
111 Вызывает GAPI_Assert(!first.empty())
112 Возвращает cv::GMetaArg{cv::descr_of(first)}
```

<a id="sym-714221"></a>

## cv::gapi::wip::make_capture_src

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/cap.hpp, строка 117 · function

```
GAPI_EXPORTS_W cv::Ptr<IStreamSource> cv::gapi::wip::make_capture_src(const std::string & path)
```

AST · строки 117–120

```
119 Возвращает make_src<GCaptureSource>(path)
```

<a id="sym-714222"></a>

## cv::gapi::streaming::detail::GDesync::id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/desync.hpp, строка 25 · function

```
const char * cv::gapi::streaming::detail::GDesync::id()
```

AST · строки 25–27

```
26 Возвращает "org.opencv.streaming.desync"
```

<a id="sym-714223"></a>

## cv::gapi::streaming::detail::GDesync::yield

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/desync.hpp, строка 35 · function

```
std::tuple<R...> cv::gapi::streaming::detail::GDesync::yield(cv::GCall & call,cv::detail::Seq<IIs...>)
```

AST · строки 35–37

```
36 Возвращает std::make_tuple(cv::detail::Yield<R>::yield(call, IIs)...)
```

<a id="sym-714224"></a>

## cv::gapi::streaming::detail::desync

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/desync.hpp, строка 41 · function

```
G cv::gapi::streaming::detail::desync(const G & g)
```

AST · строки 41–53

```
42 Объявляет — cv::GKernel k{ GDesync::id() // kernel id , "" // kernel tag , [](const GMetaArgs &a, const GArgs &) {return a;} // outMeta callback , {cv::detail::GTypeTraits<G>::shape} // output Shape , {cv::detail::GTypeTraits<G>::op_kind} // input data kinds , {cv::detail::GObtainCtor<G>::get()} // output template ctors };
50 Объявляет — cv::GCall call(std::move(k));
51 Вызывает call.pass(g)
52 Возвращает std::get<0>(GDesync::yield<G>(call, cv::detail::MkSeq<1>::type()))
```

<a id="sym-714225"></a>

## cv::gapi::streaming::detail::desync::__anon247ea03b0102

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/desync.hpp, строка 45 · function

```
cv::gapi::streaming::detail::desync::__anon247ea03b0102()
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает a
```

<a id="sym-714226"></a>

## cv::gapi::streaming::detail::desync::__anon247ea03b0202

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/desync.hpp, строка 46 · function

```
cv::gapi::streaming::detail::desync::__anon247ea03b0202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-714226)

<a id="sym-714227"></a>

## cv::gapi::streaming::detail::desync::__anon247ea03b0302

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/desync.hpp, строка 47 · function

```
cv::gapi::streaming::detail::desync::__anon247ea03b0302()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-714227)

<a id="sym-714228"></a>

## cv::gapi::streaming::detail::desync::__anon247ea03b0402

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/desync.hpp, строка 48 · function

```
cv::gapi::streaming::detail::desync::__anon247ea03b0402()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-714228)

<a id="sym-714229"></a>

## cv::gapi::streaming::desync

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/desync.hpp, строка 78 · prototype

```
GAPI_EXPORTS GMat cv::gapi::streaming::desync(const GMat & g)
```

Комментарий исходника

```
@brief Starts a desynchronized branch in the graph.

This operation takes a single G-API data object and returns a
graph-level "duplicate" of this object.

Operations which use this data object can be desynchronized
from the rest of the graph.

This operation has no effect when a GComputation is compiled with
regular cv::GComputation::compile(), since cv::GCompiled objects
always produce their full output vectors.

This operation only makes sense when a GComputation is compiled in
straming mode with cv::GComputation::compileStreaming(). If this
operation is used and there are desynchronized outputs, the user
should use a special version of cv::GStreamingCompiled::pull()
which produces an array of cv::util::optional<> objects.

@note This feature is highly experimental now and is currently
limited to a single GMat/GFrame argument only.
```

<a id="sym-714230"></a>

## cv::gapi::streaming::desync

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/desync.hpp, строка 79 · prototype

```
GAPI_EXPORTS GFrame cv::gapi::streaming::desync(const GFrame & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-714231"></a>

## cv::gapi::streaming::kernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/format.hpp, строка 16 · prototype

```
GAPI_EXPORTS cv::gapi::GKernelPackage cv::gapi::streaming::kernels()
```

Реализация для этой записи пока не установлена.

<a id="sym-714232"></a>

## cv::gapi::streaming::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/format.hpp, строка 20 · function

```
GMatDesc cv::gapi::streaming::outMeta(const GFrameDesc & in)
```

AST · строки 20–20

```
20 Возвращает GMatDesc{CV_8U, 3, in.size}
```

<a id="sym-714233"></a>

## cv::gapi::streaming::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/format.hpp, строка 24 · function

```
GMatDesc cv::gapi::streaming::outMeta(const GFrameDesc & frameDesc)
```

AST · строки 24–26

```
25 Возвращает GMatDesc { CV_8U, 1, frameDesc.size , false }
```

<a id="sym-714234"></a>

## cv::gapi::streaming::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/format.hpp, строка 30 · function

```
GMatDesc cv::gapi::streaming::outMeta(const GFrameDesc & frameDesc)
```

AST · строки 30–33

```
31 Возвращает GMatDesc { CV_8U, 2, cv::Size(frameDesc.size.width / 2, frameDesc.size.height / 2), false }
```

<a id="sym-714235"></a>

## cv::gapi::streaming::BGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/format.hpp, строка 43 · prototype

```
GAPI_EXPORTS cv::GMat cv::gapi::streaming::BGR(const cv::GFrame & in)
```

Комментарий исходника

```
@brief Gets bgr plane from input frame

@note Function textual ID is "org.opencv.streaming.BGR"

@param in Input frame
@return Image in BGR format
```

<a id="sym-714236"></a>

## cv::gapi::streaming::Y

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/format.hpp, строка 53 · prototype

```
GAPI_EXPORTS GMat cv::gapi::streaming::Y(const cv::GFrame & frame)
```

Комментарий исходника

```
@brief Extracts Y plane from media frame.

Output image is 8-bit 1-channel image of @ref CV_8UC1.

@note Function textual ID is "org.opencv.streaming.Y"

@param frame input media frame.
```

<a id="sym-714237"></a>

## cv::gapi::streaming::UV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/format.hpp, строка 63 · prototype

```
GAPI_EXPORTS GMat cv::gapi::streaming::UV(const cv::GFrame & frame)
```

Комментарий исходника

```
@brief Extracts UV plane from media frame.

Output image is 8-bit 2-channel image of @ref CV_8UC2.

@note Function textual ID is "org.opencv.streaming.UV"

@param frame input media frame.
```

<a id="sym-714238"></a>

## cv::gapi::copy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/format.hpp, строка 77 · prototype

```
GAPI_EXPORTS_W GMat cv::gapi::copy(const GMat & in)
```

Комментарий исходника

```
@brief Makes a copy of the input image. Note that this copy may be not real
(no actual data copied). Use this function to maintain graph contracts,
e.g when graph's input needs to be passed directly to output, like in Streaming mode.

@note Function textual ID is "org.opencv.streaming.copy"

@param in Input image
@return Copy of the input
```

<a id="sym-714239"></a>

## cv::gapi::copy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/format.hpp, строка 88 · prototype

```
GAPI_EXPORTS GFrame cv::gapi::copy(const GFrame & in)
```

Комментарий исходника

```
@brief Makes a copy of the input frame. Note that this copy may be not real
(no actual data copied). Use this function to maintain graph contracts,
e.g when graph's input needs to be passed directly to output, like in Streaming mode.

@note Function textual ID is "org.opencv.streaming.copy"

@param in Input frame
@return Copy of the input
```

<a id="sym-714240"></a>

## cv::gapi::wip::gst::GStreamerPipeline::GStreamerPipeline

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/gstreamer/gstreamerpipeline.hpp, строка 27 · prototype

```
cv::gapi::wip::gst::GStreamerPipeline::GStreamerPipeline(const std::string & pipeline)
```

Реализация для этой записи пока не установлена.

<a id="sym-714241"></a>

## cv::gapi::wip::gst::GStreamerPipeline::getStreamingSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/gstreamer/gstreamerpipeline.hpp, строка 28 · prototype

```
IStreamSource::Ptr cv::gapi::wip::gst::GStreamerPipeline::getStreamingSource(const std::string & appsinkName,const GStreamerSource::OutputType outputType=GStreamerSource::OutputType::MAT)
```

Реализация для этой записи пока не установлена.

<a id="sym-714242"></a>

## cv::gapi::wip::gst::GStreamerPipeline::~GStreamerPipeline

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/gstreamer/gstreamerpipeline.hpp, строка 31 · prototype

```
cv::gapi::wip::gst::GStreamerPipeline::~GStreamerPipeline()
```

Реализация для этой записи пока не установлена.

<a id="sym-714243"></a>

## cv::gapi::wip::gst::GStreamerPipeline::GStreamerPipeline

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/gstreamer/gstreamerpipeline.hpp, строка 34 · prototype

```
cv::gapi::wip::gst::GStreamerPipeline::GStreamerPipeline(std::unique_ptr<Priv> priv)
```

Реализация для этой записи пока не установлена.

<a id="sym-714244"></a>

## cv::gapi::wip::gst::GStreamerSource::GStreamerSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/gstreamer/gstreamersource.hpp, строка 63 · prototype

```
cv::gapi::wip::gst::GStreamerSource::GStreamerSource(const std::string & pipeline,const GStreamerSource::OutputType outputType=GStreamerSource::OutputType::MAT)
```

Реализация для этой записи пока не установлена.

<a id="sym-714245"></a>

## cv::gapi::wip::gst::GStreamerSource::GStreamerSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/gstreamer/gstreamersource.hpp, строка 66 · prototype

```
cv::gapi::wip::gst::GStreamerSource::GStreamerSource(std::shared_ptr<GStreamerPipelineFacade> pipeline,const std::string & appsinkName,const GStreamerSource::OutputType outputType=GStreamerSource::OutputType::MAT)
```

Реализация для этой записи пока не установлена.

<a id="sym-714246"></a>

## cv::gapi::wip::gst::GStreamerSource::pull

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/gstreamer/gstreamersource.hpp, строка 71 · prototype

```
bool cv::gapi::wip::gst::GStreamerSource::pull(cv::gapi::wip::Data & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-714247"></a>

## cv::gapi::wip::gst::GStreamerSource::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/gstreamer/gstreamersource.hpp, строка 72 · prototype

```
GMetaArg cv::gapi::wip::gst::GStreamerSource::descr_of() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714248"></a>

## cv::gapi::wip::gst::GStreamerSource::GStreamerSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/gstreamer/gstreamersource.hpp, строка 76 · prototype

```
cv::gapi::wip::gst::GStreamerSource::GStreamerSource(std::unique_ptr<Priv> priv)
```

Реализация для этой записи пока не установлена.

<a id="sym-714249"></a>

## cv::gapi::streaming::detail::GMeta::id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/meta.hpp, строка 28 · function

```
const char * cv::gapi::streaming::detail::GMeta::id()
```

AST · строки 28–30

```
29 Возвращает "org.opencv.streaming.meta"
```

<a id="sym-714250"></a>

## cv::gapi::streaming::detail::GMeta::yield

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/meta.hpp, строка 33 · function

```
std::tuple<R...> cv::gapi::streaming::detail::GMeta::yield(cv::GCall & call,cv::detail::Seq<IIs...>)
```

AST · строки 33–35

```
34 Возвращает std::make_tuple(cv::detail::Yield<R>::yield(call, IIs)...)
```

<a id="sym-714251"></a>

## cv::gapi::streaming::detail::GMeta::getOutMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/meta.hpp, строка 37 · function

```
GMetaArgs cv::gapi::streaming::detail::GMeta::getOutMeta(const GMetaArgs & args,const GArgs &)
```

AST · строки 37–39

```
38 Возвращает args
```

<a id="sym-714252"></a>

## cv::gapi::streaming::meta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/meta.hpp, строка 44 · function

```
cv::GOpaque<T> cv::gapi::streaming::meta(G g,const std::string & tag)
```

AST · строки 44–57

```
45 Операция — using O = cv::GOpaque<T>;
46 Объявляет — cv::GKernel k{ detail::GMeta::id() // kernel id , tag // kernel tag. Use meta tag here , &detail::GMeta::getOutMeta // outMeta callback , {cv::detail::GTypeTraits<O>::shape} // output Shape , {cv::detail::GTypeTraits<G>::op_kind} // input data kinds , {cv::detail::GObtainCtor<O>::get()} // output template ctors };
54 Объявляет — cv::GCall call(std::move(k));
55 Вызывает call.pass(g)
56 Возвращает std::get<0>(detail::GMeta::yield<O>(call, cv::detail::MkSeq<1>::type()))
```

<a id="sym-714253"></a>

## cv::gapi::streaming::timestamp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/meta.hpp, строка 60 · function

```
cv::GOpaque<int64_t> cv::gapi::streaming::timestamp(G g)
```

AST · строки 60–62

```
61 Возвращает meta<int64_t>(g, meta_tag::timestamp)
```

<a id="sym-714254"></a>

## cv::gapi::streaming::seq_id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/meta.hpp, строка 65 · function

```
cv::GOpaque<int64_t> cv::gapi::streaming::seq_id(G g)
```

AST · строки 65–67

```
66 Возвращает meta<int64_t>(g, meta_tag::seq_id)
```

<a id="sym-714255"></a>

## cv::gapi::streaming::seqNo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/meta.hpp, строка 70 · function

```
cv::GOpaque<int64_t> cv::gapi::streaming::seqNo(G g)
```

Возвращает результат seq_id с аргументами g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает seq_id(g)
```

<a id="sym-714256"></a>

## cv::gapi::wip::onevpl::CfgParam::frames_pool_size_name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 63 · function

```
const char * cv::gapi::wip::onevpl::CfgParam::frames_pool_size_name()
```

AST · строки 63–63

```
63 Возвращает "frames_pool_size"
```

<a id="sym-714257"></a>

## cv::gapi::wip::onevpl::CfgParam::create_frames_pool_size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 64 · prototype

```
CfgParam cv::gapi::wip::onevpl::CfgParam::create_frames_pool_size(size_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-714258"></a>

## cv::gapi::wip::onevpl::CfgParam::acceleration_mode_name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 82 · function

```
const char * cv::gapi::wip::onevpl::CfgParam::acceleration_mode_name()
```

AST · строки 82–82

```
82 Возвращает "mfxImplDescription.AccelerationMode"
```

<a id="sym-714259"></a>

## cv::gapi::wip::onevpl::CfgParam::create_acceleration_mode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 83 · prototype

```
CfgParam cv::gapi::wip::onevpl::CfgParam::create_acceleration_mode(uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-714260"></a>

## cv::gapi::wip::onevpl::CfgParam::create_acceleration_mode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 84 · prototype

```
CfgParam cv::gapi::wip::onevpl::CfgParam::create_acceleration_mode(const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-714261"></a>

## cv::gapi::wip::onevpl::CfgParam::decoder_id_name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 105 · function

```
const char * cv::gapi::wip::onevpl::CfgParam::decoder_id_name()
```

AST · строки 105–105

```
105 Возвращает "mfxImplDescription.mfxDecoderDescription.decoder.CodecID"
```

<a id="sym-714262"></a>

## cv::gapi::wip::onevpl::CfgParam::create_decoder_id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 106 · prototype

```
CfgParam cv::gapi::wip::onevpl::CfgParam::create_decoder_id(uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-714263"></a>

## cv::gapi::wip::onevpl::CfgParam::create_decoder_id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 107 · prototype

```
CfgParam cv::gapi::wip::onevpl::CfgParam::create_decoder_id(const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-714264"></a>

## cv::gapi::wip::onevpl::CfgParam::implementation_name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 109 · function

```
const char * cv::gapi::wip::onevpl::CfgParam::implementation_name()
```

AST · строки 109–109

```
109 Возвращает "mfxImplDescription.Impl"
```

<a id="sym-714265"></a>

## cv::gapi::wip::onevpl::CfgParam::create_implementation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 110 · prototype

```
CfgParam cv::gapi::wip::onevpl::CfgParam::create_implementation(uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-714266"></a>

## cv::gapi::wip::onevpl::CfgParam::create_implementation

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 111 · prototype

```
CfgParam cv::gapi::wip::onevpl::CfgParam::create_implementation(const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-714267"></a>

## cv::gapi::wip::onevpl::CfgParam::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 122 · function

```
CfgParam cv::gapi::wip::onevpl::CfgParam::create(const std::string & name,ValueType && value,bool is_major=true)
```

AST · строки 122–125

```
123 Объявляет — CfgParam param(name, CfgParam::value_t(std::forward<ValueType>(value)), is_major);
124 Возвращает param
```

<a id="sym-714268"></a>

## cv::gapi::wip::onevpl::CfgParam::get_name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 129 · prototype

```
const name_t & cv::gapi::wip::onevpl::CfgParam::get_name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714269"></a>

## cv::gapi::wip::onevpl::CfgParam::get_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 130 · prototype

```
const value_t & cv::gapi::wip::onevpl::CfgParam::get_value() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714270"></a>

## cv::gapi::wip::onevpl::CfgParam::is_major

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 131 · prototype

```
bool cv::gapi::wip::onevpl::CfgParam::is_major() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714271"></a>

## cv::gapi::wip::onevpl::CfgParam::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 132 · prototype

```
bool cv::gapi::wip::onevpl::CfgParam::operator ==(const CfgParam & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-714272"></a>

## cv::gapi::wip::onevpl::CfgParam::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 133 · prototype

```
bool cv::gapi::wip::onevpl::CfgParam::operator <(const CfgParam & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-714273"></a>

## cv::gapi::wip::onevpl::CfgParam::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 134 · prototype

```
bool cv::gapi::wip::onevpl::CfgParam::operator !=(const CfgParam & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-714274"></a>

## cv::gapi::wip::onevpl::CfgParam::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 136 · prototype

```
CfgParam & cv::gapi::wip::onevpl::CfgParam::operator =(const CfgParam & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-714275"></a>

## cv::gapi::wip::onevpl::CfgParam::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 137 · prototype

```
CfgParam & cv::gapi::wip::onevpl::CfgParam::operator =(CfgParam && src)
```

Реализация для этой записи пока не установлена.

<a id="sym-714276"></a>

## cv::gapi::wip::onevpl::CfgParam::CfgParam

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 138 · prototype

```
cv::gapi::wip::onevpl::CfgParam::CfgParam(const CfgParam & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-714277"></a>

## cv::gapi::wip::onevpl::CfgParam::CfgParam

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 139 · prototype

```
cv::gapi::wip::onevpl::CfgParam::CfgParam(CfgParam && src)
```

Вхождение вызова · строки 139–139

```
139 В теле другой функции вызывается CfgParam(CfgParam&& src). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-714278"></a>

## cv::gapi::wip::onevpl::CfgParam::~CfgParam

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 140 · prototype

```
cv::gapi::wip::onevpl::CfgParam::~CfgParam()
```

Реализация для этой записи пока не установлена.

<a id="sym-714279"></a>

## cv::gapi::wip::onevpl::CfgParam::CfgParam

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/cfg_params.hpp, строка 142 · prototype

```
cv::gapi::wip::onevpl::CfgParam::CfgParam(const std::string & param_name,value_t && param_value,bool is_major_param)
```

Вхождение вызова · строки 142–142

```
142 В теле другой функции вызывается CfgParam(const std::string& param_name, value_t&& param_value, bool is_major_param). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-714280"></a>

## cv::gapi::wip::onevpl::DataProviderException::DataProviderException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 20 · prototype

```
cv::gapi::wip::onevpl::DataProviderException::DataProviderException(const std::string & descr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714281"></a>

## cv::gapi::wip::onevpl::DataProviderException::DataProviderException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 21 · prototype

```
cv::gapi::wip::onevpl::DataProviderException::DataProviderException(std::string && descr)
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается DataProviderException(std::string&& descr). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-714282"></a>

## cv::gapi::wip::onevpl::DataProviderException::~DataProviderException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 23 · prototype

```
cv::gapi::wip::onevpl::DataProviderException::~DataProviderException()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714283"></a>

## cv::gapi::wip::onevpl::DataProviderException::what

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 24 · prototype

```
const char * cv::gapi::wip::onevpl::DataProviderException::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714284"></a>

## cv::gapi::wip::onevpl::DataProviderSystemErrorException::DataProviderSystemErrorException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 30 · prototype

```
cv::gapi::wip::onevpl::DataProviderSystemErrorException::DataProviderSystemErrorException(int error_code,const std::string & desription=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-714285"></a>

## cv::gapi::wip::onevpl::DataProviderSystemErrorException::~DataProviderSystemErrorException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 31 · prototype

```
cv::gapi::wip::onevpl::DataProviderSystemErrorException::~DataProviderSystemErrorException()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714286"></a>

## cv::gapi::wip::onevpl::DataProviderUnsupportedException::DataProviderUnsupportedException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 35 · prototype

```
cv::gapi::wip::onevpl::DataProviderUnsupportedException::DataProviderUnsupportedException(const std::string & description)
```

Реализация для этой записи пока не установлена.

<a id="sym-714287"></a>

## cv::gapi::wip::onevpl::DataProviderUnsupportedException::~DataProviderUnsupportedException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 36 · prototype

```
cv::gapi::wip::onevpl::DataProviderUnsupportedException::~DataProviderUnsupportedException()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714288"></a>

## cv::gapi::wip::onevpl::DataProviderImplementationException::DataProviderImplementationException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 40 · prototype

```
cv::gapi::wip::onevpl::DataProviderImplementationException::DataProviderImplementationException(const std::string & description)
```

Реализация для этой записи пока не установлена.

<a id="sym-714289"></a>

## cv::gapi::wip::onevpl::DataProviderImplementationException::~DataProviderImplementationException

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 41 · prototype

```
cv::gapi::wip::onevpl::DataProviderImplementationException::~DataProviderImplementationException()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714290"></a>

## cv::gapi::wip::onevpl::IDataProvider::~IDataProvider

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 69 · prototype

```
cv::gapi::wip::onevpl::IDataProvider::~IDataProvider()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714291"></a>

## cv::gapi::wip::onevpl::IDataProvider::get_mfx_codec_id

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 75 · prototype

```
mfx_codec_id_type cv::gapi::wip::onevpl::IDataProvider::get_mfx_codec_id() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714292"></a>

## cv::gapi::wip::onevpl::IDataProvider::fetch_bitstream_data

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 89 · prototype

```
bool cv::gapi::wip::onevpl::IDataProvider::fetch_bitstream_data(std::shared_ptr<mfx_bitstream> & in_out_bitsream)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714293"></a>

## cv::gapi::wip::onevpl::IDataProvider::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/data_provider_interface.hpp, строка 98 · prototype

```
bool cv::gapi::wip::onevpl::IDataProvider::empty() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714294"></a>

## cv::gapi::wip::onevpl::to_cstring

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 29 · prototype

```
GAPI_EXPORTS const char * cv::gapi::wip::onevpl::to_cstring(AccelType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-714295"></a>

## cv::gapi::wip::onevpl::Device::~Device

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 36 · prototype

```
cv::gapi::wip::onevpl::Device::~Device()
```

Реализация для этой записи пока не установлена.

<a id="sym-714296"></a>

## cv::gapi::wip::onevpl::Device::get_name

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 37 · prototype

```
const std::string & cv::gapi::wip::onevpl::Device::get_name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714297"></a>

## cv::gapi::wip::onevpl::Device::get_ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 38 · prototype

```
Ptr cv::gapi::wip::onevpl::Device::get_ptr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714298"></a>

## cv::gapi::wip::onevpl::Device::get_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 39 · prototype

```
AccelType cv::gapi::wip::onevpl::Device::get_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714299"></a>

## cv::gapi::wip::onevpl::Device::Device

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 41 · prototype

```
cv::gapi::wip::onevpl::Device::Device(Ptr device_ptr,const std::string & device_name,AccelType device_type)
```

Вхождение вызова · строки 41–42

```
41 В теле другой функции вызывается Device(Ptr device_ptr, const std::string& device_name, AccelType device_type). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-714300"></a>

## cv::gapi::wip::onevpl::Context::~Context

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 53 · prototype

```
cv::gapi::wip::onevpl::Context::~Context()
```

Реализация для этой записи пока не установлена.

<a id="sym-714301"></a>

## cv::gapi::wip::onevpl::Context::get_ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 54 · prototype

```
Ptr cv::gapi::wip::onevpl::Context::get_ptr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714302"></a>

## cv::gapi::wip::onevpl::Context::get_type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 55 · prototype

```
AccelType cv::gapi::wip::onevpl::Context::get_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714303"></a>

## cv::gapi::wip::onevpl::Context::Context

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 57 · prototype

```
cv::gapi::wip::onevpl::Context::Context(Ptr ctx_ptr,AccelType ctx_type)
```

Вхождение вызова · строки 57–57

```
57 В теле другой функции вызывается Context(Ptr ctx_ptr, AccelType ctx_type). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-714304"></a>

## cv::gapi::wip::onevpl::IDeviceSelector::Score::Score

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 73 · prototype

```
cv::gapi::wip::onevpl::IDeviceSelector::Score::Score(Type val)
```

Реализация для этой записи пока не установлена.

<a id="sym-714305"></a>

## cv::gapi::wip::onevpl::IDeviceSelector::Score::~Score

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 74 · prototype

```
cv::gapi::wip::onevpl::IDeviceSelector::Score::~Score()
```

Реализация для этой записи пока не установлена.

<a id="sym-714306"></a>

## cv::gapi::wip::onevpl::IDeviceSelector::Score::operator Type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 76 · prototype

```
cv::gapi::wip::onevpl::IDeviceSelector::Score::operator Type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714307"></a>

## cv::gapi::wip::onevpl::IDeviceSelector::Score::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 77 · prototype

```
Type cv::gapi::wip::onevpl::IDeviceSelector::Score::get() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714308"></a>

## cv::gapi::wip::onevpl::IDeviceSelector::operator <

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 78 · function

```
bool cv::gapi::wip::onevpl::IDeviceSelector::operator <(Score lhs,Score rhs)
```

AST · строки 78–80

```
79 Возвращает lhs.get() < rhs.get()
```

<a id="sym-714309"></a>

## cv::gapi::wip::onevpl::IDeviceSelector::~IDeviceSelector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 88 · prototype

```
cv::gapi::wip::onevpl::IDeviceSelector::~IDeviceSelector()
```

Реализация для этой записи пока не установлена.

<a id="sym-714310"></a>

## cv::gapi::wip::onevpl::IDeviceSelector::select_devices

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 89 · prototype

```
DeviceScoreTable cv::gapi::wip::onevpl::IDeviceSelector::select_devices() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714311"></a>

## cv::gapi::wip::onevpl::IDeviceSelector::select_context

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 90 · prototype

```
DeviceContexts cv::gapi::wip::onevpl::IDeviceSelector::select_context()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714312"></a>

## cv::gapi::wip::onevpl::IDeviceSelector::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/device_selector_interface.hpp, строка 93 · function

```
Entity cv::gapi::wip::onevpl::IDeviceSelector::create(Args &&...args)
```

AST · строки 93–95

```
94 Возвращает Entity(std::forward<Args>(args)...)
```

<a id="sym-714313"></a>

## cv::gapi::wip::onevpl::GSource::GSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/source.hpp, строка 40 · prototype

```
cv::gapi::wip::onevpl::GSource::GSource(const std::string & filePath,const CfgParams & cfg_params=CfgParams{})
```

Реализация для этой записи пока не установлена.

<a id="sym-714314"></a>

## cv::gapi::wip::onevpl::GSource::GSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/source.hpp, строка 43 · prototype

```
cv::gapi::wip::onevpl::GSource::GSource(const std::string & filePath,const CfgParams & cfg_params,const std::string & device_id,void * accel_device_ptr,void * accel_ctx_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714315"></a>

## cv::gapi::wip::onevpl::GSource::GSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/source.hpp, строка 49 · prototype

```
cv::gapi::wip::onevpl::GSource::GSource(const std::string & filePath,const CfgParams & cfg_params,std::shared_ptr<IDeviceSelector> selector)
```

Реализация для этой записи пока не установлена.

<a id="sym-714316"></a>

## cv::gapi::wip::onevpl::GSource::GSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/source.hpp, строка 54 · prototype

```
cv::gapi::wip::onevpl::GSource::GSource(std::shared_ptr<IDataProvider> source,const CfgParams & cfg_params=CfgParams{})
```

Реализация для этой записи пока не установлена.

<a id="sym-714317"></a>

## cv::gapi::wip::onevpl::GSource::GSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/source.hpp, строка 57 · prototype

```
cv::gapi::wip::onevpl::GSource::GSource(std::shared_ptr<IDataProvider> source,const CfgParams & cfg_params,const std::string & device_id,void * accel_device_ptr,void * accel_ctx_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714318"></a>

## cv::gapi::wip::onevpl::GSource::GSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/source.hpp, строка 63 · prototype

```
cv::gapi::wip::onevpl::GSource::GSource(std::shared_ptr<IDataProvider> source,const CfgParams & cfg_params,std::shared_ptr<IDeviceSelector> selector)
```

Реализация для этой записи пока не установлена.

<a id="sym-714319"></a>

## cv::gapi::wip::onevpl::GSource::pull

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/source.hpp, строка 69 · prototype

```
bool cv::gapi::wip::onevpl::GSource::pull(cv::gapi::wip::Data & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-714320"></a>

## cv::gapi::wip::onevpl::GSource::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/source.hpp, строка 70 · prototype

```
GMetaArg cv::gapi::wip::onevpl::GSource::descr_of() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714321"></a>

## cv::gapi::wip::onevpl::GSource::GSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/source.hpp, строка 73 · prototype

```
cv::gapi::wip::onevpl::GSource::GSource(std::unique_ptr<Priv> && impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-714322"></a>

## cv::gapi::wip::make_onevpl_src

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/onevpl/source.hpp, строка 81 · function

```
GAPI_EXPORTS_W cv::Ptr<IStreamSource> cv::gapi::wip::make_onevpl_src(Args &&...args)
```

AST · строки 81–84

```
83 Возвращает make_src<onevpl::GSource>(std::forward<Args>(args)...)
```

<a id="sym-714323"></a>

## cv::gapi::wip::IStreamSource::ptr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/source.hpp, строка 43 · function

```
Ptr cv::gapi::wip::IStreamSource::ptr()
```

Возвращает результат shared_from_this без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает shared_from_this()
```

<a id="sym-714324"></a>

## cv::gapi::wip::IStreamSource::pull

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/source.hpp, строка 44 · prototype

```
bool cv::gapi::wip::IStreamSource::pull(Data & data)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714325"></a>

## cv::gapi::wip::IStreamSource::descr_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/source.hpp, строка 45 · prototype

```
GMetaArg cv::gapi::wip::IStreamSource::descr_of() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714326"></a>

## cv::gapi::wip::IStreamSource::~IStreamSource

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/source.hpp, строка 46 · prototype

```
cv::gapi::wip::IStreamSource::~IStreamSource()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714327"></a>

## cv::gapi::wip::make_src

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/source.hpp, строка 50 · function

```
IStreamSource::Ptr cv::gapi::wip::make_src(Args &&...args)
```

AST · строки 50–56

```
52 Операция — static_assert(std::is_base_of<IStreamSource, T>::value, "T must implement the cv::gapi::IStreamSource interface!");
54 Объявляет — auto src_ptr = std::make_shared<T>(std::forward<Args>(args)...);
55 Возвращает src_ptr->ptr()
```

<a id="sym-714328"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/streaming/sync.hpp, строка 24 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 24–24

```
24 Возвращает "gapi.streaming.sync_policy"
```

<a id="sym-714329"></a>

## cv::internal::down_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 29 · function

```
T cv::internal::down_cast(Source operand)
```

AST · строки 29–41

```
31 Ветка препроцессора — #if defined(__GXX_RTTI) || defined(_CPPRTTI)
32   Возвращает dynamic_cast<T>(operand)
33   Ветка препроцессора — #else
34     Ветка препроцессора — #ifdef __GNUC__
35       Операция — #warning used static cast instead of dynamic because RTTI is disabled
36       Ветка препроцессора — #else
37         Операция — #pragma message("WARNING: used static cast instead of dynamic because RTTI is disabled")
39     Возвращает static_cast<T>(operand)
```

<a id="sym-714330"></a>

## cv::util::bad_any_cast::what

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 49 · function

```
const char * cv::util::bad_any_cast::what() const
```

AST · строки 49–52

```
51 Возвращает "Bad any cast"
```

<a id="sym-714331"></a>

## cv::util::any::holder::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 64 · prototype

```
holder_ptr cv::util::any::holder::clone()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714332"></a>

## cv::util::any::holder::~holder

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 65 · prototype

```
cv::util::any::holder::~holder()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714333"></a>

## cv::util::any::holder_impl::holder_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 73 · function

```
cv::util::any::holder_impl::holder_impl(arg_t && a)
```

AST · строки 73–73

```
73 Инициализирует — : v(std::forward<arg_t>(a))
73 Пустое тело функции.
```

<a id="sym-714334"></a>

## cv::util::any::holder_impl::clone

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 74 · function

```
holder_ptr cv::util::any::holder_impl::clone()
```

AST · строки 74–74

```
74 Возвращает holder_ptr(new holder_impl (v))
```

<a id="sym-714335"></a>

## cv::util::any::any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 80 · function

```
cv::util::any::any(value_t && arg)
```

AST · строки 80–80

```
80 Инициализирует — : hldr(new holder_impl<typename std::decay<value_t>::type>( std::forward<value_t>(arg)))
80 Пустое тело функции.
```

<a id="sym-714336"></a>

## cv::util::any::any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 82 · function

```
cv::util::any::any(any const & src)
```

AST · строки 82–82

```
82 Инициализирует — : hldr( src.hldr ? src.hldr->clone() : nullptr)
82 Пустое тело функции.
```

<a id="sym-714337"></a>

## cv::util::any::any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 84 · function

```
cv::util::any::any(any & src)
```

AST · строки 84–84

```
84 Инициализирует — : any (const_cast<any const&>(src))
84 Пустое тело функции.
```

<a id="sym-714338"></a>

## cv::util::any::any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 86 · prototype

```
cv::util::any::any()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714339"></a>

## cv::util::any::any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 87 · prototype

```
cv::util::any::any(any &&)
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714340"></a>

## cv::util::any::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 89 · prototype

```
any & cv::util::any::operator =(any &&)
```

Явное объявление · строки 89–89

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-714341"></a>

## cv::util::any::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 91 · function

```
any & cv::util::any::operator =(any const & src)
```

Границы Ctags · строки 91–96

```
93 Объявляет — any copy(src);
94 Вызывает swap(*this, copy)
95 Возвращает *this
```

<a id="sym-714342"></a>

## cv::util::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 110 · function

```
void cv::util::swap(any & lhs,any & rhs)
```

Передаёт управление swap с аргументами lhs.hldr, rhs.hldr. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает swap(lhs.hldr, rhs.hldr)
```

<a id="sym-714343"></a>

## cv::util::any_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 118 · function

```
value_t * cv::util::any_cast(any * operand)
```

AST · строки 118–125

```
120 Объявляет — auto casted = internal::down_cast<any::holder_impl<typename std::decay<value_t>::type> *>(operand->hldr.get());
121 Если (casted)
122   Возвращает & (casted->v)
124 Возвращает nullptr
```

<a id="sym-714344"></a>

## cv::util::any_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 128 · function

```
const value_t * cv::util::any_cast(const any * operand)
```

AST · строки 128–135

```
130 Объявляет — auto casted = internal::down_cast<any::holder_impl<typename std::decay<value_t>::type> *>(operand->hldr.get());
131 Если (casted)
132   Возвращает & (casted->v)
134 Возвращает nullptr
```

<a id="sym-714345"></a>

## cv::util::any_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 138 · function

```
value_t & cv::util::any_cast(any & operand)
```

Границы Ctags · строки 138–147

```
140 Объявляет — auto ptr = any_cast<value_t>(&operand);
141 Если (ptr)
143   Возвращает *ptr
146 Вызывает throw_error(bad_any_cast())
```

<a id="sym-714346"></a>

## cv::util::any_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 151 · function

```
const value_t & cv::util::any_cast(const any & operand)
```

Границы Ctags · строки 151–160

```
153 Объявляет — auto ptr = any_cast<value_t>(&operand);
154 Если (ptr)
156   Возвращает *ptr
159 Вызывает throw_error(bad_any_cast())
```

<a id="sym-714347"></a>

## cv::util::unsafe_any_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 163 · function

```
value_t & cv::util::unsafe_any_cast(any & operand)
```

Границы Ctags · строки 163–170

```
165 Ветка препроцессора — #ifdef DEBUG
166   Возвращает any_cast<value_t>(operand)
167   Ветка препроцессора — #else
168     Возвращает static_cast<any::holder_impl<typename std::decay<value_t>::type> *>(operand.hldr.get())->v
```

<a id="sym-714348"></a>

## cv::util::unsafe_any_cast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/any.hpp, строка 173 · function

```
const value_t & cv::util::unsafe_any_cast(const any & operand)
```

Границы Ctags · строки 173–180

```
175 Ветка препроцессора — #ifdef DEBUG
176   Возвращает any_cast<value_t>(operand)
177   Ветка препроцессора — #else
178     Возвращает static_cast<any::holder_impl<typename std::decay<value_t>::type> *>(operand.hldr.get())->v
```

<a id="sym-714349"></a>

## cv::util::suppress_unused_warning

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/compiler_hints.hpp, строка 15 · function

```
void cv::util::suppress_unused_warning(const T &)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-714350"></a>

## cv::util::copy_through_move_t::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/copy_through_move.hpp, строка 20 · function

```
const T & cv::util::copy_through_move_t::get() const
```

Границы Ctags · строки 20–20

```
20 Возвращает value
```

<a id="sym-714351"></a>

## cv::util::copy_through_move_t::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/copy_through_move.hpp, строка 21 · function

```
T & cv::util::copy_through_move_t::get()
```

Границы Ctags · строки 21–21

```
21 Возвращает value
```

<a id="sym-714352"></a>

## cv::util::copy_through_move_t::copy_through_move_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/copy_through_move.hpp, строка 22 · function

```
cv::util::copy_through_move_t::copy_through_move_t(T && g)
```

AST · строки 22–22

```
22 Инициализирует — : value(std::move(g))
22 Пустое тело функции.
```

<a id="sym-714353"></a>

## cv::util::copy_through_move_t::copy_through_move_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/copy_through_move.hpp, строка 23 · prototype

```
cv::util::copy_through_move_t::copy_through_move_t(copy_through_move_t &&)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714354"></a>

## cv::util::copy_through_move_t::copy_through_move_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/copy_through_move.hpp, строка 24 · function

```
cv::util::copy_through_move_t::copy_through_move_t(copy_through_move_t const & lhs)
```

AST · строки 24–24

```
24 Инициализирует — : copy_through_move_t(std::move(const_cast<copy_through_move_t&>(lhs)))
24 Пустое тело функции.
```

<a id="sym-714355"></a>

## cv::util::copy_through_move

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/copy_through_move.hpp, строка 28 · function

```
copy_through_move_t<util::decay_t<T>> cv::util::copy_through_move(T && t)
```

AST · строки 28–30

```
29 Возвращает std::forward<T>(t)
```

<a id="sym-714356"></a>

## cv::util::bad_optional_access::what

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 21 · function

```
const char * cv::util::bad_optional_access::what() const
```

AST · строки 21–24

```
23 Возвращает "Bad optional access"
```

<a id="sym-714357"></a>

## cv::util::optional::optional

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 36 · function

```
cv::util::optional::optional()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-714358"></a>

## cv::util::optional::optional

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 37 · prototype

```
cv::util::optional::optional(const optional &)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-714359"></a>

## cv::util::optional::optional

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 38 · prototype

```
cv::util::optional::optional(T &&)
```

[Разбор связанной реализации](symbols-0715.md#sym-714376)

<a id="sym-714360"></a>

## cv::util::optional::optional

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 39 · prototype

```
cv::util::optional::optional(const T &)
```

[Разбор связанной реализации](symbols-0715.md#sym-714377)

<a id="sym-714361"></a>

## cv::util::optional::optional

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 40 · prototype

```
cv::util::optional::optional(optional &&)
```

[Разбор связанной реализации](symbols-0715.md#sym-714378)

<a id="sym-714362"></a>

## cv::util::optional::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 49 · prototype

```
optional & cv::util::optional::operator =(const optional &)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-714363"></a>

## cv::util::optional::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 50 · prototype

```
optional & cv::util::optional::operator =(optional &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-714364"></a>

## cv::util::optional::operator ->

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 53 · prototype

```
T * cv::util::optional::operator ->()
```

[Разбор связанной реализации](symbols-0715.md#sym-714380)

Комментарий исходника

```
Observers
```

<a id="sym-714365"></a>

## cv::util::optional::operator ->

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 54 · prototype

```
const T * cv::util::optional::operator ->() const
```

[Разбор связанной реализации](symbols-0715.md#sym-714381)

<a id="sym-714366"></a>

## cv::util::optional::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 55 · prototype

```
T & cv::util::optional::operator *()
```

[Разбор связанной реализации](symbols-0715.md#sym-714382)

<a id="sym-714367"></a>

## cv::util::optional::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 56 · prototype

```
const T & cv::util::optional::operator *() const
```

[Разбор связанной реализации](symbols-0715.md#sym-714383)

<a id="sym-714368"></a>

## cv::util::optional::operator bool

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 59 · prototype

```
cv::util::optional::operator bool() const
```

[Разбор связанной реализации](symbols-0715.md#sym-714384)

<a id="sym-714369"></a>

## cv::util::optional::has_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 60 · prototype

```
bool cv::util::optional::has_value() const
```

[Разбор связанной реализации](symbols-0715.md#sym-714385)

<a id="sym-714370"></a>

## cv::util::optional::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 62 · prototype

```
T & cv::util::optional::value()
```

[Разбор связанной реализации](symbols-0715.md#sym-714386)

<a id="sym-714371"></a>

## cv::util::optional::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 63 · prototype

```
const T & cv::util::optional::value() const
```

[Разбор связанной реализации](symbols-0715.md#sym-714387)

<a id="sym-714372"></a>

## cv::util::optional::value_or

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 67 · prototype

```
T cv::util::optional::value_or(U && default_value) const
```

[Разбор связанной реализации](symbols-0715.md#sym-714388)

<a id="sym-714373"></a>

## cv::util::optional::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 69 · prototype

```
void cv::util::optional::swap(optional & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-714374"></a>

## cv::util::optional::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 70 · prototype

```
void cv::util::optional::reset()
```

[Разбор связанной реализации](symbols-0715.md#sym-714390)

<a id="sym-714375"></a>

## cv::util::make_optional

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 81 · prototype

```
optional<typename std::decay<T>::type> cv::util::make_optional(T && value)
```

[Разбор связанной реализации](symbols-0715.md#sym-714391)

<a id="sym-714376"></a>

## cv::util::optional::optional

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 86 · function

```
cv::util::optional::optional(T && v)
```

AST · строки 86–89

```
87 Инициализирует — : m_holder(std::move(v))
88 Пустое тело функции.
```

<a id="sym-714377"></a>

## cv::util::optional::optional

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 91 · function

```
cv::util::optional::optional(const T & v)
```

AST · строки 91–94

```
92 Инициализирует — : m_holder(v)
93 Пустое тело функции.
```

<a id="sym-714378"></a>

## cv::util::optional::optional

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 96 · function

```
cv::util::optional::optional(optional && rhs)
```

AST · строки 96–100

```
97 Инициализирует — : m_holder(std::move(rhs.m_holder))
99 Вызывает rhs.reset()
```

<a id="sym-714379"></a>

## cv::util::optional::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 102 · function

```
optional<T> & cv::util::optional::operator =(optional && rhs)
```

Границы Ctags · строки 102–107

```
104 Записывает в m_holder значение std::move(rhs.m_holder)
105 Вызывает rhs.reset()
106 Возвращает *this
```

<a id="sym-714380"></a>

## cv::util::optional::operator ->

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 109 · function

```
T * cv::util::optional::operator ->()
```

AST · строки 109–112

```
111 Возвращает & *(*this)
```

<a id="sym-714381"></a>

## cv::util::optional::operator ->

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 114 · function

```
const T * cv::util::optional::operator ->() const
```

AST · строки 114–117

```
116 Возвращает & *(*this)
```

<a id="sym-714382"></a>

## cv::util::optional::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 119 · function

```
T & cv::util::optional::operator *()
```

Возвращает результат this->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 119–122

```
121 Возвращает this->value()
```

<a id="sym-714383"></a>

## cv::util::optional::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 124 · function

```
const T & cv::util::optional::operator *() const
```

Возвращает результат this->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–127

```
126 Возвращает this->value()
```

<a id="sym-714384"></a>

## cv::util::optional::operator bool

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 129 · function

```
cv::util::optional::operator bool() const
```

Возвращает результат this->has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 129–132

```
131 Возвращает this->has_value()
```

<a id="sym-714385"></a>

## cv::util::optional::has_value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 134 · function

```
bool cv::util::optional::has_value() const
```

AST · строки 134–137

```
136 Возвращает util::holds_alternative<T>(m_holder)
```

<a id="sym-714386"></a>

## cv::util::optional::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 139 · function

```
T & cv::util::optional::value()
```

Границы Ctags · строки 139–144

```
141 Если (!this->has_value())
142   Вызывает throw_error(bad_optional_access())
143 Возвращает util::get<T>(m_holder)
```

<a id="sym-714387"></a>

## cv::util::optional::value

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 146 · function

```
const T & cv::util::optional::value() const
```

Границы Ctags · строки 146–151

```
148 Если (!this->has_value())
149   Вызывает throw_error(bad_optional_access())
150 Возвращает util::get<T>(m_holder)
```

<a id="sym-714388"></a>

## cv::util::optional::value_or

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 154 · function

```
T cv::util::optional::value_or(U && default_value) const
```

AST · строки 154–157

```
156 Возвращает (this->has_value() ? this->value() : T(default_value))
```

<a id="sym-714389"></a>

## cv::util::optional::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 159 · function

```
void cv::util::optional::swap(optional<T> & other)
```

Передаёт управление m_holder.swap с аргументами other.m_holder. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает m_holder.swap(other.m_holder)
```

<a id="sym-714390"></a>

## cv::util::optional::reset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 164 · function

```
void cv::util::optional::reset()
```

AST · строки 164–168

```
166 Если (this->has_value())
167   Записывает в m_holder значение nothing{}
```

<a id="sym-714391"></a>

## cv::util::make_optional

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/optional.hpp, строка 171 · function

```
optional<typename std::decay<T>::type> cv::util::make_optional(T && value)
```

AST · строки 171–174

```
173 Возвращает optional<typename std::decay<T>::type>(std::forward<T>(value))
```

<a id="sym-714392"></a>

## cv::util::throw_error

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/throw.hpp, строка 23 · function

```
void cv::util::throw_error(ExceptionType && e)
```

AST · строки 23–32

```
25 Ветка препроцессора — #if defined(__EXCEPTIONS) || defined(_CPPUNWIND)
26   Выбрасывает исключение — throw std::forward<ExceptionType>(e);
27   Ветка препроцессора — #else
28     Вызывает fprintf(stderr, "An exception thrown! %s\n" , e.what())
29     Вызывает fflush(stderr)
30     Вызывает abort()
```

<a id="sym-714393"></a>

## cv::detail::tuple_wrap_helper::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/util.hpp, строка 110 · function

```
type cv::detail::tuple_wrap_helper::get(T && obj)
```

AST · строки 110–110

```
110 Возвращает std::make_tuple(std::move(obj))
```

<a id="sym-714394"></a>

## cv::detail::tuple_wrap_helper::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/util.hpp, строка 117 · function

```
type cv::detail::tuple_wrap_helper::get(std::tuple<Objs...> && objs)
```

AST · строки 117–117

```
117 Возвращает std::forward<std::tuple<Objs...>>(objs)
```

<a id="sym-714395"></a>

## cv::util::overload_lamba_set::overload_lamba_set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/util.hpp, строка 136 · function

```
cv::util::overload_lamba_set::overload_lamba_set(L1 && lambda)
```

AST · строки 136–136

```
136 Инициализирует — : L1(std::move(lambda))
136 Пустое тело функции.
```

<a id="sym-714396"></a>

## cv::util::overload_lamba_set::overload_lamba_set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/util.hpp, строка 137 · function

```
cv::util::overload_lamba_set::overload_lamba_set(const L1 & lambda)
```

AST · строки 137–137

```
137 Инициализирует — : L1(lambda)
137 Пустое тело функции.
```

<a id="sym-714397"></a>

## cv::util::overload_lamba_set::overload_lamba_set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/util.hpp, строка 146 · function

```
cv::util::overload_lamba_set::overload_lamba_set(L1 && lambda1,L &&...lambdas)
```

AST · строки 146–148

```
146 Инициализирует — : L1(std::move(lambda1)), base_type(std::forward<L>(lambdas)...)
148 Пустое тело функции.
```

<a id="sym-714398"></a>

## cv::util::overload_lamba_set::overload_lamba_set

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/util.hpp, строка 150 · function

```
cv::util::overload_lamba_set::overload_lamba_set(const L1 & lambda1,L &&...lambdas)
```

AST · строки 150–152

```
150 Инициализирует — : L1(lambda1), base_type(std::forward<L>(lambdas)...)
152 Пустое тело функции.
```

<a id="sym-714399"></a>

## cv::util::overload_lambdas

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/util.hpp, строка 159 · function

```
overload_lamba_set<L...> cv::util::overload_lambdas(L &&...lambdas)
```

AST · строки 159–162

```
161 Возвращает overload_lamba_set<L...>(std::forward<L>(lambdas)...)
```

<a id="sym-714400"></a>

## cv::util::bad_variant_access::what

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 57 · function

```
const char * cv::util::bad_variant_access::what() const
```

AST · строки 57–60

```
59 Возвращает "Bad variant access"
```

<a id="sym-714401"></a>

## cv::util::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 65 · function

```
bool cv::util::operator ==(const util::monostate &,const util::monostate &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–68

```
67 Возвращает true
```

<a id="sym-714402"></a>

## cv::util::variant::cctr_h::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 79 · function

```
void cv::util::variant::cctr_h::help(Memory memory,const Memory from)
```

AST · строки 79–81

```
80 Операция — new (memory) T(*reinterpret_cast<const T*>(from))
```

<a id="sym-714403"></a>

## cv::util::variant::mctr_h::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 85 · function

```
void cv::util::variant::mctr_h::help(Memory memory,void * pval)
```

AST · строки 85–87

```
86 Операция — new (memory) T(std::move(*reinterpret_cast<T*>(pval)))
```

<a id="sym-714404"></a>

## cv::util::variant::cnvrt_ctor_h::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 92 · function

```
void cv::util::variant::cnvrt_ctor_h::help(Memory memory,void * from)
```

AST · строки 92–95

```
93 Объявляет — using util::decay_t;
94 Операция — new (memory) decay_t<T>(std::forward<T>(*reinterpret_cast<decay_t<T>*>(from)))
```

<a id="sym-714405"></a>

## cv::util::variant::copy_h::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 99 · function

```
void cv::util::variant::copy_h::help(Memory to,const Memory from)
```

AST · строки 99–101

```
100 Записывает в *reinterpret_cast<T*>(to) значение *reinterpret_cast<const T*>(from)
```

<a id="sym-714406"></a>

## cv::util::variant::move_h::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 105 · function

```
void cv::util::variant::move_h::help(Memory to,Memory from)
```

AST · строки 105–107

```
106 Записывает в *reinterpret_cast<T*>(to) значение std::move(*reinterpret_cast<T*>(from))
```

<a id="sym-714407"></a>

## cv::util::variant::cnvrt_assign_h::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 112 · function

```
void cv::util::variant::cnvrt_assign_h::help(Memory to,void * from)
```

AST · строки 112–115

```
113 Объявляет — using util::decay_t;
114 Записывает в *reinterpret_cast<decay_t<T>*>(to) значение std::forward<T>(*reinterpret_cast<decay_t<T>*>(from))
```

<a id="sym-714408"></a>

## cv::util::variant::swap_h::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 119 · function

```
void cv::util::variant::swap_h::help(Memory to,Memory from)
```

AST · строки 119–121

```
120 Вызывает std::swap(*reinterpret_cast<T*>(to), *reinterpret_cast<T*>(from))
```

<a id="sym-714409"></a>

## cv::util::variant::dtor_h::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 125 · function

```
void cv::util::variant::dtor_h::help(Memory memory)
```

AST · строки 125–128

```
126 Операция — (void) memory
127 Вызывает reinterpret_cast<T*>(memory)->~T()
```

<a id="sym-714410"></a>

## cv::util::variant::equal_h::help

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 132 · function

```
bool cv::util::variant::equal_h::help(const Memory lhs,const Memory rhs)
```

AST · строки 132–136

```
133 Объявляет — const T& t_lhs = *reinterpret_cast<const T*>(lhs);
134 Объявляет — const T& t_rhs = *reinterpret_cast<const T*>(rhs);
135 Возвращает t_lhs == t_rhs
```

<a id="sym-714411"></a>

## cv::util::variant::cctrs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 152 · function

```
std::array<CCtr,sizeof...(Ts)> cv::util::variant::cctrs()
```

AST · строки 152–152

```
152 Возвращает {{(&cctr_h<Ts>::help)...}}
```

<a id="sym-714412"></a>

## cv::util::variant::mctrs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 153 · function

```
std::array<MCtr,sizeof...(Ts)> cv::util::variant::mctrs()
```

AST · строки 153–153

```
153 Возвращает {{(&mctr_h<Ts>::help)...}}
```

<a id="sym-714413"></a>

## cv::util::variant::cpyrs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 154 · function

```
std::array<Copy,sizeof...(Ts)> cv::util::variant::cpyrs()
```

AST · строки 154–154

```
154 Возвращает {{(&copy_h<Ts>::help)...}}
```

<a id="sym-714414"></a>

## cv::util::variant::mvers

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 155 · function

```
std::array<Move,sizeof...(Ts)> cv::util::variant::mvers()
```

AST · строки 155–155

```
155 Возвращает {{(&move_h<Ts>::help)...}}
```

<a id="sym-714415"></a>

## cv::util::variant::swprs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 156 · function

```
std::array<Swap,sizeof...(Ts)> cv::util::variant::swprs()
```

AST · строки 156–156

```
156 Возвращает {{(&swap_h<Ts>::help)...}}
```

<a id="sym-714416"></a>

## cv::util::variant::dtors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 157 · function

```
std::array<Dtor,sizeof...(Ts)> cv::util::variant::dtors()
```

AST · строки 157–157

```
157 Возвращает {{(&dtor_h<Ts>::help)...}}
```

<a id="sym-714417"></a>

## cv::util::variant::cnvrt_assgnrs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 167 · function

```
std::array<cnvrt_assgn_t,sizeof...(Ts)> cv::util::variant::cnvrt_assgnrs()
```

AST · строки 167–169

```
168 Возвращает {{(&cnvrt_assign_h<conditional_ref_t<is_lvalue_arg,Ts>>::help)...}}
```

<a id="sym-714418"></a>

## cv::util::variant::cnvrt_ctors

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 172 · function

```
std::array<cnvrt_ctor_t,sizeof...(Ts)> cv::util::variant::cnvrt_ctors()
```

AST · строки 172–174

```
173 Возвращает {{(&cnvrt_ctor_h<conditional_ref_t<is_lvalue_arg,Ts>>::help)...}}
```

<a id="sym-714419"></a>

## cv::util::variant::variant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 190 · prototype

```
cv::util::variant::variant()
```

[Разбор связанной реализации](symbols-0715.md#sym-714440)

Комментарий исходника

```
Constructors
```

<a id="sym-714420"></a>

## cv::util::variant::variant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 191 · prototype

```
cv::util::variant::variant(const variant & other)
```

[Разбор связанной реализации](symbols-0715.md#sym-714441)

<a id="sym-714421"></a>

## cv::util::variant::variant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 192 · prototype

```
cv::util::variant::variant(variant && other)
```

[Разбор связанной реализации](symbols-0715.md#sym-714442)

<a id="sym-714422"></a>

## cv::util::variant::variant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 200 · prototype

```
cv::util::variant::variant(T && t)
```

[Разбор связанной реализации](symbols-0715.md#sym-714443)

<a id="sym-714423"></a>

## cv::util::variant::~variant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 205 · prototype

```
cv::util::variant::~variant()
```

[Разбор связанной реализации](symbols-0715.md#sym-714444)

Комментарий исходника

```
Destructor
```

<a id="sym-714424"></a>

## cv::util::variant::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 208 · prototype

```
variant & cv::util::variant::operator =(const variant & rhs)
```

Комментарий исходника

```
Assignment
```

<a id="sym-714425"></a>

## cv::util::variant::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 209 · prototype

```
variant & cv::util::variant::operator =(variant && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-714426"></a>

## cv::util::variant::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 216 · prototype

```
variant & cv::util::variant::operator =(T && t)
```

Реализация для этой записи пока не установлена.

<a id="sym-714427"></a>

## cv::util::variant::index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 219 · prototype

```
std::size_t cv::util::variant::index() const
```

Комментарий исходника

```
Observers
```

<a id="sym-714428"></a>

## cv::util::variant::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 224 · prototype

```
void cv::util::variant::swap(variant & rhs)
```

Комментарий исходника

```
Modifiers
FIXME: emplace()
```

<a id="sym-714429"></a>

## cv::util::variant::index_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 227 · prototype

```
std::size_t cv::util::variant::index_of()
```

[Разбор связанной реализации](symbols-0715.md#sym-714450)

Комментарий исходника

```
Non-C++17x!
```

<a id="sym-714430"></a>

## cv::util::get_if

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 232 · prototype

```
T * cv::util::get_if(util::variant<Types...> * v)
```

[Разбор связанной реализации](symbols-0715.md#sym-714451)

Комментарий исходника

```
FIMXE: visit
```

<a id="sym-714431"></a>

## cv::util::get_if

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 235 · prototype

```
const T * cv::util::get_if(const util::variant<Types...> * v)
```

[Разбор связанной реализации](symbols-0715.md#sym-714452)

<a id="sym-714432"></a>

## cv::util::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 238 · prototype

```
T & cv::util::get(util::variant<Types...> & v)
```

[Разбор связанной реализации](symbols-0715.md#sym-714453)

<a id="sym-714433"></a>

## cv::util::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 241 · prototype

```
const T & cv::util::get(const util::variant<Types...> & v)
```

[Разбор связанной реализации](symbols-0715.md#sym-714454)

<a id="sym-714434"></a>

## cv::util::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 244 · prototype

```
util::type_list_element<Index,Types...>::type & cv::util::get(util::variant<Types...> & v)
```

[Разбор связанной реализации](symbols-0715.md#sym-714455)

<a id="sym-714435"></a>

## cv::util::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 247 · prototype

```
const typename util::type_list_element<Index,Types...>::type & cv::util::get(const util::variant<Types...> & v)
```

[Разбор связанной реализации](symbols-0715.md#sym-714456)

<a id="sym-714436"></a>

## cv::util::holds_alternative

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 250 · prototype

```
bool cv::util::holds_alternative(const util::variant<Types...> & v)
```

[Разбор связанной реализации](symbols-0715.md#sym-714457)

<a id="sym-714437"></a>

## cv::util::detail::visitor_return_type_deduction_helper::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 274 · prototype

```
return_type cv::util::detail::visitor_return_type_deduction_helper::operator () (T &&)
```

Комментарий исходника

```
to be used in Lambda return type deduction context only
```

<a id="sym-714438"></a>

## cv::util::static_visitor::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 289 · function

```
return_type cv::util::static_visitor::operator () (std::size_t index,VariantValue && value,Args &&...args)
```

AST · строки 289–295

```
291 Вызывает suppress_unused_warning(index)
292 Возвращает static_cast<Impl*>(this)-> visit( std::forward<VariantValue>(value), std::forward<Args>(args)...)
```

<a id="sym-714439"></a>

## cv::util::static_indexed_visitor::operator () 

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 310 · function

```
return_type cv::util::static_indexed_visitor::operator () (std::size_t Index,VariantValue && value,Args &&...args)
```

AST · строки 310–315

```
312 Возвращает static_cast<Impl*>(this)-> visit(Index, std::forward<VariantValue>(value), std::forward<Args>(args)...)
```

<a id="sym-714440"></a>

## cv::util::variant::variant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 328 · function

```
cv::util::variant::variant()
```

AST · строки 328–332

```
330 Операция — typedef typename std::tuple_element<0, std::tuple<Ts...> >::type TFirst;
331 Операция — new (memory) TFirst()
```

<a id="sym-714441"></a>

## cv::util::variant::variant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 335 · function

```
cv::util::variant::variant(const variant & other)
```

AST · строки 335–339

```
336 Инициализирует — : m_index(other.m_index)
338 Вызывает (cctrs()[m_index])(memory, other.memory)
```

<a id="sym-714442"></a>

## cv::util::variant::variant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 342 · function

```
cv::util::variant::variant(variant && other)
```

AST · строки 342–346

```
343 Инициализирует — : m_index(other.m_index)
345 Вызывает (mctrs()[m_index])(memory, other.memory)
```

<a id="sym-714443"></a>

## cv::util::variant::variant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 350 · function

```
cv::util::variant::variant(T && t)
```

AST · строки 350–355

```
351 Инициализирует — : m_index(util::type_list_index<util::decay_t<T>, Ts...>::value)
353 Объявляет — const constexpr bool is_lvalue_arg = std::is_lvalue_reference<T>::value;
354 Вызывает (cnvrt_ctors<is_lvalue_arg>()[m_index])(memory, const_cast<util::decay_t<T> *>(&t))
```

<a id="sym-714444"></a>

## cv::util::variant::~variant

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 358 · function

```
cv::util::variant::~variant()
```

AST · строки 358–361

```
360 Вызывает (dtors()[m_index])(memory)
```

<a id="sym-714445"></a>

## cv::util::variant::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 364 · function

```
variant<Ts...> & cv::util::variant::operator =(const variant<Ts...> & rhs)
```

Границы Ctags · строки 364–377

```
366 Если (m_index != rhs.m_index)
368   Вызывает (dtors()[ m_index])(memory)
369   Вызывает (cctrs()[rhs.m_index])(memory, rhs.memory)
370   Записывает в m_index значение rhs.m_index
372 Иначе
374   Вызывает (cpyrs()[rhs.m_index])(memory, rhs.memory)
376 Возвращает *this
```

<a id="sym-714446"></a>

## cv::util::variant::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 380 · function

```
variant<Ts...> & cv::util::variant::operator =(variant<Ts...> && rhs)
```

Границы Ctags · строки 380–393

```
382 Если (m_index != rhs.m_index)
384   Вызывает (dtors()[ m_index])(memory)
385   Вызывает (mctrs()[rhs.m_index])(memory, rhs.memory)
386   Записывает в m_index значение rhs.m_index
388 Иначе
390   Вызывает (mvers()[rhs.m_index])(memory, rhs.memory)
392 Возвращает *this
```

<a id="sym-714447"></a>

## cv::util::variant::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 397 · function

```
variant<Ts...> & cv::util::variant::operator =(T && t)
```

Границы Ctags · строки 397–418

```
399 Операция — using decayed_t = util::decay_t<T>;
401 Объявляет — const constexpr std::size_t t_index = util::type_list_index<decayed_t, Ts...>::value;
404 Объявляет — const constexpr bool is_lvalue_arg = std::is_lvalue_reference<T>::value;
406 Если (t_index != m_index)
408   Вызывает (dtors()[m_index])(memory)
409   Вызывает (cnvrt_ctors<is_lvalue_arg>()[t_index])(memory, &t)
410   Записывает в m_index значение t_index
412 Иначе
414   Вызывает (cnvrt_assgnrs<is_lvalue_arg>()[m_index])(memory, &t)
416 Возвращает *this
```

<a id="sym-714448"></a>

## cv::util::util::variant::index

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 421 · function

```
std::size_t cv::util::util::variant::index() const
```

Границы Ctags · строки 421–424

```
423 Возвращает m_index
```

<a id="sym-714449"></a>

## cv::util::variant::swap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 427 · function

```
void cv::util::variant::swap(variant<Ts...> & rhs)
```

AST · строки 427–439

```
429 Если (m_index == rhs.index())
431   Операция — (swprs()[m_index](memory, rhs.memory))
433 Иначе
435   Объявляет — variant<Ts...> tmp(std::move(*this));
436   Записывает в *this значение std::move(rhs)
437   Записывает в rhs значение std::move(tmp)
```

<a id="sym-714450"></a>

## cv::util::variant::index_of

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 443 · function

```
std::size_t cv::util::variant::index_of()
```

AST · строки 443–446

```
445 Возвращает util::type_list_index<T, Ts...>::value
```

<a id="sym-714451"></a>

## cv::util::get_if

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 449 · function

```
T * cv::util::get_if(util::variant<Types...> * v)
```

AST · строки 449–458

```
451 Объявляет — const constexpr std::size_t t_index = util::type_list_index<T, Types...>::value;
454 Если (v && v->index() == t_index)
455   Возвращает (T*)(&v->memory)
457 Возвращает nullptr
```

<a id="sym-714452"></a>

## cv::util::get_if

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 461 · function

```
const T * cv::util::get_if(const util::variant<Types...> * v)
```

AST · строки 461–470

```
463 Объявляет — const constexpr std::size_t t_index = util::type_list_index<T, Types...>::value;
466 Если (v && v->index() == t_index)
467   Возвращает (const T*)(&v->memory)
469 Возвращает nullptr
```

<a id="sym-714453"></a>

## cv::util::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 473 · function

```
T & cv::util::get(util::variant<Types...> & v)
```

Границы Ctags · строки 473–479

```
475 Если (auto* p = get_if<T>(&v))
476   Возвращает *p
477 Иначе
478   Вызывает throw_error(bad_variant_access())
```

<a id="sym-714454"></a>

## cv::util::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 482 · function

```
const T & cv::util::get(const util::variant<Types...> & v)
```

Границы Ctags · строки 482–488

```
484 Если (auto* p = get_if<T>(&v))
485   Возвращает *p
486 Иначе
487   Вызывает throw_error(bad_variant_access())
```

<a id="sym-714455"></a>

## cv::util::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 491 · function

```
util::type_list_element<Index,Types...>::type & cv::util::get(util::variant<Types...> & v)
```

Границы Ctags · строки 491–495

```
493 Операция — using ReturnType = typename util::type_list_element<Index, Types...>::type;
494 Возвращает const_cast<ReturnType&>(get<Index, Types...>(static_cast<const util::variant<Types...> &>(v)))
```

<a id="sym-714456"></a>

## cv::util::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 498 · function

```
const typename util::type_list_element<Index,Types...>::type & cv::util::get(const util::variant<Types...> & v)
```

Границы Ctags · строки 498–504

```
500 Операция — static_assert(Index < sizeof...(Types), "`Index` it out of bound of `util::variant` type list");
502 Операция — using ReturnType = typename util::type_list_element<Index, Types...>::type;
503 Возвращает get<ReturnType>(v)
```

<a id="sym-714457"></a>

## cv::util::holds_alternative

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 507 · function

```
bool cv::util::holds_alternative(const util::variant<Types...> & v)
```

AST · строки 507–510

```
509 Возвращает v.index() == util::variant<Types...>::template index_of<T>()
```

<a id="sym-714458"></a>

## cv::util::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 512 · function

```
bool cv::util::operator ==(const variant<Us...> & lhs,const variant<Us...> & rhs)
```

AST · строки 512–525

```
515 Операция — using V = variant<Us...>;
519 Объявляет — static const std::array<typename V::Equal, sizeof...(Us)> eqs = { {(&V::template equal_h<Us>::help)...} };
522 Если (lhs.index() != rhs.index())
523   Возвращает false
524 Возвращает (eqs[lhs.index()])(lhs.memory, rhs.memory)
```

<a id="sym-714459"></a>

## cv::util::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 527 · function

```
bool cv::util::operator !=(const variant<Us...> & lhs,const variant<Us...> & rhs)
```

AST · строки 527–531

```
530 Возвращает !(lhs == rhs)
```

<a id="sym-714460"></a>

## cv::util::detail::apply_visitor_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 538 · function

```
ReturnType cv::util::detail::apply_visitor_impl(Visitor &&,Variant &,std::true_type,std::false_type,VisitorArgs &&...)
```

AST · строки 538–543

```
542 Возвращает {}
```

<a id="sym-714461"></a>

## cv::util::detail::apply_visitor_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 548 · function

```
void cv::util::detail::apply_visitor_impl(Visitor &&,Variant &,std::true_type,std::true_type,VisitorArgs &&...)
```

AST · строки 548–552

```
551 Пустое тело функции.
```

<a id="sym-714462"></a>

## cv::util::detail::apply_visitor_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 558 · function

```
std::enable_if<!std::is_base_of<visitor_interface,typename std::decay<Visitor>::type>::value,ReturnType>::type cv::util::detail::apply_visitor_impl(Visitor && visitor,Variant && v,std::false_type not_processed,std::integral_constant<bool,no_return_value> should_no_return,VisitorArgs &&...args)
```

AST с фрагментами · строки 558–578

```
562 Операция — static_assert(std::is_same<ReturnType, decltype(visitor(get<CurIndex>(v)))>::value, "Different `ReturnType`s detected! All `Visitor::visit` or `overload_lamba_set`" " must return the same type");
565 Вызывает suppress_unused_warning(not_processed)
566 Если (v.index() == CurIndex)
568   Возвращает visitor.operator()(get<CurIndex>(v), std::forward<VisitorArgs>(args)... )
571 Операция — using is_variant_processed_t = std::integral_constant<bool, CurIndex + 1 >= ElemCount>;
572 Возвращает apply_visitor_impl<ReturnType, CurIndex +1, ElemCount>( std::forward<Visitor>(visitor), std::forward<Variant>(v), is_variant_processed_t{}, should_no_return, std::forward<VisitorArgs>(args)...)
```

<a id="sym-714463"></a>

## cv::util::detail::invoke_class_visitor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 584 · function

```
cv::util::detail::invoke_class_visitor(Visitor & visitor,Value && v,VisitorArgs &&...args)
```

AST с фрагментами · строки 584–587

```
586 Возвращает static_cast<static_visitor<ReturnType, typename std::decay<Visitor>::type>&>(visitor).operator() (CurIndex, std::forward<Value>(v), std::forward<VisitorArgs>(args)... )
```

<a id="sym-714464"></a>

## cv::util::detail::invoke_class_visitor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 593 · function

```
cv::util::detail::invoke_class_visitor(Visitor & visitor,Value && v,VisitorArgs &&...args)
```

AST с фрагментами · строки 593–596

```
595 Возвращает static_cast<static_indexed_visitor<ReturnType, typename std::decay<Visitor>::type>&>(visitor).operator() (CurIndex, std::forward<Value>(v), std::forward<VisitorArgs>(args)... )
```

<a id="sym-714465"></a>

## cv::util::detail::apply_visitor_impl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 602 · function

```
std::enable_if<std::is_base_of<visitor_interface,typename std::decay<Visitor>::type>::value,ReturnType>::type cv::util::detail::apply_visitor_impl(Visitor && visitor,Variant && v,std::false_type not_processed,std::integral_constant<bool,no_return_value> should_no_return,VisitorArgs &&...args)
```

AST с фрагментами · строки 602–622

```
606 Операция — static_assert(std::is_same<ReturnType, decltype(visitor(get<CurIndex>(v)))>::value, "Different `ReturnType`s detected! All `Visitor::visit` or `overload_lamba_set`" " must return the same type");
609 Вызывает suppress_unused_warning(not_processed)
610 Если (v.index() == CurIndex)
612   Возвращает invoke_class_visitor<CurIndex, ReturnType>(visitor, get<CurIndex>(v), std::forward<VisitorArgs>(args)... )
615 Операция — using is_variant_processed_t = std::integral_constant<bool, CurIndex + 1 >= ElemCount>;
616 Возвращает apply_visitor_impl<ReturnType, CurIndex +1, ElemCount>( std::forward<Visitor>(visitor), std::forward<Variant>(v), is_variant_processed_t{}, should_no_return, std::forward<VisitorArgs>(args)...)
```

<a id="sym-714466"></a>

## cv::util::visit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 626 · function

```
decltype(visitor (get<0> (var))) cv::util::visit(Visitor & visitor,const Variant & var,VisitorArg &&...args)
```

AST · строки 626–639

```
628 Объявляет — constexpr std::size_t varsize = util::variant_size<Variant>::value;
629 Операция — static_assert(varsize != 0, "utils::variant must contains one type at least ");
630 Операция — using is_variant_processed_t = std::false_type;
632 Операция — using ReturnType = decltype(visitor(get<0>(var)));
633 Операция — using return_t = std::is_same<ReturnType, void>;
634 Возвращает detail::apply_visitor_impl<ReturnType, 0, varsize, Visitor>( std::forward<Visitor>(visitor), var, is_variant_processed_t{}, return_t{}, std::forward<VisitorArg>(args)...)
```

<a id="sym-714467"></a>

## cv::util::visit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/util/variant.hpp, строка 642 · function

```
decltype(visitor (get<0> (var))) cv::util::visit(Visitor && visitor,const Variant & var)
```

AST · строки 642–654

```
644 Объявляет — constexpr std::size_t varsize = util::variant_size<Variant>::value;
645 Операция — static_assert(varsize != 0, "utils::variant must contains one type at least ");
646 Операция — using is_variant_processed_t = std::false_type;
648 Операция — using ReturnType = decltype(visitor(get<0>(var)));
649 Операция — using return_t = std::is_same<ReturnType, void>;
650 Возвращает detail::apply_visitor_impl<ReturnType, 0, varsize, Visitor>( std::forward<Visitor>(visitor), var, is_variant_processed_t{}, return_t{})
```

<a id="sym-714468"></a>

## cv::gapi::video::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 61 · function

```
std::tuple<GArrayDesc,GScalarDesc> cv::gapi::video::outMeta(GMatDesc,const Size &,GScalarDesc,bool,int,int,bool)
```

AST · строки 61–64

```
63 Возвращает std::make_tuple(empty_array_desc(), empty_scalar_desc())
```

<a id="sym-714469"></a>

## cv::gapi::video::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 72 · function

```
std::tuple<GArrayDesc,GArrayDesc,GArrayDesc> cv::gapi::video::outMeta(GMatDesc,GMatDesc,GArrayDesc,GArrayDesc,const Size &,GScalarDesc,const TermCriteria &,int,double)
```

AST · строки 72–77

```
76 Возвращает std::make_tuple(empty_array_desc(), empty_array_desc(), empty_array_desc())
```

<a id="sym-714470"></a>

## cv::gapi::video::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 87 · function

```
std::tuple<GArrayDesc,GArrayDesc,GArrayDesc> cv::gapi::video::outMeta(GArrayDesc,GArrayDesc,GArrayDesc,GArrayDesc,const Size &,GScalarDesc,const TermCriteria &,int,double)
```

AST · строки 87–93

```
92 Возвращает std::make_tuple(empty_array_desc(), empty_array_desc(), empty_array_desc())
```

<a id="sym-714471"></a>

## cv::gapi::video::BackgroundSubtractorParams::BackgroundSubtractorParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 129 · function

```
cv::gapi::video::BackgroundSubtractorParams::BackgroundSubtractorParams()
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-714472"></a>

## cv::gapi::video::BackgroundSubtractorParams::BackgroundSubtractorParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 143 · function

```
cv::gapi::video::BackgroundSubtractorParams::BackgroundSubtractorParams(BackgroundSubtractorType op,int histLength,double thrshld,bool detect,double lRate)
```

AST · строки 143–148

```
144 Инициализирует — : operation(op), history(histLength), threshold(thrshld), detectShadows(detect), learningRate(lRate)
148 Пустое тело функции.
```

<a id="sym-714473"></a>

## cv::gapi::video::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 154 · function

```
GMatDesc cv::gapi::video::outMeta(const GMatDesc & in,const BackgroundSubtractorParams & bsParams)
```

AST · строки 154–159

```
156 Вызывает GAPI_Assert(bsParams.history >= 0)
157 Вызывает GAPI_Assert(bsParams.learningRate <= 1)
158 Возвращает in.withType(CV_8U, 1)
```

<a id="sym-714474"></a>

## cv::gapi::video::checkParams

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 162 · prototype

```
void cv::gapi::video::checkParams(const cv::gapi::KalmanParams & kfParams,const cv::GMatDesc & measurement,const cv::GMatDesc & control={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 171](symbols-0715.md#sym-714475) · [строка 180](symbols-0715.md#sym-714476)

<a id="sym-714475"></a>

## cv::gapi::video::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 168 · function

```
GMatDesc cv::gapi::video::outMeta(const GMatDesc & measurement,const GOpaqueDesc &,const GMatDesc & control,const KalmanParams & kfParams)
```

AST · строки 168–173

```
171 Вызывает checkParams(kfParams, measurement, control)
172 Возвращает measurement.withSize(Size(1, kfParams.transitionMatrix.rows))
```

<a id="sym-714476"></a>

## cv::gapi::video::outMeta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 178 · function

```
GMatDesc cv::gapi::video::outMeta(const GMatDesc & measurement,const GOpaqueDesc &,const KalmanParams & kfParams)
```

AST · строки 178–182

```
180 Вызывает checkParams(kfParams, measurement)
181 Возвращает measurement.withSize(Size(1, kfParams.transitionMatrix.rows))
```

<a id="sym-714477"></a>

## cv::gapi::buildOpticalFlowPyramid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 210 · prototype

```
GAPI_EXPORTS std::tuple<GArray<GMat>,GScalar> cv::gapi::buildOpticalFlowPyramid(const GMat & img,const Size & winSize,const GScalar & maxLevel,bool withDerivatives=true,int pyrBorder=BORDER_REFLECT_101,int derivBorder=BORDER_CONSTANT,bool tryReuseInputImage=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-714478"></a>

## cv::gapi::calcOpticalFlowPyrLK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 264 · prototype

```
GAPI_EXPORTS std::tuple<GArray<Point2f>,GArray<uchar>,GArray<float>> cv::gapi::calcOpticalFlowPyrLK(const GMat & prevImg,const GMat & nextImg,const GArray<Point2f> & prevPts,const GArray<Point2f> & predPts,const Size & winSize=Size (21,21),const GScalar & maxLevel=3,const TermCriteria & criteria=TermCriteria (TermCriteria::COUNT|TermCriteria::EPS,30,0.01),int flags=0,double minEigThresh=1e-4)
```

Реализация для этой записи пока не установлена.

<a id="sym-714479"></a>

## cv::gapi::calcOpticalFlowPyrLK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 281 · prototype

```
GAPI_EXPORTS std::tuple<GArray<Point2f>,GArray<uchar>,GArray<float>> cv::gapi::calcOpticalFlowPyrLK(const GArray<GMat> & prevPyr,const GArray<GMat> & nextPyr,const GArray<Point2f> & prevPts,const GArray<Point2f> & predPts,const Size & winSize=Size (21,21),const GScalar & maxLevel=3,const TermCriteria & criteria=TermCriteria (TermCriteria::COUNT|TermCriteria::EPS,30,0.01),int flags=0,double minEigThresh=1e-4)
```

Реализация для этой записи пока не установлена.

<a id="sym-714480"></a>

## cv::gapi::BackgroundSubtractor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 303 · prototype

```
GAPI_EXPORTS GMat cv::gapi::BackgroundSubtractor(const GMat & src,const cv::gapi::video::BackgroundSubtractorParams & bsParams)
```

Комментарий исходника

```
@brief Gaussian Mixture-based or K-nearest neighbours-based Background/Foreground Segmentation Algorithm.
The operation generates a foreground mask.

@return Output image is foreground mask, i.e. 8-bit unsigned 1-channel (binary) matrix @ref CV_8UC1.

@note Functional textual ID is "org.opencv.video.BackgroundSubtractor"

@param src input image: Floating point frame is used without scaling and should be in range [0,255].
@param bsParams Set of initialization parameters for Background Subtractor kernel.
```

<a id="sym-714481"></a>

## cv::gapi::KalmanFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 326 · prototype

```
GAPI_EXPORTS GMat cv::gapi::KalmanFilter(const GMat & measurement,const GOpaque<bool> & haveMeasurement,const GMat & control,const cv::gapi::KalmanParams & kfParams)
```

Комментарий исходника

```
@brief Standard Kalman filter algorithm <http://en.wikipedia.org/wiki/Kalman_filter>.

@note Functional textual ID is "org.opencv.video.KalmanFilter"

@param measurement input matrix: 32-bit or 64-bit float 1-channel matrix containing measurements.
@param haveMeasurement dynamic input flag that indicates whether we get measurements
at a particular iteration .
@param control input matrix: 32-bit or 64-bit float 1-channel matrix contains control data
for changing dynamic system.
@param kfParams Set of initialization parameters for Kalman filter kernel.

@return Output matrix is predicted or corrected state. They can be 32-bit or 64-bit float
1-channel matrix @ref CV_32FC1 or @ref CV_64FC1.

@details If measurement matrix is given (haveMeasurements == true), corrected state will
be returned which corresponds to the pipeline
cv::KalmanFilter::predict(control) -> cv::KalmanFilter::correct(measurement).
Otherwise, predicted state will be returned which corresponds to the call of
cv::KalmanFilter::predict(control).
@sa cv::KalmanFilter
```

<a id="sym-714482"></a>

## cv::gapi::KalmanFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 345 · prototype

```
GAPI_EXPORTS GMat cv::gapi::KalmanFilter(const GMat & measurement,const GOpaque<bool> & haveMeasurement,const cv::gapi::KalmanParams & kfParams)
```

Комментарий исходника

```
@overload
The case of Standard Kalman filter algorithm when there is no control in a dynamic system.
In this case the controlMatrix is empty and control vector is absent.

@note Function textual ID is "org.opencv.video.KalmanFilterNoControl"

@param measurement input matrix: 32-bit or 64-bit float 1-channel matrix containing measurements.
@param haveMeasurement dynamic input flag that indicates whether we get measurements
at a particular iteration.
@param kfParams Set of initialization parameters for Kalman filter kernel.

@return Output matrix is predicted or corrected state. They can be 32-bit or 64-bit float
1-channel matrix @ref CV_32FC1 or @ref CV_64FC1.

@sa cv::KalmanFilter
```

<a id="sym-714483"></a>

## cv::detail::CompileArgTag::tag

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/gapi/video.hpp, строка 356 · function

```
const char * cv::detail::CompileArgTag::tag()
```

AST · строки 356–359

```
358 Возвращает "org.opencv.video.background_substractor_params"
```

<a id="sym-714484"></a>

## cv::hfs::HfsSegment::setSegEgbThresholdI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 54 · prototype

```
CV_WRAP void cv::hfs::HfsSegment::setSegEgbThresholdI(float c)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714485"></a>

## cv::hfs::HfsSegment::getSegEgbThresholdI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 55 · prototype

```
CV_WRAP float cv::hfs::HfsSegment::getSegEgbThresholdI()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714486"></a>

## cv::hfs::HfsSegment::setMinRegionSizeI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 63 · prototype

```
CV_WRAP void cv::hfs::HfsSegment::setMinRegionSizeI(int n)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714487"></a>

## cv::hfs::HfsSegment::getMinRegionSizeI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 64 · prototype

```
CV_WRAP int cv::hfs::HfsSegment::getMinRegionSizeI()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714488"></a>

## cv::hfs::HfsSegment::setSegEgbThresholdII

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 73 · prototype

```
CV_WRAP void cv::hfs::HfsSegment::setSegEgbThresholdII(float c)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714489"></a>

## cv::hfs::HfsSegment::getSegEgbThresholdII

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 74 · prototype

```
CV_WRAP float cv::hfs::HfsSegment::getSegEgbThresholdII()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714490"></a>

## cv::hfs::HfsSegment::setMinRegionSizeII

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 81 · prototype

```
CV_WRAP void cv::hfs::HfsSegment::setMinRegionSizeII(int n)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714491"></a>

## cv::hfs::HfsSegment::getMinRegionSizeII

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 82 · prototype

```
CV_WRAP int cv::hfs::HfsSegment::getMinRegionSizeII()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714492"></a>

## cv::hfs::HfsSegment::setSpatialWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 94 · prototype

```
CV_WRAP void cv::hfs::HfsSegment::setSpatialWeight(float w)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714493"></a>

## cv::hfs::HfsSegment::getSpatialWeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 95 · prototype

```
CV_WRAP float cv::hfs::HfsSegment::getSpatialWeight()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714494"></a>

## cv::hfs::HfsSegment::setSlicSpixelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 105 · prototype

```
CV_WRAP void cv::hfs::HfsSegment::setSlicSpixelSize(int n)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714495"></a>

## cv::hfs::HfsSegment::getSlicSpixelSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 106 · prototype

```
CV_WRAP int cv::hfs::HfsSegment::getSlicSpixelSize()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714496"></a>

## cv::hfs::HfsSegment::setNumSlicIter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 113 · prototype

```
CV_WRAP void cv::hfs::HfsSegment::setNumSlicIter(int n)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714497"></a>

## cv::hfs::HfsSegment::getNumSlicIter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 114 · prototype

```
CV_WRAP int cv::hfs::HfsSegment::getNumSlicIter()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714498"></a>

## cv::hfs::HfsSegment::performSegmentGpu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 125 · prototype

```
CV_WRAP Mat cv::hfs::HfsSegment::performSegmentGpu(InputArray src,bool ifDraw=true)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714499"></a>

## cv::hfs::HfsSegment::performSegmentCpu

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 131 · prototype

```
CV_WRAP Mat cv::hfs::HfsSegment::performSegmentCpu(InputArray src,bool ifDraw=true)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714500"></a>

## cv::hfs::HfsSegment::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/hfs.hpp, строка 144 · prototype

```
CV_WRAP Ptr<HfsSegment> cv::hfs::HfsSegment::create(int height,int width,float segEgbThresholdI=0.08f,int minRegionSizeI=100,float segEgbThresholdII=0.28f,int minRegionSizeII=200,float spatialWeight=0.6f,int slicSpixelSize=8,int numSlicIter=5)
```

Комментарий исходника

```
@brief: create a hfs object
@param height: the height of the input image
@param width: the width of the input image
@param segEgbThresholdI: parameter segEgbThresholdI
@param minRegionSizeI: parameter minRegionSizeI
@param segEgbThresholdII: parameter segEgbThresholdII
@param minRegionSizeII: parameter minRegionSizeII
@param spatialWeight: parameter spatialWeight
@param slicSpixelSize: parameter slicSpixelSize
@param numSlicIter: parameter numSlicIter
```

<a id="sym-714501"></a>

## cv::namedWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 318 · prototype

```
CV_EXPORTS_W void cv::namedWindow(const String & winname,int flags=WINDOW_AUTOSIZE)
```

Комментарий исходника

```
@brief Creates a window.

The function namedWindow creates a window that can be used as a placeholder for images and
trackbars. Created windows are referred to by their names.

If a window with the same name already exists, the function does nothing.

You can call cv::destroyWindow or cv::destroyAllWindows to close the window and de-allocate any associated
memory usage. For a simple program, you do not really have to call these functions because all the
resources and windows of the application are closed automatically by the operating system upon exit.

@note

Qt backend supports additional flags:
-   **WINDOW_NORMAL or WINDOW_AUTOSIZE:** WINDOW_NORMAL enables you to resize the
window, whereas WINDOW_AUTOSIZE adjusts automatically the window size to fit the
displayed image (see imshow ), and you cannot change the window size manually.
-   **WINDOW_FREERATIO or WINDOW_KEEPRATIO:** WINDOW_FREERATIO adjusts the image
with no respect to its ratio, whereas WINDOW_KEEPRATIO keeps the image ratio.
-   **WINDOW_GUI_NORMAL or WINDOW_GUI_EXPANDED:** WINDOW_GUI_NORMAL is the old way to draw the window
without statusbar and toolbar, whereas WINDOW_GUI_EXPANDED is a new enhanced GUI.
By default, flags == WINDOW_AUTOSIZE | WINDOW_KEEPRATIO | WINDOW_GUI_EXPANDED

@param winname Name of the window in the window caption that may be used as a window identifier.
@param flags Flags of the window. The supported flags are: (cv::WindowFlags)
```

<a id="sym-714502"></a>

## cv::destroyWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 326 · prototype

```
CV_EXPORTS_W void cv::destroyWindow(const String & winname)
```

Комментарий исходника

```
@brief Destroys the specified window.

The function destroyWindow destroys the window with the given name.

@param winname Name of the window to be destroyed.
```

<a id="sym-714503"></a>

## cv::destroyAllWindows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 332 · prototype

```
CV_EXPORTS_W void cv::destroyAllWindows()
```

Комментарий исходника

```
@brief Destroys all of the HighGUI windows.

The function destroyAllWindows destroys all of the opened HighGUI windows.
```

<a id="sym-714504"></a>

## cv::startWindowThread

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 334 · prototype

```
CV_EXPORTS_W int cv::startWindowThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-714505"></a>

## cv::waitKeyEx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 343 · prototype

```
CV_EXPORTS_W int cv::waitKeyEx(int delay=0)
```

Комментарий исходника

```
@brief Similar to #waitKey, but returns full key code.

@note

Key code is implementation specific and depends on used backend: QT/GTK/Win32/etc
```

<a id="sym-714506"></a>

## cv::waitKey

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 363 · prototype

```
CV_EXPORTS_W int cv::waitKey(int delay=0)
```

Комментарий исходника

```
@brief Waits for a pressed key.

The function waitKey waits for a key event infinitely (when \f$\texttt{delay}\leq 0\f$ ) or for delay
milliseconds, when it is positive. Since the OS has a minimum time between switching threads, the
function will not wait exactly delay ms, it will wait at least delay ms, depending on what else is
running on your computer at that time. It returns the code of the pressed key or -1 if no key was
pressed before the specified time had elapsed. To check for a key press but not wait for it, use
#pollKey.

@note The functions #waitKey and #pollKey are the only methods in HighGUI that can fetch and handle
GUI events, so one of them needs to be called periodically for normal event processing unless
HighGUI is used within an environment that takes care of event processing.

@note The function only works if there is at least one HighGUI window created and the window is
active. If there are several HighGUI windows, any of them can be active.

@param delay Delay in milliseconds. 0 is the special value that means "forever".
```

<a id="sym-714507"></a>

## cv::pollKey

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 377 · prototype

```
CV_EXPORTS_W int cv::pollKey()
```

Комментарий исходника

```
@brief Polls for a pressed key.

The function pollKey polls for a key event without waiting. It returns the code of the pressed key
or -1 if no key was pressed since the last invocation. To wait until a key was pressed, use #waitKey.

@note The functions #waitKey and #pollKey are the only methods in HighGUI that can fetch and handle
GUI events, so one of them needs to be called periodically for normal event processing unless
HighGUI is used within an environment that takes care of event processing.

@note The function only works if there is at least one HighGUI window created and the window is
active. If there are several HighGUI windows, any of them can be active.
```

<a id="sym-714508"></a>

## cv::imshow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 416 · prototype

```
CV_EXPORTS_W void cv::imshow(const String & winname,InputArray mat)
```

Комментарий исходника

```
@brief Displays an image in the specified window.

The function imshow displays an image in the specified window. If the window was created with the
cv::WINDOW_AUTOSIZE flag, the image is shown with its original size, however it is still limited by the screen resolution.
Otherwise, the image is scaled to fit the window. The function may scale the image, depending on its depth:

-   If the image is 8-bit unsigned, it is displayed as is.
-   If the image is 16-bit unsigned, the pixels are divided by 256. That is, the
value range [0,255\*256] is mapped to [0,255].
-   If the image is 32-bit or 64-bit floating-point, the pixel values are multiplied by 255. That is, the
value range [0,1] is mapped to [0,255].
-   32-bit integer images are not processed anymore due to ambiguouty of required transform.
Convert to 8-bit unsigned matrix using a custom preprocessing specific to image's context.

If window was created with OpenGL support, cv::imshow also support ogl::Buffer , ogl::Texture2D and
cuda::GpuMat as input.

If the window was not created before this function, it is assumed creating a window with cv::WINDOW_AUTOSIZE.

If you need to show an image that is bigger than the screen resolution, you will need to call namedWindow("", WINDOW_NORMAL) before the imshow.

@note This function should be followed by a call to cv::waitKey or cv::pollKey to perform GUI
housekeeping tasks that are necessary to actually show the given image and make the window respond
to mouse and keyboard events. Otherwise, it won't display the image and the window might lock up.
For example, **waitKey(0)** will display the window infinitely until any keypress (it is suitable
for image display). **waitKey(25)** will display a frame and wait approximately 25 ms for a key
press (suitable for displaying a video frame-by-frame). To remove the window, use cv::destroyWindow.

@note

[__Windows Backend Only__] Pressing Ctrl+C will copy the image to the clipboard.

[__Windows Backend Only__] Pressing Ctrl+S will show a dialog to save the image.

@param winname Name of the window.
@param mat Image to be shown.
```

<a id="sym-714509"></a>

## cv::resizeWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 429 · prototype

```
CV_EXPORTS_W void cv::resizeWindow(const String & winname,int width,int height)
```

Комментарий исходника

```
@brief Resizes the window to the specified size

@note

-   The specified window size is for the image area. Toolbars are not counted.
-   Only windows created without cv::WINDOW_AUTOSIZE flag can be resized.

@param winname Window name.
@param width The new window width.
@param height The new window height.
```

<a id="sym-714510"></a>

## cv::resizeWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 435 · prototype

```
CV_EXPORTS_W void cv::resizeWindow(const String & winname,const cv::Size & size)
```

Комментарий исходника

```
@overload
@param winname Window name.
@param size The new window size.
```

<a id="sym-714511"></a>

## cv::moveWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 443 · prototype

```
CV_EXPORTS_W void cv::moveWindow(const String & winname,int x,int y)
```

Комментарий исходника

```
@brief Moves the window to the specified position

@param winname Name of the window.
@param x The new x-coordinate of the window.
@param y The new y-coordinate of the window.
```

<a id="sym-714512"></a>

## cv::setWindowProperty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 453 · prototype

```
CV_EXPORTS_W void cv::setWindowProperty(const String & winname,int prop_id,double prop_value)
```

Комментарий исходника

```
@brief Changes parameters of a window dynamically.

The function setWindowProperty enables changing properties of a window.

@param winname Name of the window.
@param prop_id Window property to edit. The supported operation flags are: (cv::WindowPropertyFlags)
@param prop_value New value of the window property. The supported flags are: (cv::WindowFlags)
```

<a id="sym-714513"></a>

## cv::setWindowTitle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 459 · prototype

```
CV_EXPORTS_W void cv::setWindowTitle(const String & winname,const String & title)
```

Комментарий исходника

```
@brief Updates window title
@param winname Name of the window.
@param title New title.
```

<a id="sym-714514"></a>

## cv::getWindowProperty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 470 · prototype

```
CV_EXPORTS_W double cv::getWindowProperty(const String & winname,int prop_id)
```

Комментарий исходника

```
@brief Provides parameters of a window.

The function getWindowProperty returns properties of a window.

@param winname Name of the window.
@param prop_id Window property to retrieve. The following operation flags are available: (cv::WindowPropertyFlags)

@sa setWindowProperty
```

<a id="sym-714515"></a>

## cv::getWindowImageRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 480 · prototype

```
CV_EXPORTS_W Rect cv::getWindowImageRect(const String & winname)
```

Комментарий исходника

```
@brief Provides rectangle of image in the window.

The function getWindowImageRect returns the client screen coordinates, width and height of the image rendering area.

@param winname Name of the window.

@sa resizeWindow moveWindow
```

<a id="sym-714516"></a>

## cv::setMouseCallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 491 · prototype

```
CV_EXPORTS void cv::setMouseCallback(const String & winname,MouseCallback onMouse,void * userdata=0)
```

Комментарий исходника

```
@brief Sets mouse handler for the specified window

@param winname Name of the window.
@param onMouse Callback function for mouse events. See OpenCV samples on how to specify and use the callback.
@param userdata The optional parameter passed to the callback.
```

<a id="sym-714517"></a>

## cv::getMouseWheelDelta

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 511 · prototype

```
CV_EXPORTS int cv::getMouseWheelDelta(int flags)
```

Комментарий исходника

```
@brief Gets the mouse-wheel motion delta, when handling mouse-wheel events cv::EVENT_MOUSEWHEEL and
cv::EVENT_MOUSEHWHEEL.

For regular mice with a scroll-wheel, delta will be a multiple of 120. The value 120 corresponds to
a one notch rotation of the wheel or the threshold for action to be taken and one such action should
occur for each delta. Some high-precision mice with higher-resolution freely-rotating wheels may
generate smaller values.

For cv::EVENT_MOUSEWHEEL positive and negative values mean forward and backward scrolling,
respectively. For cv::EVENT_MOUSEHWHEEL, where available, positive and negative values mean right and
left scrolling, respectively.

@note

Mouse-wheel events are currently supported only on Windows.

@param flags The mouse callback flags parameter.
```

<a id="sym-714518"></a>

## cv::selectROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 528 · prototype

```
CV_EXPORTS_W Rect cv::selectROI(const String & windowName,InputArray img,bool showCrosshair=true,bool fromCenter=false)
```

Комментарий исходника

```
@brief Allows users to select a ROI on the given image.

The function creates a window and allows users to select a ROI using the mouse.
Controls: use `space` or `enter` to finish selection, use key `c` to cancel selection (function will return the zero cv::Rect).

@param windowName name of the window where selection process will be shown.
@param img image to select a ROI.
@param showCrosshair if true crosshair of selection rectangle will be shown.
@param fromCenter if true center of selection will match initial mouse position. In opposite case a corner of
selection rectangle will correspont to the initial mouse position.
@return selected ROI or empty rect if selection canceled.

@note The function sets it's own mouse callback for specified window using cv::setMouseCallback(windowName, ...).
After finish of work an empty callback will be set for the used window.
```

<a id="sym-714519"></a>

## cv::selectROI

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 532 · prototype

```
CV_EXPORTS_W Rect cv::selectROI(InputArray img,bool showCrosshair=true,bool fromCenter=false)
```

Комментарий исходника

```
@overload
```

<a id="sym-714520"></a>

## cv::selectROIs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 550 · prototype

```
CV_EXPORTS_W void cv::selectROIs(const String & windowName,InputArray img,CV_OUT std::vector<Rect> & boundingBoxes,bool showCrosshair=true,bool fromCenter=false)
```

Комментарий исходника

```
@brief Allows users to select multiple ROIs on the given image.

The function creates a window and allows users to select multiple ROIs using the mouse.
Controls: use `space` or `enter` to finish current selection and start a new one,
use `esc` to terminate multiple ROI selection process.

@param windowName name of the window where selection process will be shown.
@param img image to select a ROI.
@param boundingBoxes selected ROIs.
@param showCrosshair if true crosshair of selection rectangle will be shown.
@param fromCenter if true center of selection will match initial mouse position. In opposite case a corner of
selection rectangle will correspont to the initial mouse position.

@note The function sets it's own mouse callback for specified window using cv::setMouseCallback(windowName, ...).
After finish of work an empty callback will be set for the used window.
```

<a id="sym-714521"></a>

## cv::createTrackbar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 579 · prototype

```
CV_EXPORTS int cv::createTrackbar(const String & trackbarname,const String & winname,int * value,int count,TrackbarCallback onChange=0,void * userdata=0)
```

Комментарий исходника

```
@brief Creates a trackbar and attaches it to the specified window.

The function createTrackbar creates a trackbar (a slider or range control) with the specified name
and range, assigns a variable value to be a position synchronized with the trackbar and specifies
the callback function onChange to be called on the trackbar position change. The created trackbar is
displayed in the specified window winname.

@note

[__Qt Backend Only__] winname can be empty if the trackbar should be attached to the
control panel.

Clicking the label of each trackbar enables editing the trackbar values manually.

@param trackbarname Name of the created trackbar.
@param winname Name of the window that will be used as a parent of the created trackbar.
@param value Optional pointer to an integer variable whose value reflects the position of the
slider. Upon creation, the slider position is defined by this variable.
@param count Maximal position of the slider. The minimal position is always 0.
@param onChange Pointer to the function to be called every time the slider changes position. This
function should be prototyped as void Foo(int,void\*); , where the first parameter is the trackbar
position and the second parameter is the user data (see the next parameter). If the callback is
the NULL pointer, no callbacks are called, but only value is updated.
@param userdata User data that is passed as is to the callback. It can be used to handle trackbar
events without using global variables.
```

<a id="sym-714522"></a>

## cv::getTrackbarPos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 596 · prototype

```
CV_EXPORTS_W int cv::getTrackbarPos(const String & trackbarname,const String & winname)
```

Комментарий исходника

```
@brief Returns the trackbar position.

The function returns the current position of the specified trackbar.

@note

[__Qt Backend Only__] winname can be empty if the trackbar is attached to the control
panel.

@param trackbarname Name of the trackbar.
@param winname Name of the window that is the parent of the trackbar.
```

<a id="sym-714523"></a>

## cv::setTrackbarPos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 611 · prototype

```
CV_EXPORTS_W void cv::setTrackbarPos(const String & trackbarname,const String & winname,int pos)
```

Комментарий исходника

```
@brief Sets the trackbar position.

The function sets the position of the specified trackbar in the specified window.

@note

[__Qt Backend Only__] winname can be empty if the trackbar is attached to the control
panel.

@param trackbarname Name of the trackbar.
@param winname Name of the window that is the parent of trackbar.
@param pos New position.
```

<a id="sym-714524"></a>

## cv::setTrackbarMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 626 · prototype

```
CV_EXPORTS_W void cv::setTrackbarMax(const String & trackbarname,const String & winname,int maxval)
```

Комментарий исходника

```
@brief Sets the trackbar maximum position.

The function sets the maximum position of the specified trackbar in the specified window.

@note

[__Qt Backend Only__] winname can be empty if the trackbar is attached to the control
panel.

@param trackbarname Name of the trackbar.
@param winname Name of the window that is the parent of trackbar.
@param maxval New maximum position.
```

<a id="sym-714525"></a>

## cv::setTrackbarMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 641 · prototype

```
CV_EXPORTS_W void cv::setTrackbarMin(const String & trackbarname,const String & winname,int minval)
```

Комментарий исходника

```
@brief Sets the trackbar minimum position.

The function sets the minimum position of the specified trackbar in the specified window.

@note

[__Qt Backend Only__] winname can be empty if the trackbar is attached to the control
panel.

@param trackbarname Name of the trackbar.
@param winname Name of the window that is the parent of trackbar.
@param minval New minimum position.
```

<a id="sym-714526"></a>

## cv::imshow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 651 · prototype

```
CV_EXPORTS void cv::imshow(const String & winname,const ogl::Texture2D & tex)
```

Комментарий исходника

```
@brief Displays OpenGL 2D texture in the specified window.

@param winname Name of the window.
@param tex OpenGL 2D texture data.
```

<a id="sym-714527"></a>

## cv::setOpenGlDrawCallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 693 · prototype

```
CV_EXPORTS void cv::setOpenGlDrawCallback(const String & winname,OpenGlDrawCallback onOpenGlDraw,void * userdata=0)
```

Комментарий исходника

```
@brief Sets a callback function to be called to draw on top of displayed image.

The function setOpenGlDrawCallback can be used to draw 3D data on the window. See the example of
callback function below:
@code
void on_opengl(void* param)
{
glLoadIdentity();

glTranslated(0.0, 0.0, -1.0);

glRotatef( 55, 1, 0, 0 );
glRotatef( 45, 0, 1, 0 );
glRotatef( 0, 0, 0, 1 );

static const int coords[6][4][3] = {
{ { +1, -1, -1 }, { -1, -1, -1 }, { -1, +1, -1 }, { +1, +1, -1 } },
{ { +1, +1, -1 }, { -1, +1, -1 }, { -1, +1, +1 }, { +1, +1, +1 } },
{ { +1, -1, +1 }, { +1, -1, -1 }, { +1, +1, -1 }, { +1, +1, +1 } },
{ { -1, -1, -1 }, { -1, -1, +1 }, { -1, +1, +1 }, { -1, +1, -1 } },
{ { +1, -1, +1 }, { -1, -1, +1 }, { -1, -1, -1 }, { +1, -1, -1 } },
{ { -1, -1, +1 }, { +1, -1, +1 }, { +1, +1, +1 }, { -1, +1, +1 } }
};

for (int i = 0; i < 6; ++i) {
glColor3ub( i*20, 100+i*10, i*42 );
glBegin(GL_QUADS);
for (int j = 0; j < 4; ++j) {
glVertex3d(0.2 * coords[i][j][0], 0.2 * coords[i][j][1], 0.2 * coords[i][j][2]);
}
glEnd();
}
}
@endcode

@param winname Name of the window.
@param onOpenGlDraw Pointer to the function to be called every frame. This function should be
prototyped as void Foo(void\*) .
@param userdata Pointer passed to the callback function.(__Optional__)
```

<a id="sym-714528"></a>

## cv::setOpenGlContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 699 · prototype

```
CV_EXPORTS void cv::setOpenGlContext(const String & winname)
```

Комментарий исходника

```
@brief Sets the specified window as current OpenGL context.

@param winname Name of the window.
```

<a id="sym-714529"></a>

## cv::updateWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 705 · prototype

```
CV_EXPORTS void cv::updateWindow(const String & winname)
```

Комментарий исходника

```
@brief Force window to redraw its context and call draw callback ( See cv::setOpenGlDrawCallback ).

@param winname Name of the window.
```

<a id="sym-714530"></a>

## cv::fontQt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 749 · prototype

```
CV_EXPORTS QtFont cv::fontQt(const String & nameFont,int pointSize=-1,Scalar color=Scalar::all (0),int weight=QT_FONT_NORMAL,int style=QT_STYLE_NORMAL,int spacing=0)
```

Комментарий исходника

```
@brief Creates the font to draw a text on an image.

The function fontQt creates a cv::QtFont object. This cv::QtFont is not compatible with putText .

A basic usage of this function is the following: :
@code
QtFont font = fontQt("Times");
addText( img1, "Hello World !", Point(50,50), font);
@endcode

@param nameFont Name of the font. The name should match the name of a system font (such as
Times*). If the font is not found, a default one is used.
@param pointSize Size of the font. If not specified, equal zero or negative, the point size of the
font is set to a system-dependent default value. Generally, this is 12 points.
@param color Color of the font in BGRA where A = 255 is fully transparent. Use the macro CV_RGB
for simplicity.
@param weight Font weight. Available operation flags are : cv::QtFontWeights You can also specify a positive integer for better control.
@param style Font style. Available operation flags are : cv::QtFontStyles
@param spacing Spacing between characters. It can be negative or positive.
```

<a id="sym-714531"></a>

## cv::addText

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 763 · prototype

```
CV_EXPORTS void cv::addText(const Mat & img,const String & text,Point org,const QtFont & font)
```

Комментарий исходника

```
@brief Draws a text on the image.

The function addText draws *text* on the image *img* using a specific font *font* (see example cv::fontQt
)

@param img 8-bit 3-channel image where the text should be drawn.
@param text Text to write on an image.
@param org Point(x,y) where the text should start on an image.
@param font Font to use to draw a text.
```

<a id="sym-714532"></a>

## cv::addText

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 779 · prototype

```
CV_EXPORTS_W void cv::addText(const Mat & img,const String & text,Point org,const String & nameFont,int pointSize=-1,Scalar color=Scalar::all (0),int weight=QT_FONT_NORMAL,int style=QT_STYLE_NORMAL,int spacing=0)
```

Комментарий исходника

```
@brief Draws a text on the image.

@param img 8-bit 3-channel image where the text should be drawn.
@param text Text to write on an image.
@param org Point(x,y) where the text should start on an image.
@param nameFont Name of the font. The name should match the name of a system font (such as
Times*). If the font is not found, a default one is used.
@param pointSize Size of the font. If not specified, equal zero or negative, the point size of the
font is set to a system-dependent default value. Generally, this is 12 points.
@param color Color of the font in BGRA where A = 255 is fully transparent.
@param weight Font weight. Available operation flags are : cv::QtFontWeights You can also specify a positive integer for better control.
@param style Font style. Available operation flags are : cv::QtFontStyles
@param spacing Spacing between characters. It can be negative or positive.
```

<a id="sym-714533"></a>

## cv::displayOverlay

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 794 · prototype

```
CV_EXPORTS_W void cv::displayOverlay(const String & winname,const String & text,int delayms=0)
```

Комментарий исходника

```
@brief Displays a text on a window image as an overlay for a specified duration.

The function displayOverlay displays useful information/tips on top of the window for a certain
amount of time *delayms*. The function does not modify the image, displayed in the window, that is,
after the specified delay the original content of the window is restored.

@param winname Name of the window.
@param text Overlay text to write on a window image.
@param delayms The period (in milliseconds), during which the overlay text is displayed. If this
function is called before the previous overlay text timed out, the timer is restarted and the text
is updated. If this value is zero, the text never disappears.
```

<a id="sym-714534"></a>

## cv::displayStatusBar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 808 · prototype

```
CV_EXPORTS_W void cv::displayStatusBar(const String & winname,const String & text,int delayms=0)
```

Комментарий исходника

```
@brief Displays a text on the window statusbar during the specified period of time.

The function displayStatusBar displays useful information/tips on top of the window for a certain
amount of time *delayms* . This information is displayed on the window statusbar (the window must be
created with the CV_GUI_EXPANDED flags).

@param winname Name of the window.
@param text Text to write on the window statusbar.
@param delayms Duration (in milliseconds) to display the text. If this function is called before
the previous text timed out, the timer is restarted and the text is updated. If this value is
zero, the text never disappears.
```

<a id="sym-714535"></a>

## cv::saveWindowParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 817 · prototype

```
CV_EXPORTS void cv::saveWindowParameters(const String & windowName)
```

Комментарий исходника

```
@brief Saves parameters of the specified window.

The function saveWindowParameters saves size, location, flags, trackbars value, zoom and panning
location of the window windowName.

@param windowName Name of the window.
```

<a id="sym-714536"></a>

## cv::loadWindowParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 826 · prototype

```
CV_EXPORTS void cv::loadWindowParameters(const String & windowName)
```

Комментарий исходника

```
@brief Loads parameters of the specified window.

The function loadWindowParameters loads size, location, flags, trackbars value, zoom and panning
location of the window windowName.

@param windowName Name of the window.
```

<a id="sym-714537"></a>

## cv::startLoop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 828 · prototype

```
CV_EXPORTS int cv::startLoop(int (* pt2Func)(int argc,char * argv[]),int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-714538"></a>

## cv::stopLoop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 830 · prototype

```
CV_EXPORTS void cv::stopLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-714539"></a>

## cv::createButton

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui.hpp, строка 858 · prototype

```
CV_EXPORTS int cv::createButton(const String & bar_name,ButtonCallback on_change,void * userdata=0,int type=QT_PUSH_BUTTON,bool initial_button_state=false)
```

Комментарий исходника

```
@brief Attaches a button to the control panel.

The function createButton attaches a button to the control panel. Each button is added to a
buttonbar to the right of the last button. A new buttonbar is created if nothing was attached to the
control panel before, or if the last element attached to the control panel was a trackbar or if the
QT_NEW_BUTTONBAR flag is added to the type.

See below various examples of the cv::createButton function call: :
@code
createButton("",callbackButton);//create a push button "button 0", that will call callbackButton.
createButton("button2",callbackButton,NULL,QT_CHECKBOX,0);
createButton("button3",callbackButton,&value);
createButton("button5",callbackButton1,NULL,QT_RADIOBOX);
createButton("button6",callbackButton2,NULL,QT_PUSH_BUTTON,1);
createButton("button6",callbackButton2,NULL,QT_PUSH_BUTTON|QT_NEW_BUTTONBAR);// create a push button in a new row
@endcode

@param  bar_name Name of the button.
@param on_change Pointer to the function to be called every time the button changes its state.
This function should be prototyped as void Foo(int state,\*void); . *state* is the current state
of the button. It could be -1 for a push button, 0 or 1 for a check/radio box button.
@param userdata Pointer passed to the callback function.
@param type Optional type of the button. Available types are: (cv::QtButtonTypes)
@param initial_button_state Default state of the button. Use for checkbox and radiobox. Its
value could be 0 or 1. (__Optional__)
```

<a id="sym-714540"></a>

## cvAddText

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 79 · prototype

```
void cvAddText(const CvArr * img,const char * text,CvPoint org,CvFont * arg2)
```

Реализация для этой записи пока не установлена.

<a id="sym-714541"></a>

## cvSaveWindowParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 84 · prototype

```
void cvSaveWindowParameters(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-714542"></a>

## cvLoadWindowParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 85 · prototype

```
void cvLoadWindowParameters(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-714543"></a>

## cvStartLoop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 86 · prototype

```
int cvStartLoop(int (* pt2Func)(int argc,char * argv[]),int argc,char * argv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-714544"></a>

## cvStopLoop

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 87 · prototype

```
void cvStopLoop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-714545"></a>

## cvInitSystem

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 96 · prototype

```
int cvInitSystem(int argc,char ** argv)
```

Комментарий исходника

```
this function is used to set some external parameters in case of X Window
```

<a id="sym-714546"></a>

## cvStartWindowThread

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 98 · prototype

```
int cvStartWindowThread(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-714547"></a>

## cvNamedWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 126 · prototype

```
int cvNamedWindow(const char * name,int flags CV_DEFAULT (CV_WINDOW_AUTOSIZE))
```

Комментарий исходника

```
create window
```

<a id="sym-714548"></a>

## cvSetWindowProperty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 129 · prototype

```
void cvSetWindowProperty(const char * name,int prop_id,double prop_value)
```

Комментарий исходника

```
Set and Get Property of the window
```

<a id="sym-714549"></a>

## cvGetWindowProperty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 130 · prototype

```
double cvGetWindowProperty(const char * name,int prop_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-714550"></a>

## cvShowImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 133 · prototype

```
void cvShowImage(const char * name,const CvArr * image)
```

Комментарий исходника

```
display image within window (highgui windows remember their content)
```

<a id="sym-714551"></a>

## cvResizeWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 136 · prototype

```
void cvResizeWindow(const char * name,int width,int height)
```

Комментарий исходника

```
resize/move window
```

<a id="sym-714552"></a>

## cvMoveWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 137 · prototype

```
void cvMoveWindow(const char * name,int x,int y)
```

Реализация для этой записи пока не установлена.

<a id="sym-714553"></a>

## cvDestroyWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 141 · prototype

```
void cvDestroyWindow(const char * name)
```

Комментарий исходника

```
destroy window and all the trackers associated with it
```

<a id="sym-714554"></a>

## cvDestroyAllWindows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 143 · prototype

```
void cvDestroyAllWindows(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-714555"></a>

## cvGetWindowHandle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 146 · prototype

```
void * cvGetWindowHandle(const char * name)
```

Комментарий исходника

```
get native window handle (HWND in case of Win32 and Widget in case of X Window)
```

<a id="sym-714556"></a>

## cvGetWindowName

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 149 · prototype

```
const char * cvGetWindowName(void * window_handle)
```

Комментарий исходника

```
get name of highgui window given its native handle
```

<a id="sym-714557"></a>

## cvCreateTrackbar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 155 · prototype

```
int cvCreateTrackbar(const char * trackbar_name,const char * window_name,int * value,int count,CvTrackbarCallback on_change CV_DEFAULT (NULL))
```

Комментарий исходника

```
create trackbar and display it on top of given window, set callback
```

<a id="sym-714558"></a>

## cvGetTrackbarPos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 165 · prototype

```
int cvGetTrackbarPos(const char * trackbar_name,const char * window_name)
```

Комментарий исходника

```
retrieve or set trackbar position
```

<a id="sym-714559"></a>

## cvSetTrackbarPos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 166 · prototype

```
void cvSetTrackbarPos(const char * trackbar_name,const char * window_name,int pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-714560"></a>

## cvSetTrackbarMax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 167 · prototype

```
void cvSetTrackbarMax(const char * trackbar_name,const char * window_name,int maxval)
```

Реализация для этой записи пока не установлена.

<a id="sym-714561"></a>

## cvSetTrackbarMin

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 168 · prototype

```
void cvSetTrackbarMin(const char * trackbar_name,const char * window_name,int minval)
```

Реализация для этой записи пока не установлена.

<a id="sym-714562"></a>

## cvSetMouseCallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 202 · prototype

```
void cvSetMouseCallback(const char * window_name,CvMouseCallback on_mouse,void * param CV_DEFAULT (NULL))
```

Комментарий исходника

```
assign callback for mouse events
```

<a id="sym-714563"></a>

## cvSetOpenGlDrawCallback

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 211 · prototype

```
void cvSetOpenGlDrawCallback(const char * window_name,CvOpenGlDrawCallback callback,void * userdata CV_DEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-714564"></a>

## cvSetOpenGlContext

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 213 · prototype

```
void cvSetOpenGlContext(const char * window_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-714565"></a>

## cvUpdateWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 214 · prototype

```
void cvUpdateWindow(const char * window_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-714566"></a>

## cvSetPreprocessFuncWin32_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 238 · prototype

```
void cvSetPreprocessFuncWin32_(const void * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-714567"></a>

## cvSetPostprocessFuncWin32_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/highgui/highgui_c.h, строка 239 · prototype

```
void cvSetPostprocessFuncWin32_(const void * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-714568"></a>

## cv::imread

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs.hpp, строка 206 · prototype

```
CV_EXPORTS_W Mat cv::imread(const String & filename,int flags=IMREAD_COLOR)
```

Комментарий исходника

```
@brief Loads an image from a file.

@anchor imread

The function imread loads an image from the specified file and returns it. If the image cannot be
read (because of missing file, improper permissions, unsupported or invalid format), the function
returns an empty matrix ( Mat::data==NULL ).

Currently, the following file formats are supported:

-   Windows bitmaps - \*.bmp, \*.dib (always supported)
-   JPEG files - \*.jpeg, \*.jpg, \*.jpe (see the *Note* section)
-   JPEG 2000 files - \*.jp2 (see the *Note* section)
-   Portable Network Graphics - \*.png (see the *Note* section)
-   WebP - \*.webp (see the *Note* section)
-   Portable image format - \*.pbm, \*.pgm, \*.ppm \*.pxm, \*.pnm (always supported)
-   PFM files - \*.pfm (see the *Note* section)
-   Sun rasters - \*.sr, \*.ras (always supported)
-   TIFF files - \*.tiff, \*.tif (see the *Note* section)
-   OpenEXR Image files - \*.exr (see the *Note* section)
-   Radiance HDR - \*.hdr, \*.pic (always supported)
-   Raster and Vector geospatial data supported by GDAL (see the *Note* section)

@note
-   The function determines the type of an image by the content, not by the file extension.
-   In the case of color images, the decoded images will have the channels stored in **B G R** order.
-   When using IMREAD_GRAYSCALE, the codec's internal grayscale conversion will be used, if available.
Results may differ to the output of cvtColor()
-   On Microsoft Windows\* OS and MacOSX\*, the codecs shipped with an OpenCV image (libjpeg,
libpng, libtiff, and libjasper) are used by default. So, OpenCV can always read JPEGs, PNGs,
and TIFFs. On MacOSX, there is also an option to use native MacOSX image readers. But beware
that currently these native image loaders give images with different pixel values because of
the color management embedded into MacOSX.
-   On Linux\*, BSD flavors and other Unix-like open-source operating systems, OpenCV looks for
codecs supplied with an OS image. Install the relevant packages (do not forget the development
files, for example, "libjpeg-dev", in Debian\* and Ubuntu\*) to get the codec support or turn
on the OPENCV_BUILD_3RDPARTY_LIBS flag in CMake.
-   In the case you set *WITH_GDAL* flag to true in CMake and @ref IMREAD_LOAD_GDAL to load the image,
then the [GDAL](http://www.gdal.org) driver will be used in order to decode the image, supporting
the following formats: [Raster](http://www.gdal.org/formats_list.html),
[Vector](http://www.gdal.org/ogr_formats.html).
-   If EXIF information is embedded in the image file, the EXIF orientation will be taken into account
and thus the image will be rotated accordingly except if the flags @ref IMREAD_IGNORE_ORIENTATION
or @ref IMREAD_UNCHANGED are passed.
-   Use the IMREAD_UNCHANGED flag to keep the floating point values from PFM image.
-   By default number of pixels must be less than 2^30. Limit can be set using system
variable OPENCV_IO_MAX_IMAGE_PIXELS

@param filename Name of file to be loaded.
@param flags Flag that can take values of cv::ImreadModes
```

<a id="sym-714569"></a>

## cv::imreadmulti

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs.hpp, строка 216 · prototype

```
CV_EXPORTS_W bool cv::imreadmulti(const String & filename,CV_OUT std::vector<Mat> & mats,int flags=IMREAD_ANYCOLOR)
```

Комментарий исходника

```
@brief Loads a multi-page image from a file.

The function imreadmulti loads a multi-page image from the specified file into a vector of Mat objects.
@param filename Name of file to be loaded.
@param flags Flag that can take values of cv::ImreadModes, default with cv::IMREAD_ANYCOLOR.
@param mats A vector of Mat objects holding each page, if more than one.
@sa cv::imread
```

<a id="sym-714570"></a>

## cv::imreadmulti

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs.hpp, строка 228 · prototype

```
CV_EXPORTS_W bool cv::imreadmulti(const String & filename,CV_OUT std::vector<Mat> & mats,int start,int count,int flags=IMREAD_ANYCOLOR)
```

Комментарий исходника

```
@brief Loads a of images of a multi-page image from a file.

The function imreadmulti loads a specified range from a multi-page image from the specified file into a vector of Mat objects.
@param filename Name of file to be loaded.
@param start Start index of the image to load
@param count Count number of images to load
@param flags Flag that can take values of cv::ImreadModes, default with cv::IMREAD_ANYCOLOR.
@param mats A vector of Mat objects holding each page, if more than one.
@sa cv::imread
```

<a id="sym-714571"></a>

## cv::imcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs.hpp, строка 236 · prototype

```
CV_EXPORTS_W size_t cv::imcount(const String & filename,int flags=IMREAD_ANYCOLOR)
```

Комментарий исходника

```
@brief Returns the number of images inside the give file

The function imcount will return the number of pages in a multi-page image, or 1 for single-page images
@param filename Name of file to be loaded.
@param flags Flag that can take values of cv::ImreadModes, default with cv::IMREAD_ANYCOLOR.
```

<a id="sym-714572"></a>

## cv::imwrite

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs.hpp, строка 267 · prototype

```
CV_EXPORTS_W bool cv::imwrite(const String & filename,InputArray img,const std::vector<int> & params=std::vector<int> ())
```

Комментарий исходника

```
@brief Saves an image to a specified file.

The function imwrite saves the image to the specified file. The image format is chosen based on the
filename extension (see cv::imread for the list of extensions). In general, only 8-bit
single-channel or 3-channel (with 'BGR' channel order) images
can be saved using this function, with these exceptions:

- 16-bit unsigned (CV_16U) images can be saved in the case of PNG, JPEG 2000, and TIFF formats
- 32-bit float (CV_32F) images can be saved in PFM, TIFF, OpenEXR, and Radiance HDR formats;
3-channel (CV_32FC3) TIFF images will be saved using the LogLuv high dynamic range encoding
(4 bytes per pixel)
- PNG images with an alpha channel can be saved using this function. To do this, create
8-bit (or 16-bit) 4-channel image BGRA, where the alpha channel goes last. Fully transparent pixels
should have alpha set to 0, fully opaque pixels should have alpha set to 255/65535 (see the code sample below).
- Multiple images (vector of Mat) can be saved in TIFF format (see the code sample below).

If the image format is not supported, the image will be converted to 8-bit unsigned (CV_8U) and saved that way.

If the format, depth or channel order is different, use
Mat::convertTo and cv::cvtColor to convert it before saving. Or, use the universal FileStorage I/O
functions to save the image to XML or YAML format.

The sample below shows how to create a BGRA image, how to set custom compression parameters and save it to a PNG file.
It also demonstrates how to save multiple images in a TIFF file:
@include snippets/imgcodecs_imwrite.cpp
@param filename Name of the file.
@param img (Mat or vector of Mat) Image or Images to be saved.
@param params Format-specific parameters encoded as pairs (paramId_1, paramValue_1, paramId_2, paramValue_2, ... .) see cv::ImwriteFlags
```

<a id="sym-714573"></a>

## cv::imwritemulti

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs.hpp, строка 272 · function

```
CV_WRAP bool cv::imwritemulti(const String & filename,InputArrayOfArrays img,const std::vector<int> & params=std::vector<int> ())
```

Возвращает результат imwrite с аргументами filename, img, params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–276

```
275 Возвращает imwrite(filename, img, params)
```

<a id="sym-714574"></a>

## cv::imdecode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs.hpp, строка 289 · prototype

```
CV_EXPORTS_W Mat cv::imdecode(InputArray buf,int flags)
```

Комментарий исходника

```
@brief Reads an image from a buffer in memory.

The function imdecode reads an image from the specified buffer in the memory. If the buffer is too short or
contains invalid data, the function returns an empty matrix ( Mat::data==NULL ).

See cv::imread for the list of supported formats and flags description.

@note In the case of color images, the decoded images will have the channels stored in **B G R** order.
@param buf Input array or vector of bytes.
@param flags The same flags as in cv::imread, see cv::ImreadModes.
```

<a id="sym-714575"></a>

## cv::imdecode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs.hpp, строка 297 · prototype

```
CV_EXPORTS Mat cv::imdecode(InputArray buf,int flags,Mat * dst)
```

Комментарий исходника

```
@overload
@param buf
@param flags
@param dst The optional output placeholder for the decoded matrix. It can save the image
reallocations when the function is called repeatedly for images of the same size.
```

<a id="sym-714576"></a>

## cv::imencode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs.hpp, строка 309 · prototype

```
CV_EXPORTS_W bool cv::imencode(const String & ext,InputArray img,CV_OUT std::vector<uchar> & buf,const std::vector<int> & params=std::vector<int> ())
```

Комментарий исходника

```
@brief Encodes an image into a memory buffer.

The function imencode compresses the image and stores it in the memory buffer that is resized to fit the
result. See cv::imwrite for the list of supported formats and flags description.

@param ext File extension that defines the output format.
@param img Image to be written.
@param buf Output buffer resized to fit the compressed image.
@param params Format-specific parameters. See cv::imwrite and cv::ImwriteFlags.
```

<a id="sym-714577"></a>

## cv::haveImageReader

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs.hpp, строка 317 · prototype

```
CV_EXPORTS_W bool cv::haveImageReader(const String & filename)
```

Комментарий исходника

```
@brief Returns true if the specified image can be decoded by OpenCV

@param filename File name of the image
```

<a id="sym-714578"></a>

## cv::haveImageWriter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs.hpp, строка 323 · prototype

```
CV_EXPORTS_W bool cv::haveImageWriter(const String & filename)
```

Комментарий исходника

```
@brief Returns true if an image with the specified filename can be encoded by OpenCV

@param filename File name of the image
```

<a id="sym-714579"></a>

## MatToCGImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs/ios.h, строка 53 · prototype

```
CV_EXPORTS CGImageRef MatToCGImage(const cv::Mat & image)
```

Реализация для этой записи пока не установлена.

<a id="sym-714580"></a>

## CGImageToMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs/ios.h, строка 54 · prototype

```
CV_EXPORTS void CGImageToMat(const CGImageRef image,cv::Mat & m,bool alphaExist=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-714581"></a>

## MatToUIImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs/ios.h, строка 55 · prototype

```
CV_EXPORTS UIImage * MatToUIImage(const cv::Mat & image)
```

Реализация для этой записи пока не установлена.

<a id="sym-714582"></a>

## UIImageToMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs/ios.h, строка 56 · prototype

```
CV_EXPORTS void UIImageToMat(const UIImage * image,cv::Mat & m,bool alphaExist=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-714583"></a>

## MatToCGImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs/macosx.h, строка 15 · prototype

```
CV_EXPORTS CGImageRef MatToCGImage(const cv::Mat & image)
```

Реализация для этой записи пока не установлена.

<a id="sym-714584"></a>

## CGImageToMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs/macosx.h, строка 16 · prototype

```
CV_EXPORTS void CGImageToMat(const CGImageRef image,cv::Mat & m,bool alphaExist=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-714585"></a>

## MatToNSImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs/macosx.h, строка 17 · prototype

```
CV_EXPORTS NSImage * MatToNSImage(const cv::Mat & image)
```

Реализация для этой записи пока не установлена.

<a id="sym-714586"></a>

## NSImageToMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgcodecs/macosx.h, строка 18 · prototype

```
CV_EXPORTS void NSImageToMat(const NSImage * image,cv::Mat & m,bool alphaExist=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-714587"></a>

## cv::GeneralizedHough::setTemplate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 899 · prototype

```
CV_WRAP void cv::GeneralizedHough::setTemplate(InputArray templ,Point templCenter=Point (-1,-1))
```

Явное объявление · строки 899–899

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714588"></a>

## cv::GeneralizedHough::setTemplate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 900 · prototype

```
CV_WRAP void cv::GeneralizedHough::setTemplate(InputArray edges,InputArray dx,InputArray dy,Point templCenter=Point (-1,-1))
```

Явное объявление · строки 900–900

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714589"></a>

## cv::GeneralizedHough::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 903 · prototype

```
CV_WRAP void cv::GeneralizedHough::detect(InputArray image,OutputArray positions,OutputArray votes=noArray ())
```

Явное объявление · строки 903–903

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714590"></a>

## cv::GeneralizedHough::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 904 · prototype

```
CV_WRAP void cv::GeneralizedHough::detect(InputArray edges,InputArray dx,InputArray dy,OutputArray positions,OutputArray votes=noArray ())
```

Явное объявление · строки 904–904

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714591"></a>

## cv::GeneralizedHough::setCannyLowThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 907 · prototype

```
CV_WRAP void cv::GeneralizedHough::setCannyLowThresh(int cannyLowThresh)
```

Явное объявление · строки 907–907

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714592"></a>

## cv::GeneralizedHough::getCannyLowThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 908 · prototype

```
CV_WRAP int cv::GeneralizedHough::getCannyLowThresh() const
```

Явное объявление · строки 908–908

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714593"></a>

## cv::GeneralizedHough::setCannyHighThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 911 · prototype

```
CV_WRAP void cv::GeneralizedHough::setCannyHighThresh(int cannyHighThresh)
```

Явное объявление · строки 911–911

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714594"></a>

## cv::GeneralizedHough::getCannyHighThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 912 · prototype

```
CV_WRAP int cv::GeneralizedHough::getCannyHighThresh() const
```

Явное объявление · строки 912–912

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714595"></a>

## cv::GeneralizedHough::setMinDist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 915 · prototype

```
CV_WRAP void cv::GeneralizedHough::setMinDist(double minDist)
```

Явное объявление · строки 915–915

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714596"></a>

## cv::GeneralizedHough::getMinDist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 916 · prototype

```
CV_WRAP double cv::GeneralizedHough::getMinDist() const
```

Явное объявление · строки 916–916

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714597"></a>

## cv::GeneralizedHough::setDp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 919 · prototype

```
CV_WRAP void cv::GeneralizedHough::setDp(double dp)
```

Явное объявление · строки 919–919

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714598"></a>

## cv::GeneralizedHough::getDp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 920 · prototype

```
CV_WRAP double cv::GeneralizedHough::getDp() const
```

Явное объявление · строки 920–920

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714599"></a>

## cv::GeneralizedHough::setMaxBufferSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 923 · prototype

```
CV_WRAP void cv::GeneralizedHough::setMaxBufferSize(int maxBufferSize)
```

Явное объявление · строки 923–923

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714600"></a>

## cv::GeneralizedHough::getMaxBufferSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 924 · prototype

```
CV_WRAP int cv::GeneralizedHough::getMaxBufferSize() const
```

Явное объявление · строки 924–924

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714601"></a>

## cv::GeneralizedHoughBallard::setLevels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 935 · prototype

```
CV_WRAP void cv::GeneralizedHoughBallard::setLevels(int levels)
```

Явное объявление · строки 935–935

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714602"></a>

## cv::GeneralizedHoughBallard::getLevels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 936 · prototype

```
CV_WRAP int cv::GeneralizedHoughBallard::getLevels() const
```

Явное объявление · строки 936–936

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714603"></a>

## cv::GeneralizedHoughBallard::setVotesThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 939 · prototype

```
CV_WRAP void cv::GeneralizedHoughBallard::setVotesThreshold(int votesThreshold)
```

Явное объявление · строки 939–939

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714604"></a>

## cv::GeneralizedHoughBallard::getVotesThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 940 · prototype

```
CV_WRAP int cv::GeneralizedHoughBallard::getVotesThreshold() const
```

Явное объявление · строки 940–940

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714605"></a>

## cv::GeneralizedHoughGuil::setXi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 951 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setXi(double xi)
```

Явное объявление · строки 951–951

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714606"></a>

## cv::GeneralizedHoughGuil::getXi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 952 · prototype

```
CV_WRAP double cv::GeneralizedHoughGuil::getXi() const
```

Явное объявление · строки 952–952

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714607"></a>

## cv::GeneralizedHoughGuil::setLevels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 955 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setLevels(int levels)
```

Явное объявление · строки 955–955

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714608"></a>

## cv::GeneralizedHoughGuil::getLevels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 956 · prototype

```
CV_WRAP int cv::GeneralizedHoughGuil::getLevels() const
```

Явное объявление · строки 956–956

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714609"></a>

## cv::GeneralizedHoughGuil::setAngleEpsilon

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 959 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setAngleEpsilon(double angleEpsilon)
```

Явное объявление · строки 959–959

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714610"></a>

## cv::GeneralizedHoughGuil::getAngleEpsilon

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 960 · prototype

```
CV_WRAP double cv::GeneralizedHoughGuil::getAngleEpsilon() const
```

Явное объявление · строки 960–960

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714611"></a>

## cv::GeneralizedHoughGuil::setMinAngle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 963 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setMinAngle(double minAngle)
```

Явное объявление · строки 963–963

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714612"></a>

## cv::GeneralizedHoughGuil::getMinAngle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 964 · prototype

```
CV_WRAP double cv::GeneralizedHoughGuil::getMinAngle() const
```

Явное объявление · строки 964–964

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714613"></a>

## cv::GeneralizedHoughGuil::setMaxAngle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 967 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setMaxAngle(double maxAngle)
```

Явное объявление · строки 967–967

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714614"></a>

## cv::GeneralizedHoughGuil::getMaxAngle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 968 · prototype

```
CV_WRAP double cv::GeneralizedHoughGuil::getMaxAngle() const
```

Явное объявление · строки 968–968

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714615"></a>

## cv::GeneralizedHoughGuil::setAngleStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 971 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setAngleStep(double angleStep)
```

Явное объявление · строки 971–971

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714616"></a>

## cv::GeneralizedHoughGuil::getAngleStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 972 · prototype

```
CV_WRAP double cv::GeneralizedHoughGuil::getAngleStep() const
```

Явное объявление · строки 972–972

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714617"></a>

## cv::GeneralizedHoughGuil::setAngleThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 975 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setAngleThresh(int angleThresh)
```

Явное объявление · строки 975–975

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714618"></a>

## cv::GeneralizedHoughGuil::getAngleThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 976 · prototype

```
CV_WRAP int cv::GeneralizedHoughGuil::getAngleThresh() const
```

Явное объявление · строки 976–976

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714619"></a>

## cv::GeneralizedHoughGuil::setMinScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 979 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setMinScale(double minScale)
```

Явное объявление · строки 979–979

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714620"></a>

## cv::GeneralizedHoughGuil::getMinScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 980 · prototype

```
CV_WRAP double cv::GeneralizedHoughGuil::getMinScale() const
```

Явное объявление · строки 980–980

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714621"></a>

## cv::GeneralizedHoughGuil::setMaxScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 983 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setMaxScale(double maxScale)
```

Явное объявление · строки 983–983

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714622"></a>

## cv::GeneralizedHoughGuil::getMaxScale

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 984 · prototype

```
CV_WRAP double cv::GeneralizedHoughGuil::getMaxScale() const
```

Явное объявление · строки 984–984

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714623"></a>

## cv::GeneralizedHoughGuil::setScaleStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 987 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setScaleStep(double scaleStep)
```

Явное объявление · строки 987–987

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714624"></a>

## cv::GeneralizedHoughGuil::getScaleStep

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 988 · prototype

```
CV_WRAP double cv::GeneralizedHoughGuil::getScaleStep() const
```

Явное объявление · строки 988–988

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714625"></a>

## cv::GeneralizedHoughGuil::setScaleThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 991 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setScaleThresh(int scaleThresh)
```

Явное объявление · строки 991–991

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714626"></a>

## cv::GeneralizedHoughGuil::getScaleThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 992 · prototype

```
CV_WRAP int cv::GeneralizedHoughGuil::getScaleThresh() const
```

Явное объявление · строки 992–992

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714627"></a>

## cv::GeneralizedHoughGuil::setPosThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 995 · prototype

```
CV_WRAP void cv::GeneralizedHoughGuil::setPosThresh(int posThresh)
```

Явное объявление · строки 995–995

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714628"></a>

## cv::GeneralizedHoughGuil::getPosThresh

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 996 · prototype

```
CV_WRAP int cv::GeneralizedHoughGuil::getPosThresh() const
```

Явное объявление · строки 996–996

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714629"></a>

## cv::CLAHE::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1014 · prototype

```
CV_WRAP void cv::CLAHE::apply(InputArray src,OutputArray dst)
```

Явное объявление · строки 1014–1014

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714630"></a>

## cv::CLAHE::setClipLimit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1020 · prototype

```
CV_WRAP void cv::CLAHE::setClipLimit(double clipLimit)
```

Явное объявление · строки 1020–1020

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714631"></a>

## cv::CLAHE::getClipLimit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1023 · prototype

```
CV_WRAP double cv::CLAHE::getClipLimit() const
```

Явное объявление · строки 1023–1023

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714632"></a>

## cv::CLAHE::setTilesGridSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1030 · prototype

```
CV_WRAP void cv::CLAHE::setTilesGridSize(Size tileGridSize)
```

Явное объявление · строки 1030–1030

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714633"></a>

## cv::CLAHE::getTilesGridSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1033 · prototype

```
CV_WRAP Size cv::CLAHE::getTilesGridSize() const
```

Явное объявление · строки 1033–1033

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714634"></a>

## cv::CLAHE::collectGarbage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1035 · prototype

```
CV_WRAP void cv::CLAHE::collectGarbage()
```

Явное объявление · строки 1035–1035

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714635"></a>

## cv::Subdiv2D::Subdiv2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1068 · prototype

```
CV_WRAP cv::Subdiv2D::Subdiv2D()
```

Комментарий исходника

```
creates an empty Subdiv2D object.
To create a new empty Delaunay subdivision you need to use the #initDelaunay function.
```

<a id="sym-714636"></a>

## cv::Subdiv2D::Subdiv2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1078 · prototype

```
CV_WRAP cv::Subdiv2D::Subdiv2D(Rect rect)
```

Комментарий исходника

```
@overload

@param rect Rectangle that includes all of the 2D points that are to be added to the subdivision.

The function creates an empty Delaunay subdivision where 2D points can be added using the function
insert() . All of the points to be added must be within the specified rectangle, otherwise a runtime
error is raised.
```

<a id="sym-714637"></a>

## cv::Subdiv2D::initDelaunay

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1085 · prototype

```
CV_WRAP void cv::Subdiv2D::initDelaunay(Rect rect)
```

Комментарий исходника

```
@brief Creates a new empty Delaunay subdivision

@param rect Rectangle that includes all of the 2D points that are to be added to the subdivision.
```

<a id="sym-714638"></a>

## cv::Subdiv2D::insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1097 · prototype

```
CV_WRAP int cv::Subdiv2D::insert(Point2f pt)
```

Комментарий исходника

```
@brief Insert a single point into a Delaunay triangulation.

@param pt Point to insert.

The function inserts a single point into a subdivision and modifies the subdivision topology
appropriately. If a point with the same coordinates exists already, no new point is added.
@returns the ID of the point.

@note If the point is outside of the triangulation specified rect a runtime error is raised.
```

<a id="sym-714639"></a>

## cv::Subdiv2D::insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1106 · prototype

```
CV_WRAP void cv::Subdiv2D::insert(const std::vector<Point2f> & ptvec)
```

Комментарий исходника

```
@brief Insert multiple points into a Delaunay triangulation.

@param ptvec Points to insert.

The function inserts a vector of points into a subdivision and modifies the subdivision topology
appropriately.
```

<a id="sym-714640"></a>

## cv::Subdiv2D::locate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1128 · prototype

```
CV_WRAP int cv::Subdiv2D::locate(Point2f pt,CV_OUT int & edge,CV_OUT int & vertex)
```

Комментарий исходника

```
@brief Returns the location of a point within a Delaunay triangulation.

@param pt Point to locate.
@param edge Output edge that the point belongs to or is located to the right of it.
@param vertex Optional output vertex the input point coincides with.

The function locates the input point within the subdivision and gives one of the triangle edges
or vertices.

@returns an integer which specify one of the following five cases for point location:
-  The point falls into some facet. The function returns #PTLOC_INSIDE and edge will contain one of
edges of the facet.
-  The point falls onto the edge. The function returns #PTLOC_ON_EDGE and edge will contain this edge.
-  The point coincides with one of the subdivision vertices. The function returns #PTLOC_VERTEX and
vertex will contain a pointer to the vertex.
-  The point is outside the subdivision reference rectangle. The function returns #PTLOC_OUTSIDE_RECT
and no pointers are filled.
-  One of input arguments is invalid. A runtime error is raised or, if silent or "parent" error
processing mode is selected, #PTLOC_ERROR is returned.
```

<a id="sym-714641"></a>

## cv::Subdiv2D::findNearest

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1142 · prototype

```
CV_WRAP int cv::Subdiv2D::findNearest(Point2f pt,CV_OUT Point2f * nearestPt=0)
```

Комментарий исходника

```
@brief Finds the subdivision vertex closest to the given point.

@param pt Input point.
@param nearestPt Output subdivision vertex point.

The function is another function that locates the input point within the subdivision. It finds the
subdivision vertex that is the closest to the input point. It is not necessarily one of vertices
of the facet containing the input point, though the facet (located using locate() ) is used as a
starting point.

@returns vertex ID.
```

<a id="sym-714642"></a>

## cv::Subdiv2D::getEdgeList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1151 · prototype

```
CV_WRAP void cv::Subdiv2D::getEdgeList(CV_OUT std::vector<Vec4f> & edgeList) const
```

Комментарий исходника

```
@brief Returns a list of all edges.

@param edgeList Output vector.

The function gives each edge as a 4 numbers vector, where each two are one of the edge
vertices. i.e. org_x = v[0], org_y = v[1], dst_x = v[2], dst_y = v[3].
```

<a id="sym-714643"></a>

## cv::Subdiv2D::getLeadingEdgeList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1159 · prototype

```
CV_WRAP void cv::Subdiv2D::getLeadingEdgeList(CV_OUT std::vector<int> & leadingEdgeList) const
```

Комментарий исходника

```
@brief Returns a list of the leading edge ID connected to each triangle.

@param leadingEdgeList Output vector.

The function gives one edge ID for each triangle.
```

<a id="sym-714644"></a>

## cv::Subdiv2D::getTriangleList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1168 · prototype

```
CV_WRAP void cv::Subdiv2D::getTriangleList(CV_OUT std::vector<Vec6f> & triangleList) const
```

Комментарий исходника

```
@brief Returns a list of all triangles.

@param triangleList Output vector.

The function gives each triangle as a 6 numbers vector, where each two are one of the triangle
vertices. i.e. p1_x = v[0], p1_y = v[1], p2_x = v[2], p2_y = v[3], p3_x = v[4], p3_y = v[5].
```

<a id="sym-714645"></a>

## cv::Subdiv2D::getVoronoiFacetList

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1177 · prototype

```
CV_WRAP void cv::Subdiv2D::getVoronoiFacetList(const std::vector<int> & idx,CV_OUT std::vector<std::vector<Point2f>> & facetList,CV_OUT std::vector<Point2f> & facetCenters)
```

Комментарий исходника

```
@brief Returns a list of all Voronoi facets.

@param idx Vector of vertices IDs to consider. For all vertices you can pass empty vector.
@param facetList Output vector of the Voronoi facets.
@param facetCenters Output vector of the Voronoi facets center points.
```

<a id="sym-714646"></a>

## cv::Subdiv2D::getVertex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1187 · prototype

```
CV_WRAP Point2f cv::Subdiv2D::getVertex(int vertex,CV_OUT int * firstEdge=0) const
```

Комментарий исходника

```
@brief Returns vertex location from vertex ID.

@param vertex vertex ID.
@param firstEdge Optional. The first edge ID which is connected to the vertex.
@returns vertex (x,y)
```

<a id="sym-714647"></a>

## cv::Subdiv2D::getEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1207 · prototype

```
CV_WRAP int cv::Subdiv2D::getEdge(int edge,int nextEdgeType) const
```

Комментарий исходника

```
@brief Returns one of the edges related to the given edge.

@param edge Subdivision edge ID.
@param nextEdgeType Parameter specifying which of the related edges to return.
The following values are possible:
-   NEXT_AROUND_ORG next around the edge origin ( eOnext on the picture below if e is the input edge)
-   NEXT_AROUND_DST next around the edge vertex ( eDnext )
-   PREV_AROUND_ORG previous around the edge origin (reversed eRnext )
-   PREV_AROUND_DST previous around the edge destination (reversed eLnext )
-   NEXT_AROUND_LEFT next around the left facet ( eLnext )
-   NEXT_AROUND_RIGHT next around the right facet ( eRnext )
-   PREV_AROUND_LEFT previous around the left facet (reversed eOnext )
-   PREV_AROUND_RIGHT previous around the right facet (reversed eDnext )

![sample output](pics/quadedge.png)

@returns edge ID related to the input edge.
```

<a id="sym-714648"></a>

## cv::Subdiv2D::nextEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1216 · prototype

```
CV_WRAP int cv::Subdiv2D::nextEdge(int edge) const
```

Комментарий исходника

```
@brief Returns next edge around the edge origin.

@param edge Subdivision edge ID.

@returns an integer which is next edge ID around the edge origin: eOnext on the
picture above if e is the input edge).
```

<a id="sym-714649"></a>

## cv::Subdiv2D::rotateEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1230 · prototype

```
CV_WRAP int cv::Subdiv2D::rotateEdge(int edge,int rotate) const
```

Комментарий исходника

```
@brief Returns another edge of the same quad-edge.

@param edge Subdivision edge ID.
@param rotate Parameter specifying which of the edges of the same quad-edge as the input
one to return. The following values are possible:
-   0 - the input edge ( e on the picture below if e is the input edge)
-   1 - the rotated edge ( eRot )
-   2 - the reversed edge (reversed e (in green))
-   3 - the reversed rotated edge (reversed eRot (in green))

@returns one of the edges ID of the same quad-edge as the input edge.
```

<a id="sym-714650"></a>

## cv::Subdiv2D::symEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1231 · prototype

```
CV_WRAP int cv::Subdiv2D::symEdge(int edge) const
```

Реализация для этой записи пока не установлена.

<a id="sym-714651"></a>

## cv::Subdiv2D::edgeOrg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1240 · prototype

```
CV_WRAP int cv::Subdiv2D::edgeOrg(int edge,CV_OUT Point2f * orgpt=0) const
```

Комментарий исходника

```
@brief Returns the edge origin.

@param edge Subdivision edge ID.
@param orgpt Output vertex location.

@returns vertex ID.
```

<a id="sym-714652"></a>

## cv::Subdiv2D::edgeDst

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1249 · prototype

```
CV_WRAP int cv::Subdiv2D::edgeDst(int edge,CV_OUT Point2f * dstpt=0) const
```

Комментарий исходника

```
@brief Returns the edge destination.

@param edge Subdivision edge ID.
@param dstpt Output vertex location.

@returns vertex ID.
```

<a id="sym-714653"></a>

## cv::Subdiv2D::newEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1252 · prototype

```
int cv::Subdiv2D::newEdge()
```

Реализация для этой записи пока не установлена.

<a id="sym-714654"></a>

## cv::Subdiv2D::deleteEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1253 · prototype

```
void cv::Subdiv2D::deleteEdge(int edge)
```

Реализация для этой записи пока не установлена.

<a id="sym-714655"></a>

## cv::Subdiv2D::newPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1254 · prototype

```
int cv::Subdiv2D::newPoint(Point2f pt,bool isvirtual,int firstEdge=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-714656"></a>

## cv::Subdiv2D::deletePoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1255 · prototype

```
void cv::Subdiv2D::deletePoint(int vtx)
```

Реализация для этой записи пока не установлена.

<a id="sym-714657"></a>

## cv::Subdiv2D::setEdgePoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1256 · prototype

```
void cv::Subdiv2D::setEdgePoints(int edge,int orgPt,int dstPt)
```

Реализация для этой записи пока не установлена.

<a id="sym-714658"></a>

## cv::Subdiv2D::splice

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1257 · prototype

```
void cv::Subdiv2D::splice(int edgeA,int edgeB)
```

Реализация для этой записи пока не установлена.

<a id="sym-714659"></a>

## cv::Subdiv2D::connectEdges

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1258 · prototype

```
int cv::Subdiv2D::connectEdges(int edgeA,int edgeB)
```

Реализация для этой записи пока не установлена.

<a id="sym-714660"></a>

## cv::Subdiv2D::swapEdges

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1259 · prototype

```
void cv::Subdiv2D::swapEdges(int edge)
```

Реализация для этой записи пока не установлена.

<a id="sym-714661"></a>

## cv::Subdiv2D::isRightOf

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1260 · prototype

```
int cv::Subdiv2D::isRightOf(Point2f pt,int edge) const
```

Реализация для этой записи пока не установлена.

<a id="sym-714662"></a>

## cv::Subdiv2D::calcVoronoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1261 · prototype

```
void cv::Subdiv2D::calcVoronoi()
```

Реализация для этой записи пока не установлена.

<a id="sym-714663"></a>

## cv::Subdiv2D::clearVoronoi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1262 · prototype

```
void cv::Subdiv2D::clearVoronoi()
```

Реализация для этой записи пока не установлена.

<a id="sym-714664"></a>

## cv::Subdiv2D::checkSubdiv

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1263 · prototype

```
void cv::Subdiv2D::checkSubdiv() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714665"></a>

## cv::Subdiv2D::Vertex::Vertex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1267 · prototype

```
cv::Subdiv2D::Vertex::Vertex()
```

Вхождение вызова · строки 1267–1267

```
1267 В теле другой функции вызывается Vertex(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-714666"></a>

## cv::Subdiv2D::Vertex::Vertex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1268 · prototype

```
cv::Subdiv2D::Vertex::Vertex(Point2f pt,bool isvirtual,int firstEdge=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-714667"></a>

## cv::Subdiv2D::Vertex::isvirtual

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1269 · prototype

```
bool cv::Subdiv2D::Vertex::isvirtual() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714668"></a>

## cv::Subdiv2D::Vertex::isfree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1270 · prototype

```
bool cv::Subdiv2D::Vertex::isfree() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714669"></a>

## cv::Subdiv2D::QuadEdge::QuadEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1279 · prototype

```
cv::Subdiv2D::QuadEdge::QuadEdge()
```

Вхождение вызова · строки 1279–1279

```
1279 В теле другой функции вызывается QuadEdge(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-714670"></a>

## cv::Subdiv2D::QuadEdge::QuadEdge

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1280 · prototype

```
cv::Subdiv2D::QuadEdge::QuadEdge(int edgeidx)
```

Реализация для этой записи пока не установлена.

<a id="sym-714671"></a>

## cv::Subdiv2D::QuadEdge::isfree

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1281 · prototype

```
bool cv::Subdiv2D::QuadEdge::isfree() const
```

Реализация для этой записи пока не установлена.

<a id="sym-714672"></a>

## cv::LineSegmentDetector::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1343 · prototype

```
CV_WRAP void cv::LineSegmentDetector::detect(InputArray image,OutputArray lines,OutputArray width=noArray (),OutputArray prec=noArray (),OutputArray nfa=noArray ())
```

Явное объявление · строки 1343–1343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714673"></a>

## cv::LineSegmentDetector::drawSegments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1352 · prototype

```
CV_WRAP void cv::LineSegmentDetector::drawSegments(InputOutputArray image,InputArray lines)
```

Явное объявление · строки 1352–1352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714674"></a>

## cv::LineSegmentDetector::compareSegments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1362 · prototype

```
CV_WRAP int cv::LineSegmentDetector::compareSegments(const Size & size,InputArray lines1,InputArray lines2,InputOutputArray image=noArray ())
```

Явное объявление · строки 1362–1362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714675"></a>

## cv::LineSegmentDetector::~LineSegmentDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1364 · function

```
cv::LineSegmentDetector::~LineSegmentDetector()
```

AST · строки 1364–1364

```
1364 Пустое тело функции.
```

<a id="sym-714676"></a>

## cv::createLineSegmentDetector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1381 · prototype

```
CV_EXPORTS_W Ptr<LineSegmentDetector> cv::createLineSegmentDetector(int refine=LSD_REFINE_STD,double scale=0.8,double sigma_scale=0.6,double quant=2.0,double ang_th=22.5,double log_eps=0,double density_th=0.7,int n_bins=1024)
```

Комментарий исходника

```
@brief Creates a smart pointer to a LineSegmentDetector object and initializes it.

The LineSegmentDetector algorithm is defined using the standard values. Only advanced users may want
to edit those, as to tailor it for their own application.

@param refine The way found lines will be refined, see #LineSegmentDetectorModes
@param scale The scale of the image that will be used to find the lines. Range (0..1].
@param sigma_scale Sigma for Gaussian filter. It is computed as sigma = sigma_scale/scale.
@param quant Bound to the quantization error on the gradient norm.
@param ang_th Gradient angle tolerance in degrees.
@param log_eps Detection threshold: -log10(NFA) \> log_eps. Used only when advance refinement is chosen.
@param density_th Minimal density of aligned region points in the enclosing rectangle.
@param n_bins Number of bins in pseudo-ordering of gradient modulus.
```

<a id="sym-714677"></a>

## cv::getGaussianKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1409 · prototype

```
CV_EXPORTS_W Mat cv::getGaussianKernel(int ksize,double sigma,int ktype=CV_64F)
```

Комментарий исходника

```
@brief Returns Gaussian filter coefficients.

The function computes and returns the \f$\texttt{ksize} \times 1\f$ matrix of Gaussian filter
coefficients:

\f[G_i= \alpha *e^{-(i-( \texttt{ksize} -1)/2)^2/(2* \texttt{sigma}^2)},\f]

where \f$i=0..\texttt{ksize}-1\f$ and \f$\alpha\f$ is the scale factor chosen so that \f$\sum_i G_i=1\f$.

Two of such generated kernels can be passed to sepFilter2D. Those functions automatically recognize
smoothing kernels (a symmetrical kernel with sum of weights equal to 1) and handle them accordingly.
You may also use the higher-level GaussianBlur.
@param ksize Aperture size. It should be odd ( \f$\texttt{ksize} \mod 2 = 1\f$ ) and positive.
@param sigma Gaussian standard deviation. If it is non-positive, it is computed from ksize as
`sigma = 0.3*((ksize-1)*0.5 - 1) + 0.8`.
@param ktype Type of filter coefficients. It can be CV_32F or CV_64F .
@sa  sepFilter2D, getDerivKernels, getStructuringElement, GaussianBlur
```

<a id="sym-714678"></a>

## cv::getDerivKernels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1429 · prototype

```
CV_EXPORTS_W void cv::getDerivKernels(OutputArray kx,OutputArray ky,int dx,int dy,int ksize,bool normalize=false,int ktype=CV_32F)
```

Комментарий исходника

```
@brief Returns filter coefficients for computing spatial image derivatives.

The function computes and returns the filter coefficients for spatial image derivatives. When
`ksize=FILTER_SCHARR`, the Scharr \f$3 \times 3\f$ kernels are generated (see #Scharr). Otherwise, Sobel
kernels are generated (see #Sobel). The filters are normally passed to #sepFilter2D or to

@param kx Output matrix of row filter coefficients. It has the type ktype .
@param ky Output matrix of column filter coefficients. It has the type ktype .
@param dx Derivative order in respect of x.
@param dy Derivative order in respect of y.
@param ksize Aperture size. It can be FILTER_SCHARR, 1, 3, 5, or 7.
@param normalize Flag indicating whether to normalize (scale down) the filter coefficients or not.
Theoretically, the coefficients should have the denominator \f$=2^{ksize*2-dx-dy-2}\f$. If you are
going to filter floating-point images, you are likely to use the normalized kernels. But if you
compute derivatives of an 8-bit image, store the results in a 16-bit image, and wish to preserve
all the fractional bits, you may want to set normalize=false .
@param ktype Type of filter coefficients. It can be CV_32f or CV_64F .
```

<a id="sym-714679"></a>

## cv::getGaborKernel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1446 · prototype

```
CV_EXPORTS_W Mat cv::getGaborKernel(Size ksize,double sigma,double theta,double lambd,double gamma,double psi=CV_PI * 0.5,int ktype=CV_64F)
```

Комментарий исходника

```
@brief Returns Gabor filter coefficients.

For more details about gabor filter equations and parameters, see: [Gabor
Filter](http://en.wikipedia.org/wiki/Gabor_filter).

@param ksize Size of the filter returned.
@param sigma Standard deviation of the gaussian envelope.
@param theta Orientation of the normal to the parallel stripes of a Gabor function.
@param lambd Wavelength of the sinusoidal factor.
@param gamma Spatial aspect ratio.
@param psi Phase offset.
@param ktype Type of filter coefficients. It can be CV_32F or CV_64F .
```

<a id="sym-714680"></a>

## cv::morphologyDefaultBorderValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1450 · function

```
Scalar cv::morphologyDefaultBorderValue()
```

Возвращает результат Scalar::all с аргументами DBL_MAX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1450–1450

```
1450 Возвращает Scalar::all(DBL_MAX)
```

<a id="sym-714681"></a>

## cv::getStructuringElement

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1465 · prototype

```
CV_EXPORTS_W Mat cv::getStructuringElement(int shape,Size ksize,Point anchor=Point (-1,-1))
```

Комментарий исходника

```
@brief Returns a structuring element of the specified size and shape for morphological operations.

The function constructs and returns the structuring element that can be further passed to #erode,
#dilate or #morphologyEx. But you can also construct an arbitrary binary mask yourself and use it as
the structuring element.

@param shape Element shape that could be one of #MorphShapes
@param ksize Size of the structuring element.
@param anchor Anchor position within the element. The default value \f$(-1, -1)\f$ means that the
anchor is at the center. Note that only the shape of a cross-shaped element depends on the anchor
position. In other cases the anchor just regulates how much the result of the morphological
operation is shifted.
```

<a id="sym-714682"></a>

## cv::medianBlur

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1487 · prototype

```
CV_EXPORTS_W void cv::medianBlur(InputArray src,OutputArray dst,int ksize)
```

Комментарий исходника

```
@brief Blurs an image using the median filter.

The function smoothes an image using the median filter with the \f$\texttt{ksize} \times
\texttt{ksize}\f$ aperture. Each channel of a multi-channel image is processed independently.
In-place operation is supported.

@note The median filter uses #BORDER_REPLICATE internally to cope with border pixels, see #BorderTypes

@param src input 1-, 3-, or 4-channel image; when ksize is 3 or 5, the image depth should be
CV_8U, CV_16U, or CV_32F, for larger aperture sizes, it can only be CV_8U.
@param dst destination array of the same size and type as src.
@param ksize aperture linear size; it must be odd and greater than 1, for example: 3, 5, 7 ...
@sa  bilateralFilter, blur, boxFilter, GaussianBlur
```

<a id="sym-714683"></a>

## cv::GaussianBlur

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1509 · prototype

```
CV_EXPORTS_W void cv::GaussianBlur(InputArray src,OutputArray dst,Size ksize,double sigmaX,double sigmaY=0,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Blurs an image using a Gaussian filter.

The function convolves the source image with the specified Gaussian kernel. In-place filtering is
supported.

@param src input image; the image can have any number of channels, which are processed
independently, but the depth should be CV_8U, CV_16U, CV_16S, CV_32F or CV_64F.
@param dst output image of the same size and type as src.
@param ksize Gaussian kernel size. ksize.width and ksize.height can differ but they both must be
positive and odd. Or, they can be zero's and then they are computed from sigma.
@param sigmaX Gaussian kernel standard deviation in X direction.
@param sigmaY Gaussian kernel standard deviation in Y direction; if sigmaY is zero, it is set to be
equal to sigmaX, if both sigmas are zeros, they are computed from ksize.width and ksize.height,
respectively (see #getGaussianKernel for details); to fully control the result regardless of
possible future modifications of all this semantics, it is recommended to specify all of ksize,
sigmaX, and sigmaY.
@param borderType pixel extrapolation method, see #BorderTypes. #BORDER_WRAP is not supported.

@sa  sepFilter2D, filter2D, blur, boxFilter, bilateralFilter, medianBlur
```

<a id="sym-714684"></a>

## cv::bilateralFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1541 · prototype

```
CV_EXPORTS_W void cv::bilateralFilter(InputArray src,OutputArray dst,int d,double sigmaColor,double sigmaSpace,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Applies the bilateral filter to an image.

The function applies bilateral filtering to the input image, as described in
http://www.dai.ed.ac.uk/CVonline/LOCAL_COPIES/MANDUCHI1/Bilateral_Filtering.html
bilateralFilter can reduce unwanted noise very well while keeping edges fairly sharp. However, it is
very slow compared to most filters.

_Sigma values_: For simplicity, you can set the 2 sigma values to be the same. If they are small (\<
10), the filter will not have much effect, whereas if they are large (\> 150), they will have a very
strong effect, making the image look "cartoonish".

_Filter size_: Large filters (d \> 5) are very slow, so it is recommended to use d=5 for real-time
applications, and perhaps d=9 for offline applications that need heavy noise filtering.

This filter does not work inplace.
@param src Source 8-bit or floating-point, 1-channel or 3-channel image.
@param dst Destination image of the same size and type as src .
@param d Diameter of each pixel neighborhood that is used during filtering. If it is non-positive,
it is computed from sigmaSpace.
@param sigmaColor Filter sigma in the color space. A larger value of the parameter means that
farther colors within the pixel neighborhood (see sigmaSpace) will be mixed together, resulting
in larger areas of semi-equal color.
@param sigmaSpace Filter sigma in the coordinate space. A larger value of the parameter means that
farther pixels will influence each other as long as their colors are close enough (see sigmaColor
). When d\>0, it specifies the neighborhood size regardless of sigmaSpace. Otherwise, d is
proportional to sigmaSpace.
@param borderType border mode used to extrapolate pixels outside of the image, see #BorderTypes
```

<a id="sym-714685"></a>

## cv::boxFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1569 · prototype

```
CV_EXPORTS_W void cv::boxFilter(InputArray src,OutputArray dst,int ddepth,Size ksize,Point anchor=Point (-1,-1),bool normalize=true,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Blurs an image using the box filter.

The function smooths an image using the kernel:

\f[\texttt{K} =  \alpha \begin{bmatrix} 1 & 1 & 1 &  \cdots & 1 & 1  \\ 1 & 1 & 1 &  \cdots & 1 & 1  \\ \hdotsfor{6} \\ 1 & 1 & 1 &  \cdots & 1 & 1 \end{bmatrix}\f]

where

\f[\alpha = \begin{cases} \frac{1}{\texttt{ksize.width*ksize.height}} & \texttt{when } \texttt{normalize=true}  \\1 & \texttt{otherwise}\end{cases}\f]

Unnormalized box filter is useful for computing various integral characteristics over each pixel
neighborhood, such as covariance matrices of image derivatives (used in dense optical flow
algorithms, and so on). If you need to compute pixel sums over variable-size windows, use #integral.

@param src input image.
@param dst output image of the same size and type as src.
@param ddepth the output image depth (-1 to use src.depth()).
@param ksize blurring kernel size.
@param anchor anchor point; default value Point(-1,-1) means that the anchor is at the kernel
center.
@param normalize flag, specifying whether the kernel is normalized by its area or not.
@param borderType border mode used to extrapolate pixels outside of the image, see #BorderTypes. #BORDER_WRAP is not supported.
@sa  blur, bilateralFilter, GaussianBlur, medianBlur, integral
```

<a id="sym-714686"></a>

## cv::sqrBoxFilter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1592 · prototype

```
CV_EXPORTS_W void cv::sqrBoxFilter(InputArray src,OutputArray dst,int ddepth,Size ksize,Point anchor=Point (-1,-1),bool normalize=true,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Calculates the normalized sum of squares of the pixel values overlapping the filter.

For every pixel \f$ (x, y) \f$ in the source image, the function calculates the sum of squares of those neighboring
pixel values which overlap the filter placed over the pixel \f$ (x, y) \f$.

The unnormalized square box filter can be useful in computing local image statistics such as the the local
variance and standard deviation around the neighborhood of a pixel.

@param src input image
@param dst output image of the same size and type as src
@param ddepth the output image depth (-1 to use src.depth())
@param ksize kernel size
@param anchor kernel anchor point. The default value of Point(-1, -1) denotes that the anchor is at the kernel
center.
@param normalize flag, specifying whether the kernel is to be normalized by it's area or not.
@param borderType border mode used to extrapolate pixels outside of the image, see #BorderTypes. #BORDER_WRAP is not supported.
@sa boxFilter
```

<a id="sym-714687"></a>

## cv::blur

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1615 · prototype

```
CV_EXPORTS_W void cv::blur(InputArray src,OutputArray dst,Size ksize,Point anchor=Point (-1,-1),int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Blurs an image using the normalized box filter.

The function smooths an image using the kernel:

\f[\texttt{K} =  \frac{1}{\texttt{ksize.width*ksize.height}} \begin{bmatrix} 1 & 1 & 1 &  \cdots & 1 & 1  \\ 1 & 1 & 1 &  \cdots & 1 & 1  \\ \hdotsfor{6} \\ 1 & 1 & 1 &  \cdots & 1 & 1  \\ \end{bmatrix}\f]

The call `blur(src, dst, ksize, anchor, borderType)` is equivalent to `boxFilter(src, dst, src.type(), ksize,
anchor, true, borderType)`.

@param src input image; it can have any number of channels, which are processed independently, but
the depth should be CV_8U, CV_16U, CV_16S, CV_32F or CV_64F.
@param dst output image of the same size and type as src.
@param ksize blurring kernel size.
@param anchor anchor point; default value Point(-1,-1) means that the anchor is at the kernel
center.
@param borderType border mode used to extrapolate pixels outside of the image, see #BorderTypes. #BORDER_WRAP is not supported.
@sa  boxFilter, bilateralFilter, GaussianBlur, medianBlur
```

<a id="sym-714688"></a>

## cv::filter2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1649 · prototype

```
CV_EXPORTS_W void cv::filter2D(InputArray src,OutputArray dst,int ddepth,InputArray kernel,Point anchor=Point (-1,-1),double delta=0,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Convolves an image with the kernel.

The function applies an arbitrary linear filter to an image. In-place operation is supported. When
the aperture is partially outside the image, the function interpolates outlier pixel values
according to the specified border mode.

The function does actually compute correlation, not the convolution:

\f[\texttt{dst} (x,y) =  \sum _{ \substack{0\leq x' < \texttt{kernel.cols}\\{0\leq y' < \texttt{kernel.rows}}}}  \texttt{kernel} (x',y')* \texttt{src} (x+x'- \texttt{anchor.x} ,y+y'- \texttt{anchor.y} )\f]

That is, the kernel is not mirrored around the anchor point. If you need a real convolution, flip
the kernel using #flip and set the new anchor to `(kernel.cols - anchor.x - 1, kernel.rows -
anchor.y - 1)`.

The function uses the DFT-based algorithm in case of sufficiently large kernels (~`11 x 11` or
larger) and the direct algorithm for small kernels.

@param src input image.
@param dst output image of the same size and the same number of channels as src.
@param ddepth desired depth of the destination image, see @ref filter_depths "combinations"
@param kernel convolution kernel (or rather a correlation kernel), a single-channel floating point
matrix; if you want to apply different kernels to different channels, split the image into
separate color planes using split and process them individually.
@param anchor anchor of the kernel that indicates the relative position of a filtered point within
the kernel; the anchor should lie within the kernel; default value (-1,-1) means that the anchor
is at the kernel center.
@param delta optional value added to the filtered pixels before storing them in dst.
@param borderType pixel extrapolation method, see #BorderTypes. #BORDER_WRAP is not supported.
@sa  sepFilter2D, dft, matchTemplate
```

<a id="sym-714689"></a>

## cv::sepFilter2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1670 · prototype

```
CV_EXPORTS_W void cv::sepFilter2D(InputArray src,OutputArray dst,int ddepth,InputArray kernelX,InputArray kernelY,Point anchor=Point (-1,-1),double delta=0,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Applies a separable linear filter to an image.

The function applies a separable linear filter to the image. That is, first, every row of src is
filtered with the 1D kernel kernelX. Then, every column of the result is filtered with the 1D
kernel kernelY. The final result shifted by delta is stored in dst .

@param src Source image.
@param dst Destination image of the same size and the same number of channels as src .
@param ddepth Destination image depth, see @ref filter_depths "combinations"
@param kernelX Coefficients for filtering each row.
@param kernelY Coefficients for filtering each column.
@param anchor Anchor position within the kernel. The default value \f$(-1,-1)\f$ means that the anchor
is at the kernel center.
@param delta Value added to the filtered results before storing them.
@param borderType Pixel extrapolation method, see #BorderTypes. #BORDER_WRAP is not supported.
@sa  filter2D, Sobel, GaussianBlur, boxFilter, blur
```

<a id="sym-714690"></a>

## cv::Sobel

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1723 · prototype

```
CV_EXPORTS_W void cv::Sobel(InputArray src,OutputArray dst,int ddepth,int dx,int dy,int ksize=3,double scale=1,double delta=0,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Calculates the first, second, third, or mixed image derivatives using an extended Sobel operator.

In all cases except one, the \f$\texttt{ksize} \times \texttt{ksize}\f$ separable kernel is used to
calculate the derivative. When \f$\texttt{ksize = 1}\f$, the \f$3 \times 1\f$ or \f$1 \times 3\f$
kernel is used (that is, no Gaussian smoothing is done). `ksize = 1` can only be used for the first
or the second x- or y- derivatives.

There is also the special value `ksize = #FILTER_SCHARR (-1)` that corresponds to the \f$3\times3\f$ Scharr
filter that may give more accurate results than the \f$3\times3\f$ Sobel. The Scharr aperture is

\f[\vecthreethree{-3}{0}{3}{-10}{0}{10}{-3}{0}{3}\f]

for the x-derivative, or transposed for the y-derivative.

The function calculates an image derivative by convolving the image with the appropriate kernel:

\f[\texttt{dst} =  \frac{\partial^{xorder+yorder} \texttt{src}}{\partial x^{xorder} \partial y^{yorder}}\f]

The Sobel operators combine Gaussian smoothing and differentiation, so the result is more or less
resistant to the noise. Most often, the function is called with ( xorder = 1, yorder = 0, ksize = 3)
or ( xorder = 0, yorder = 1, ksize = 3) to calculate the first x- or y- image derivative. The first
case corresponds to a kernel of:

\f[\vecthreethree{-1}{0}{1}{-2}{0}{2}{-1}{0}{1}\f]

The second case corresponds to a kernel of:

\f[\vecthreethree{-1}{-2}{-1}{0}{0}{0}{1}{2}{1}\f]

@param src input image.
@param dst output image of the same size and the same number of channels as src .
@param ddepth output image depth, see @ref filter_depths "combinations"; in the case of
8-bit input images it will result in truncated derivatives.
@param dx order of the derivative x.
@param dy order of the derivative y.
@param ksize size of the extended Sobel kernel; it must be 1, 3, 5, or 7.
@param scale optional scale factor for the computed derivative values; by default, no scaling is
applied (see #getDerivKernels for details).
@param delta optional delta value that is added to the results prior to storing them in dst.
@param borderType pixel extrapolation method, see #BorderTypes. #BORDER_WRAP is not supported.
@sa  Scharr, Laplacian, sepFilter2D, filter2D, GaussianBlur, cartToPolar
```

<a id="sym-714691"></a>

## cv::spatialGradient

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1747 · prototype

```
CV_EXPORTS_W void cv::spatialGradient(InputArray src,OutputArray dx,OutputArray dy,int ksize=3,int borderType=BORDER_DEFAULT)
```

Реализация для этой записи пока не установлена.

<a id="sym-714692"></a>

## cv::Scharr

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1773 · prototype

```
CV_EXPORTS_W void cv::Scharr(InputArray src,OutputArray dst,int ddepth,int dx,int dy,double scale=1,double delta=0,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Calculates the first x- or y- image derivative using Scharr operator.

The function computes the first x- or y- spatial image derivative using the Scharr operator. The
call

\f[\texttt{Scharr(src, dst, ddepth, dx, dy, scale, delta, borderType)}\f]

is equivalent to

\f[\texttt{Sobel(src, dst, ddepth, dx, dy, FILTER_SCHARR, scale, delta, borderType)} .\f]

@param src input image.
@param dst output image of the same size and the same number of channels as src.
@param ddepth output image depth, see @ref filter_depths "combinations"
@param dx order of the derivative x.
@param dy order of the derivative y.
@param scale optional scale factor for the computed derivative values; by default, no scaling is
applied (see #getDerivKernels for details).
@param delta optional delta value that is added to the results prior to storing them in dst.
@param borderType pixel extrapolation method, see #BorderTypes. #BORDER_WRAP is not supported.
@sa  cartToPolar
```

<a id="sym-714693"></a>

## cv::Laplacian

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1804 · prototype

```
CV_EXPORTS_W void cv::Laplacian(InputArray src,OutputArray dst,int ddepth,int ksize=1,double scale=1,double delta=0,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Calculates the Laplacian of an image.

The function calculates the Laplacian of the source image by adding up the second x and y
derivatives calculated using the Sobel operator:

\f[\texttt{dst} =  \Delta \texttt{src} =  \frac{\partial^2 \texttt{src}}{\partial x^2} +  \frac{\partial^2 \texttt{src}}{\partial y^2}\f]

This is done when `ksize > 1`. When `ksize == 1`, the Laplacian is computed by filtering the image
with the following \f$3 \times 3\f$ aperture:

\f[\vecthreethree {0}{1}{0}{1}{-4}{1}{0}{1}{0}\f]

@param src Source image.
@param dst Destination image of the same size and the same number of channels as src .
@param ddepth Desired depth of the destination image.
@param ksize Aperture size used to compute the second-derivative filters. See #getDerivKernels for
details. The size must be positive and odd.
@param scale Optional scale factor for the computed Laplacian values. By default, no scaling is
applied. See #getDerivKernels for details.
@param delta Optional delta value that is added to the results prior to storing them in dst .
@param borderType Pixel extrapolation method, see #BorderTypes. #BORDER_WRAP is not supported.
@sa  Sobel, Scharr
```

<a id="sym-714694"></a>

## cv::Canny

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1836 · prototype

```
CV_EXPORTS_W void cv::Canny(InputArray image,OutputArray edges,double threshold1,double threshold2,int apertureSize=3,bool L2gradient=false)
```

Комментарий исходника

```
@brief Finds edges in an image using the Canny algorithm @cite Canny86 .

The function finds edges in the input image and marks them in the output map edges using the
Canny algorithm. The smallest value between threshold1 and threshold2 is used for edge linking. The
largest value is used to find initial segments of strong edges. See
<http://en.wikipedia.org/wiki/Canny_edge_detector>

@param image 8-bit input image.
@param edges output edge map; single channels 8-bit image, which has the same size as image .
@param threshold1 first threshold for the hysteresis procedure.
@param threshold2 second threshold for the hysteresis procedure.
@param apertureSize aperture size for the Sobel operator.
@param L2gradient a flag, indicating whether a more accurate \f$L_2\f$ norm
\f$=\sqrt{(dI/dx)^2 + (dI/dy)^2}\f$ should be used to calculate the image gradient magnitude (
L2gradient=true ), or whether the default \f$L_1\f$ norm \f$=|dI/dx|+|dI/dy|\f$ is enough (
L2gradient=false ).
```

<a id="sym-714695"></a>

## cv::Canny

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1854 · prototype

```
CV_EXPORTS_W void cv::Canny(InputArray dx,InputArray dy,OutputArray edges,double threshold1,double threshold2,bool L2gradient=false)
```

Комментарий исходника

```
\overload

Finds edges in an image using the Canny algorithm with custom image gradient.

@param dx 16-bit x derivative of input image (CV_16SC1 or CV_16SC3).
@param dy 16-bit y derivative of input image (same type as dx).
@param edges output edge map; single channels 8-bit image, which has the same size as image .
@param threshold1 first threshold for the hysteresis procedure.
@param threshold2 second threshold for the hysteresis procedure.
@param L2gradient a flag, indicating whether a more accurate \f$L_2\f$ norm
\f$=\sqrt{(dI/dx)^2 + (dI/dy)^2}\f$ should be used to calculate the image gradient magnitude (
L2gradient=true ), or whether the default \f$L_1\f$ norm \f$=|dI/dx|+|dI/dy|\f$ is enough (
L2gradient=false ).
```

<a id="sym-714696"></a>

## cv::cornerMinEigenVal

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1872 · prototype

```
CV_EXPORTS_W void cv::cornerMinEigenVal(InputArray src,OutputArray dst,int blockSize,int ksize=3,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Calculates the minimal eigenvalue of gradient matrices for corner detection.

The function is similar to cornerEigenValsAndVecs but it calculates and stores only the minimal
eigenvalue of the covariance matrix of derivatives, that is, \f$\min(\lambda_1, \lambda_2)\f$ in terms
of the formulae in the cornerEigenValsAndVecs description.

@param src Input single-channel 8-bit or floating-point image.
@param dst Image to store the minimal eigenvalues. It has the type CV_32FC1 and the same size as
src .
@param blockSize Neighborhood size (see the details on #cornerEigenValsAndVecs ).
@param ksize Aperture parameter for the Sobel operator.
@param borderType Pixel extrapolation method. See #BorderTypes. #BORDER_WRAP is not supported.
```

<a id="sym-714697"></a>

## cv::cornerHarris

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1895 · prototype

```
CV_EXPORTS_W void cv::cornerHarris(InputArray src,OutputArray dst,int blockSize,int ksize,double k,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Harris corner detector.

The function runs the Harris corner detector on the image. Similarly to cornerMinEigenVal and
cornerEigenValsAndVecs , for each pixel \f$(x, y)\f$ it calculates a \f$2\times2\f$ gradient covariance
matrix \f$M^{(x,y)}\f$ over a \f$\texttt{blockSize} \times \texttt{blockSize}\f$ neighborhood. Then, it
computes the following characteristic:

\f[\texttt{dst} (x,y) =  \mathrm{det} M^{(x,y)} - k  \cdot \left ( \mathrm{tr} M^{(x,y)} \right )^2\f]

Corners in the image can be found as the local maxima of this response map.

@param src Input single-channel 8-bit or floating-point image.
@param dst Image to store the Harris detector responses. It has the type CV_32FC1 and the same
size as src .
@param blockSize Neighborhood size (see the details on #cornerEigenValsAndVecs ).
@param ksize Aperture parameter for the Sobel operator.
@param k Harris detector free parameter. See the formula above.
@param borderType Pixel extrapolation method. See #BorderTypes. #BORDER_WRAP is not supported.
```

<a id="sym-714698"></a>

## cv::cornerEigenValsAndVecs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1925 · prototype

```
CV_EXPORTS_W void cv::cornerEigenValsAndVecs(InputArray src,OutputArray dst,int blockSize,int ksize,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Calculates eigenvalues and eigenvectors of image blocks for corner detection.

For every pixel \f$p\f$ , the function cornerEigenValsAndVecs considers a blockSize \f$\times\f$ blockSize
neighborhood \f$S(p)\f$ . It calculates the covariation matrix of derivatives over the neighborhood as:

\f[M =  \begin{bmatrix} \sum _{S(p)}(dI/dx)^2 &  \sum _{S(p)}dI/dx dI/dy  \\ \sum _{S(p)}dI/dx dI/dy &  \sum _{S(p)}(dI/dy)^2 \end{bmatrix}\f]

where the derivatives are computed using the Sobel operator.

After that, it finds eigenvectors and eigenvalues of \f$M\f$ and stores them in the destination image as
\f$(\lambda_1, \lambda_2, x_1, y_1, x_2, y_2)\f$ where

-   \f$\lambda_1, \lambda_2\f$ are the non-sorted eigenvalues of \f$M\f$
-   \f$x_1, y_1\f$ are the eigenvectors corresponding to \f$\lambda_1\f$
-   \f$x_2, y_2\f$ are the eigenvectors corresponding to \f$\lambda_2\f$

The output of the function can be used for robust edge or corner detection.

@param src Input single-channel 8-bit or floating-point image.
@param dst Image to store the results. It has the same size as src and the type CV_32FC(6) .
@param blockSize Neighborhood size (see details below).
@param ksize Aperture parameter for the Sobel operator.
@param borderType Pixel extrapolation method. See #BorderTypes. #BORDER_WRAP is not supported.

@sa  cornerMinEigenVal, cornerHarris, preCornerDetect
```

<a id="sym-714699"></a>

## cv::preCornerDetect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1952 · prototype

```
CV_EXPORTS_W void cv::preCornerDetect(InputArray src,OutputArray dst,int ksize,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Calculates a feature map for corner detection.

The function calculates the complex spatial derivative-based function of the source image

\f[\texttt{dst} = (D_x  \texttt{src} )^2  \cdot D_{yy}  \texttt{src} + (D_y  \texttt{src} )^2  \cdot D_{xx}  \texttt{src} - 2 D_x  \texttt{src} \cdot D_y  \texttt{src} \cdot D_{xy}  \texttt{src}\f]

where \f$D_x\f$,\f$D_y\f$ are the first image derivatives, \f$D_{xx}\f$,\f$D_{yy}\f$ are the second image
derivatives, and \f$D_{xy}\f$ is the mixed derivative.

The corners can be found as local maximums of the functions, as shown below:
@code
Mat corners, dilated_corners;
preCornerDetect(image, corners, 3);
// dilation with 3x3 rectangular structuring element
dilate(corners, dilated_corners, Mat(), 1);
Mat corner_mask = corners == dilated_corners;
@endcode

@param src Source single-channel 8-bit of floating-point image.
@param dst Output image that has the type CV_32F and the same size as src .
@param ksize %Aperture size of the Sobel .
@param borderType Pixel extrapolation method. See #BorderTypes. #BORDER_WRAP is not supported.
```

<a id="sym-714700"></a>

## cv::cornerSubPix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 1995 · prototype

```
CV_EXPORTS_W void cv::cornerSubPix(InputArray image,InputOutputArray corners,Size winSize,Size zeroZone,TermCriteria criteria)
```

Комментарий исходника

```
@brief Refines the corner locations.

The function iterates to find the sub-pixel accurate location of corners or radial saddle
points as described in @cite forstner1987fast, and as shown on the figure below.

![image](pics/cornersubpix.png)

Sub-pixel accurate corner locator is based on the observation that every vector from the center \f$q\f$
to a point \f$p\f$ located within a neighborhood of \f$q\f$ is orthogonal to the image gradient at \f$p\f$
subject to image and measurement noise. Consider the expression:

\f[\epsilon _i = {DI_{p_i}}^T  \cdot (q - p_i)\f]

where \f${DI_{p_i}}\f$ is an image gradient at one of the points \f$p_i\f$ in a neighborhood of \f$q\f$ . The
value of \f$q\f$ is to be found so that \f$\epsilon_i\f$ is minimized. A system of equations may be set up
with \f$\epsilon_i\f$ set to zero:

\f[\sum _i(DI_{p_i}  \cdot {DI_{p_i}}^T) \cdot q -  \sum _i(DI_{p_i}  \cdot {DI_{p_i}}^T  \cdot p_i)\f]

where the gradients are summed within a neighborhood ("search window") of \f$q\f$ . Calling the first
gradient term \f$G\f$ and the second gradient term \f$b\f$ gives:

\f[q = G^{-1}  \cdot b\f]

The algorithm sets the center of the neighborhood window at this new center \f$q\f$ and then iterates
until the center stays within a set threshold.

@param image Input single-channel, 8-bit or float image.
@param corners Initial coordinates of the input corners and refined coordinates provided for
output.
@param winSize Half of the side length of the search window. For example, if winSize=Size(5,5) ,
then a \f$(5*2+1) \times (5*2+1) = 11 \times 11\f$ search window is used.
@param zeroZone Half of the size of the dead region in the middle of the search zone over which
the summation in the formula below is not done. It is used sometimes to avoid possible
singularities of the autocorrelation matrix. The value of (-1,-1) indicates that there is no such
a size.
@param criteria Criteria for termination of the iterative process of corner refinement. That is,
the process of corner position refinement stops either after criteria.maxCount iterations or when
the corner position moves by less than criteria.epsilon on some iteration.
```

<a id="sym-714701"></a>

## cv::goodFeaturesToTrack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2043 · prototype

```
CV_EXPORTS_W void cv::goodFeaturesToTrack(InputArray image,OutputArray corners,int maxCorners,double qualityLevel,double minDistance,InputArray mask=noArray (),int blockSize=3,bool useHarrisDetector=false,double k=0.04)
```

Реализация для этой записи пока не установлена.

<a id="sym-714702"></a>

## cv::goodFeaturesToTrack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2048 · prototype

```
CV_EXPORTS_W void cv::goodFeaturesToTrack(InputArray image,OutputArray corners,int maxCorners,double qualityLevel,double minDistance,InputArray mask,int blockSize,int gradientSize,bool useHarrisDetector=false,double k=0.04)
```

Реализация для этой записи пока не установлена.

<a id="sym-714703"></a>

## cv::CV_WRAP_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2079 · prototype

```
CV_EXPORTS cv::CV_WRAP_AS(goodFeaturesToTrackWithQuality)
```

[Одноимённые определения макроса](macros.md#macro-215)

Комментарий исходника

```
@brief Same as above, but returns also quality measure of the detected corners.

@param image Input 8-bit or floating-point 32-bit, single-channel image.
@param corners Output vector of detected corners.
@param maxCorners Maximum number of corners to return. If there are more corners than are found,
the strongest of them is returned. `maxCorners <= 0` implies that no limit on the maximum is set
and all detected corners are returned.
@param qualityLevel Parameter characterizing the minimal accepted quality of image corners. The
parameter value is multiplied by the best corner quality measure, which is the minimal eigenvalue
(see #cornerMinEigenVal ) or the Harris function response (see #cornerHarris ). The corners with the
quality measure less than the product are rejected. For example, if the best corner has the
quality measure = 1500, and the qualityLevel=0.01 , then all the corners with the quality measure
less than 15 are rejected.
@param minDistance Minimum possible Euclidean distance between the returned corners.
@param mask Region of interest. If the image is not empty (it needs to have the type
CV_8UC1 and the same size as image ), it specifies the region in which the corners are detected.
@param cornersQuality Output vector of quality measure of the detected corners.
@param blockSize Size of an average block for computing a derivative covariation matrix over each
pixel neighborhood. See cornerEigenValsAndVecs .
@param gradientSize Aperture parameter for the Sobel operator used for derivatives computation.
See cornerEigenValsAndVecs .
@param useHarrisDetector Parameter indicating whether to use a Harris detector (see #cornerHarris)
or #cornerMinEigenVal.
@param k Free parameter of the Harris detector.
```

<a id="sym-714704"></a>

## cv::HoughLines

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2116 · prototype

```
CV_EXPORTS_W void cv::HoughLines(InputArray image,OutputArray lines,double rho,double theta,int threshold,double srn=0,double stn=0,double min_theta=0,double max_theta=CV_PI)
```

Комментарий исходника

```
@brief Finds lines in a binary image using the standard Hough transform.

The function implements the standard or standard multi-scale Hough transform algorithm for line
detection. See <http://homepages.inf.ed.ac.uk/rbf/HIPR2/hough.htm> for a good explanation of Hough
transform.

@param image 8-bit, single-channel binary source image. The image may be modified by the function.
@param lines Output vector of lines. Each line is represented by a 2 or 3 element vector
\f$(\rho, \theta)\f$ or \f$(\rho, \theta, \textrm{votes})\f$ . \f$\rho\f$ is the distance from the coordinate origin \f$(0,0)\f$ (top-left corner of
the image). \f$\theta\f$ is the line rotation angle in radians (
\f$0 \sim \textrm{vertical line}, \pi/2 \sim \textrm{horizontal line}\f$ ).
\f$\textrm{votes}\f$ is the value of accumulator.
@param rho Distance resolution of the accumulator in pixels.
@param theta Angle resolution of the accumulator in radians.
@param threshold Accumulator threshold parameter. Only those lines are returned that get enough
votes ( \f$>\texttt{threshold}\f$ ).
@param srn For the multi-scale Hough transform, it is a divisor for the distance resolution rho .
The coarse accumulator distance resolution is rho and the accurate accumulator resolution is
rho/srn . If both srn=0 and stn=0 , the classical Hough transform is used. Otherwise, both these
parameters should be positive.
@param stn For the multi-scale Hough transform, it is a divisor for the distance resolution theta.
@param min_theta For standard and multi-scale Hough transform, minimum angle to check for lines.
Must fall between 0 and max_theta.
@param max_theta For standard and multi-scale Hough transform, maximum angle to check for lines.
Must fall between min_theta and CV_PI.
```

<a id="sym-714705"></a>

## cv::HoughLinesP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2149 · prototype

```
CV_EXPORTS_W void cv::HoughLinesP(InputArray image,OutputArray lines,double rho,double theta,int threshold,double minLineLength=0,double maxLineGap=0)
```

Комментарий исходника

```
@brief Finds line segments in a binary image using the probabilistic Hough transform.

The function implements the probabilistic Hough transform algorithm for line detection, described
in @cite Matas00

See the line detection example below:
@include snippets/imgproc_HoughLinesP.cpp
This is a sample picture the function parameters have been tuned for:

![image](pics/building.jpg)

And this is the output of the above program in case of the probabilistic Hough transform:

![image](pics/houghp.png)

@param image 8-bit, single-channel binary source image. The image may be modified by the function.
@param lines Output vector of lines. Each line is represented by a 4-element vector
\f$(x_1, y_1, x_2, y_2)\f$ , where \f$(x_1,y_1)\f$ and \f$(x_2, y_2)\f$ are the ending points of each detected
line segment.
@param rho Distance resolution of the accumulator in pixels.
@param theta Angle resolution of the accumulator in radians.
@param threshold Accumulator threshold parameter. Only those lines are returned that get enough
votes ( \f$>\texttt{threshold}\f$ ).
@param minLineLength Minimum line length. Line segments shorter than that are rejected.
@param maxLineGap Maximum allowed gap between points on the same line to link them.

@sa LineSegmentDetector
```

<a id="sym-714706"></a>

## cv::HoughLinesPointSet

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2170 · prototype

```
CV_EXPORTS_W void cv::HoughLinesPointSet(InputArray point,OutputArray lines,int lines_max,int threshold,double min_rho,double max_rho,double rho_step,double min_theta,double max_theta,double theta_step)
```

Комментарий исходника

```
@brief Finds lines in a set of points using the standard Hough transform.

The function finds lines in a set of points using a modification of the Hough transform.
@include snippets/imgproc_HoughLinesPointSet.cpp
@param point Input vector of points. Each vector must be encoded as a Point vector \f$(x,y)\f$. Type must be CV_32FC2 or CV_32SC2.
@param lines Output vector of found lines. Each vector is encoded as a vector<Vec3d> \f$(votes, rho, theta)\f$.
The larger the value of 'votes', the higher the reliability of the Hough line.
@param lines_max Max count of Hough lines.
@param threshold Accumulator threshold parameter. Only those lines are returned that get enough
votes ( \f$>\texttt{threshold}\f$ ).
@param min_rho Minimum value for \f$\rho\f$ for the accumulator (Note: \f$\rho\f$ can be negative. The absolute value \f$|\rho|\f$ is the distance of a line to the origin.).
@param max_rho Maximum value for \f$\rho\f$ for the accumulator.
@param rho_step Distance resolution of the accumulator.
@param min_theta Minimum angle value of the accumulator in radians.
@param max_theta Maximum angle value of the accumulator in radians.
@param theta_step Angle resolution of the accumulator in radians.
```

<a id="sym-714707"></a>

## cv::HoughCircles

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2221 · prototype

```
CV_EXPORTS_W void cv::HoughCircles(InputArray image,OutputArray circles,int method,double dp,double minDist,double param1=100,double param2=100,int minRadius=0,int maxRadius=0)
```

Комментарий исходника

```
@brief Finds circles in a grayscale image using the Hough transform.

The function finds circles in a grayscale image using a modification of the Hough transform.

Example: :
@include snippets/imgproc_HoughLinesCircles.cpp

@note Usually the function detects the centers of circles well. However, it may fail to find correct
radii. You can assist to the function by specifying the radius range ( minRadius and maxRadius ) if
you know it. Or, in the case of #HOUGH_GRADIENT method you may set maxRadius to a negative number
to return centers only without radius search, and find the correct radius using an additional procedure.

It also helps to smooth image a bit unless it's already soft. For example,
GaussianBlur() with 7x7 kernel and 1.5x1.5 sigma or similar blurring may help.

@param image 8-bit, single-channel, grayscale input image.
@param circles Output vector of found circles. Each vector is encoded as  3 or 4 element
floating-point vector \f$(x, y, radius)\f$ or \f$(x, y, radius, votes)\f$ .
@param method Detection method, see #HoughModes. The available methods are #HOUGH_GRADIENT and #HOUGH_GRADIENT_ALT.
@param dp Inverse ratio of the accumulator resolution to the image resolution. For example, if
dp=1 , the accumulator has the same resolution as the input image. If dp=2 , the accumulator has
half as big width and height. For #HOUGH_GRADIENT_ALT the recommended value is dp=1.5,
unless some small very circles need to be detected.
@param minDist Minimum distance between the centers of the detected circles. If the parameter is
too small, multiple neighbor circles may be falsely detected in addition to a true one. If it is
too large, some circles may be missed.
@param param1 First method-specific parameter. In case of #HOUGH_GRADIENT and #HOUGH_GRADIENT_ALT,
it is the higher threshold of the two passed to the Canny edge detector (the lower one is twice smaller).
Note that #HOUGH_GRADIENT_ALT uses #Scharr algorithm to compute image derivatives, so the threshold value
shough normally be higher, such as 300 or normally exposed and contrasty images.
@param param2 Second method-specific parameter. In case of #HOUGH_GRADIENT, it is the
accumulator threshold for the circle centers at the detection stage. The smaller it is, the more
false circles may be detected. Circles, corresponding to the larger accumulator values, will be
returned first. In the case of #HOUGH_GRADIENT_ALT algorithm, this is the circle "perfectness" measure.
The closer it to 1, the better shaped circles algorithm selects. In most cases 0.9 should be fine.
If you want get better detection of small circles, you may decrease it to 0.85, 0.8 or even less.
But then also try to limit the search range [minRadius, maxRadius] to avoid many false circles.
@param minRadius Minimum circle radius.
@param maxRadius Maximum circle radius. If <= 0, uses the maximum image dimension. If < 0, #HOUGH_GRADIENT returns
centers without finding the radius. #HOUGH_GRADIENT_ALT always computes circle radiuses.

@sa fitEllipse, minEnclosingCircle
```

<a id="sym-714708"></a>

## cv::erode

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2259 · prototype

```
CV_EXPORTS_W void cv::erode(InputArray src,OutputArray dst,InputArray kernel,Point anchor=Point (-1,-1),int iterations=1,int borderType=BORDER_CONSTANT,const Scalar & borderValue=morphologyDefaultBorderValue ())
```

Комментарий исходника

```
@brief Erodes an image by using a specific structuring element.

The function erodes the source image using the specified structuring element that determines the
shape of a pixel neighborhood over which the minimum is taken:

\f[\texttt{dst} (x,y) =  \min _{(x',y'):  \, \texttt{element} (x',y') \ne0 } \texttt{src} (x+x',y+y')\f]

The function supports the in-place mode. Erosion can be applied several ( iterations ) times. In
case of multi-channel images, each channel is processed independently.

@param src input image; the number of channels can be arbitrary, but the depth should be one of
CV_8U, CV_16U, CV_16S, CV_32F or CV_64F.
@param dst output image of the same size and type as src.
@param kernel structuring element used for erosion; if `element=Mat()`, a `3 x 3` rectangular
structuring element is used. Kernel can be created using #getStructuringElement.
@param anchor position of the anchor within the element; default value (-1, -1) means that the
anchor is at the element center.
@param iterations number of times erosion is applied.
@param borderType pixel extrapolation method, see #BorderTypes. #BORDER_WRAP is not supported.
@param borderValue border value in case of a constant border
@sa  dilate, morphologyEx, getStructuringElement
```

<a id="sym-714709"></a>

## cv::dilate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2291 · prototype

```
CV_EXPORTS_W void cv::dilate(InputArray src,OutputArray dst,InputArray kernel,Point anchor=Point (-1,-1),int iterations=1,int borderType=BORDER_CONSTANT,const Scalar & borderValue=morphologyDefaultBorderValue ())
```

Комментарий исходника

```
@brief Dilates an image by using a specific structuring element.

The function dilates the source image using the specified structuring element that determines the
shape of a pixel neighborhood over which the maximum is taken:
\f[\texttt{dst} (x,y) =  \max _{(x',y'):  \, \texttt{element} (x',y') \ne0 } \texttt{src} (x+x',y+y')\f]

The function supports the in-place mode. Dilation can be applied several ( iterations ) times. In
case of multi-channel images, each channel is processed independently.

@param src input image; the number of channels can be arbitrary, but the depth should be one of
CV_8U, CV_16U, CV_16S, CV_32F or CV_64F.
@param dst output image of the same size and type as src.
@param kernel structuring element used for dilation; if elemenat=Mat(), a 3 x 3 rectangular
structuring element is used. Kernel can be created using #getStructuringElement
@param anchor position of the anchor within the element; default value (-1, -1) means that the
anchor is at the element center.
@param iterations number of times dilation is applied.
@param borderType pixel extrapolation method, see #BorderTypes. #BORDER_WRAP is not suported.
@param borderValue border value in case of a constant border
@sa  erode, morphologyEx, getStructuringElement
```

<a id="sym-714710"></a>

## cv::morphologyEx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2320 · prototype

```
CV_EXPORTS_W void cv::morphologyEx(InputArray src,OutputArray dst,int op,InputArray kernel,Point anchor=Point (-1,-1),int iterations=1,int borderType=BORDER_CONSTANT,const Scalar & borderValue=morphologyDefaultBorderValue ())
```

Комментарий исходника

```
@brief Performs advanced morphological transformations.

The function cv::morphologyEx can perform advanced morphological transformations using an erosion and dilation as
basic operations.

Any of the operations can be done in-place. In case of multi-channel images, each channel is
processed independently.

@param src Source image. The number of channels can be arbitrary. The depth should be one of
CV_8U, CV_16U, CV_16S, CV_32F or CV_64F.
@param dst Destination image of the same size and type as source image.
@param op Type of a morphological operation, see #MorphTypes
@param kernel Structuring element. It can be created using #getStructuringElement.
@param anchor Anchor position with the kernel. Negative values mean that the anchor is at the
kernel center.
@param iterations Number of times erosion and dilation are applied.
@param borderType Pixel extrapolation method, see #BorderTypes. #BORDER_WRAP is not supported.
@param borderValue Border value in case of a constant border. The default value has a special
meaning.
@sa  dilate, erode, getStructuringElement
@note The number of iterations is the number of times erosion or dilatation operation will be applied.
For instance, an opening operation (#MORPH_OPEN) with two iterations is equivalent to apply
successively: erode -> erode -> dilate -> dilate (and not erode -> dilate -> erode -> dilate).
```

<a id="sym-714711"></a>

## cv::resize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2365 · prototype

```
CV_EXPORTS_W void cv::resize(InputArray src,OutputArray dst,Size dsize,double fx=0,double fy=0,int interpolation=INTER_LINEAR)
```

Комментарий исходника

```
@brief Resizes an image.

The function resize resizes the image src down to or up to the specified size. Note that the
initial dst type or size are not taken into account. Instead, the size and type are derived from
the `src`,`dsize`,`fx`, and `fy`. If you want to resize src so that it fits the pre-created dst,
you may call the function as follows:
@code
// explicitly specify dsize=dst.size(); fx and fy will be computed from that.
resize(src, dst, dst.size(), 0, 0, interpolation);
@endcode
If you want to decimate the image by factor of 2 in each direction, you can call the function this
way:
@code
// specify fx and fy and let the function compute the destination image size.
resize(src, dst, Size(), 0.5, 0.5, interpolation);
@endcode
To shrink an image, it will generally look best with #INTER_AREA interpolation, whereas to
enlarge an image, it will generally look best with c#INTER_CUBIC (slow) or #INTER_LINEAR
(faster but still looks OK).

@param src input image.
@param dst output image; it has the size dsize (when it is non-zero) or the size computed from
src.size(), fx, and fy; the type of dst is the same as of src.
@param dsize output image size; if it equals zero (`None` in Python), it is computed as:
\f[\texttt{dsize = Size(round(fx*src.cols), round(fy*src.rows))}\f]
Either dsize or both fx and fy must be non-zero.
@param fx scale factor along the horizontal axis; when it equals 0, it is computed as
\f[\texttt{(double)dsize.width/src.cols}\f]
@param fy scale factor along the vertical axis; when it equals 0, it is computed as
\f[\texttt{(double)dsize.height/src.rows}\f]
@param interpolation interpolation method, see #InterpolationFlags

@sa  warpAffine, warpPerspective, remap
```

<a id="sym-714712"></a>

## cv::warpAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2393 · prototype

```
CV_EXPORTS_W void cv::warpAffine(InputArray src,OutputArray dst,InputArray M,Size dsize,int flags=INTER_LINEAR,int borderMode=BORDER_CONSTANT,const Scalar & borderValue=Scalar ())
```

Комментарий исходника

```
@brief Applies an affine transformation to an image.

The function warpAffine transforms the source image using the specified matrix:

\f[\texttt{dst} (x,y) =  \texttt{src} ( \texttt{M} _{11} x +  \texttt{M} _{12} y +  \texttt{M} _{13}, \texttt{M} _{21} x +  \texttt{M} _{22} y +  \texttt{M} _{23})\f]

when the flag #WARP_INVERSE_MAP is set. Otherwise, the transformation is first inverted
with #invertAffineTransform and then put in the formula above instead of M. The function cannot
operate in-place.

@param src input image.
@param dst output image that has the size dsize and the same type as src .
@param M \f$2\times 3\f$ transformation matrix.
@param dsize size of the output image.
@param flags combination of interpolation methods (see #InterpolationFlags) and the optional
flag #WARP_INVERSE_MAP that means that M is the inverse transformation (
\f$\texttt{dst}\rightarrow\texttt{src}\f$ ).
@param borderMode pixel extrapolation method (see #BorderTypes); when
borderMode=#BORDER_TRANSPARENT, it means that the pixels in the destination image corresponding to
the "outliers" in the source image are not modified by the function.
@param borderValue value used in case of a constant border; by default, it is 0.

@sa  warpPerspective, resize, remap, getRectSubPix, transform
```

<a id="sym-714713"></a>

## cv::warpPerspective

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2425 · prototype

```
CV_EXPORTS_W void cv::warpPerspective(InputArray src,OutputArray dst,InputArray M,Size dsize,int flags=INTER_LINEAR,int borderMode=BORDER_CONSTANT,const Scalar & borderValue=Scalar ())
```

Комментарий исходника

```
@brief Applies a perspective transformation to an image.

The function warpPerspective transforms the source image using the specified matrix:

\f[\texttt{dst} (x,y) =  \texttt{src} \left ( \frac{M_{11} x + M_{12} y + M_{13}}{M_{31} x + M_{32} y + M_{33}} ,
\frac{M_{21} x + M_{22} y + M_{23}}{M_{31} x + M_{32} y + M_{33}} \right )\f]

when the flag #WARP_INVERSE_MAP is set. Otherwise, the transformation is first inverted with invert
and then put in the formula above instead of M. The function cannot operate in-place.

@param src input image.
@param dst output image that has the size dsize and the same type as src .
@param M \f$3\times 3\f$ transformation matrix.
@param dsize size of the output image.
@param flags combination of interpolation methods (#INTER_LINEAR or #INTER_NEAREST) and the
optional flag #WARP_INVERSE_MAP, that sets M as the inverse transformation (
\f$\texttt{dst}\rightarrow\texttt{src}\f$ ).
@param borderMode pixel extrapolation method (#BORDER_CONSTANT or #BORDER_REPLICATE).
@param borderValue value used in case of a constant border; by default, it equals 0.

@sa  warpAffine, resize, remap, getRectSubPix, perspectiveTransform
```

<a id="sym-714714"></a>

## cv::remap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2463 · prototype

```
CV_EXPORTS_W void cv::remap(InputArray src,OutputArray dst,InputArray map1,InputArray map2,int interpolation,int borderMode=BORDER_CONSTANT,const Scalar & borderValue=Scalar ())
```

Комментарий исходника

```
@brief Applies a generic geometrical transformation to an image.

The function remap transforms the source image using the specified map:

\f[\texttt{dst} (x,y) =  \texttt{src} (map_x(x,y),map_y(x,y))\f]

where values of pixels with non-integer coordinates are computed using one of available
interpolation methods. \f$map_x\f$ and \f$map_y\f$ can be encoded as separate floating-point maps
in \f$map_1\f$ and \f$map_2\f$ respectively, or interleaved floating-point maps of \f$(x,y)\f$ in
\f$map_1\f$, or fixed-point maps created by using convertMaps. The reason you might want to
convert from floating to fixed-point representations of a map is that they can yield much faster
(\~2x) remapping operations. In the converted case, \f$map_1\f$ contains pairs (cvFloor(x),
cvFloor(y)) and \f$map_2\f$ contains indices in a table of interpolation coefficients.

This function cannot operate in-place.

@param src Source image.
@param dst Destination image. It has the same size as map1 and the same type as src .
@param map1 The first map of either (x,y) points or just x values having the type CV_16SC2 ,
CV_32FC1, or CV_32FC2. See convertMaps for details on converting a floating point
representation to fixed-point for speed.
@param map2 The second map of y values having the type CV_16UC1, CV_32FC1, or none (empty map
if map1 is (x,y) points), respectively.
@param interpolation Interpolation method (see #InterpolationFlags). The methods #INTER_AREA
and #INTER_LINEAR_EXACT are not supported by this function.
@param borderMode Pixel extrapolation method (see #BorderTypes). When
borderMode=#BORDER_TRANSPARENT, it means that the pixels in the destination image that
corresponds to the "outliers" in the source image are not modified by the function.
@param borderValue Value used in case of a constant border. By default, it is 0.
@note
Due to current implementation limitations the size of an input and output images should be less than 32767x32767.
```

<a id="sym-714715"></a>

## cv::convertMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2498 · prototype

```
CV_EXPORTS_W void cv::convertMaps(InputArray map1,InputArray map2,OutputArray dstmap1,OutputArray dstmap2,int dstmap1type,bool nninterpolation=false)
```

Комментарий исходника

```
@brief Converts image transformation maps from one representation to another.

The function converts a pair of maps for remap from one representation to another. The following
options ( (map1.type(), map2.type()) \f$\rightarrow\f$ (dstmap1.type(), dstmap2.type()) ) are
supported:

- \f$\texttt{(CV_32FC1, CV_32FC1)} \rightarrow \texttt{(CV_16SC2, CV_16UC1)}\f$. This is the
most frequently used conversion operation, in which the original floating-point maps (see remap )
are converted to a more compact and much faster fixed-point representation. The first output array
contains the rounded coordinates and the second array (created only when nninterpolation=false )
contains indices in the interpolation tables.

- \f$\texttt{(CV_32FC2)} \rightarrow \texttt{(CV_16SC2, CV_16UC1)}\f$. The same as above but
the original maps are stored in one 2-channel matrix.

- Reverse conversion. Obviously, the reconstructed floating-point maps will not be exactly the same
as the originals.

@param map1 The first input map of type CV_16SC2, CV_32FC1, or CV_32FC2 .
@param map2 The second input map of type CV_16UC1, CV_32FC1, or none (empty matrix),
respectively.
@param dstmap1 The first output map that has the type dstmap1type and the same size as src .
@param dstmap2 The second output map.
@param dstmap1type Type of the first output map that should be CV_16SC2, CV_32FC1, or
CV_32FC2 .
@param nninterpolation Flag indicating whether the fixed-point maps are used for the
nearest-neighbor or for a more complex interpolation.

@sa  remap, undistort, initUndistortRectifyMap
```

<a id="sym-714716"></a>

## cv::getRotationMatrix2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2521 · prototype

```
CV_EXPORTS_W Mat cv::getRotationMatrix2D(Point2f center,double angle,double scale)
```

Комментарий исходника

```
@brief Calculates an affine matrix of 2D rotation.

The function calculates the following matrix:

\f[\begin{bmatrix} \alpha &  \beta & (1- \alpha )  \cdot \texttt{center.x} -  \beta \cdot \texttt{center.y} \\ - \beta &  \alpha &  \beta \cdot \texttt{center.x} + (1- \alpha )  \cdot \texttt{center.y} \end{bmatrix}\f]

where

\f[\begin{array}{l} \alpha =  \texttt{scale} \cdot \cos \texttt{angle} , \\ \beta =  \texttt{scale} \cdot \sin \texttt{angle} \end{array}\f]

The transformation maps the rotation center to itself. If this is not the target, adjust the shift.

@param center Center of the rotation in the source image.
@param angle Rotation angle in degrees. Positive values mean counter-clockwise rotation (the
coordinate origin is assumed to be the top-left corner).
@param scale Isotropic scale factor.

@sa  getAffineTransform, warpAffine, transform
```

<a id="sym-714717"></a>

## cv::getRotationMatrix2D_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2524 · prototype

```
CV_EXPORTS Matx23d cv::getRotationMatrix2D_(Point2f center,double angle,double scale)
```

Комментарий исходника

```
@sa getRotationMatrix2D
```

<a id="sym-714718"></a>

## cv::getRotationMatrix2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2527 · function

```
Mat cv::getRotationMatrix2D(Point2f center,double angle,double scale)
```

AST · строки 2527–2530

```
2529 Возвращает Mat(getRotationMatrix2D_(center, angle, scale), true)
```

<a id="sym-714719"></a>

## cv::getAffineTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2547 · prototype

```
CV_EXPORTS Mat cv::getAffineTransform(const Point2f src[],const Point2f dst[])
```

Комментарий исходника

```
@brief Calculates an affine transform from three pairs of the corresponding points.

The function calculates the \f$2 \times 3\f$ matrix of an affine transform so that:

\f[\begin{bmatrix} x'_i \\ y'_i \end{bmatrix} = \texttt{map_matrix} \cdot \begin{bmatrix} x_i \\ y_i \\ 1 \end{bmatrix}\f]

where

\f[dst(i)=(x'_i,y'_i), src(i)=(x_i, y_i), i=0,1,2\f]

@param src Coordinates of triangle vertices in the source image.
@param dst Coordinates of the corresponding triangle vertices in the destination image.

@sa  warpAffine, transform
```

<a id="sym-714720"></a>

## cv::invertAffineTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2560 · prototype

```
CV_EXPORTS_W void cv::invertAffineTransform(InputArray M,OutputArray iM)
```

Комментарий исходника

```
@brief Inverts an affine transformation.

The function computes an inverse affine transformation represented by \f$2 \times 3\f$ matrix M:

\f[\begin{bmatrix} a_{11} & a_{12} & b_1  \\ a_{21} & a_{22} & b_2 \end{bmatrix}\f]

The result is also a \f$2 \times 3\f$ matrix of the same type as M.

@param M Original affine transformation.
@param iM Output reverse affine transformation.
```

<a id="sym-714721"></a>

## cv::getPerspectiveTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2578 · prototype

```
CV_EXPORTS_W Mat cv::getPerspectiveTransform(InputArray src,InputArray dst,int solveMethod=DECOMP_LU)
```

Комментарий исходника

```
@brief Calculates a perspective transform from four pairs of the corresponding points.

The function calculates the \f$3 \times 3\f$ matrix of a perspective transform so that:

\f[\begin{bmatrix} t_i x'_i \\ t_i y'_i \\ t_i \end{bmatrix} = \texttt{map_matrix} \cdot \begin{bmatrix} x_i \\ y_i \\ 1 \end{bmatrix}\f]

where

\f[dst(i)=(x'_i,y'_i), src(i)=(x_i, y_i), i=0,1,2,3\f]

@param src Coordinates of quadrangle vertices in the source image.
@param dst Coordinates of the corresponding quadrangle vertices in the destination image.
@param solveMethod method passed to cv::solve (#DecompTypes)

@sa  findHomography, warpPerspective, perspectiveTransform
```

<a id="sym-714722"></a>

## cv::getPerspectiveTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2581 · prototype

```
CV_EXPORTS Mat cv::getPerspectiveTransform(const Point2f src[],const Point2f dst[],int solveMethod=DECOMP_LU)
```

Комментарий исходника

```
@overload
```

<a id="sym-714723"></a>

## cv::getAffineTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2584 · prototype

```
CV_EXPORTS_W Mat cv::getAffineTransform(InputArray src,InputArray dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-714724"></a>

## cv::getRectSubPix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2606 · prototype

```
CV_EXPORTS_W void cv::getRectSubPix(InputArray image,Size patchSize,Point2f center,OutputArray patch,int patchType=-1)
```

Комментарий исходника

```
@brief Retrieves a pixel rectangle from an image with sub-pixel accuracy.

The function getRectSubPix extracts pixels from src:

\f[patch(x, y) = src(x +  \texttt{center.x} - ( \texttt{dst.cols} -1)*0.5, y +  \texttt{center.y} - ( \texttt{dst.rows} -1)*0.5)\f]

where the values of the pixels at non-integer coordinates are retrieved using bilinear
interpolation. Every channel of multi-channel images is processed independently. Also
the image should be a single channel or three channel image. While the center of the
rectangle must be inside the image, parts of the rectangle may be outside.

@param image Source image.
@param patchSize Size of the extracted patch.
@param center Floating point coordinates of the center of the extracted rectangle within the
source image. The center must be inside the image.
@param patch Extracted patch that has the size patchSize and the same number of channels as src .
@param patchType Depth of the extracted pixels. By default, they have the same depth as src .

@sa  warpAffine, warpPerspective
```

<a id="sym-714725"></a>

## cv::logPolar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2652 · prototype

```
CV_EXPORTS_W void cv::logPolar(InputArray src,OutputArray dst,Point2f center,double M,int flags)
```

Комментарий исходника

```
@brief Remaps an image to semilog-polar coordinates space.

@deprecated This function produces same result as cv::warpPolar(src, dst, src.size(), center, maxRadius, flags+WARP_POLAR_LOG);

@internal
Transform the source image using the following transformation (See @ref polar_remaps_reference_image "Polar remaps reference image d)"):
\f[\begin{array}{l}
dst( \rho , \phi ) = src(x,y) \\
dst.size() \leftarrow src.size()
\end{array}\f]

where
\f[\begin{array}{l}
I = (dx,dy) = (x - center.x,y - center.y) \\
\rho = M \cdot log_e(\texttt{magnitude} (I)) ,\\
\phi = Kangle \cdot \texttt{angle} (I) \\
\end{array}\f]

and
\f[\begin{array}{l}
M = src.cols / log_e(maxRadius) \\
Kangle = src.rows / 2\Pi \\
\end{array}\f]

The function emulates the human "foveal" vision and can be used for fast scale and
rotation-invariant template matching, for object tracking and so forth.
@param src Source image
@param dst Destination image. It will have same size and type as src.
@param center The transformation center; where the output precision is maximal
@param M Magnitude scale parameter. It determines the radius of the bounding circle to transform too.
@param flags A combination of interpolation methods, see #InterpolationFlags

@note
-   The function can not operate in-place.
-   To calculate magnitude and angle in degrees #cartToPolar is used internally thus angles are measured from 0 to 360 with accuracy about 0.3 degrees.

@sa cv::linearPolar
@endinternal
```

<a id="sym-714726"></a>

## cv::linearPolar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2693 · prototype

```
CV_EXPORTS_W void cv::linearPolar(InputArray src,OutputArray dst,Point2f center,double maxRadius,int flags)
```

Комментарий исходника

```
@brief Remaps an image to polar coordinates space.

@deprecated This function produces same result as cv::warpPolar(src, dst, src.size(), center, maxRadius, flags)

@internal
Transform the source image using the following transformation (See @ref polar_remaps_reference_image "Polar remaps reference image c)"):
\f[\begin{array}{l}
dst( \rho , \phi ) = src(x,y) \\
dst.size() \leftarrow src.size()
\end{array}\f]

where
\f[\begin{array}{l}
I = (dx,dy) = (x - center.x,y - center.y) \\
\rho = Kmag \cdot \texttt{magnitude} (I) ,\\
\phi = angle \cdot \texttt{angle} (I)
\end{array}\f]

and
\f[\begin{array}{l}
Kx = src.cols / maxRadius \\
Ky = src.rows / 2\Pi
\end{array}\f]


@param src Source image
@param dst Destination image. It will have same size and type as src.
@param center The transformation center;
@param maxRadius The radius of the bounding circle to transform. It determines the inverse magnitude scale parameter too.
@param flags A combination of interpolation methods, see #InterpolationFlags

@note
-   The function can not operate in-place.
-   To calculate magnitude and angle in degrees #cartToPolar is used internally thus angles are measured from 0 to 360 with accuracy about 0.3 degrees.

@sa cv::logPolar
@endinternal
```

<a id="sym-714727"></a>

## cv::warpPolar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2784 · prototype

```
CV_EXPORTS_W void cv::warpPolar(InputArray src,OutputArray dst,Size dsize,Point2f center,double maxRadius,int flags)
```

Комментарий исходника

```
\brief Remaps an image to polar or semilog-polar coordinates space

@anchor polar_remaps_reference_image
![Polar remaps reference](pics/polar_remap_doc.png)

Transform the source image using the following transformation:
\f[
dst(\rho , \phi ) = src(x,y)
\f]

where
\f[
\begin{array}{l}
\vec{I} = (x - center.x, \;y - center.y) \\
\phi = Kangle \cdot \texttt{angle} (\vec{I}) \\
\rho = \left\{\begin{matrix}
Klin \cdot \texttt{magnitude} (\vec{I}) & default \\
Klog \cdot log_e(\texttt{magnitude} (\vec{I})) & if \; semilog \\
\end{matrix}\right.
\end{array}
\f]

and
\f[
\begin{array}{l}
Kangle = dsize.height / 2\Pi \\
Klin = dsize.width / maxRadius \\
Klog = dsize.width / log_e(maxRadius) \\
\end{array}
\f]


\par Linear vs semilog mapping

Polar mapping can be linear or semi-log. Add one of #WarpPolarMode to `flags` to specify the polar mapping mode.

Linear is the default mode.

The semilog mapping emulates the human "foveal" vision that permit very high acuity on the line of sight (central vision)
in contrast to peripheral vision where acuity is minor.

\par Option on `dsize`:

- if both values in `dsize <=0 ` (default),
the destination image will have (almost) same area of source bounding circle:
\f[\begin{array}{l}
dsize.area  \leftarrow (maxRadius^2 \cdot \Pi) \\
dsize.width = \texttt{cvRound}(maxRadius) \\
dsize.height = \texttt{cvRound}(maxRadius \cdot \Pi) \\
\end{array}\f]


- if only `dsize.height <= 0`,
the destination image area will be proportional to the bounding circle area but scaled by `Kx * Kx`:
\f[\begin{array}{l}
dsize.height = \texttt{cvRound}(dsize.width \cdot \Pi) \\
\end{array}
\f]

- if both values in `dsize > 0 `,
the destination image will have the given size therefore the area of the bounding circle will be scaled to `dsize`.


\par Reverse mapping

You can get reverse mapping adding #WARP_INVERSE_MAP to `flags`
\snippet polar_transforms.cpp InverseMap

In addiction, to calculate the original coordinate from a polar mapped coordinate \f$(rho, phi)->(x, y)\f$:
\snippet polar_transforms.cpp InverseCoordinate

@param src Source image.
@param dst Destination image. It will have same type as src.
@param dsize The destination image size (see description for valid options).
@param center The transformation center.
@param maxRadius The radius of the bounding circle to transform. It determines the inverse magnitude scale parameter too.
@param flags A combination of interpolation methods, #InterpolationFlags + #WarpPolarMode.
- Add #WARP_POLAR_LINEAR to select linear polar mapping (default)
- Add #WARP_POLAR_LOG to select semilog polar mapping
- Add #WARP_INVERSE_MAP for reverse mapping.
@note
-  The function can not operate in-place.
-  To calculate magnitude and angle in degrees #cartToPolar is used internally thus angles are measured from 0 to 360 with accuracy about 0.3 degrees.
-  This function uses #remap. Due to current implementation limitations the size of an input and output images should be less than 32767x32767.

@sa cv::remap
```

<a id="sym-714728"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2827 · prototype

```
cv::CV_EXPORTS_AS(integral3)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Calculates the integral of an image.

The function calculates one or more integral images for the source image as follows:

\f[\texttt{sum} (X,Y) =  \sum _{x<X,y<Y}  \texttt{image} (x,y)\f]

\f[\texttt{sqsum} (X,Y) =  \sum _{x<X,y<Y}  \texttt{image} (x,y)^2\f]

\f[\texttt{tilted} (X,Y) =  \sum _{y<Y,abs(x-X+1) \leq Y-y-1}  \texttt{image} (x,y)\f]

Using these integral images, you can calculate sum, mean, and standard deviation over a specific
up-right or rotated rectangular region of the image in a constant time, for example:

\f[\sum _{x_1 \leq x < x_2,  \, y_1  \leq y < y_2}  \texttt{image} (x,y) =  \texttt{sum} (x_2,y_2)- \texttt{sum} (x_1,y_2)- \texttt{sum} (x_2,y_1)+ \texttt{sum} (x_1,y_1)\f]

It makes possible to do a fast blurring or fast block correlation with a variable window size, for
example. In case of multi-channel images, sums for each channel are accumulated independently.

As a practical example, the next figure shows the calculation of the integral of a straight
rectangle Rect(3,3,3,2) and of a tilted rectangle Rect(5,1,2,3) . The selected pixels in the
original image are shown, as well as the relative pixels in the integral images sum and tilted .

![integral calculation example](pics/integral.png)

@param src input image as \f$W \times H\f$, 8-bit or floating-point (32f or 64f).
@param sum integral image as \f$(W+1)\times (H+1)\f$ , 32-bit integer or floating-point (32f or 64f).
@param sqsum integral image for squared pixel values; it is \f$(W+1)\times (H+1)\f$, double-precision
floating-point (64f) array.
@param tilted integral for the image rotated by 45 degrees; it is \f$(W+1)\times (H+1)\f$ array with
the same data type as sum.
@param sdepth desired depth of the integral and the tilted integral images, CV_32S, CV_32F, or
CV_64F.
@param sqdepth desired depth of the integral image of squared pixel values, CV_32F or CV_64F.
```

<a id="sym-714729"></a>

## cv::integral

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2832 · prototype

```
CV_EXPORTS_W void cv::integral(InputArray src,OutputArray sum,int sdepth=-1)
```

Комментарий исходника

```
@overload
```

<a id="sym-714730"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2835 · prototype

```
cv::CV_EXPORTS_AS(integral2)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@overload
```

<a id="sym-714731"></a>

## cv::accumulate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2860 · prototype

```
CV_EXPORTS_W void cv::accumulate(InputArray src,InputOutputArray dst,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Adds an image to the accumulator image.

The function adds src or some of its elements to dst :

\f[\texttt{dst} (x,y)  \leftarrow \texttt{dst} (x,y) +  \texttt{src} (x,y)  \quad \text{if} \quad \texttt{mask} (x,y)  \ne 0\f]

The function supports multi-channel images. Each channel is processed independently.

The function cv::accumulate can be used, for example, to collect statistics of a scene background
viewed by a still camera and for the further foreground-background segmentation.

@param src Input image of type CV_8UC(n), CV_16UC(n), CV_32FC(n) or CV_64FC(n), where n is a positive integer.
@param dst %Accumulator image with the same number of channels as input image, and a depth of CV_32F or CV_64F.
@param mask Optional operation mask.

@sa  accumulateSquare, accumulateProduct, accumulateWeighted
```

<a id="sym-714732"></a>

## cv::accumulateSquare

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2879 · prototype

```
CV_EXPORTS_W void cv::accumulateSquare(InputArray src,InputOutputArray dst,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Adds the square of a source image to the accumulator image.

The function adds the input image src or its selected region, raised to a power of 2, to the
accumulator dst :

\f[\texttt{dst} (x,y)  \leftarrow \texttt{dst} (x,y) +  \texttt{src} (x,y)^2  \quad \text{if} \quad \texttt{mask} (x,y)  \ne 0\f]

The function supports multi-channel images. Each channel is processed independently.

@param src Input image as 1- or 3-channel, 8-bit or 32-bit floating point.
@param dst %Accumulator image with the same number of channels as input image, 32-bit or 64-bit
floating-point.
@param mask Optional operation mask.

@sa  accumulateSquare, accumulateProduct, accumulateWeighted
```

<a id="sym-714733"></a>

## cv::accumulateProduct

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2898 · prototype

```
CV_EXPORTS_W void cv::accumulateProduct(InputArray src1,InputArray src2,InputOutputArray dst,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Adds the per-element product of two input images to the accumulator image.

The function adds the product of two images or their selected regions to the accumulator dst :

\f[\texttt{dst} (x,y)  \leftarrow \texttt{dst} (x,y) +  \texttt{src1} (x,y)  \cdot \texttt{src2} (x,y)  \quad \text{if} \quad \texttt{mask} (x,y)  \ne 0\f]

The function supports multi-channel images. Each channel is processed independently.

@param src1 First input image, 1- or 3-channel, 8-bit or 32-bit floating point.
@param src2 Second input image of the same type and the same size as src1 .
@param dst %Accumulator image with the same number of channels as input images, 32-bit or 64-bit
floating-point.
@param mask Optional operation mask.

@sa  accumulate, accumulateSquare, accumulateWeighted
```

<a id="sym-714734"></a>

## cv::accumulateWeighted

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2919 · prototype

```
CV_EXPORTS_W void cv::accumulateWeighted(InputArray src,InputOutputArray dst,double alpha,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Updates a running average.

The function calculates the weighted sum of the input image src and the accumulator dst so that dst
becomes a running average of a frame sequence:

\f[\texttt{dst} (x,y)  \leftarrow (1- \texttt{alpha} )  \cdot \texttt{dst} (x,y) +  \texttt{alpha} \cdot \texttt{src} (x,y)  \quad \text{if} \quad \texttt{mask} (x,y)  \ne 0\f]

That is, alpha regulates the update speed (how fast the accumulator "forgets" about earlier images).
The function supports multi-channel images. Each channel is processed independently.

@param src Input image as 1- or 3-channel, 8-bit or 32-bit floating point.
@param dst %Accumulator image with the same number of channels as input image, 32-bit or 64-bit
floating-point.
@param alpha Weight of the input image.
@param mask Optional operation mask.

@sa  accumulate, accumulateSquare, accumulateProduct
```

<a id="sym-714735"></a>

## cv::phaseCorrelate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2957 · prototype

```
CV_EXPORTS_W Point2d cv::phaseCorrelate(InputArray src1,InputArray src2,InputArray window=noArray (),CV_OUT double * response=0)
```

Комментарий исходника

```
@brief The function is used to detect translational shifts that occur between two images.

The operation takes advantage of the Fourier shift theorem for detecting the translational shift in
the frequency domain. It can be used for fast image registration as well as motion estimation. For
more information please see <http://en.wikipedia.org/wiki/Phase_correlation>

Calculates the cross-power spectrum of two supplied source arrays. The arrays are padded if needed
with getOptimalDFTSize.

The function performs the following equations:
- First it applies a Hanning window (see <http://en.wikipedia.org/wiki/Hann_function>) to each
image to remove possible edge effects. This window is cached until the array size changes to speed
up processing time.
- Next it computes the forward DFTs of each source array:
\f[\mathbf{G}_a = \mathcal{F}\{src_1\}, \; \mathbf{G}_b = \mathcal{F}\{src_2\}\f]
where \f$\mathcal{F}\f$ is the forward DFT.
- It then computes the cross-power spectrum of each frequency domain array:
\f[R = \frac{ \mathbf{G}_a \mathbf{G}_b^*}{|\mathbf{G}_a \mathbf{G}_b^*|}\f]
- Next the cross-correlation is converted back into the time domain via the inverse DFT:
\f[r = \mathcal{F}^{-1}\{R\}\f]
- Finally, it computes the peak location and computes a 5x5 weighted centroid around the peak to
achieve sub-pixel accuracy.
\f[(\Delta x, \Delta y) = \texttt{weightedCentroid} \{\arg \max_{(x, y)}\{r\}\}\f]
- If non-zero, the response parameter is computed as the sum of the elements of r within the 5x5
centroid around the peak location. It is normalized to a maximum of 1 (meaning there is a single
peak) and will be smaller when there are multiple peaks.

@param src1 Source floating point array (CV_32FC1 or CV_64FC1)
@param src2 Source floating point array (CV_32FC1 or CV_64FC1)
@param window Floating point array with windowing coefficients to reduce edge effects (optional).
@param response Signal power within the 5x5 centroid around the peak, between 0 and 1 (optional).
@returns detected phase shift (sub-pixel) between the two arrays.

@sa dft, getOptimalDFTSize, idft, mulSpectrums createHanningWindow
```

<a id="sym-714736"></a>

## cv::createHanningWindow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2975 · prototype

```
CV_EXPORTS_W void cv::createHanningWindow(OutputArray dst,Size winSize,int type)
```

Комментарий исходника

```
@brief This function computes a Hanning window coefficients in two dimensions.

See (http://en.wikipedia.org/wiki/Hann_function) and (http://en.wikipedia.org/wiki/Window_function)
for more information.

An example is shown below:
@code
// create hanning window of size 100x100 and type CV_32F
Mat hann;
createHanningWindow(hann, Size(100, 100), CV_32F);
@endcode
@param dst Destination array to place Hann coefficients in
@param winSize The window size specifications (both width and height must be > 1)
@param type Created array type
```

<a id="sym-714737"></a>

## cv::divSpectrums

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 2990 · prototype

```
CV_EXPORTS_W void cv::divSpectrums(InputArray a,InputArray b,OutputArray c,int flags,bool conjB=false)
```

Комментарий исходника

```
@brief Performs the per-element division of the first Fourier spectrum by the second Fourier spectrum.

The function cv::divSpectrums performs the per-element division of the first array by the second array.
The arrays are CCS-packed or complex matrices that are results of a real or complex Fourier transform.

@param a first input array.
@param b second input array of the same size and type as src1 .
@param c output array of the same size and type as src1 .
@param flags operation flags; currently, the only supported flag is cv::DFT_ROWS, which indicates that
each row of src1 and src2 is an independent 1D Fourier spectrum. If you do not want to use this flag, then simply add a `0` as value.
@param conjB optional flag that conjugates the second input array before the multiplication (true)
or not (false).
```

<a id="sym-714738"></a>

## cv::threshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3022 · prototype

```
CV_EXPORTS_W double cv::threshold(InputArray src,OutputArray dst,double thresh,double maxval,int type)
```

Комментарий исходника

```
@brief Applies a fixed-level threshold to each array element.

The function applies fixed-level thresholding to a multiple-channel array. The function is typically
used to get a bi-level (binary) image out of a grayscale image ( #compare could be also used for
this purpose) or for removing a noise, that is, filtering out pixels with too small or too large
values. There are several types of thresholding supported by the function. They are determined by
type parameter.

Also, the special values #THRESH_OTSU or #THRESH_TRIANGLE may be combined with one of the
above values. In these cases, the function determines the optimal threshold value using the Otsu's
or Triangle algorithm and uses it instead of the specified thresh.

@note Currently, the Otsu's and Triangle methods are implemented only for 8-bit single-channel images.

@param src input array (multiple-channel, 8-bit or 32-bit floating point).
@param dst output array of the same size  and type and the same number of channels as src.
@param thresh threshold value.
@param maxval maximum value to use with the #THRESH_BINARY and #THRESH_BINARY_INV thresholding
types.
@param type thresholding type (see #ThresholdTypes).
@return the computed threshold value if Otsu's or Triangle methods used.

@sa  adaptiveThreshold, findContours, compare, min, max
```

<a id="sym-714739"></a>

## cv::adaptiveThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3051 · prototype

```
CV_EXPORTS_W void cv::adaptiveThreshold(InputArray src,OutputArray dst,double maxValue,int adaptiveMethod,int thresholdType,int blockSize,double C)
```

Комментарий исходника

```
@brief Applies an adaptive threshold to an array.

The function transforms a grayscale image to a binary image according to the formulae:
-   **THRESH_BINARY**
\f[dst(x,y) =  \fork{\texttt{maxValue}}{if \(src(x,y) > T(x,y)\)}{0}{otherwise}\f]
-   **THRESH_BINARY_INV**
\f[dst(x,y) =  \fork{0}{if \(src(x,y) > T(x,y)\)}{\texttt{maxValue}}{otherwise}\f]
where \f$T(x,y)\f$ is a threshold calculated individually for each pixel (see adaptiveMethod parameter).

The function can process the image in-place.

@param src Source 8-bit single-channel image.
@param dst Destination image of the same size and the same type as src.
@param maxValue Non-zero value assigned to the pixels for which the condition is satisfied
@param adaptiveMethod Adaptive thresholding algorithm to use, see #AdaptiveThresholdTypes.
The #BORDER_REPLICATE | #BORDER_ISOLATED is used to process boundaries.
@param thresholdType Thresholding type that must be either #THRESH_BINARY or #THRESH_BINARY_INV,
see #ThresholdTypes.
@param blockSize Size of a pixel neighborhood that is used to calculate a threshold value for the
pixel: 3, 5, 7, and so on.
@param C Constant subtracted from the mean or weighted mean (see the details below). Normally, it
is positive but may be zero or negative as well.

@sa  threshold, blur, GaussianBlur
```

<a id="sym-714740"></a>

## cv::pyrDown

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3083 · prototype

```
CV_EXPORTS_W void cv::pyrDown(InputArray src,OutputArray dst,const Size & dstsize=Size (),int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Blurs an image and downsamples it.

By default, size of the output image is computed as `Size((src.cols+1)/2, (src.rows+1)/2)`, but in
any case, the following conditions should be satisfied:

\f[\begin{array}{l} | \texttt{dstsize.width} *2-src.cols| \leq 2 \\ | \texttt{dstsize.height} *2-src.rows| \leq 2 \end{array}\f]

The function performs the downsampling step of the Gaussian pyramid construction. First, it
convolves the source image with the kernel:

\f[\frac{1}{256} \begin{bmatrix} 1 & 4 & 6 & 4 & 1  \\ 4 & 16 & 24 & 16 & 4  \\ 6 & 24 & 36 & 24 & 6  \\ 4 & 16 & 24 & 16 & 4  \\ 1 & 4 & 6 & 4 & 1 \end{bmatrix}\f]

Then, it downsamples the image by rejecting even rows and columns.

@param src input image.
@param dst output image; it has the specified size and the same type as src.
@param dstsize size of the output image.
@param borderType Pixel extrapolation method, see #BorderTypes (#BORDER_CONSTANT isn't supported)
```

<a id="sym-714741"></a>

## cv::pyrUp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3103 · prototype

```
CV_EXPORTS_W void cv::pyrUp(InputArray src,OutputArray dst,const Size & dstsize=Size (),int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Upsamples an image and then blurs it.

By default, size of the output image is computed as `Size(src.cols\*2, (src.rows\*2)`, but in any
case, the following conditions should be satisfied:

\f[\begin{array}{l} | \texttt{dstsize.width} -src.cols*2| \leq  ( \texttt{dstsize.width}   \mod  2)  \\ | \texttt{dstsize.height} -src.rows*2| \leq  ( \texttt{dstsize.height}   \mod  2) \end{array}\f]

The function performs the upsampling step of the Gaussian pyramid construction, though it can
actually be used to construct the Laplacian pyramid. First, it upsamples the source image by
injecting even zero rows and columns and then convolves the result with the same kernel as in
pyrDown multiplied by 4.

@param src input image.
@param dst output image. It has the specified size and the same type as src .
@param dstsize size of the output image.
@param borderType Pixel extrapolation method, see #BorderTypes (only #BORDER_DEFAULT is supported)
```

<a id="sym-714742"></a>

## cv::buildPyramid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3117 · prototype

```
CV_EXPORTS void cv::buildPyramid(InputArray src,OutputArrayOfArrays dst,int maxlevel,int borderType=BORDER_DEFAULT)
```

Комментарий исходника

```
@brief Constructs the Gaussian pyramid for an image.

The function constructs a vector of images and builds the Gaussian pyramid by recursively applying
pyrDown to the previously built pyramid layers, starting from `dst[0]==src`.

@param src Source image. Check pyrDown for the list of supported types.
@param dst Destination vector of maxlevel+1 images of the same type as src. dst[0] will be the
same as src. dst[1] is the next pyramid layer, a smoothed and down-sized src, and so on.
@param maxlevel 0-based index of the last (the smallest) pyramid layer. It must be non-negative.
@param borderType Pixel extrapolation method, see #BorderTypes (#BORDER_CONSTANT isn't supported)
```

<a id="sym-714743"></a>

## cv::calcHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3162 · prototype

```
CV_EXPORTS void cv::calcHist(const Mat * images,int nimages,const int * channels,InputArray mask,OutputArray hist,int dims,const int * histSize,const float ** ranges,bool uniform=true,bool accumulate=false)
```

Комментарий исходника

```
@brief Calculates a histogram of a set of arrays.

The function cv::calcHist calculates the histogram of one or more arrays. The elements of a tuple used
to increment a histogram bin are taken from the corresponding input arrays at the same location. The
sample below shows how to compute a 2D Hue-Saturation histogram for a color image. :
@include snippets/imgproc_calcHist.cpp

@param images Source arrays. They all should have the same depth, CV_8U, CV_16U or CV_32F , and the same
size. Each of them can have an arbitrary number of channels.
@param nimages Number of source images.
@param channels List of the dims channels used to compute the histogram. The first array channels
are numerated from 0 to images[0].channels()-1 , the second array channels are counted from
images[0].channels() to images[0].channels() + images[1].channels()-1, and so on.
@param mask Optional mask. If the matrix is not empty, it must be an 8-bit array of the same size
as images[i] . The non-zero mask elements mark the array elements counted in the histogram.
@param hist Output histogram, which is a dense or sparse dims -dimensional array.
@param dims Histogram dimensionality that must be positive and not greater than CV_MAX_DIMS
(equal to 32 in the current OpenCV version).
@param histSize Array of histogram sizes in each dimension.
@param ranges Array of the dims arrays of the histogram bin boundaries in each dimension. When the
histogram is uniform ( uniform =true), then for each dimension i it is enough to specify the lower
(inclusive) boundary \f$L_0\f$ of the 0-th histogram bin and the upper (exclusive) boundary
\f$U_{\texttt{histSize}[i]-1}\f$ for the last histogram bin histSize[i]-1 . That is, in case of a
uniform histogram each of ranges[i] is an array of 2 elements. When the histogram is not uniform (
uniform=false ), then each of ranges[i] contains histSize[i]+1 elements:
\f$L_0, U_0=L_1, U_1=L_2, ..., U_{\texttt{histSize[i]}-2}=L_{\texttt{histSize[i]}-1}, U_{\texttt{histSize[i]}-1}\f$
. The array elements, that are not between \f$L_0\f$ and \f$U_{\texttt{histSize[i]}-1}\f$ , are not
counted in the histogram.
@param uniform Flag indicating whether the histogram is uniform or not (see above).
@param accumulate Accumulation flag. If it is set, the histogram is not cleared in the beginning
when it is allocated. This feature enables you to compute a single histogram from several sets of
arrays, or to update the histogram in time.
```

<a id="sym-714744"></a>

## cv::calcHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3171 · prototype

```
CV_EXPORTS void cv::calcHist(const Mat * images,int nimages,const int * channels,InputArray mask,SparseMat & hist,int dims,const int * histSize,const float ** ranges,bool uniform=true,bool accumulate=false)
```

Комментарий исходника

```
@overload

this variant uses %SparseMat for output
```

<a id="sym-714745"></a>

## cv::calcHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3178 · prototype

```
CV_EXPORTS_W void cv::calcHist(InputArrayOfArrays images,const std::vector<int> & channels,InputArray mask,OutputArray hist,const std::vector<int> & histSize,const std::vector<float> & ranges,bool accumulate=false)
```

Комментарий исходника

```
@overload
```

<a id="sym-714746"></a>

## cv::calcBackProject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3224 · prototype

```
CV_EXPORTS void cv::calcBackProject(const Mat * images,int nimages,const int * channels,InputArray hist,OutputArray backProject,const float ** ranges,double scale=1,bool uniform=true)
```

Комментарий исходника

```
@brief Calculates the back projection of a histogram.

The function cv::calcBackProject calculates the back project of the histogram. That is, similarly to
#calcHist , at each location (x, y) the function collects the values from the selected channels
in the input images and finds the corresponding histogram bin. But instead of incrementing it, the
function reads the bin value, scales it by scale , and stores in backProject(x,y) . In terms of
statistics, the function computes probability of each element value in respect with the empirical
probability distribution represented by the histogram. See how, for example, you can find and track
a bright-colored object in a scene:

- Before tracking, show the object to the camera so that it covers almost the whole frame.
Calculate a hue histogram. The histogram may have strong maximums, corresponding to the dominant
colors in the object.

- When tracking, calculate a back projection of a hue plane of each input video frame using that
pre-computed histogram. Threshold the back projection to suppress weak colors. It may also make
sense to suppress pixels with non-sufficient color saturation and too dark or too bright pixels.

- Find connected components in the resulting picture and choose, for example, the largest
component.

This is an approximate algorithm of the CamShift color object tracker.

@param images Source arrays. They all should have the same depth, CV_8U, CV_16U or CV_32F , and the same
size. Each of them can have an arbitrary number of channels.
@param nimages Number of source images.
@param channels The list of channels used to compute the back projection. The number of channels
must match the histogram dimensionality. The first array channels are numerated from 0 to
images[0].channels()-1 , the second array channels are counted from images[0].channels() to
images[0].channels() + images[1].channels()-1, and so on.
@param hist Input histogram that can be dense or sparse.
@param backProject Destination back projection array that is a single-channel array of the same
size and depth as images[0] .
@param ranges Array of arrays of the histogram bin boundaries in each dimension. See #calcHist .
@param scale Optional scale factor for the output back projection.
@param uniform Flag indicating whether the histogram is uniform or not (see above).

@sa calcHist, compareHist
```

<a id="sym-714747"></a>

## cv::calcBackProject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3230 · prototype

```
CV_EXPORTS void cv::calcBackProject(const Mat * images,int nimages,const int * channels,const SparseMat & hist,OutputArray backProject,const float ** ranges,double scale=1,bool uniform=true)
```

Комментарий исходника

```
@overload
```

<a id="sym-714748"></a>

## cv::calcBackProject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3236 · prototype

```
CV_EXPORTS_W void cv::calcBackProject(InputArrayOfArrays images,const std::vector<int> & channels,InputArray hist,OutputArray dst,const std::vector<float> & ranges,double scale)
```

Комментарий исходника

```
@overload
```

<a id="sym-714749"></a>

## cv::compareHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3256 · prototype

```
CV_EXPORTS_W double cv::compareHist(InputArray H1,InputArray H2,int method)
```

Комментарий исходника

```
@brief Compares two histograms.

The function cv::compareHist compares two dense or two sparse histograms using the specified method.

The function returns \f$d(H_1, H_2)\f$ .

While the function works well with 1-, 2-, 3-dimensional dense histograms, it may not be suitable
for high-dimensional sparse histograms. In such histograms, because of aliasing and sampling
problems, the coordinates of non-zero histogram bins can slightly shift. To compare such histograms
or more general sparse configurations of weighted points, consider using the #EMD function.

@param H1 First compared histogram.
@param H2 Second compared histogram of the same size as H1 .
@param method Comparison method, see #HistCompMethods
```

<a id="sym-714750"></a>

## cv::compareHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3259 · prototype

```
CV_EXPORTS double cv::compareHist(const SparseMat & H1,const SparseMat & H2,int method)
```

Комментарий исходника

```
@overload
```

<a id="sym-714751"></a>

## cv::equalizeHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3276 · prototype

```
CV_EXPORTS_W void cv::equalizeHist(InputArray src,OutputArray dst)
```

Комментарий исходника

```
@brief Equalizes the histogram of a grayscale image.

The function equalizes the histogram of the input image using the following algorithm:

- Calculate the histogram \f$H\f$ for src .
- Normalize the histogram so that the sum of histogram bins is 255.
- Compute the integral of the histogram:
\f[H'_i =  \sum _{0  \le j < i} H(j)\f]
- Transform the image using \f$H'\f$ as a look-up table: \f$\texttt{dst}(x,y) = H'(\texttt{src}(x,y))\f$

The algorithm normalizes the brightness and increases the contrast of the image.

@param src Source 8-bit single channel image.
@param dst Destination image of the same size and type as src .
```

<a id="sym-714752"></a>

## cv::createCLAHE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3284 · prototype

```
CV_EXPORTS_W Ptr<CLAHE> cv::createCLAHE(double clipLimit=40.0,Size tileGridSize=Size (8,8))
```

Комментарий исходника

```
@brief Creates a smart pointer to a cv::CLAHE class and initializes it.

@param clipLimit Threshold for contrast limiting.
@param tileGridSize Size of grid for histogram equalization. Input image will be divided into
equally sized rectangular tiles. tileGridSize defines the number of tiles in row and column.
```

<a id="sym-714753"></a>

## cv::EMD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3320 · prototype

```
CV_EXPORTS float cv::EMD(InputArray signature1,InputArray signature2,int distType,InputArray cost=noArray (),float * lowerBound=0,OutputArray flow=noArray ())
```

Комментарий исходника

```
@brief Computes the "minimal work" distance between two weighted point configurations.

The function computes the earth mover distance and/or a lower boundary of the distance between the
two weighted point configurations. One of the applications described in @cite RubnerSept98,
@cite Rubner2000 is multi-dimensional histogram comparison for image retrieval. EMD is a transportation
problem that is solved using some modification of a simplex algorithm, thus the complexity is
exponential in the worst case, though, on average it is much faster. In the case of a real metric
the lower boundary can be calculated even faster (using linear-time algorithm) and it can be used
to determine roughly whether the two signatures are far enough so that they cannot relate to the
same object.

@param signature1 First signature, a \f$\texttt{size1}\times \texttt{dims}+1\f$ floating-point matrix.
Each row stores the point weight followed by the point coordinates. The matrix is allowed to have
a single column (weights only) if the user-defined cost matrix is used. The weights must be
non-negative and have at least one non-zero value.
@param signature2 Second signature of the same format as signature1 , though the number of rows
may be different. The total weights may be different. In this case an extra "dummy" point is added
to either signature1 or signature2. The weights must be non-negative and have at least one non-zero
value.
@param distType Used metric. See #DistanceTypes.
@param cost User-defined \f$\texttt{size1}\times \texttt{size2}\f$ cost matrix. Also, if a cost matrix
is used, lower boundary lowerBound cannot be calculated because it needs a metric function.
@param lowerBound Optional input/output parameter: lower boundary of a distance between the two
signatures that is a distance between mass centers. The lower boundary may not be calculated if
the user-defined cost matrix is used, the total weights of point configurations are not equal, or
if the signatures consist of weights only (the signature matrices have a single column). You
*must** initialize \*lowerBound . If the calculated distance between mass centers is greater or
equal to \*lowerBound (it means that the signatures are far enough), the function does not
calculate EMD. In any case \*lowerBound is set to the calculated distance between mass centers on
return. Thus, if you want to calculate both distance between mass centers and EMD, \*lowerBound
should be set to 0.
@param flow Resultant \f$\texttt{size1} \times \texttt{size2}\f$ flow matrix: \f$\texttt{flow}_{i,j}\f$ is
a flow from \f$i\f$ -th point of signature1 to \f$j\f$ -th point of signature2 .
```

<a id="sym-714754"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3324 · prototype

```
cv::CV_EXPORTS_AS(EMD)
```

[Одноимённые определения макроса](macros.md#macro-206)

<a id="sym-714755"></a>

## cv::watershed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3361 · prototype

```
CV_EXPORTS_W void cv::watershed(InputArray image,InputOutputArray markers)
```

Комментарий исходника

```
@brief Performs a marker-based image segmentation using the watershed algorithm.

The function implements one of the variants of watershed, non-parametric marker-based segmentation
algorithm, described in @cite Meyer92 .

Before passing the image to the function, you have to roughly outline the desired regions in the
image markers with positive (\>0) indices. So, every region is represented as one or more connected
components with the pixel values 1, 2, 3, and so on. Such markers can be retrieved from a binary
mask using #findContours and #drawContours (see the watershed.cpp demo). The markers are "seeds" of
the future image regions. All the other pixels in markers , whose relation to the outlined regions
is not known and should be defined by the algorithm, should be set to 0's. In the function output,
each pixel in markers is set to a value of the "seed" components or to -1 at boundaries between the
regions.

@note Any two neighbor connected components are not necessarily separated by a watershed boundary
(-1's pixels); for example, they can touch each other in the initial marker image passed to the
function.

@param image Input 8-bit 3-channel image.
@param markers Input/output 32-bit single-channel image (map) of markers. It should have the same
size as image .

@sa findContours
```

<a id="sym-714756"></a>

## cv::pyrMeanShiftFiltering

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3404 · prototype

```
CV_EXPORTS_W void cv::pyrMeanShiftFiltering(InputArray src,OutputArray dst,double sp,double sr,int maxLevel=1,TermCriteria termcrit=TermCriteria (TermCriteria::MAX_ITER+TermCriteria::EPS,5,1))
```

Комментарий исходника

```
@brief Performs initial step of meanshift segmentation of an image.

The function implements the filtering stage of meanshift segmentation, that is, the output of the
function is the filtered "posterized" image with color gradients and fine-grain texture flattened.
At every pixel (X,Y) of the input image (or down-sized input image, see below) the function executes
meanshift iterations, that is, the pixel (X,Y) neighborhood in the joint space-color hyperspace is
considered:

\f[(x,y): X- \texttt{sp} \le x  \le X+ \texttt{sp} , Y- \texttt{sp} \le y  \le Y+ \texttt{sp} , ||(R,G,B)-(r,g,b)||   \le \texttt{sr}\f]

where (R,G,B) and (r,g,b) are the vectors of color components at (X,Y) and (x,y), respectively
(though, the algorithm does not depend on the color space used, so any 3-component color space can
be used instead). Over the neighborhood the average spatial value (X',Y') and average color vector
(R',G',B') are found and they act as the neighborhood center on the next iteration:

\f[(X,Y)~(X',Y'), (R,G,B)~(R',G',B').\f]

After the iterations over, the color components of the initial pixel (that is, the pixel from where
the iterations started) are set to the final value (average color at the last iteration):

\f[I(X,Y) <- (R*,G*,B*)\f]

When maxLevel \> 0, the gaussian pyramid of maxLevel+1 levels is built, and the above procedure is
run on the smallest layer first. After that, the results are propagated to the larger layer and the
iterations are run again only on those pixels where the layer colors differ by more than sr from the
lower-resolution layer of the pyramid. That makes boundaries of color regions sharper. Note that the
results will be actually different from the ones obtained by running the meanshift procedure on the
whole original image (i.e. when maxLevel==0).

@param src The source 8-bit, 3-channel image.
@param dst The destination image of the same format and the same size as the source.
@param sp The spatial window radius.
@param sr The color window radius.
@param maxLevel Maximum level of the pyramid for the segmentation.
@param termcrit Termination criteria: when to stop meanshift iterations.
```

<a id="sym-714757"></a>

## cv::grabCut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3436 · prototype

```
CV_EXPORTS_W void cv::grabCut(InputArray img,InputOutputArray mask,Rect rect,InputOutputArray bgdModel,InputOutputArray fgdModel,int iterCount,int mode=GC_EVAL)
```

Комментарий исходника

```
@brief Runs the GrabCut algorithm.

The function implements the [GrabCut image segmentation algorithm](http://en.wikipedia.org/wiki/GrabCut).

@param img Input 8-bit 3-channel image.
@param mask Input/output 8-bit single-channel mask. The mask is initialized by the function when
mode is set to #GC_INIT_WITH_RECT. Its elements may have one of the #GrabCutClasses.
@param rect ROI containing a segmented object. The pixels outside of the ROI are marked as
"obvious background". The parameter is only used when mode==#GC_INIT_WITH_RECT .
@param bgdModel Temporary array for the background model. Do not modify it while you are
processing the same image.
@param fgdModel Temporary arrays for the foreground model. Do not modify it while you are
processing the same image.
@param iterCount Number of iterations the algorithm should make before returning the result. Note
that the result can be refined with further calls with mode==#GC_INIT_WITH_MASK or
mode==GC_EVAL .
@param mode Operation mode that could be one of the #GrabCutModes
```

<a id="sym-714758"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3502 · prototype

```
cv::CV_EXPORTS_AS(distanceTransformWithLabels)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Calculates the distance to the closest zero pixel for each pixel of the source image.

The function cv::distanceTransform calculates the approximate or precise distance from every binary
image pixel to the nearest zero pixel. For zero image pixels, the distance will obviously be zero.

When maskSize == #DIST_MASK_PRECISE and distanceType == #DIST_L2 , the function runs the
algorithm described in @cite Felzenszwalb04 . This algorithm is parallelized with the TBB library.

In other cases, the algorithm @cite Borgefors86 is used. This means that for a pixel the function
finds the shortest path to the nearest zero pixel consisting of basic shifts: horizontal, vertical,
diagonal, or knight's move (the latest is available for a \f$5\times 5\f$ mask). The overall
distance is calculated as a sum of these basic distances. Since the distance function should be
symmetric, all of the horizontal and vertical shifts must have the same cost (denoted as a ), all
the diagonal shifts must have the same cost (denoted as `b`), and all knight's moves must have the
same cost (denoted as `c`). For the #DIST_C and #DIST_L1 types, the distance is calculated
precisely, whereas for #DIST_L2 (Euclidean distance) the distance can be calculated only with a
relative error (a \f$5\times 5\f$ mask gives more accurate results). For `a`,`b`, and `c`, OpenCV
uses the values suggested in the original paper:
- DIST_L1: `a = 1, b = 2`
- DIST_L2:
- `3 x 3`: `a=0.955, b=1.3693`
- `5 x 5`: `a=1, b=1.4, c=2.1969`
- DIST_C: `a = 1, b = 1`

Typically, for a fast, coarse distance estimation #DIST_L2, a \f$3\times 3\f$ mask is used. For a
more accurate distance estimation #DIST_L2, a \f$5\times 5\f$ mask or the precise algorithm is used.
Note that both the precise and the approximate algorithms are linear on the number of pixels.

This variant of the function does not only compute the minimum distance for each pixel \f$(x, y)\f$
but also identifies the nearest connected component consisting of zero pixels
(labelType==#DIST_LABEL_CCOMP) or the nearest zero pixel (labelType==#DIST_LABEL_PIXEL). Index of the
component/pixel is stored in `labels(x, y)`. When labelType==#DIST_LABEL_CCOMP, the function
automatically finds connected components of zero pixels in the input image and marks them with
distinct labels. When labelType==#DIST_LABEL_PIXEL, the function scans through the input image and
marks all the zero pixels with distinct labels.

In this mode, the complexity is still linear. That is, the function provides a very fast way to
compute the Voronoi diagram for a binary image. Currently, the second variant can use only the
approximate distance transform algorithm, i.e. maskSize=#DIST_MASK_PRECISE is not supported
yet.

@param src 8-bit, single-channel (binary) source image.
@param dst Output image with calculated distances. It is a 8-bit or 32-bit floating-point,
single-channel image of the same size as src.
@param labels Output 2D array of labels (the discrete Voronoi diagram). It has the type
CV_32SC1 and the same size as src.
@param distanceType Type of distance, see #DistanceTypes
@param maskSize Size of the distance transform mask, see #DistanceTransformMasks.
#DIST_MASK_PRECISE is not supported by this variant. In case of the #DIST_L1 or #DIST_C distance type,
the parameter is forced to 3 because a \f$3\times 3\f$ mask gives the same result as \f$5\times
5\f$ or any larger aperture.
@param labelType Type of the label array to build, see #DistanceTransformLabelTypes.
```

<a id="sym-714759"></a>

## cv::distanceTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3517 · prototype

```
CV_EXPORTS_W void cv::distanceTransform(InputArray src,OutputArray dst,int distanceType,int maskSize,int dstType=CV_32F)
```

Комментарий исходника

```
@overload
@param src 8-bit, single-channel (binary) source image.
@param dst Output image with calculated distances. It is a 8-bit or 32-bit floating-point,
single-channel image of the same size as src .
@param distanceType Type of distance, see #DistanceTypes
@param maskSize Size of the distance transform mask, see #DistanceTransformMasks. In case of the
#DIST_L1 or #DIST_C distance type, the parameter is forced to 3 because a \f$3\times 3\f$ mask gives
the same result as \f$5\times 5\f$ or any larger aperture.
@param dstType Type of output image. It can be CV_8U or CV_32F. Type CV_8U can be used only for
the first variant of the function and distanceType == #DIST_L1.
```

<a id="sym-714760"></a>

## cv::floodFill

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3591 · prototype

```
CV_EXPORTS_W int cv::floodFill(InputOutputArray image,InputOutputArray mask,Point seedPoint,Scalar newVal,CV_OUT Rect * rect=0,Scalar loDiff=Scalar (),Scalar upDiff=Scalar (),int flags=4)
```

Комментарий исходника

```
@brief Fills a connected component with the given color.

The function cv::floodFill fills a connected component starting from the seed point with the specified
color. The connectivity is determined by the color/brightness closeness of the neighbor pixels. The
pixel at \f$(x,y)\f$ is considered to belong to the repainted domain if:

- in case of a grayscale image and floating range
\f[\texttt{src} (x',y')- \texttt{loDiff} \leq \texttt{src} (x,y)  \leq \texttt{src} (x',y')+ \texttt{upDiff}\f]


- in case of a grayscale image and fixed range
\f[\texttt{src} ( \texttt{seedPoint} .x, \texttt{seedPoint} .y)- \texttt{loDiff} \leq \texttt{src} (x,y)  \leq \texttt{src} ( \texttt{seedPoint} .x, \texttt{seedPoint} .y)+ \texttt{upDiff}\f]


- in case of a color image and floating range
\f[\texttt{src} (x',y')_r- \texttt{loDiff} _r \leq \texttt{src} (x,y)_r \leq \texttt{src} (x',y')_r+ \texttt{upDiff} _r,\f]
\f[\texttt{src} (x',y')_g- \texttt{loDiff} _g \leq \texttt{src} (x,y)_g \leq \texttt{src} (x',y')_g+ \texttt{upDiff} _g\f]
and
\f[\texttt{src} (x',y')_b- \texttt{loDiff} _b \leq \texttt{src} (x,y)_b \leq \texttt{src} (x',y')_b+ \texttt{upDiff} _b\f]


- in case of a color image and fixed range
\f[\texttt{src} ( \texttt{seedPoint} .x, \texttt{seedPoint} .y)_r- \texttt{loDiff} _r \leq \texttt{src} (x,y)_r \leq \texttt{src} ( \texttt{seedPoint} .x, \texttt{seedPoint} .y)_r+ \texttt{upDiff} _r,\f]
\f[\texttt{src} ( \texttt{seedPoint} .x, \texttt{seedPoint} .y)_g- \texttt{loDiff} _g \leq \texttt{src} (x,y)_g \leq \texttt{src} ( \texttt{seedPoint} .x, \texttt{seedPoint} .y)_g+ \texttt{upDiff} _g\f]
and
\f[\texttt{src} ( \texttt{seedPoint} .x, \texttt{seedPoint} .y)_b- \texttt{loDiff} _b \leq \texttt{src} (x,y)_b \leq \texttt{src} ( \texttt{seedPoint} .x, \texttt{seedPoint} .y)_b+ \texttt{upDiff} _b\f]


where \f$src(x',y')\f$ is the value of one of pixel neighbors that is already known to belong to the
component. That is, to be added to the connected component, a color/brightness of the pixel should
be close enough to:
- Color/brightness of one of its neighbors that already belong to the connected component in case
of a floating range.
- Color/brightness of the seed point in case of a fixed range.

Use these functions to either mark a connected component with the specified color in-place, or build
a mask and then extract the contour, or copy the region to another image, and so on.

@param image Input/output 1- or 3-channel, 8-bit, or floating-point image. It is modified by the
function unless the #FLOODFILL_MASK_ONLY flag is set in the second variant of the function. See
the details below.
@param mask Operation mask that should be a single-channel 8-bit image, 2 pixels wider and 2 pixels
taller than image. Since this is both an input and output parameter, you must take responsibility
of initializing it. Flood-filling cannot go across non-zero pixels in the input mask. For example,
an edge detector output can be used as a mask to stop filling at edges. On output, pixels in the
mask corresponding to filled pixels in the image are set to 1 or to the a value specified in flags
as described below. Additionally, the function fills the border of the mask with ones to simplify
internal processing. It is therefore possible to use the same mask in multiple calls to the function
to make sure the filled areas do not overlap.
@param seedPoint Starting point.
@param newVal New value of the repainted domain pixels.
@param loDiff Maximal lower brightness/color difference between the currently observed pixel and
one of its neighbors belonging to the component, or a seed pixel being added to the component.
@param upDiff Maximal upper brightness/color difference between the currently observed pixel and
one of its neighbors belonging to the component, or a seed pixel being added to the component.
@param rect Optional output parameter set by the function to the minimum bounding rectangle of the
repainted domain.
@param flags Operation flags. The first 8 bits contain a connectivity value. The default value of
4 means that only the four nearest neighbor pixels (those that share an edge) are considered. A
connectivity value of 8 means that the eight nearest neighbor pixels (those that share a corner)
will be considered. The next 8 bits (8-16) contain a value between 1 and 255 with which to fill
the mask (the default value is 1). For example, 4 | ( 255 \<\< 8 ) will consider 4 nearest
neighbours and fill the mask with a value of 255. The following additional options occupy higher
bits and therefore may be further combined with the connectivity and mask fill values using
bit-wise or (|), see #FloodFillFlags.

@note Since the mask is larger than the filled image, a pixel \f$(x, y)\f$ in image corresponds to the
pixel \f$(x+1, y+1)\f$ in the mask .

@sa findContours
```

<a id="sym-714761"></a>

## cv::floodFill

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3604 · prototype

```
CV_EXPORTS int cv::floodFill(InputOutputArray image,Point seedPoint,Scalar newVal,CV_OUT Rect * rect=0,Scalar loDiff=Scalar (),Scalar upDiff=Scalar (),int flags=4)
```

Комментарий исходника

```
@overload

variant without `mask` parameter
```

<a id="sym-714762"></a>

## cv::blendLinear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3616 · prototype

```
CV_EXPORTS_W void cv::blendLinear(InputArray src1,InputArray src2,InputArray weights1,InputArray weights2,OutputArray dst)
```

Комментарий исходника

```
! Performs linear blending of two images:
! \f[ \texttt{dst}(i,j) = \texttt{weights1}(i,j)*\texttt{src1}(i,j) + \texttt{weights2}(i,j)*\texttt{src2}(i,j) \f]
! @param src1 It has a type of CV_8UC(n) or CV_32FC(n), where n is a positive integer.
! @param src2 It has the same type and size as src1.
! @param weights1 It has a type of CV_32FC1 and the same size with src1.
! @param weights2 It has a type of CV_32FC1 and the same size with src1.
! @param dst It is created if it does not have the same size and type with src1.
```

<a id="sym-714763"></a>

## cv::cvtColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3664 · prototype

```
CV_EXPORTS_W void cv::cvtColor(InputArray src,OutputArray dst,int code,int dstCn=0)
```

Комментарий исходника

```
@brief Converts an image from one color space to another.

The function converts an input image from one color space to another. In case of a transformation
to-from RGB color space, the order of the channels should be specified explicitly (RGB or BGR). Note
that the default color format in OpenCV is often referred to as RGB but it is actually BGR (the
bytes are reversed). So the first byte in a standard (24-bit) color image will be an 8-bit Blue
component, the second byte will be Green, and the third byte will be Red. The fourth, fifth, and
sixth bytes would then be the second pixel (Blue, then Green, then Red), and so on.

The conventional ranges for R, G, and B channel values are:
-   0 to 255 for CV_8U images
-   0 to 65535 for CV_16U images
-   0 to 1 for CV_32F images

In case of linear transformations, the range does not matter. But in case of a non-linear
transformation, an input RGB image should be normalized to the proper value range to get the correct
results, for example, for RGB \f$\rightarrow\f$ L\*u\*v\* transformation. For example, if you have a
32-bit floating-point image directly converted from an 8-bit image without any scaling, then it will
have the 0..255 value range instead of 0..1 assumed by the function. So, before calling #cvtColor ,
you need first to scale the image down:
@code
img *= 1./255;
cvtColor(img, img, COLOR_BGR2Luv);
@endcode
If you use #cvtColor with 8-bit images, the conversion will have some information lost. For many
applications, this will not be noticeable but it is recommended to use 32-bit images in applications
that need the full range of colors or that convert an image before an operation and then convert
back.

If conversion adds the alpha channel, its value will set to the maximum of corresponding channel
range: 255 for CV_8U, 65535 for CV_16U, 1 for CV_32F.

@param src input image: 8-bit unsigned, 16-bit unsigned ( CV_16UC... ), or single-precision
floating-point.
@param dst output image of the same size and depth as src.
@param code color space conversion code (see #ColorConversionCodes).
@param dstCn number of channels in the destination image; if the parameter is 0, the number of the
channels is derived automatically from src and code.

@see @ref imgproc_color_conversions
```

<a id="sym-714764"></a>

## cv::cvtColorTwoPlane

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3684 · prototype

```
CV_EXPORTS_W void cv::cvtColorTwoPlane(InputArray src1,InputArray src2,OutputArray dst,int code)
```

Комментарий исходника

```
@brief Converts an image from one color space to another where the source image is
stored in two planes.

This function only supports YUV420 to RGB conversion as of now.

@param src1: 8-bit image (#CV_8U) of the Y plane.
@param src2: image containing interleaved U/V plane.
@param dst: output image.
@param code: Specifies the type of conversion. It can take any of the following values:
- #COLOR_YUV2BGR_NV12
- #COLOR_YUV2RGB_NV12
- #COLOR_YUV2BGRA_NV12
- #COLOR_YUV2RGBA_NV12
- #COLOR_YUV2BGR_NV21
- #COLOR_YUV2RGB_NV21
- #COLOR_YUV2BGRA_NV21
- #COLOR_YUV2RGBA_NV21
```

<a id="sym-714765"></a>

## cv::demosaicing

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3716 · prototype

```
CV_EXPORTS_W void cv::demosaicing(InputArray src,OutputArray dst,int code,int dstCn=0)
```

Комментарий исходника

```
@brief main function for all demosaicing processes

@param src input image: 8-bit unsigned or 16-bit unsigned.
@param dst output image of the same size and depth as src.
@param code Color space conversion code (see the description below).
@param dstCn number of channels in the destination image; if the parameter is 0, the number of the
channels is derived automatically from src and code.

The function can do the following transformations:

-   Demosaicing using bilinear interpolation

#COLOR_BayerBG2BGR , #COLOR_BayerGB2BGR , #COLOR_BayerRG2BGR , #COLOR_BayerGR2BGR

#COLOR_BayerBG2GRAY , #COLOR_BayerGB2GRAY , #COLOR_BayerRG2GRAY , #COLOR_BayerGR2GRAY

-   Demosaicing using Variable Number of Gradients.

#COLOR_BayerBG2BGR_VNG , #COLOR_BayerGB2BGR_VNG , #COLOR_BayerRG2BGR_VNG , #COLOR_BayerGR2BGR_VNG

-   Edge-Aware Demosaicing.

#COLOR_BayerBG2BGR_EA , #COLOR_BayerGB2BGR_EA , #COLOR_BayerRG2BGR_EA , #COLOR_BayerGR2BGR_EA

-   Demosaicing with alpha channel

#COLOR_BayerBG2BGRA , #COLOR_BayerGB2BGRA , #COLOR_BayerRG2BGRA , #COLOR_BayerGR2BGRA

@sa cvtColor
```

<a id="sym-714766"></a>

## cv::moments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3739 · prototype

```
CV_EXPORTS_W Moments cv::moments(InputArray array,bool binaryImage=false)
```

Комментарий исходника

```
@brief Calculates all of the moments up to the third order of a polygon or rasterized shape.

The function computes moments, up to the 3rd order, of a vector shape or a rasterized shape. The
results are returned in the structure cv::Moments.

@param array Raster image (single-channel, 8-bit or floating-point 2D array) or an array (
\f$1 \times N\f$ or \f$N \times 1\f$ ) of 2D points (Point or Point2f ).
@param binaryImage If it is true, all non-zero image pixels are treated as 1's. The parameter is
used for images only.
@returns moments.

@note Only applicable to contour moments calculations from Python bindings: Note that the numpy
type for the input array should be either np.int32 or np.float32.

@sa  contourArea, arcLength
```

<a id="sym-714767"></a>

## cv::HuMoments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3760 · prototype

```
CV_EXPORTS void cv::HuMoments(const Moments & moments,double hu[7])
```

Комментарий исходника

```
@brief Calculates seven Hu invariants.

The function calculates seven Hu invariants (introduced in @cite Hu62; see also
<http://en.wikipedia.org/wiki/Image_moment>) defined as:

\f[\begin{array}{l} hu[0]= \eta _{20}+ \eta _{02} \\ hu[1]=( \eta _{20}- \eta _{02})^{2}+4 \eta _{11}^{2} \\ hu[2]=( \eta _{30}-3 \eta _{12})^{2}+ (3 \eta _{21}- \eta _{03})^{2} \\ hu[3]=( \eta _{30}+ \eta _{12})^{2}+ ( \eta _{21}+ \eta _{03})^{2} \\ hu[4]=( \eta _{30}-3 \eta _{12})( \eta _{30}+ \eta _{12})[( \eta _{30}+ \eta _{12})^{2}-3( \eta _{21}+ \eta _{03})^{2}]+(3 \eta _{21}- \eta _{03})( \eta _{21}+ \eta _{03})[3( \eta _{30}+ \eta _{12})^{2}-( \eta _{21}+ \eta _{03})^{2}] \\ hu[5]=( \eta _{20}- \eta _{02})[( \eta _{30}+ \eta _{12})^{2}- ( \eta _{21}+ \eta _{03})^{2}]+4 \eta _{11}( \eta _{30}+ \eta _{12})( \eta _{21}+ \eta _{03}) \\ hu[6]=(3 \eta _{21}- \eta _{03})( \eta _{21}+ \eta _{03})[3( \eta _{30}+ \eta _{12})^{2}-( \eta _{21}+ \eta _{03})^{2}]-( \eta _{30}-3 \eta _{12})( \eta _{21}+ \eta _{03})[3( \eta _{30}+ \eta _{12})^{2}-( \eta _{21}+ \eta _{03})^{2}] \\ \end{array}\f]

where \f$\eta_{ji}\f$ stands for \f$\texttt{Moments::nu}_{ji}\f$ .

These values are proved to be invariants to the image scale, rotation, and reflection except the
seventh one, whose sign is changed by reflection. This invariance is proved with the assumption of
infinite image resolution. In case of raster images, the computed Hu invariants for the original and
transformed images are a bit different.

@param moments Input moments computed with moments .
@param hu Output Hu invariants.

@sa matchShapes
```

<a id="sym-714768"></a>

## cv::HuMoments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3763 · prototype

```
CV_EXPORTS_W void cv::HuMoments(const Moments & m,OutputArray hu)
```

Комментарий исходника

```
@overload
```

<a id="sym-714769"></a>

## cv::matchTemplate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3843 · prototype

```
CV_EXPORTS_W void cv::matchTemplate(InputArray image,InputArray templ,OutputArray result,int method,InputArray mask=noArray ())
```

Комментарий исходника

```
@brief Compares a template against overlapped image regions.

The function slides through image , compares the overlapped patches of size \f$w \times h\f$ against
templ using the specified method and stores the comparison results in result . #TemplateMatchModes
describes the formulae for the available comparison methods ( \f$I\f$ denotes image, \f$T\f$
template, \f$R\f$ result, \f$M\f$ the optional mask ). The summation is done over template and/or
the image patch: \f$x' = 0...w-1, y' = 0...h-1\f$

After the function finishes the comparison, the best matches can be found as global minimums (when
#TM_SQDIFF was used) or maximums (when #TM_CCORR or #TM_CCOEFF was used) using the
#minMaxLoc function. In case of a color image, template summation in the numerator and each sum in
the denominator is done over all of the channels and separate mean values are used for each channel.
That is, the function can take a color template and a color image. The result will still be a
single-channel image, which is easier to analyze.

@param image Image where the search is running. It must be 8-bit or 32-bit floating-point.
@param templ Searched template. It must be not greater than the source image and have the same
data type.
@param result Map of comparison results. It must be single-channel 32-bit floating-point. If image
is \f$W \times H\f$ and templ is \f$w \times h\f$ , then result is \f$(W-w+1) \times (H-h+1)\f$ .
@param method Parameter specifying the comparison method, see #TemplateMatchModes
@param mask Optional mask. It must have the same size as templ. It must either have the same number
of channels as template or only one channel, which is then used for all template and
image channels. If the data type is #CV_8U, the mask is interpreted as a binary mask,
meaning only elements where mask is nonzero are used and are kept unchanged independent
of the actual mask value (weight equals 1). For data tpye #CV_32F, the mask values are
used as weights. The exact formulas are documented in #TemplateMatchModes.
```

<a id="sym-714770"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3873 · prototype

```
cv::CV_EXPORTS_AS(connectedComponentsWithAlgorithm)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief computes the connected components labeled image of boolean image

image with 4 or 8 way connectivity - returns N, the total number of labels [0, N-1] where 0
represents the background label. ltype specifies the output label image type, an important
consideration based on the total number of labels or alternatively the total number of pixels in
the source image. ccltype specifies the connected components labeling algorithm to use, currently
Bolelli (Spaghetti) @cite Bolelli2019, Grana (BBDT) @cite Grana2010 and Wu's (SAUF) @cite Wu2009 algorithms
are supported, see the #ConnectedComponentsAlgorithmsTypes for details. Note that SAUF algorithm forces
a row major ordering of labels while Spaghetti and BBDT do not.
This function uses parallel version of the algorithms if at least one allowed
parallel framework is enabled and if the rows of the image are at least twice the number returned by #getNumberOfCPUs.

@param image the 8-bit single-channel image to be labeled
@param labels destination labeled image
@param connectivity 8 or 4 for 8-way or 4-way connectivity respectively
@param ltype output image label type. Currently CV_32S and CV_16U are supported.
@param ccltype connected components algorithm type (see the #ConnectedComponentsAlgorithmsTypes).
```

<a id="sym-714771"></a>

## cv::connectedComponents

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3884 · prototype

```
CV_EXPORTS_W int cv::connectedComponents(InputArray image,OutputArray labels,int connectivity=8,int ltype=CV_32S)
```

Комментарий исходника

```
@overload

@param image the 8-bit single-channel image to be labeled
@param labels destination labeled image
@param connectivity 8 or 4 for 8-way or 4-way connectivity respectively
@param ltype output image label type. Currently CV_32S and CV_16U are supported.
```

<a id="sym-714772"></a>

## cv::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3911 · prototype

```
cv::CV_EXPORTS_AS(connectedComponentsWithStatsWithAlgorithm)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief computes the connected components labeled image of boolean image and also produces a statistics output for each label

image with 4 or 8 way connectivity - returns N, the total number of labels [0, N-1] where 0
represents the background label. ltype specifies the output label image type, an important
consideration based on the total number of labels or alternatively the total number of pixels in
the source image. ccltype specifies the connected components labeling algorithm to use, currently
Bolelli (Spaghetti) @cite Bolelli2019, Grana (BBDT) @cite Grana2010 and Wu's (SAUF) @cite Wu2009 algorithms
are supported, see the #ConnectedComponentsAlgorithmsTypes for details. Note that SAUF algorithm forces
a row major ordering of labels while Spaghetti and BBDT do not.
This function uses parallel version of the algorithms (statistics included) if at least one allowed
parallel framework is enabled and if the rows of the image are at least twice the number returned by #getNumberOfCPUs.

@param image the 8-bit single-channel image to be labeled
@param labels destination labeled image
@param stats statistics output for each label, including the background label.
Statistics are accessed via stats(label, COLUMN) where COLUMN is one of
#ConnectedComponentsTypes, selecting the statistic. The data type is CV_32S.
@param centroids centroid output for each label, including the background label. Centroids are
accessed via centroids(label, 0) for x and centroids(label, 1) for y. The data type CV_64F.
@param connectivity 8 or 4 for 8-way or 4-way connectivity respectively
@param ltype output image label type. Currently CV_32S and CV_16U are supported.
@param ccltype connected components algorithm type (see #ConnectedComponentsAlgorithmsTypes).
```

<a id="sym-714773"></a>

## cv::connectedComponentsWithStats

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3926 · prototype

```
CV_EXPORTS_W int cv::connectedComponentsWithStats(InputArray image,OutputArray labels,OutputArray stats,OutputArray centroids,int connectivity=8,int ltype=CV_32S)
```

Комментарий исходника

```
@overload
@param image the 8-bit single-channel image to be labeled
@param labels destination labeled image
@param stats statistics output for each label, including the background label.
Statistics are accessed via stats(label, COLUMN) where COLUMN is one of
#ConnectedComponentsTypes, selecting the statistic. The data type is CV_32S.
@param centroids centroid output for each label, including the background label. Centroids are
accessed via centroids(label, 0) for x and centroids(label, 1) for y. The data type CV_64F.
@param connectivity 8 or 4 for 8-way or 4-way connectivity respectively
@param ltype output image label type. Currently CV_32S and CV_16U are supported.
```

<a id="sym-714774"></a>

## cv::findContours

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3957 · prototype

```
CV_EXPORTS_W void cv::findContours(InputArray image,OutputArrayOfArrays contours,OutputArray hierarchy,int mode,int method,Point offset=Point ())
```

Комментарий исходника

```
@brief Finds contours in a binary image.

The function retrieves contours from the binary image using the algorithm @cite Suzuki85 . The contours
are a useful tool for shape analysis and object detection and recognition. See squares.cpp in the
OpenCV sample directory.
@note Since opencv 3.2 source image is not modified by this function.

@param image Source, an 8-bit single-channel image. Non-zero pixels are treated as 1's. Zero
pixels remain 0's, so the image is treated as binary . You can use #compare, #inRange, #threshold ,
#adaptiveThreshold, #Canny, and others to create a binary image out of a grayscale or color one.
If mode equals to #RETR_CCOMP or #RETR_FLOODFILL, the input can also be a 32-bit integer image of labels (CV_32SC1).
@param contours Detected contours. Each contour is stored as a vector of points (e.g.
std::vector<std::vector<cv::Point> >).
@param hierarchy Optional output vector (e.g. std::vector<cv::Vec4i>), containing information about the image topology. It has
as many elements as the number of contours. For each i-th contour contours[i], the elements
hierarchy[i][0] , hierarchy[i][1] , hierarchy[i][2] , and hierarchy[i][3] are set to 0-based indices
in contours of the next and previous contours at the same hierarchical level, the first child
contour and the parent contour, respectively. If for the contour i there are no next, previous,
parent, or nested contours, the corresponding elements of hierarchy[i] will be negative.
@note In Python, hierarchy is nested inside a top level array. Use hierarchy[0][i] to access hierarchical elements of i-th contour.
@param mode Contour retrieval mode, see #RetrievalModes
@param method Contour approximation method, see #ContourApproximationModes
@param offset Optional offset by which every contour point is shifted. This is useful if the
contours are extracted from the image ROI and then they should be analyzed in the whole image
context.
```

<a id="sym-714775"></a>

## cv::findContours

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3962 · prototype

```
CV_EXPORTS void cv::findContours(InputArray image,OutputArrayOfArrays contours,int mode,int method,Point offset=Point ())
```

Комментарий исходника

```
@overload
```

<a id="sym-714776"></a>

## cv::approxPolyDP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3988 · prototype

```
CV_EXPORTS_W void cv::approxPolyDP(InputArray curve,OutputArray approxCurve,double epsilon,bool closed)
```

Комментарий исходника

```
@brief Approximates a polygonal curve(s) with the specified precision.

The function cv::approxPolyDP approximates a curve or a polygon with another curve/polygon with less
vertices so that the distance between them is less or equal to the specified precision. It uses the
Douglas-Peucker algorithm <http://en.wikipedia.org/wiki/Ramer-Douglas-Peucker_algorithm>

@param curve Input vector of a 2D point stored in std::vector or Mat
@param approxCurve Result of the approximation. The type should match the type of the input curve.
@param epsilon Parameter specifying the approximation accuracy. This is the maximum distance
between the original curve and its approximation.
@param closed If true, the approximated curve is closed (its first and last vertices are
connected). Otherwise, it is not closed.
```

<a id="sym-714777"></a>

## cv::arcLength

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 3999 · prototype

```
CV_EXPORTS_W double cv::arcLength(InputArray curve,bool closed)
```

Комментарий исходника

```
@brief Calculates a contour perimeter or a curve length.

The function computes a curve length or a closed contour perimeter.

@param curve Input vector of 2D points, stored in std::vector or Mat.
@param closed Flag indicating whether the curve is closed or not.
```

<a id="sym-714778"></a>

## cv::boundingRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4008 · prototype

```
CV_EXPORTS_W Rect cv::boundingRect(InputArray array)
```

Комментарий исходника

```
@brief Calculates the up-right bounding rectangle of a point set or non-zero pixels of gray-scale image.

The function calculates and returns the minimal up-right bounding rectangle for the specified point set or
non-zero pixels of gray-scale image.

@param array Input gray-scale image or 2D point set, stored in std::vector or Mat.
```

<a id="sym-714779"></a>

## cv::contourArea

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4040 · prototype

```
CV_EXPORTS_W double cv::contourArea(InputArray contour,bool oriented=false)
```

Комментарий исходника

```
@brief Calculates a contour area.

The function computes a contour area. Similarly to moments , the area is computed using the Green
formula. Thus, the returned area and the number of non-zero pixels, if you draw the contour using
#drawContours or #fillPoly , can be different. Also, the function will most certainly give a wrong
results for contours with self-intersections.

Example:
@code
vector<Point> contour;
contour.push_back(Point2f(0, 0));
contour.push_back(Point2f(10, 0));
contour.push_back(Point2f(10, 10));
contour.push_back(Point2f(5, 4));

double area0 = contourArea(contour);
vector<Point> approx;
approxPolyDP(contour, approx, 5, true);
double area1 = contourArea(approx);

cout << "area0 =" << area0 << endl <<
"area1 =" << area1 << endl <<
"approx poly vertices" << approx.size() << endl;
@endcode
@param contour Input vector of 2D points (contour vertices), stored in std::vector or Mat.
@param oriented Oriented area flag. If it is true, the function returns a signed area value,
depending on the contour orientation (clockwise or counter-clockwise). Using this feature you can
determine orientation of a contour by taking the sign of an area. By default, the parameter is
false, which means that the absolute value is returned.
```

<a id="sym-714780"></a>

## cv::minAreaRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4050 · prototype

```
CV_EXPORTS_W RotatedRect cv::minAreaRect(InputArray points)
```

Комментарий исходника

```
@brief Finds a rotated rectangle of the minimum area enclosing the input 2D point set.

The function calculates and returns the minimum-area bounding rectangle (possibly rotated) for a
specified point set. Developer should keep in mind that the returned RotatedRect can contain negative
indices when data is close to the containing Mat element boundary.

@param points Input vector of 2D points, stored in std::vector\<\> or Mat
```

<a id="sym-714781"></a>

## cv::boxPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4061 · prototype

```
CV_EXPORTS_W void cv::boxPoints(RotatedRect box,OutputArray points)
```

Комментарий исходника

```
@brief Finds the four vertices of a rotated rect. Useful to draw the rotated rectangle.

The function finds the four vertices of a rotated rectangle. This function is useful to draw the
rectangle. In C++, instead of using this function, you can directly use RotatedRect::points method. Please
visit the @ref tutorial_bounding_rotated_ellipses "tutorial on Creating Bounding rotated boxes and ellipses for contours" for more information.

@param box The input rotated rectangle. It may be the output of
@param points The output array of four vertices of rectangles.
```

<a id="sym-714782"></a>

## cv::minEnclosingCircle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4071 · prototype

```
CV_EXPORTS_W void cv::minEnclosingCircle(InputArray points,CV_OUT Point2f & center,CV_OUT float & radius)
```

Комментарий исходника

```
@brief Finds a circle of the minimum area enclosing a 2D point set.

The function finds the minimal enclosing circle of a 2D point set using an iterative algorithm.

@param points Input vector of 2D points, stored in std::vector\<\> or Mat
@param center Output center of the circle.
@param radius Output radius of the circle.
```

<a id="sym-714783"></a>

## cv::minEnclosingTriangle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4096 · prototype

```
CV_EXPORTS_W double cv::minEnclosingTriangle(InputArray points,CV_OUT OutputArray triangle)
```

Комментарий исходника

```
@brief Finds a triangle of minimum area enclosing a 2D point set and returns its area.

The function finds a triangle of minimum area enclosing the given set of 2D points and returns its
area. The output for a given 2D point set is shown in the image below. 2D points are depicted in
red* and the enclosing triangle in *yellow*.

![Sample output of the minimum enclosing triangle function](pics/minenclosingtriangle.png)

The implementation of the algorithm is based on O'Rourke's @cite ORourke86 and Klee and Laskowski's
@cite KleeLaskowski85 papers. O'Rourke provides a \f$\theta(n)\f$ algorithm for finding the minimal
enclosing triangle of a 2D convex polygon with n vertices. Since the #minEnclosingTriangle function
takes a 2D point set as input an additional preprocessing step of computing the convex hull of the
2D point set is required. The complexity of the #convexHull function is \f$O(n log(n))\f$ which is higher
than \f$\theta(n)\f$. Thus the overall complexity of the function is \f$O(n log(n))\f$.

@param points Input vector of 2D points with depth CV_32S or CV_32F, stored in std::vector\<\> or Mat
@param triangle Output vector of three 2D points defining the vertices of the triangle. The depth
of the OutputArray must be CV_32F.
```

<a id="sym-714784"></a>

## cv::matchShapes

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4107 · prototype

```
CV_EXPORTS_W double cv::matchShapes(InputArray contour1,InputArray contour2,int method,double parameter)
```

Комментарий исходника

```
@brief Compares two shapes.

The function compares two shapes. All three implemented methods use the Hu invariants (see #HuMoments)

@param contour1 First contour or grayscale image.
@param contour2 Second contour or grayscale image.
@param method Comparison method, see #ShapeMatchModes
@param parameter Method-specific parameter (not supported now).
```

<a id="sym-714785"></a>

## cv::convexHull

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4141 · prototype

```
CV_EXPORTS_W void cv::convexHull(InputArray points,OutputArray hull,bool clockwise=false,bool returnPoints=true)
```

Комментарий исходника

```
@brief Finds the convex hull of a point set.

The function cv::convexHull finds the convex hull of a 2D point set using the Sklansky's algorithm @cite Sklansky82
that has *O(N logN)* complexity in the current implementation.

@param points Input 2D point set, stored in std::vector or Mat.
@param hull Output convex hull. It is either an integer vector of indices or vector of points. In
the first case, the hull elements are 0-based indices of the convex hull points in the original
array (since the set of convex hull points is a subset of the original point set). In the second
case, hull elements are the convex hull points themselves.
@param clockwise Orientation flag. If it is true, the output convex hull is oriented clockwise.
Otherwise, it is oriented counter-clockwise. The assumed coordinate system has its X axis pointing
to the right, and its Y axis pointing upwards.
@param returnPoints Operation flag. In case of a matrix, when the flag is true, the function
returns convex hull points. Otherwise, it returns indices of the convex hull points. When the
output array is std::vector, the flag is ignored, and the output depends on the type of the
vector: std::vector\<int\> implies returnPoints=false, std::vector\<Point\> implies
returnPoints=true.

@note `points` and `hull` should be different arrays, inplace processing isn't supported.

Check @ref tutorial_hull "the corresponding tutorial" for more details.

useful links:

https://www.learnopencv.com/convex-hull-using-opencv-in-python-and-c/
```

<a id="sym-714786"></a>

## cv::convexityDefects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4161 · prototype

```
CV_EXPORTS_W void cv::convexityDefects(InputArray contour,InputArray convexhull,OutputArray convexityDefects)
```

Комментарий исходника

```
@brief Finds the convexity defects of a contour.

The figure below displays convexity defects of a hand contour:

![image](pics/defects.png)

@param contour Input contour.
@param convexhull Convex hull obtained using convexHull that should contain indices of the contour
points that make the hull.
@param convexityDefects The output vector of convexity defects. In C++ and the new Python/Java
interface each convexity defect is represented as 4-element integer vector (a.k.a. #Vec4i):
(start_index, end_index, farthest_pt_index, fixpt_depth), where indices are 0-based indices
in the original contour of the convexity defect beginning, end and the farthest point, and
fixpt_depth is fixed-point approximation (with 8 fractional bits) of the distance between the
farthest contour point and the hull. That is, to get the floating-point value of the depth will be
fixpt_depth/256.0.
```

<a id="sym-714787"></a>

## cv::isContourConvex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4170 · prototype

```
CV_EXPORTS_W bool cv::isContourConvex(InputArray contour)
```

Комментарий исходника

```
@brief Tests a contour convexity.

The function tests whether the input contour is convex or not. The contour must be simple, that is,
without self-intersections. Otherwise, the function output is undefined.

@param contour Input vector of 2D points, stored in std::vector\<\> or Mat
```

<a id="sym-714788"></a>

## cv::intersectConvexConvex

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4189 · prototype

```
CV_EXPORTS_W float cv::intersectConvexConvex(InputArray p1,InputArray p2,OutputArray p12,bool handleNested=true)
```

Комментарий исходника

```
@brief Finds intersection of two convex polygons

@param p1 First polygon
@param p2 Second polygon
@param p12 Output polygon describing the intersecting area
@param handleNested When true, an intersection is found if one of the polygons is fully enclosed in the other.
When false, no intersection is found. If the polygons share a side or the vertex of one polygon lies on an edge
of the other, they are not considered nested and an intersection will be found regardless of the value of handleNested.

@returns Absolute value of area of intersecting polygon

@note intersectConvexConvex doesn't confirm that both polygons are convex and will return invalid results if they aren't.
```

<a id="sym-714789"></a>

## cv::fitEllipse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4206 · prototype

```
CV_EXPORTS_W RotatedRect cv::fitEllipse(InputArray points)
```

Комментарий исходника

```
@brief Fits an ellipse around a set of 2D points.

The function calculates the ellipse that fits (in a least-squares sense) a set of 2D points best of
all. It returns the rotated rectangle in which the ellipse is inscribed. The first algorithm described by @cite Fitzgibbon95
is used. Developer should keep in mind that it is possible that the returned
ellipse/rotatedRect data contains negative indices, due to the data points being close to the
border of the containing Mat element.

@param points Input 2D point set, stored in std::vector\<\> or Mat
```

<a id="sym-714790"></a>

## cv::fitEllipseAMS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4243 · prototype

```
CV_EXPORTS_W RotatedRect cv::fitEllipseAMS(InputArray points)
```

Комментарий исходника

```
@brief Fits an ellipse around a set of 2D points.

The function calculates the ellipse that fits a set of 2D points.
It returns the rotated rectangle in which the ellipse is inscribed.
The Approximate Mean Square (AMS) proposed by @cite Taubin1991 is used.

For an ellipse, this basis set is \f$ \chi= \left(x^2, x y, y^2, x, y, 1\right) \f$,
which is a set of six free coefficients \f$ A^T=\left\{A_{\text{xx}},A_{\text{xy}},A_{\text{yy}},A_x,A_y,A_0\right\} \f$.
However, to specify an ellipse, all that is needed is five numbers; the major and minor axes lengths \f$ (a,b) \f$,
the position \f$ (x_0,y_0) \f$, and the orientation \f$ \theta \f$. This is because the basis set includes lines,
quadratics, parabolic and hyperbolic functions as well as elliptical functions as possible fits.
If the fit is found to be a parabolic or hyperbolic function then the standard #fitEllipse method is used.
The AMS method restricts the fit to parabolic, hyperbolic and elliptical curves
by imposing the condition that \f$ A^T ( D_x^T D_x  +   D_y^T D_y) A = 1 \f$ where
the matrices \f$ Dx \f$ and \f$ Dy \f$ are the partial derivatives of the design matrix \f$ D \f$ with
respect to x and y. The matrices are formed row by row applying the following to
each of the points in the set:
\f{align*}{
D(i,:)&=\left\{x_i^2, x_i y_i, y_i^2, x_i, y_i, 1\right\} &
D_x(i,:)&=\left\{2 x_i,y_i,0,1,0,0\right\} &
D_y(i,:)&=\left\{0,x_i,2 y_i,0,1,0\right\}
\f}
The AMS method minimizes the cost function
\f{equation*}{
\epsilon ^2=\frac{ A^T D^T D A }{ A^T (D_x^T D_x +  D_y^T D_y) A^T }
\f}

The minimum cost is found by solving the generalized eigenvalue problem.

\f{equation*}{
D^T D A = \lambda  \left( D_x^T D_x +  D_y^T D_y\right) A
\f}

@param points Input 2D point set, stored in std::vector\<\> or Mat
```

<a id="sym-714791"></a>

## cv::fitEllipseDirect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4288 · prototype

```
CV_EXPORTS_W RotatedRect cv::fitEllipseDirect(InputArray points)
```

Комментарий исходника

```
@brief Fits an ellipse around a set of 2D points.

The function calculates the ellipse that fits a set of 2D points.
It returns the rotated rectangle in which the ellipse is inscribed.
The Direct least square (Direct) method by @cite Fitzgibbon1999 is used.

For an ellipse, this basis set is \f$ \chi= \left(x^2, x y, y^2, x, y, 1\right) \f$,
which is a set of six free coefficients \f$ A^T=\left\{A_{\text{xx}},A_{\text{xy}},A_{\text{yy}},A_x,A_y,A_0\right\} \f$.
However, to specify an ellipse, all that is needed is five numbers; the major and minor axes lengths \f$ (a,b) \f$,
the position \f$ (x_0,y_0) \f$, and the orientation \f$ \theta \f$. This is because the basis set includes lines,
quadratics, parabolic and hyperbolic functions as well as elliptical functions as possible fits.
The Direct method confines the fit to ellipses by ensuring that \f$ 4 A_{xx} A_{yy}- A_{xy}^2 > 0 \f$.
The condition imposed is that \f$ 4 A_{xx} A_{yy}- A_{xy}^2=1 \f$ which satisfies the inequality
and as the coefficients can be arbitrarily scaled is not overly restrictive.

\f{equation*}{
\epsilon ^2= A^T D^T D A \quad \text{with} \quad A^T C A =1 \quad \text{and} \quad C=\left(\begin{matrix}
0 & 0  & 2  & 0  & 0  &  0  \\
0 & -1  & 0  & 0  & 0  &  0 \\
2 & 0  & 0  & 0  & 0  &  0 \\
0 & 0  & 0  & 0  & 0  &  0 \\
0 & 0  & 0  & 0  & 0  &  0 \\
0 & 0  & 0  & 0  & 0  &  0
\end{matrix} \right)
\f}

The minimum cost is found by solving the generalized eigenvalue problem.

\f{equation*}{
D^T D A = \lambda  \left( C\right) A
\f}

The system produces only one positive eigenvalue \f$ \lambda\f$ which is chosen as the solution
with its eigenvector \f$\mathbf{u}\f$. These are used to find the coefficients

\f{equation*}{
A = \sqrt{\frac{1}{\mathbf{u}^T C \mathbf{u}}}  \mathbf{u}
\f}
The scaling factor guarantees that  \f$A^T C A =1\f$.

@param points Input 2D point set, stored in std::vector\<\> or Mat
```

<a id="sym-714792"></a>

## cv::fitLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4324 · prototype

```
CV_EXPORTS_W void cv::fitLine(InputArray points,OutputArray line,int distType,double param,double reps,double aeps)
```

Комментарий исходника

```
@brief Fits a line to a 2D or 3D point set.

The function fitLine fits a line to a 2D or 3D point set by minimizing \f$\sum_i \rho(r_i)\f$ where
\f$r_i\f$ is a distance between the \f$i^{th}\f$ point, the line and \f$\rho(r)\f$ is a distance function, one
of the following:
-  DIST_L2
\f[\rho (r) = r^2/2  \quad \text{(the simplest and the fastest least-squares method)}\f]
- DIST_L1
\f[\rho (r) = r\f]
- DIST_L12
\f[\rho (r) = 2  \cdot ( \sqrt{1 + \frac{r^2}{2}} - 1)\f]
- DIST_FAIR
\f[\rho \left (r \right ) = C^2  \cdot \left (  \frac{r}{C} -  \log{\left(1 + \frac{r}{C}\right)} \right )  \quad \text{where} \quad C=1.3998\f]
- DIST_WELSCH
\f[\rho \left (r \right ) =  \frac{C^2}{2} \cdot \left ( 1 -  \exp{\left(-\left(\frac{r}{C}\right)^2\right)} \right )  \quad \text{where} \quad C=2.9846\f]
- DIST_HUBER
\f[\rho (r) =  \fork{r^2/2}{if \(r < C\)}{C \cdot (r-C/2)}{otherwise} \quad \text{where} \quad C=1.345\f]

The algorithm is based on the M-estimator ( <http://en.wikipedia.org/wiki/M-estimator> ) technique
that iteratively fits the line using the weighted least-squares algorithm. After each iteration the
weights \f$w_i\f$ are adjusted to be inversely proportional to \f$\rho(r_i)\f$ .

@param points Input vector of 2D or 3D points, stored in std::vector\<\> or Mat.
@param line Output line parameters. In case of 2D fitting, it should be a vector of 4 elements
(like Vec4f) - (vx, vy, x0, y0), where (vx, vy) is a normalized vector collinear to the line and
(x0, y0) is a point on the line. In case of 3D fitting, it should be a vector of 6 elements (like
Vec6f) - (vx, vy, vz, x0, y0, z0), where (vx, vy, vz) is a normalized vector collinear to the line
and (x0, y0, z0) is a point on the line.
@param distType Distance used by the M-estimator, see #DistanceTypes
@param param Numerical parameter ( C ) for some types of distances. If it is 0, an optimal value
is chosen.
@param reps Sufficient accuracy for the radius (distance between the coordinate origin and the line).
@param aeps Sufficient accuracy for the angle. 0.01 would be a good default value for reps and aeps.
```

<a id="sym-714793"></a>

## cv::pointPolygonTest

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4343 · prototype

```
CV_EXPORTS_W double cv::pointPolygonTest(InputArray contour,Point2f pt,bool measureDist)
```

Комментарий исходника

```
@brief Performs a point-in-contour test.

The function determines whether the point is inside a contour, outside, or lies on an edge (or
coincides with a vertex). It returns positive (inside), negative (outside), or zero (on an edge)
value, correspondingly. When measureDist=false , the return value is +1, -1, and 0, respectively.
Otherwise, the return value is a signed distance between the point and the nearest contour edge.

See below a sample output of the function where each image pixel is tested against the contour:

![sample output](pics/pointpolygon.png)

@param contour Input contour.
@param pt Point tested against the contour.
@param measureDist If true, the function estimates the signed distance from the point to the
nearest contour edge. Otherwise, the function only checks if the point is inside a contour or not.
```

<a id="sym-714794"></a>

## cv::rotatedRectangleIntersection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4360 · prototype

```
CV_EXPORTS_W int cv::rotatedRectangleIntersection(const RotatedRect & rect1,const RotatedRect & rect2,OutputArray intersectingRegion)
```

Комментарий исходника

```
@brief Finds out if there is any intersection between two rotated rectangles.

If there is then the vertices of the intersecting region are returned as well.

Below are some examples of intersection configurations. The hatched pattern indicates the
intersecting region and the red vertices are returned by the function.

![intersection examples](pics/intersection.png)

@param rect1 First rectangle
@param rect2 Second rectangle
@param intersectingRegion The output array of the vertices of the intersecting region. It returns
at most 8 vertices. Stored as std::vector\<cv::Point2f\> or cv::Mat as Mx1 of type CV_32FC2.
@returns One of #RectanglesIntersectTypes
```

<a id="sym-714795"></a>

## cv::createGeneralizedHoughBallard

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4364 · prototype

```
CV_EXPORTS_W Ptr<GeneralizedHoughBallard> cv::createGeneralizedHoughBallard()
```

Комментарий исходника

```
@brief Creates a smart pointer to a cv::GeneralizedHoughBallard class and initializes it.
```

<a id="sym-714796"></a>

## cv::createGeneralizedHoughGuil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4368 · prototype

```
CV_EXPORTS_W Ptr<GeneralizedHoughGuil> cv::createGeneralizedHoughGuil()
```

Комментарий исходника

```
@brief Creates a smart pointer to a cv::GeneralizedHoughGuil class and initializes it.
```

<a id="sym-714797"></a>

## cv::applyColorMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4412 · prototype

```
CV_EXPORTS_W void cv::applyColorMap(InputArray src,OutputArray dst,int colormap)
```

Комментарий исходника

```
@brief Applies a GNU Octave/MATLAB equivalent colormap on a given image.

@param src The source image, grayscale or colored of type CV_8UC1 or CV_8UC3.
@param dst The result is the colormapped source image. Note: Mat::create is called on dst.
@param colormap The colormap to apply, see #ColormapTypes
```

<a id="sym-714798"></a>

## cv::applyColorMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4420 · prototype

```
CV_EXPORTS_W void cv::applyColorMap(InputArray src,OutputArray dst,InputArray userColor)
```

Комментарий исходника

```
@brief Applies a user colormap on a given image.

@param src The source image, grayscale or colored of type CV_8UC1 or CV_8UC3.
@param dst The result is the colormapped source image. Note: Mat::create is called on dst.
@param userColor The colormap to apply of type CV_8UC1 or CV_8UC3 and size 256
```

<a id="sym-714799"></a>

## cv::line

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4446 · prototype

```
CV_EXPORTS_W void cv::line(InputOutputArray img,Point pt1,Point pt2,const Scalar & color,int thickness=1,int lineType=LINE_8,int shift=0)
```

Комментарий исходника

```
@brief Draws a line segment connecting two points.

The function line draws the line segment between pt1 and pt2 points in the image. The line is
clipped by the image boundaries. For non-antialiased lines with integer coordinates, the 8-connected
or 4-connected Bresenham algorithm is used. Thick lines are drawn with rounding endings. Antialiased
lines are drawn using Gaussian filtering.

@param img Image.
@param pt1 First point of the line segment.
@param pt2 Second point of the line segment.
@param color Line color.
@param thickness Line thickness.
@param lineType Type of the line. See #LineTypes.
@param shift Number of fractional bits in the point coordinates.
```

<a id="sym-714800"></a>

## cv::arrowedLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4462 · prototype

```
CV_EXPORTS_W void cv::arrowedLine(InputOutputArray img,Point pt1,Point pt2,const Scalar & color,int thickness=1,int line_type=8,int shift=0,double tipLength=0.1)
```

Комментарий исходника

```
@brief Draws an arrow segment pointing from the first point to the second one.

The function cv::arrowedLine draws an arrow between pt1 and pt2 points in the image. See also #line.

@param img Image.
@param pt1 The point the arrow starts from.
@param pt2 The point the arrow points to.
@param color Line color.
@param thickness Line thickness.
@param line_type Type of the line. See #LineTypes
@param shift Number of fractional bits in the point coordinates.
@param tipLength The length of the arrow tip in relation to the arrow length
```

<a id="sym-714801"></a>

## cv::rectangle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4479 · prototype

```
CV_EXPORTS_W void cv::rectangle(InputOutputArray img,Point pt1,Point pt2,const Scalar & color,int thickness=1,int lineType=LINE_8,int shift=0)
```

Комментарий исходника

```
@brief Draws a simple, thick, or filled up-right rectangle.

The function cv::rectangle draws a rectangle outline or a filled rectangle whose two opposite corners
are pt1 and pt2.

@param img Image.
@param pt1 Vertex of the rectangle.
@param pt2 Vertex of the rectangle opposite to pt1 .
@param color Rectangle color or brightness (grayscale image).
@param thickness Thickness of lines that make up the rectangle. Negative values, like #FILLED,
mean that the function has to draw a filled rectangle.
@param lineType Type of the line. See #LineTypes
@param shift Number of fractional bits in the point coordinates.
```

<a id="sym-714802"></a>

## cv::rectangle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4488 · prototype

```
CV_EXPORTS_W void cv::rectangle(InputOutputArray img,Rect rec,const Scalar & color,int thickness=1,int lineType=LINE_8,int shift=0)
```

Комментарий исходника

```
@overload

use `rec` parameter as alternative specification of the drawn rectangle: `r.tl() and
r.br()-Point(1,1)` are opposite corners
```

<a id="sym-714803"></a>

## cv::circle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4508 · prototype

```
CV_EXPORTS_W void cv::circle(InputOutputArray img,Point center,int radius,const Scalar & color,int thickness=1,int lineType=LINE_8,int shift=0)
```

Комментарий исходника

```
@brief Draws a circle.

The function cv::circle draws a simple or filled circle with a given center and radius.
@param img Image where the circle is drawn.
@param center Center of the circle.
@param radius Radius of the circle.
@param color Circle color.
@param thickness Thickness of the circle outline, if positive. Negative values, like #FILLED,
mean that a filled circle is to be drawn.
@param lineType Type of the circle boundary. See #LineTypes
@param shift Number of fractional bits in the coordinates of the center and in the radius value.
```

<a id="sym-714804"></a>

## cv::ellipse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4537 · prototype

```
CV_EXPORTS_W void cv::ellipse(InputOutputArray img,Point center,Size axes,double angle,double startAngle,double endAngle,const Scalar & color,int thickness=1,int lineType=LINE_8,int shift=0)
```

Комментарий исходника

```
@brief Draws a simple or thick elliptic arc or fills an ellipse sector.

The function cv::ellipse with more parameters draws an ellipse outline, a filled ellipse, an elliptic
arc, or a filled ellipse sector. The drawing code uses general parametric form.
A piecewise-linear curve is used to approximate the elliptic arc
boundary. If you need more control of the ellipse rendering, you can retrieve the curve using
#ellipse2Poly and then render it with #polylines or fill it with #fillPoly. If you use the first
variant of the function and want to draw the whole ellipse, not an arc, pass `startAngle=0` and
`endAngle=360`. If `startAngle` is greater than `endAngle`, they are swapped. The figure below explains
the meaning of the parameters to draw the blue arc.

![Parameters of Elliptic Arc](pics/ellipse.svg)

@param img Image.
@param center Center of the ellipse.
@param axes Half of the size of the ellipse main axes.
@param angle Ellipse rotation angle in degrees.
@param startAngle Starting angle of the elliptic arc in degrees.
@param endAngle Ending angle of the elliptic arc in degrees.
@param color Ellipse color.
@param thickness Thickness of the ellipse arc outline, if positive. Otherwise, this indicates that
a filled ellipse sector is to be drawn.
@param lineType Type of the ellipse boundary. See #LineTypes
@param shift Number of fractional bits in the coordinates of the center and values of axes.
```

<a id="sym-714805"></a>

## cv::ellipse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4551 · prototype

```
CV_EXPORTS_W void cv::ellipse(InputOutputArray img,const RotatedRect & box,const Scalar & color,int thickness=1,int lineType=LINE_8)
```

Комментарий исходника

```
@overload
@param img Image.
@param box Alternative ellipse representation via RotatedRect. This means that the function draws
an ellipse inscribed in the rotated rectangle.
@param color Ellipse color.
@param thickness Thickness of the ellipse arc outline, if positive. Otherwise, this indicates that
a filled ellipse sector is to be drawn.
@param lineType Type of the ellipse boundary. See #LineTypes
```

<a id="sym-714806"></a>

## cv::drawMarker

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4571 · prototype

```
CV_EXPORTS_W void cv::drawMarker(InputOutputArray img,Point position,const Scalar & color,int markerType=MARKER_CROSS,int markerSize=20,int thickness=1,int line_type=8)
```

Комментарий исходника

```
@brief Draws a marker on a predefined position in an image.

The function cv::drawMarker draws a marker on a given position in the image. For the moment several
marker types are supported, see #MarkerTypes for more information.

@param img Image.
@param position The point where the crosshair is positioned.
@param color Line color.
@param markerType The specific type of marker you want to use, see #MarkerTypes
@param thickness Line thickness.
@param line_type Type of the line, See #LineTypes
@param markerSize The length of the marker axis [default = 20 pixels]
```

<a id="sym-714807"></a>

## cv::fillConvexPoly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4592 · prototype

```
CV_EXPORTS_W void cv::fillConvexPoly(InputOutputArray img,InputArray points,const Scalar & color,int lineType=LINE_8,int shift=0)
```

Комментарий исходника

```
@brief Fills a convex polygon.

The function cv::fillConvexPoly draws a filled convex polygon. This function is much faster than the
function #fillPoly . It can fill not only convex polygons but any monotonic polygon without
self-intersections, that is, a polygon whose contour intersects every horizontal line (scan line)
twice at the most (though, its top-most and/or the bottom edge could be horizontal).

@param img Image.
@param points Polygon vertices.
@param color Polygon color.
@param lineType Type of the polygon boundaries. See #LineTypes
@param shift Number of fractional bits in the vertex coordinates.
```

<a id="sym-714808"></a>

## cv::fillConvexPoly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4597 · prototype

```
CV_EXPORTS void cv::fillConvexPoly(InputOutputArray img,const Point * pts,int npts,const Scalar & color,int lineType=LINE_8,int shift=0)
```

Комментарий исходника

```
@overload
```

<a id="sym-714809"></a>

## cv::fillPoly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4619 · prototype

```
CV_EXPORTS_W void cv::fillPoly(InputOutputArray img,InputArrayOfArrays pts,const Scalar & color,int lineType=LINE_8,int shift=0,Point offset=Point ())
```

Комментарий исходника

```
@brief Fills the area bounded by one or more polygons.

The function cv::fillPoly fills an area bounded by several polygonal contours. The function can fill
complex areas, for example, areas with holes, contours with self-intersections (some of their
parts), and so forth.

@param img Image.
@param pts Array of polygons where each polygon is represented as an array of points.
@param color Polygon color.
@param lineType Type of the polygon boundaries. See #LineTypes
@param shift Number of fractional bits in the vertex coordinates.
@param offset Optional offset of all points of the contours.
```

<a id="sym-714810"></a>

## cv::fillPoly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4624 · prototype

```
CV_EXPORTS void cv::fillPoly(InputOutputArray img,const Point ** pts,const int * npts,int ncontours,const Scalar & color,int lineType=LINE_8,int shift=0,Point offset=Point ())
```

Комментарий исходника

```
@overload
```

<a id="sym-714811"></a>

## cv::polylines

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4642 · prototype

```
CV_EXPORTS_W void cv::polylines(InputOutputArray img,InputArrayOfArrays pts,bool isClosed,const Scalar & color,int thickness=1,int lineType=LINE_8,int shift=0)
```

Комментарий исходника

```
@brief Draws several polygonal curves.

@param img Image.
@param pts Array of polygonal curves.
@param isClosed Flag indicating whether the drawn polylines are closed or not. If they are closed,
the function draws a line from the last vertex of each curve to its first vertex.
@param color Polyline color.
@param thickness Thickness of the polyline edges.
@param lineType Type of the line segments. See #LineTypes
@param shift Number of fractional bits in the vertex coordinates.

The function cv::polylines draws one or more polygonal curves.
```

<a id="sym-714812"></a>

## cv::polylines

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4647 · prototype

```
CV_EXPORTS void cv::polylines(InputOutputArray img,const Point * const * pts,const int * npts,int ncontours,bool isClosed,const Scalar & color,int thickness=1,int lineType=LINE_8,int shift=0)
```

Комментарий исходника

```
@overload
```

<a id="sym-714813"></a>

## cv::drawContours

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4688 · prototype

```
CV_EXPORTS_W void cv::drawContours(InputOutputArray image,InputArrayOfArrays contours,int contourIdx,const Scalar & color,int thickness=1,int lineType=LINE_8,InputArray hierarchy=noArray (),int maxLevel=INT_MAX,Point offset=Point ())
```

Комментарий исходника

```
@brief Draws contours outlines or filled contours.

The function draws contour outlines in the image if \f$\texttt{thickness} \ge 0\f$ or fills the area
bounded by the contours if \f$\texttt{thickness}<0\f$ . The example below shows how to retrieve
connected components from the binary image and label them: :
@include snippets/imgproc_drawContours.cpp

@param image Destination image.
@param contours All the input contours. Each contour is stored as a point vector.
@param contourIdx Parameter indicating a contour to draw. If it is negative, all the contours are drawn.
@param color Color of the contours.
@param thickness Thickness of lines the contours are drawn with. If it is negative (for example,
thickness=#FILLED ), the contour interiors are drawn.
@param lineType Line connectivity. See #LineTypes
@param hierarchy Optional information about hierarchy. It is only needed if you want to draw only
some of the contours (see maxLevel ).
@param maxLevel Maximal level for drawn contours. If it is 0, only the specified contour is drawn.
If it is 1, the function draws the contour(s) and all the nested contours. If it is 2, the function
draws the contours, all the nested contours, all the nested-to-nested contours, and so on. This
parameter is only taken into account when there is hierarchy available.
@param offset Optional contour shift parameter. Shift all the drawn contours by the specified
\f$\texttt{offset}=(dx,dy)\f$ .
@note When thickness=#FILLED, the function is designed to handle connected components with holes correctly
even when no hierarchy data is provided. This is done by analyzing all the outlines together
using even-odd rule. This may give incorrect results if you have a joint collection of separately retrieved
contours. In order to solve this problem, you need to call #drawContours separately for each sub-group
of contours, or iterate over the collection using contourIdx parameter.
```

<a id="sym-714814"></a>

## cv::clipLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4703 · prototype

```
CV_EXPORTS bool cv::clipLine(Size imgSize,CV_IN_OUT Point & pt1,CV_IN_OUT Point & pt2)
```

Комментарий исходника

```
@brief Clips the line against the image rectangle.

The function cv::clipLine calculates a part of the line segment that is entirely within the specified
rectangle. It returns false if the line segment is completely outside the rectangle. Otherwise,
it returns true .
@param imgSize Image size. The image rectangle is Rect(0, 0, imgSize.width, imgSize.height) .
@param pt1 First line point.
@param pt2 Second line point.
```

<a id="sym-714815"></a>

## cv::clipLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4710 · prototype

```
CV_EXPORTS bool cv::clipLine(Size2l imgSize,CV_IN_OUT Point2l & pt1,CV_IN_OUT Point2l & pt2)
```

Комментарий исходника

```
@overload
@param imgSize Image size. The image rectangle is Rect(0, 0, imgSize.width, imgSize.height) .
@param pt1 First line point.
@param pt2 Second line point.
```

<a id="sym-714816"></a>

## cv::clipLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4717 · prototype

```
CV_EXPORTS_W bool cv::clipLine(Rect imgRect,CV_OUT CV_IN_OUT Point & pt1,CV_OUT CV_IN_OUT Point & pt2)
```

Комментарий исходника

```
@overload
@param imgRect Image rectangle.
@param pt1 First line point.
@param pt2 Second line point.
```

<a id="sym-714817"></a>

## cv::ellipse2Poly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4733 · prototype

```
CV_EXPORTS_W void cv::ellipse2Poly(Point center,Size axes,int angle,int arcStart,int arcEnd,int delta,CV_OUT std::vector<Point> & pts)
```

Комментарий исходника

```
@brief Approximates an elliptic arc with a polyline.

The function ellipse2Poly computes the vertices of a polyline that approximates the specified
elliptic arc. It is used by #ellipse. If `arcStart` is greater than `arcEnd`, they are swapped.

@param center Center of the arc.
@param axes Half of the size of the ellipse main axes. See #ellipse for details.
@param angle Rotation angle of the ellipse in degrees. See #ellipse for details.
@param arcStart Starting angle of the elliptic arc in degrees.
@param arcEnd Ending angle of the elliptic arc in degrees.
@param delta Angle between the subsequent polyline vertices. It defines the approximation
accuracy.
@param pts Output vector of polyline vertices.
```

<a id="sym-714818"></a>

## cv::ellipse2Poly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4746 · prototype

```
CV_EXPORTS void cv::ellipse2Poly(Point2d center,Size2d axes,int angle,int arcStart,int arcEnd,int delta,CV_OUT std::vector<Point2d> & pts)
```

Комментарий исходника

```
@overload
@param center Center of the arc.
@param axes Half of the size of the ellipse main axes. See #ellipse for details.
@param angle Rotation angle of the ellipse in degrees. See #ellipse for details.
@param arcStart Starting angle of the elliptic arc in degrees.
@param arcEnd Ending angle of the elliptic arc in degrees.
@param delta Angle between the subsequent polyline vertices. It defines the approximation accuracy.
@param pts Output vector of polyline vertices.
```

<a id="sym-714819"></a>

## cv::putText

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4767 · prototype

```
CV_EXPORTS_W void cv::putText(InputOutputArray img,const String & text,Point org,int fontFace,double fontScale,Scalar color,int thickness=1,int lineType=LINE_8,bool bottomLeftOrigin=false)
```

Комментарий исходника

```
@brief Draws a text string.

The function cv::putText renders the specified text string in the image. Symbols that cannot be rendered
using the specified font are replaced by question marks. See #getTextSize for a text rendering code
example.

@param img Image.
@param text Text string to be drawn.
@param org Bottom-left corner of the text string in the image.
@param fontFace Font type, see #HersheyFonts.
@param fontScale Font scale factor that is multiplied by the font-specific base size.
@param color Text color.
@param thickness Thickness of the lines used to draw a text.
@param lineType Line type. See #LineTypes
@param bottomLeftOrigin When true, the image data origin is at the bottom-left corner. Otherwise,
it is at the top-left corner.
```

<a id="sym-714820"></a>

## cv::getTextSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4817 · prototype

```
CV_EXPORTS_W Size cv::getTextSize(const String & text,int fontFace,double fontScale,int thickness,CV_OUT int * baseLine)
```

Комментарий исходника

```
@brief Calculates the width and height of a text string.

The function cv::getTextSize calculates and returns the size of a box that contains the specified text.
That is, the following code renders some text, the tight box surrounding it, and the baseline: :
@code
String text = "Funny text inside the box";
int fontFace = FONT_HERSHEY_SCRIPT_SIMPLEX;
double fontScale = 2;
int thickness = 3;

Mat img(600, 800, CV_8UC3, Scalar::all(0));

int baseline=0;
Size textSize = getTextSize(text, fontFace,
fontScale, thickness, &baseline);
baseline += thickness;

// center the text
Point textOrg((img.cols - textSize.width)/2,
(img.rows + textSize.height)/2);

// draw the box
rectangle(img, textOrg + Point(0, baseline),
textOrg + Point(textSize.width, -textSize.height),
Scalar(0,0,255));
// ... and the baseline first
line(img, textOrg + Point(0, thickness),
textOrg + Point(textSize.width, thickness),
Scalar(0, 0, 255));

// then put the text itself
putText(img, text, textOrg, fontFace, fontScale,
Scalar::all(255), thickness, 8);
@endcode

@param text Input text string.
@param fontFace Font to use, see #HersheyFonts.
@param fontScale Font scale factor that is multiplied by the font-specific base size.
@param thickness Thickness of lines used to render the text. See #putText for details.
@param[out] baseLine y-coordinate of the baseline relative to the bottom-most text
point.
@return The size of a box that contains the specified text.

@see putText
```

<a id="sym-714821"></a>

## cv::getFontScaleFromHeight

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4831 · prototype

```
CV_EXPORTS_W double cv::getFontScaleFromHeight(const int fontFace,const int pixelHeight,const int thickness=1)
```

Комментарий исходника

```
@brief Calculates the font-specific size to use to achieve a given height in pixels.

@param fontFace Font to use, see cv::HersheyFonts.
@param pixelHeight Pixel height to compute the fontScale for
@param thickness Thickness of lines used to render the text.See putText for details.
@return The fontSize to use for cv::putText

@see cv::putText
```

<a id="sym-714822"></a>

## cv::LineIterator::LineIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4879 · function

```
cv::LineIterator::LineIterator(const Mat & img,Point pt1,Point pt2,int connectivity=8,bool leftToRight=false)
```

AST · строки 4879–4884

```
4882 Вызывает init(&img, Rect(0, 0, img.cols, img.rows), pt1, pt2, connectivity, leftToRight)
4883 Записывает в ptmode значение false
```

<a id="sym-714823"></a>

## cv::LineIterator::LineIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4885 · function

```
cv::LineIterator::LineIterator(Point pt1,Point pt2,int connectivity=8,bool leftToRight=false)
```

AST · строки 4885–4894

```
4888 Вызывает init(0, Rect(std::min(pt1.x, pt2.x), std::min(pt1.y, pt2.y), std::max(pt1.x, pt2.x) - std::min(pt1.x, pt2.x) + 1, std::max(pt1.y, pt2.y) - std::min(pt1.y, pt2.y) + 1), pt1, pt2, connectivity, leftToRight)
4893 Записывает в ptmode значение true
```

<a id="sym-714824"></a>

## cv::LineIterator::LineIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4895 · function

```
cv::LineIterator::LineIterator(Size boundingAreaSize,Point pt1,Point pt2,int connectivity=8,bool leftToRight=false)
```

AST · строки 4895–4901

```
4898 Вызывает init(0, Rect(0, 0, boundingAreaSize.width, boundingAreaSize.height), pt1, pt2, connectivity, leftToRight)
4900 Записывает в ptmode значение true
```

<a id="sym-714825"></a>

## cv::LineIterator::LineIterator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4902 · function

```
cv::LineIterator::LineIterator(Rect boundingAreaRect,Point pt1,Point pt2,int connectivity=8,bool leftToRight=false)
```

AST · строки 4902–4907

```
4905 Вызывает init(0, boundingAreaRect, pt1, pt2, connectivity, leftToRight)
4906 Записывает в ptmode значение true
```

<a id="sym-714826"></a>

## cv::LineIterator::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4908 · prototype

```
void cv::LineIterator::init(const Mat * img,Rect boundingAreaRect,Point pt1,Point pt2,int connectivity,bool leftToRight)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4882](symbols-0715.md#sym-714822) · [строка 4888](symbols-0715.md#sym-714823) · [строка 4898](symbols-0715.md#sym-714824) · [строка 4905](symbols-0715.md#sym-714825)

<a id="sym-714827"></a>

## cv::LineIterator::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4912 · prototype

```
uchar * cv::LineIterator::operator *()
```

[Разбор связанной реализации](symbols-0715.md#sym-714831)

Комментарий исходника

```
@brief returns pointer to the current pixel
```

<a id="sym-714828"></a>

## cv::LineIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4915 · prototype

```
LineIterator & cv::LineIterator::operator ++()
```

[Разбор связанной реализации](symbols-0715.md#sym-714832)

Комментарий исходника

```
@brief prefix increment operator (++it). shifts iterator to the next pixel
```

<a id="sym-714829"></a>

## cv::LineIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4918 · prototype

```
LineIterator cv::LineIterator::operator ++(int)
```

[Разбор связанной реализации](symbols-0715.md#sym-714833)

Комментарий исходника

```
@brief postfix increment operator (it++). shifts iterator to the next pixel
```

<a id="sym-714830"></a>

## cv::LineIterator::pos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4921 · prototype

```
Point cv::LineIterator::pos() const
```

[Разбор связанной реализации](symbols-0715.md#sym-714834)

Комментарий исходника

```
@brief returns coordinates of the current pixel
```

<a id="sym-714831"></a>

## cv::LineIterator::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4939 · function

```
uchar * cv::LineIterator::operator *()
```

Выбирает возвращаемое выражение по условию ptmode. При истинном условии вычисляется 0, при ложном — ptr.

AST · строки 4939–4942

```
4941 Возвращает ptmode ? 0 : ptr
```

<a id="sym-714832"></a>

## cv::LineIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4945 · function

```
LineIterator & cv::LineIterator::operator ++()
```

Границы Ctags · строки 4945–4959

```
4947 Объявляет — int mask = err < 0 ? -1 : 0;
4948 Обновляет err операцией += с minusDelta + (plusDelta & mask)
4949 Если (!ptmode)
4951   Обновляет ptr операцией += с minusStep + (plusStep & mask)
4953 Иначе
4955   Обновляет p.x операцией += с minusShift + (plusShift & mask)
4956   Обновляет p.y операцией += с minusStep + (plusStep & mask)
4958 Возвращает *this
```

<a id="sym-714833"></a>

## cv::LineIterator::operator ++

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4962 · function

```
LineIterator cv::LineIterator::operator ++(int)
```

AST · строки 4962–4967

```
4964 Объявляет — LineIterator it = *this;
4965 Операция — ++(*this)
4966 Возвращает it
```

<a id="sym-714834"></a>

## cv::LineIterator::pos

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc.hpp, строка 4970 · function

```
Point cv::LineIterator::pos() const
```

AST · строки 4970–4980

```
4972 Если (!ptmode)
4974   Объявляет — size_t offset = (size_t)(ptr - ptr0);
4975   Объявляет — int y = (int)(offset/step);
4976   Объявляет — int x = (int)((offset - (size_t)y*step)/elemSize);
4977   Возвращает Point(x, y)
4979 Возвращает p
```

<a id="sym-714835"></a>

## cv::HoughLinesWithAccumulator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/bindings.hpp, строка 20 · function

```
CV_WRAP void cv::HoughLinesWithAccumulator(InputArray image,OutputArray lines,double rho,double theta,int threshold,double srn=0,double stn=0,double min_theta=0,double max_theta=CV_PI)
```

AST · строки 20–30

```
27 Объявляет — std::vector<Vec3f> lines_acc;
28 Вызывает HoughLines(image, lines_acc, rho, theta, threshold, srn, stn, min_theta, max_theta)
29 Вызывает Mat(lines_acc).copyTo(lines)
```

<a id="sym-714836"></a>

## cv::detail::computeTiltProjectionMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/distortion_model.hpp, строка 75 · function

```
void cv::detail::computeTiltProjectionMatrix(FLOAT tauX,FLOAT tauY,Matx<FLOAT,3,3> * matTilt=0,Matx<FLOAT,3,3> * dMatTiltdTauX=0,Matx<FLOAT,3,3> * dMatTiltdTauY=0,Matx<FLOAT,3,3> * invMatTilt=0)
```

AST · строки 75–117

```
82 Объявляет — FLOAT cTauX = cos(tauX);
83 Объявляет — FLOAT sTauX = sin(tauX);
84 Объявляет — FLOAT cTauY = cos(tauY);
85 Объявляет — FLOAT sTauY = sin(tauY);
86 Объявляет — Matx<FLOAT, 3, 3> matRotX = Matx<FLOAT, 3, 3>(1,0,0,0,cTauX,sTauX,0,-sTauX,cTauX);
87 Объявляет — Matx<FLOAT, 3, 3> matRotY = Matx<FLOAT, 3, 3>(cTauY,0,-sTauY,0,1,0,sTauY,0,cTauY);
88 Объявляет — Matx<FLOAT, 3, 3> matRotXY = matRotY * matRotX;
89 Объявляет — Matx<FLOAT, 3, 3> matProjZ = Matx<FLOAT, 3, 3>(matRotXY(2,2),0,-matRotXY(0,2),0,matRotXY(2,2),-matRotXY(1,2),0,0,1);
90 Если (matTilt)
93   Записывает в *matTilt значение matProjZ * matRotXY
95 Если (dMatTiltdTauX)
98   Объявляет — Matx<FLOAT, 3, 3> dMatRotXYdTauX = matRotY * Matx<FLOAT, 3, 3>(0,0,0,0,-sTauX,cTauX,0,-cTauX,-sTauX);
99   Объявляет — Matx<FLOAT, 3, 3> dMatProjZdTauX = Matx<FLOAT, 3, 3>(dMatRotXYdTauX(2,2),0,-dMatRotXYdTauX(0,2), 0,dMatRotXYdTauX(2,2),-dMatRotXYdTauX(1,2),0,0,0);
101   Записывает в *dMatTiltdTauX значение (matProjZ * dMatRotXYdTauX) + (dMatProjZdTauX * matRotXY)
103 Если (dMatTiltdTauY)
106   Объявляет — Matx<FLOAT, 3, 3> dMatRotXYdTauY = Matx<FLOAT, 3, 3>(-sTauY,0,-cTauY,0,0,0,cTauY,0,-sTauY) * matRotX;
107   Объявляет — Matx<FLOAT, 3, 3> dMatProjZdTauY = Matx<FLOAT, 3, 3>(dMatRotXYdTauY(2,2),0,-dMatRotXYdTauY(0,2), 0,dMatRotXYdTauY(2,2),-dMatRotXYdTauY(1,2),0,0,0);
109   Записывает в *dMatTiltdTauY значение (matProjZ * dMatRotXYdTauY) + (dMatProjZdTauY * matRotXY)
111 Если (invMatTilt)
113   Объявляет — FLOAT inv = 1./matRotXY(2,2);
114   Объявляет — Matx<FLOAT, 3, 3> invMatProjZ = Matx<FLOAT, 3, 3>(inv,0,inv*matRotXY(0,2),0,inv,inv*matRotXY(1,2),0,0,1);
115   Записывает в *invMatTilt значение matRotXY.t()*invMatProjZ
```

<a id="sym-714837"></a>

## cv::detail::GCGraph::GCGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 51 · prototype

```
cv::detail::GCGraph::GCGraph()
```

[Разбор связанной реализации](symbols-0715.md#sym-714846)

<a id="sym-714838"></a>

## cv::detail::GCGraph::GCGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 52 · prototype

```
cv::detail::GCGraph::GCGraph(unsigned int vtxCount,unsigned int edgeCount)
```

[Разбор связанной реализации](symbols-0715.md#sym-714847)

<a id="sym-714839"></a>

## cv::detail::GCGraph::~GCGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 53 · prototype

```
cv::detail::GCGraph::~GCGraph()
```

[Разбор связанной реализации](symbols-0715.md#sym-714848)

<a id="sym-714840"></a>

## cv::detail::GCGraph::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 54 · prototype

```
void cv::detail::GCGraph::create(unsigned int vtxCount,unsigned int edgeCount)
```

[Разбор связанной реализации](symbols-0715.md#sym-714849)

<a id="sym-714841"></a>

## cv::detail::GCGraph::addVtx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 55 · prototype

```
int cv::detail::GCGraph::addVtx()
```

[Разбор связанной реализации](symbols-0715.md#sym-714850)

<a id="sym-714842"></a>

## cv::detail::GCGraph::addEdges

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 56 · prototype

```
void cv::detail::GCGraph::addEdges(int i,int j,TWeight w,TWeight revw)
```

[Разбор связанной реализации](symbols-0715.md#sym-714851)

<a id="sym-714843"></a>

## cv::detail::GCGraph::addTermWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 57 · prototype

```
void cv::detail::GCGraph::addTermWeights(int i,TWeight sourceW,TWeight sinkW)
```

[Разбор связанной реализации](symbols-0715.md#sym-714852)

<a id="sym-714844"></a>

## cv::detail::GCGraph::maxFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 58 · prototype

```
TWeight cv::detail::GCGraph::maxFlow()
```

[Разбор связанной реализации](symbols-0715.md#sym-714853)

<a id="sym-714845"></a>

## cv::detail::GCGraph::inSourceSegment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 59 · prototype

```
bool cv::detail::GCGraph::inSourceSegment(int i)
```

[Разбор связанной реализации](symbols-0715.md#sym-714854)

<a id="sym-714846"></a>

## cv::detail::GCGraph::GCGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 86 · function

```
cv::detail::GCGraph::GCGraph()
```

Выполняет присваивание flow из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в flow значение 0
```

<a id="sym-714847"></a>

## cv::detail::GCGraph::GCGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 91 · function

```
cv::detail::GCGraph::GCGraph(unsigned int vtxCount,unsigned int edgeCount)
```

Передаёт управление create с аргументами  vtxCount, edgeCount . Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает create( vtxCount, edgeCount )
```

<a id="sym-714848"></a>

## cv::detail::GCGraph::~GCGraph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 96 · function

```
cv::detail::GCGraph::~GCGraph()
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-714849"></a>

## cv::detail::GCGraph::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 100 · function

```
void cv::detail::GCGraph::create(unsigned int vtxCount,unsigned int edgeCount)
```

AST · строки 100–105

```
102 Вызывает vtcs.reserve( vtxCount )
103 Вызывает edges.reserve( edgeCount + 2 )
104 Записывает в flow значение 0
```

<a id="sym-714850"></a>

## cv::detail::GCGraph::addVtx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 108 · function

```
int cv::detail::GCGraph::addVtx()
```

AST · строки 108–114

```
110 Объявляет — Vtx v;
111 Вызывает memset( &v, 0, sizeof(Vtx))
112 Вызывает vtcs.push_back(v)
113 Возвращает (int)vtcs.size() - 1
```

<a id="sym-714851"></a>

## cv::detail::GCGraph::addEdges

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 117 · function

```
void cv::detail::GCGraph::addEdges(int i,int j,TWeight w,TWeight revw)
```

AST · строки 117–139

```
119 Вызывает CV_Assert( i>=0 && i<(int)vtcs.size() )
120 Вызывает CV_Assert( j>=0 && j<(int)vtcs.size() )
121 Вызывает CV_Assert( w>=0 && revw>=0 )
122 Вызывает CV_Assert( i != j )
124 Если ( !edges.size() )
125   Вызывает edges.resize( 2 )
127 Объявляет — Edge fromI, toI;
128 Записывает в fromI.dst значение j
129 Записывает в fromI.next значение vtcs[i].first
130 Записывает в fromI.weight значение w
131 Записывает в vtcs[i].first значение (int)edges.size()
132 Вызывает edges.push_back( fromI )
134 Записывает в toI.dst значение i
135 Записывает в toI.next значение vtcs[j].first
136 Записывает в toI.weight значение revw
137 Записывает в vtcs[j].first значение (int)edges.size()
138 Вызывает edges.push_back( toI )
```

<a id="sym-714852"></a>

## cv::detail::GCGraph::addTermWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 142 · function

```
void cv::detail::GCGraph::addTermWeights(int i,TWeight sourceW,TWeight sinkW)
```

AST · строки 142–153

```
144 Вызывает CV_Assert( i>=0 && i<(int)vtcs.size() )
146 Объявляет — TWeight dw = vtcs[i].weight;
147 Если ( dw > 0 )
148   Обновляет sourceW операцией += с dw
149 Иначе
150   Обновляет sinkW операцией -= с dw
151 Обновляет flow операцией += с (sourceW < sinkW) ? sourceW : sinkW
152 Записывает в vtcs[i].weight значение sourceW - sinkW
```

<a id="sym-714853"></a>

## cv::detail::GCGraph::maxFlow

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 156 · function

```
TWeight cv::detail::GCGraph::maxFlow()
```

AST · строки 156–381

```
158 Вызывает CV_Assert(!vtcs.empty())
159 Вызывает CV_Assert(!edges.empty())
160 Объявляет — const int TERMINAL = -1, ORPHAN = -2;
161 Объявляет — Vtx stub, *nilNode = &stub, *first = nilNode, *last = nilNode;
162 Объявляет — int curr_ts = 0;
163 Записывает в stub.next значение nilNode
164 Объявляет — Vtx *vtxPtr = &vtcs[0];
165 Объявляет — Edge *edgePtr = &edges[0];
167 Объявляет — std::vector<Vtx*> orphans;
170 Цикл — for( int i = 0; i < (int)vtcs.size(); i++ )
172   Объявляет — Vtx* v = vtxPtr + i;
173   Записывает в v->ts значение 0
174   Если ( v->weight != 0 )
176     Записывает в last значение last->next = v
177     Записывает в v->dist значение 1
178     Записывает в v->parent значение TERMINAL
179     Записывает в v->t значение v->weight < 0
181   Иначе
182     Записывает в v->parent значение 0
184 Записывает в first значение first->next
185 Записывает в last->next значение nilNode
186 Записывает в nilNode->next значение 0
189 Цикл — for(;;)
191   Объявляет — Vtx* v, *u;
192   Объявляет — int e0 = -1, ei = 0, ej = 0;
193   Объявляет — TWeight minWeight, weight;
194   Объявляет — uchar vt;
197   Цикл с условием — while( first != nilNode )
199     Записывает в v значение first
200     Если ( v->parent )
202       Записывает в vt значение v->t
203       Цикл — for( ei = v->first; ei != 0; ei = edgePtr[ei].next )
205         Если ( edgePtr[ei^vt].weight == 0 )
206           Переходит к следующей итерации — continue;
207         Записывает в u значение vtxPtr+edgePtr[ei].dst
208         Если ( !u->parent )
210           Записывает в u->t значение vt
211           Записывает в u->parent значение ei ^ 1
212           Записывает в u->ts значение v->ts
213           Записывает в u->dist значение v->dist + 1
214           Если ( !u->next )
216             Записывает в u->next значение nilNode
217             Записывает в last значение last->next = u
219           Переходит к следующей итерации — continue;
222         Если ( u->t != vt )
224           Записывает в e0 значение ei ^ vt
225           Выходит из ближайшего цикла или switch — break;
228         Если ( u->dist > v->dist+1 && u->ts <= v->ts )
231           Записывает в u->parent значение ei ^ 1
232           Записывает в u->ts значение v->ts
233           Записывает в u->dist значение v->dist + 1
236       Если ( e0 > 0 )
237         Выходит из ближайшего цикла или switch — break;
240     Записывает в first значение first->next
241     Записывает в v->next значение 0
244   Если ( e0 <= 0 )
245     Выходит из ближайшего цикла или switch — break;
248   Записывает в minWeight значение edgePtr[e0].weight
249   Вызывает CV_Assert( minWeight > 0 )
251   Цикл — for( int k = 1; k >= 0; k-- )
253     Цикл — for( v = vtxPtr+edgePtr[e0^k].dst;; v = vtxPtr+edgePtr[ei].dst )
255       Если ( (ei = v->parent) < 0 )
256         Выходит из ближайшего цикла или switch — break;
257       Записывает в weight значение edgePtr[ei^k].weight
258       Записывает в minWeight значение MIN(minWeight, weight)
259       Вызывает CV_Assert( minWeight > 0 )
261     Записывает в weight значение fabs(v->weight)
262     Записывает в minWeight значение MIN(minWeight, weight)
263     Вызывает CV_Assert( minWeight > 0 )
267   Обновляет edgePtr[e0].weight операцией -= с minWeight
268   Обновляет edgePtr[e0^1].weight операцией += с minWeight
269   Обновляет flow операцией += с minWeight
272   Цикл — for( int k = 1; k >= 0; k-- )
274     Цикл — for( v = vtxPtr+edgePtr[e0^k].dst;; v = vtxPtr+edgePtr[ei].dst )
276       Если ( (ei = v->parent) < 0 )
277         Выходит из ближайшего цикла или switch — break;
278       Обновляет edgePtr[ei^(k^1)].weight операцией += с minWeight
279       Если ( (edgePtr[ei^k].weight -= minWeight) == 0 )
281         Вызывает orphans.push_back(v)
282         Записывает в v->parent значение ORPHAN
286     Записывает в v->weight значение v->weight + minWeight*(1-k*2)
287     Если ( v->weight == 0 )
289       Вызывает orphans.push_back(v)
290       Записывает в v->parent значение ORPHAN
295   Операция — curr_ts++
296   Цикл с условием — while( !orphans.empty() )
298     Объявляет — Vtx* v2 = orphans.back();
299     Вызывает orphans.pop_back()
301     Объявляет — int d, minDist = INT_MAX;
302     Записывает в e0 значение 0
303     Записывает в vt значение v2->t
305     Цикл — for( ei = v2->first; ei != 0; ei = edgePtr[ei].next )
307       Если ( edgePtr[ei^(vt^1)].weight == 0 )
308         Переходит к следующей итерации — continue;
309       Записывает в u значение vtxPtr+edgePtr[ei].dst
310       Если ( u->t != vt || u->parent == 0 )
311         Переходит к следующей итерации — continue;
313       Цикл — for( d = 0;; )
315         Если ( u->ts == curr_ts )
317           Обновляет d операцией += с u->dist
318           Выходит из ближайшего цикла или switch — break;
320         Записывает в ej значение u->parent
321         Операция — d++
322         Если ( ej < 0 )
324           Если ( ej == ORPHAN )
325             Записывает в d значение INT_MAX-1
326           Иначе
328             Записывает в u->ts значение curr_ts
329             Записывает в u->dist значение 1
331           Выходит из ближайшего цикла или switch — break;
333         Записывает в u значение vtxPtr+edgePtr[ej].dst
337       Если ( ++d < INT_MAX )
339         Если ( d < minDist )
341           Записывает в minDist значение d
342           Записывает в e0 значение ei
344         Цикл — for( u = vtxPtr+edgePtr[ei].dst; u->ts != curr_ts; u = vtxPtr+edgePtr[u->parent].dst )
346           Записывает в u->ts значение curr_ts
347           Записывает в u->dist значение --d
352     Если ( (v2->parent = e0) > 0 )
354       Записывает в v2->ts значение curr_ts
355       Записывает в v2->dist значение minDist
356       Переходит к следующей итерации — continue;
360     Записывает в v2->ts значение 0
361     Цикл — for( ei = v2->first; ei != 0; ei = edgePtr[ei].next )
363       Записывает в u значение vtxPtr+edgePtr[ei].dst
364       Записывает в ej значение u->parent
365       Если ( u->t != vt || !ej )
366         Переходит к следующей итерации — continue;
367       Если ( edgePtr[ei^(vt^1)].weight && !u->next )
369         Записывает в u->next значение nilNode
370         Записывает в last значение last->next = u
372       Если ( ej > 0 && vtxPtr+edgePtr[ej].dst == v2 )
374         Вызывает orphans.push_back(u)
375         Записывает в u->parent значение ORPHAN
380 Возвращает flow
```

<a id="sym-714854"></a>

## cv::detail::GCGraph::inSourceSegment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/detail/gcgraph.hpp, строка 384 · function

```
bool cv::detail::GCGraph::inSourceSegment(int i)
```

AST · строки 384–388

```
386 Вызывает CV_Assert( i>=0 && i<(int)vtcs.size() )
387 Возвращает vtcs[i].t == 0
```

<a id="sym-714855"></a>

## cv::hal::Filter2D::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 18 · prototype

```
CV_DEPRECATED Ptr<hal::Filter2D> cv::hal::Filter2D::create(uchar *,size_t,int,int,int,int,int,int,int,int,double,int,int,bool,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-714856"></a>

## cv::hal::Filter2D::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 25 · prototype

```
void cv::hal::Filter2D::apply(uchar *,size_t,uchar *,size_t,int,int,int,int,int,int)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714857"></a>

## cv::hal::Filter2D::~Filter2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 30 · function

```
cv::hal::Filter2D::~Filter2D()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-714858"></a>

## cv::hal::SepFilter2D::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 35 · prototype

```
CV_DEPRECATED Ptr<hal::SepFilter2D> cv::hal::SepFilter2D::create(int,int,int,uchar *,int,uchar *,int,int,int,double,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-714859"></a>

## cv::hal::SepFilter2D::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 40 · prototype

```
void cv::hal::SepFilter2D::apply(uchar *,size_t,uchar *,size_t,int,int,int,int,int,int)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714860"></a>

## cv::hal::SepFilter2D::~SepFilter2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 45 · function

```
cv::hal::SepFilter2D::~SepFilter2D()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-714861"></a>

## cv::hal::Morph::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 51 · prototype

```
CV_DEPRECATED Ptr<hal::Morph> cv::hal::Morph::create(int,int,int,int,int,int,uchar *,size_t,int,int,int,int,int,const double *,int,bool,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-714862"></a>

## cv::hal::Morph::apply

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 57 · prototype

```
void cv::hal::Morph::apply(uchar *,size_t,uchar *,size_t,int,int,int,int,int,int,int,int,int,int)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-714863"></a>

## cv::hal::Morph::~Morph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 60 · function

```
cv::hal::Morph::~Morph()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-714864"></a>

## cv::hal::filter2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 66 · prototype

```
CV_EXPORTS void cv::hal::filter2D(int stype,int dtype,int kernel_type,uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int full_width,int full_height,int offset_x,int offset_y,uchar * kernel_data,size_t kernel_step,int kernel_width,int kernel_height,int anchor_x,int anchor_y,double delta,int borderType,bool isSubmatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-714865"></a>

## cv::hal::sepFilter2D

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 78 · prototype

```
CV_EXPORTS void cv::hal::sepFilter2D(int stype,int dtype,int ktype,uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int full_width,int full_height,int offset_x,int offset_y,uchar * kernelx_data,int kernelx_len,uchar * kernely_data,int kernely_len,int anchor_x,int anchor_y,double delta,int borderType)
```

Реализация для этой записи пока не установлена.

<a id="sym-714866"></a>

## cv::hal::morph

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 89 · prototype

```
CV_EXPORTS void cv::hal::morph(int op,int src_type,int dst_type,uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int roi_width,int roi_height,int roi_x,int roi_y,int roi_width2,int roi_height2,int roi_x2,int roi_y2,int kernel_type,uchar * kernel_data,size_t kernel_step,int kernel_width,int kernel_height,int anchor_x,int anchor_y,int borderType,const double borderValue[4],int iterations,bool isSubmatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-714867"></a>

## cv::hal::resize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 101 · prototype

```
CV_EXPORTS void cv::hal::resize(int src_type,const uchar * src_data,size_t src_step,int src_width,int src_height,uchar * dst_data,size_t dst_step,int dst_width,int dst_height,double inv_scale_x,double inv_scale_y,int interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-714868"></a>

## cv::hal::warpAffine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 106 · prototype

```
CV_EXPORTS void cv::hal::warpAffine(int src_type,const uchar * src_data,size_t src_step,int src_width,int src_height,uchar * dst_data,size_t dst_step,int dst_width,int dst_height,const double M[6],int interpolation,int borderType,const double borderValue[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-714869"></a>

## cv::hal::warpPerspective

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 111 · prototype

```
CV_EXPORTS void cv::hal::warpPerspective(int src_type,const uchar * src_data,size_t src_step,int src_width,int src_height,uchar * dst_data,size_t dst_step,int dst_width,int dst_height,const double M[9],int interpolation,int borderType,const double borderValue[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-714870"></a>

## cv::hal::cvtBGRtoBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 116 · prototype

```
CV_EXPORTS void cv::hal::cvtBGRtoBGR(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int depth,int scn,int dcn,bool swapBlue)
```

Реализация для этой записи пока не установлена.

<a id="sym-714871"></a>

## cv::hal::cvtBGRtoBGR5x5

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 121 · prototype

```
CV_EXPORTS void cv::hal::cvtBGRtoBGR5x5(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int scn,bool swapBlue,int greenBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-714872"></a>

## cv::hal::cvtBGR5x5toBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 126 · prototype

```
CV_EXPORTS void cv::hal::cvtBGR5x5toBGR(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int dcn,bool swapBlue,int greenBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-714873"></a>

## cv::hal::cvtBGRtoGray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 131 · prototype

```
CV_EXPORTS void cv::hal::cvtBGRtoGray(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int depth,int scn,bool swapBlue)
```

Реализация для этой записи пока не установлена.

<a id="sym-714874"></a>

## cv::hal::cvtGraytoBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 136 · prototype

```
CV_EXPORTS void cv::hal::cvtGraytoBGR(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int depth,int dcn)
```

Реализация для этой записи пока не установлена.

<a id="sym-714875"></a>

## cv::hal::cvtBGR5x5toGray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 141 · prototype

```
CV_EXPORTS void cv::hal::cvtBGR5x5toGray(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int greenBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-714876"></a>

## cv::hal::cvtGraytoBGR5x5

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 146 · prototype

```
CV_EXPORTS void cv::hal::cvtGraytoBGR5x5(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int greenBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-714877"></a>

## cv::hal::cvtBGRtoYUV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 150 · prototype

```
CV_EXPORTS void cv::hal::cvtBGRtoYUV(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int depth,int scn,bool swapBlue,bool isCbCr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714878"></a>

## cv::hal::cvtYUVtoBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 155 · prototype

```
CV_EXPORTS void cv::hal::cvtYUVtoBGR(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int depth,int dcn,bool swapBlue,bool isCbCr)
```

Реализация для этой записи пока не установлена.

<a id="sym-714879"></a>

## cv::hal::cvtBGRtoXYZ

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 160 · prototype

```
CV_EXPORTS void cv::hal::cvtBGRtoXYZ(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int depth,int scn,bool swapBlue)
```

Реализация для этой записи пока не установлена.

<a id="sym-714880"></a>

## cv::hal::cvtXYZtoBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 165 · prototype

```
CV_EXPORTS void cv::hal::cvtXYZtoBGR(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int depth,int dcn,bool swapBlue)
```

Реализация для этой записи пока не установлена.

<a id="sym-714881"></a>

## cv::hal::cvtBGRtoHSV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 170 · prototype

```
CV_EXPORTS void cv::hal::cvtBGRtoHSV(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int depth,int scn,bool swapBlue,bool isFullRange,bool isHSV)
```

Реализация для этой записи пока не установлена.

<a id="sym-714882"></a>

## cv::hal::cvtHSVtoBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 175 · prototype

```
CV_EXPORTS void cv::hal::cvtHSVtoBGR(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int depth,int dcn,bool swapBlue,bool isFullRange,bool isHSV)
```

Реализация для этой записи пока не установлена.

<a id="sym-714883"></a>

## cv::hal::cvtBGRtoLab

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 180 · prototype

```
CV_EXPORTS void cv::hal::cvtBGRtoLab(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int depth,int scn,bool swapBlue,bool isLab,bool srgb)
```

Реализация для этой записи пока не установлена.

<a id="sym-714884"></a>

## cv::hal::cvtLabtoBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 185 · prototype

```
CV_EXPORTS void cv::hal::cvtLabtoBGR(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int depth,int dcn,bool swapBlue,bool isLab,bool srgb)
```

Реализация для этой записи пока не установлена.

<a id="sym-714885"></a>

## cv::hal::cvtTwoPlaneYUVtoBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 190 · prototype

```
CV_EXPORTS void cv::hal::cvtTwoPlaneYUVtoBGR(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int dst_width,int dst_height,int dcn,bool swapBlue,int uIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-714886"></a>

## cv::hal::cvtTwoPlaneYUVtoBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 196 · prototype

```
CV_EXPORTS void cv::hal::cvtTwoPlaneYUVtoBGR(const uchar * y_data,const uchar * uv_data,size_t src_step,uchar * dst_data,size_t dst_step,int dst_width,int dst_height,int dcn,bool swapBlue,int uIdx)
```

Комментарий исходника

```
! Separate Y and UV planes
```

<a id="sym-714887"></a>

## cv::hal::cvtTwoPlaneYUVtoBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 201 · prototype

```
CV_EXPORTS void cv::hal::cvtTwoPlaneYUVtoBGR(const uchar * y_data,size_t y_step,const uchar * uv_data,size_t uv_step,uchar * dst_data,size_t dst_step,int dst_width,int dst_height,int dcn,bool swapBlue,int uIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-714888"></a>

## cv::hal::cvtThreePlaneYUVtoBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 206 · prototype

```
CV_EXPORTS void cv::hal::cvtThreePlaneYUVtoBGR(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int dst_width,int dst_height,int dcn,bool swapBlue,int uIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-714889"></a>

## cv::hal::cvtBGRtoThreePlaneYUV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 211 · prototype

```
CV_EXPORTS void cv::hal::cvtBGRtoThreePlaneYUV(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int scn,bool swapBlue,int uIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-714890"></a>

## cv::hal::cvtBGRtoTwoPlaneYUV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 217 · prototype

```
CV_EXPORTS void cv::hal::cvtBGRtoTwoPlaneYUV(const uchar * src_data,size_t src_step,uchar * y_data,uchar * uv_data,size_t dst_step,int width,int height,int scn,bool swapBlue,int uIdx)
```

Комментарий исходника

```
! Separate Y and UV planes
```

<a id="sym-714891"></a>

## cv::hal::cvtOnePlaneYUVtoBGR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 222 · prototype

```
CV_EXPORTS void cv::hal::cvtOnePlaneYUVtoBGR(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height,int dcn,bool swapBlue,int uIdx,int ycn)
```

Реализация для этой записи пока не установлена.

<a id="sym-714892"></a>

## cv::hal::cvtRGBAtoMultipliedRGBA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 227 · prototype

```
CV_EXPORTS void cv::hal::cvtRGBAtoMultipliedRGBA(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-714893"></a>

## cv::hal::cvtMultipliedRGBAtoRGBA

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 231 · prototype

```
CV_EXPORTS void cv::hal::cvtMultipliedRGBAtoRGBA(const uchar * src_data,size_t src_step,uchar * dst_data,size_t dst_step,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-714894"></a>

## cv::hal::integral

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/hal/hal.hpp, строка 235 · prototype

```
CV_EXPORTS void cv::hal::integral(int depth,int sdepth,int sqdepth,const uchar * src,size_t srcstep,uchar * sum,size_t sumstep,uchar * sqsum,size_t sqsumstep,uchar * tilted,size_t tstep,int width,int height,int cn)
```

Реализация для этой записи пока не установлена.

<a id="sym-714895"></a>

## cvAcc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 61 · prototype

```
void cvAcc(const CvArr * image,CvArr * sum,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Adds image to accumulator
@see cv::accumulate
```

<a id="sym-714896"></a>

## cvSquareAcc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 67 · prototype

```
void cvSquareAcc(const CvArr * image,CvArr * sqsum,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Adds squared image to accumulator
@see cv::accumulateSquare
```

<a id="sym-714897"></a>

## cvMultiplyAcc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 73 · prototype

```
void cvMultiplyAcc(const CvArr * image1,const CvArr * image2,CvArr * acc,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Adds a product of two images to accumulator
@see cv::accumulateProduct
```

<a id="sym-714898"></a>

## cvRunningAvg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 79 · prototype

```
void cvRunningAvg(const CvArr * image,CvArr * acc,double alpha,const CvArr * mask CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Adds image to accumulator with weights: acc = acc*(1-alpha) + image*alpha
@see cv::accumulateWeighted
```

<a id="sym-714899"></a>

## cvIntegral

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 137 · prototype

```
void cvIntegral(const CvArr * image,CvArr * sum,CvArr * sqsum CV_DEFAULT (NULL),CvArr * tilted_sum CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Finds integral image: SUM(X,Y) = sum(x<X,y<Y)I(x,y)
@see cv::integral
```

<a id="sym-714900"></a>

## cvPyrDown

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 147 · prototype

```
void cvPyrDown(const CvArr * src,CvArr * dst,int filter CV_DEFAULT (CV_GAUSSIAN_5x5))
```

Комментарий исходника

```
@brief Smoothes the input image with gaussian kernel and then down-samples it.

dst_width = floor(src_width/2)[+1],
dst_height = floor(src_height/2)[+1]
@see cv::pyrDown
```

<a id="sym-714901"></a>

## cvPyrUp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 156 · prototype

```
void cvPyrUp(const CvArr * src,CvArr * dst,int filter CV_DEFAULT (CV_GAUSSIAN_5x5))
```

Комментарий исходника

```
@brief Up-samples image and smoothes the result with gaussian kernel.

dst_width = src_width*2,
dst_height = src_height*2
@see cv::pyrUp
```

<a id="sym-714902"></a>

## cvReleasePyramid

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 169 · prototype

```
void cvReleasePyramid(CvMat *** pyramid,int extra_layers)
```

Комментарий исходника

```
@brief Releases pyramid
```

<a id="sym-714903"></a>

## cvWatershed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 182 · prototype

```
void cvWatershed(const CvArr * image,CvArr * markers)
```

Комментарий исходника

```
@brief Segments image using seed "markers"
@see cv::watershed
```

<a id="sym-714904"></a>

## cvCvtColor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 203 · prototype

```
void cvCvtColor(const CvArr * src,CvArr * dst,int code)
```

Комментарий исходника

```
@brief Converts input array pixels from one color space to another
@see cv::cvtColor
```

<a id="sym-714905"></a>

## cvResize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 209 · prototype

```
void cvResize(const CvArr * src,CvArr * dst,int interpolation CV_DEFAULT (CV_INTER_LINEAR))
```

Комментарий исходника

```
@brief Resizes image (input array is resized to fit the destination array)
@see cv::resize
```

<a id="sym-714906"></a>

## cvGetAffineTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 224 · prototype

```
CvMat * cvGetAffineTransform(const CvPoint2D32f * src,const CvPoint2D32f * dst,CvMat * map_matrix)
```

Комментарий исходника

```
@brief Computes affine transform matrix for mapping src[i] to dst[i] (i=0,1,2)
@see cv::getAffineTransform
```

<a id="sym-714907"></a>

## cv2DRotationMatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 231 · prototype

```
CvMat * cv2DRotationMatrix(CvPoint2D32f center,double angle,double scale,CvMat * map_matrix)
```

Комментарий исходника

```
@brief Computes rotation_matrix matrix
@see cv::getRotationMatrix2D
```

<a id="sym-714908"></a>

## cvGetPerspectiveTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 244 · prototype

```
CvMat * cvGetPerspectiveTransform(const CvPoint2D32f * src,const CvPoint2D32f * dst,CvMat * map_matrix)
```

Комментарий исходника

```
@brief Computes perspective transform matrix for mapping src[i] to dst[i] (i=0,1,2,3)
@see cv::getPerspectiveTransform
```

<a id="sym-714909"></a>

## cvConvertMaps

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 259 · prototype

```
void cvConvertMaps(const CvArr * mapx,const CvArr * mapy,CvArr * mapxy,CvArr * mapalpha)
```

Комментарий исходника

```
@brief Converts mapx & mapy from floating-point to integer formats for cvRemap
@see cv::convertMaps
```

<a id="sym-714910"></a>

## cvCreateStructuringElementEx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 291 · prototype

```
IplConvKernel * cvCreateStructuringElementEx(int cols,int rows,int anchor_x,int anchor_y,int shape,int * values CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Returns a structuring element of the specified size and shape for morphological operations.

@note the created structuring element IplConvKernel\* element must be released in the end using
`cvReleaseStructuringElement(&element)`.

@param cols Width of the structuring element
@param rows Height of the structuring element
@param anchor_x x-coordinate of the anchor
@param anchor_y y-coordinate of the anchor
@param shape element shape that could be one of the cv::MorphShapes_c
@param values integer array of cols*rows elements that specifies the custom shape of the
structuring element, when shape=CV_SHAPE_CUSTOM.

@see cv::getStructuringElement
```

<a id="sym-714911"></a>

## cvReleaseStructuringElement

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 298 · prototype

```
void cvReleaseStructuringElement(IplConvKernel ** element)
```

Комментарий исходника

```
@brief releases structuring element
@see cvCreateStructuringElementEx
```

<a id="sym-714912"></a>

## cvGetSpatialMoment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 330 · prototype

```
double cvGetSpatialMoment(CvMoments * moments,int x_order,int y_order)
```

Комментарий исходника

```
@brief Retrieve spatial moments
```

<a id="sym-714913"></a>

## cvGetCentralMoment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 332 · prototype

```
double cvGetCentralMoment(CvMoments * moments,int x_order,int y_order)
```

Комментарий исходника

```
@brief Retrieve central moments
```

<a id="sym-714914"></a>

## cvGetNormalizedCentralMoment

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 334 · prototype

```
double cvGetNormalizedCentralMoment(CvMoments * moments,int x_order,int y_order)
```

Комментарий исходника

```
@brief Retrieve normalized central moments
```

<a id="sym-714915"></a>

## cvGetHuMoments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 340 · prototype

```
void cvGetHuMoments(CvMoments * moments,CvHuMoments * hu_moments)
```

Комментарий исходника

```
@brief Calculates 7 Hu's invariants from precalculated spatial and central moments
@see cv::HuMoments
```

<a id="sym-714916"></a>

## cvGetRectSubPix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 358 · prototype

```
void cvGetRectSubPix(const CvArr * src,CvArr * dst,CvPoint2D32f center)
```

Комментарий исходника

```
@brief Retrieves the rectangular image region with specified center from the input array.

dst(x,y) <- src(x + center.x - dst_width/2, y + center.y - dst_height/2).
Values of pixels with fractional coordinates are retrieved using bilinear interpolation
@see cv::getRectSubPix
```

<a id="sym-714917"></a>

## cvGetQuadrangleSubPix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 368 · prototype

```
void cvGetQuadrangleSubPix(const CvArr * src,CvArr * dst,const CvMat * map_matrix)
```

Комментарий исходника

```
@brief Retrieves quadrangle from the input array.

matrixarr = ( a11  a12 | b1 )   dst(x,y) <- src(A[x y]' + b)
( a21  a22 | b2 )   (bilinear interpolation is used to retrieve pixels
with fractional coordinates)
@see cvWarpAffine
```

<a id="sym-714918"></a>

## cvMatchTemplate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 375 · prototype

```
void cvMatchTemplate(const CvArr * image,const CvArr * templ,CvArr * result,int method)
```

Комментарий исходника

```
@brief Measures similarity between template and overlapped windows in the source image
and fills the resultant image with the measurements
@see cv::matchTemplate
```

<a id="sym-714919"></a>

## cvCalcEMD2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 382 · prototype

```
float cvCalcEMD2(const CvArr * signature1,const CvArr * signature2,int distance_type,CvDistanceFunction distance_func CV_DEFAULT (NULL),const CvArr * cost_matrix CV_DEFAULT (NULL),CvArr * flow CV_DEFAULT (NULL),float * lower_bound CV_DEFAULT (NULL),void * userdata CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Computes earth mover distance between
two weighted point sets (called signatures)
@see cv::EMD
```

<a id="sym-714920"></a>

## cvFindNextContour

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 422 · prototype

```
CvSeq * cvFindNextContour(CvContourScanner scanner)
```

Комментарий исходника

```
@brief Retrieves next contour
@see cvFindContours
```

<a id="sym-714921"></a>

## cvSubstituteContour

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 430 · prototype

```
void cvSubstituteContour(CvContourScanner scanner,CvSeq * new_contour)
```

Комментарий исходника

```
@brief Substitutes the last retrieved contour with the new one

(if the substitutor is null, the last retrieved contour is removed from the tree)
@see cvFindContours
```

<a id="sym-714922"></a>

## cvEndFindContours

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 436 · prototype

```
CvSeq * cvEndFindContours(CvContourScanner * scanner)
```

Комментарий исходника

```
@brief Releases contour scanner and returns pointer to the first outer contour
@see cvFindContours
```

<a id="sym-714923"></a>

## cvStartReadChainPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 467 · prototype

```
void cvStartReadChainPoints(CvChain * chain,CvChainPtReader * reader)
```

Комментарий исходника

```
@brief Initializes Freeman chain reader.

The reader is used to iteratively get coordinates of all the chain points.
If the Freeman codes should be read as is, a simple sequence reader should be used
@see cvApproxChains
```

<a id="sym-714924"></a>

## cvReadChainPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 472 · prototype

```
CvPoint cvReadChainPoint(CvChainPtReader * reader)
```

Комментарий исходника

```
@brief Retrieves the next chain point
@see cvApproxChains
```

<a id="sym-714925"></a>

## cvContourPerimeter

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 497 · function

```
CV_INLINE double cvContourPerimeter(const void * contour)
```

Возвращает результат cvArcLength с аргументами  contour, CV_WHOLE_SEQ, 1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает cvArcLength( contour, CV_WHOLE_SEQ, 1 )
```

<a id="sym-714926"></a>

## cvMinAreaRect2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 519 · prototype

```
CvBox2D cvMinAreaRect2(const CvArr * points,CvMemStorage * storage CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Finds minimum area rotated rectangle bounding a set of points
@see cv::minAreaRect
```

<a id="sym-714927"></a>

## cvMinEnclosingCircle

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 525 · prototype

```
int cvMinEnclosingCircle(const CvArr * points,CvPoint2D32f * center,float * radius)
```

Комментарий исходника

```
@brief Finds minimum enclosing circle for a set of points
@see cv::minEnclosingCircle
```

<a id="sym-714928"></a>

## cvCheckContourConvexity

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 545 · prototype

```
int cvCheckContourConvexity(const CvArr * contour)
```

Комментарий исходника

```
@brief Checks whether the contour is convex or not (returns 1 if convex, 0 if not)
@see cv::isContourConvex
```

<a id="sym-714929"></a>

## cvConvexityDefects

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 551 · prototype

```
CvSeq * cvConvexityDefects(const CvArr * contour,const CvArr * convexhull,CvMemStorage * storage CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Finds convexity defects for the contour
@see cv::convexityDefects
```

<a id="sym-714930"></a>

## cvFitEllipse2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 557 · prototype

```
CvBox2D cvFitEllipse2(const CvArr * points)
```

Комментарий исходника

```
@brief Fits ellipse into a set of 2d points
@see cv::fitEllipse
```

<a id="sym-714931"></a>

## cvMaxRect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 560 · prototype

```
CvRect cvMaxRect(const CvRect * rect1,const CvRect * rect2)
```

Комментарий исходника

```
@brief Finds minimum rectangle containing two given rectangles
```

<a id="sym-714932"></a>

## cvBoxPoints

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 563 · prototype

```
void cvBoxPoints(CvBox2D box,CvPoint2D32f pt[4])
```

Комментарий исходника

```
@brief Finds coordinates of the box vertices
```

<a id="sym-714933"></a>

## cvPointSeqFromMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 568 · prototype

```
CvSeq * cvPointSeqFromMat(int seq_kind,const CvArr * mat,CvContour * contour_header,CvSeqBlock * block)
```

Комментарий исходника

```
@brief Initializes sequence header for a matrix (column or row vector) of points

a wrapper for cvMakeSeqHeaderForArray (it does not initialize bounding rectangle!!!)
```

<a id="sym-714934"></a>

## cvPointPolygonTest

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 579 · prototype

```
double cvPointPolygonTest(const CvArr * contour,CvPoint2D32f pt,int measure_dist)
```

Комментарий исходника

```
@brief Checks whether the point is inside polygon, outside, on an edge (at a vertex).

Returns positive, negative or zero value, correspondingly.
Optionally, measures a signed distance between
the point and the nearest polygon edge (measure_dist=1)
@see cv::pointPolygonTest
```

<a id="sym-714935"></a>

## cvReleaseHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 656 · prototype

```
void cvReleaseHist(CvHistogram ** hist)
```

Комментарий исходника

```
@brief Releases the histogram.

The function releases the histogram (header and the data). The pointer to the histogram is cleared
by the function. If \*hist pointer is already NULL, the function does nothing.

@param hist Double pointer to the released histogram.
```

<a id="sym-714936"></a>

## cvClearHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 665 · prototype

```
void cvClearHist(CvHistogram * hist)
```

Комментарий исходника

```
@brief Clears the histogram.

The function sets all of the histogram bins to 0 in case of a dense histogram and removes all
histogram bins in case of a sparse array.

@param hist Histogram.
```

<a id="sym-714937"></a>

## cvGetMinMaxHistValue

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 680 · prototype

```
void cvGetMinMaxHistValue(const CvHistogram * hist,float * min_value,float * max_value,int * min_idx CV_DEFAULT (NULL),int * max_idx CV_DEFAULT (NULL))
```

Комментарий исходника

```
@brief Finds the minimum and maximum histogram bins.

The function finds the minimum and maximum histogram bins and their positions. All of output
arguments are optional. Among several extremas with the same value the ones with the minimum index
(in the lexicographical order) are returned. In case of several maximums or minimums, the earliest
in the lexicographical order (extrema locations) is returned.

@param hist Histogram.
@param min_value Pointer to the minimum value of the histogram.
@param max_value Pointer to the maximum value of the histogram.
@param min_idx Pointer to the array of coordinates for the minimum.
@param max_idx Pointer to the array of coordinates for the maximum.
```

<a id="sym-714938"></a>

## cvNormalizeHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 694 · prototype

```
void cvNormalizeHist(CvHistogram * hist,double factor)
```

Комментарий исходника

```
@brief Normalizes the histogram.

The function normalizes the histogram bins by scaling them so that the sum of the bins becomes equal
to factor.

@param hist Pointer to the histogram.
@param factor Normalization factor.
```

<a id="sym-714939"></a>

## cvThreshHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 704 · prototype

```
void cvThreshHist(CvHistogram * hist,double threshold)
```

Комментарий исходника

```
@brief Thresholds the histogram.

The function clears histogram bins that are below the specified threshold.

@param hist Pointer to the histogram.
@param threshold Threshold level.
```

<a id="sym-714940"></a>

## cvCompareHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 708 · prototype

```
double cvCompareHist(const CvHistogram * hist1,const CvHistogram * hist2,int method)
```

Комментарий исходника

```
Compares two histogram
```

<a id="sym-714941"></a>

## cvCopyHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 722 · prototype

```
void cvCopyHist(const CvHistogram * src,CvHistogram ** dst)
```

Комментарий исходника

```
@brief Copies a histogram.

The function makes a copy of the histogram. If the second histogram pointer \*dst is NULL, a new
histogram of the same size as src is created. Otherwise, both histograms must have equal types and
sizes. Then the function copies the bin values of the source histogram to the destination histogram
and sets the same bin value ranges as in src.

@param src Source histogram.
@param dst Pointer to the destination histogram.
```

<a id="sym-714942"></a>

## cvCalcBayesianProb

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 727 · prototype

```
void cvCalcBayesianProb(CvHistogram ** src,int number,CvHistogram ** dst)
```

Комментарий исходника

```
@brief Calculates bayesian probabilistic histograms
(each or src and dst is an array of _number_ histograms
```

<a id="sym-714943"></a>

## cvCalcArrBackProject

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 748 · prototype

```
void cvCalcArrBackProject(CvArr ** image,CvArr * dst,const CvHistogram * hist)
```

Комментарий исходника

```
@brief Calculates back project
@see cvCalcBackProject, cv::calcBackProject
```

<a id="sym-714944"></a>

## cvCalcArrBackProjectPatch

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 773 · prototype

```
void cvCalcArrBackProjectPatch(CvArr ** image,CvArr * dst,CvSize range,CvHistogram * hist,int method,double factor)
```

Комментарий исходника

```
@brief Locates a template within an image by using a histogram comparison.

The function calculates the back projection by comparing histograms of the source image patches with
the given histogram. The function is similar to matchTemplate, but instead of comparing the raster
patch with all its possible positions within the search window, the function CalcBackProjectPatch
compares histograms. See the algorithm diagram below:

![image](pics/backprojectpatch.png)

@param image Source images (though, you may pass CvMat\*\* as well).
@param dst Destination image.
@param range
@param hist Histogram.
@param method Comparison method passed to cvCompareHist (see the function description).
@param factor Normalization factor for histograms that affects the normalization scale of the
destination image. Pass 1 if not sure.

@see cvCalcBackProjectPatch
```

<a id="sym-714945"></a>

## cvEqualizeHist

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 798 · prototype

```
void cvEqualizeHist(const CvArr * src,CvArr * dst)
```

Комментарий исходника

```
@brief equalizes histogram of 8-bit single-channel image
@see cv::equalizeHist
```

<a id="sym-714946"></a>

## cvThreshold

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 817 · prototype

```
double cvThreshold(const CvArr * src,CvArr * dst,double threshold,double max_value,int threshold_type)
```

Комментарий исходника

```
@brief Applies fixed-level threshold to grayscale image.

This is a basic operation applied before retrieving contours
@see cv::threshold
```

<a id="sym-714947"></a>

## cvFindCornerSubPix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 890 · prototype

```
void cvFindCornerSubPix(const CvArr * image,CvPoint2D32f * corners,int count,CvSize win,CvSize zero_zone,CvTermCriteria criteria)
```

Комментарий исходника

```
@brief Adjust corner position using some sort of gradient search
@see cv::cornerSubPix
```

<a id="sym-714948"></a>

## cvFitLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 935 · prototype

```
void cvFitLine(const CvArr * points,int dist_type,double param,double reps,double aeps,float * line)
```

Комментарий исходника

```
@brief Fits a line into set of 2d or 3d points in a robust way (M-estimator technique)
@see cv::fitLine
```

<a id="sym-714949"></a>

## cvClipLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 1047 · prototype

```
int cvClipLine(CvSize img_size,CvPoint * pt1,CvPoint * pt2)
```

Комментарий исходника

```
@brief Clips the line segment connecting *pt1 and *pt2
by the rectangular window

(0<=x<img_size.width, 0<=y<img_size.height).
@see cv::clipLine
```

<a id="sym-714950"></a>

## cvPutText

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 1135 · prototype

```
void cvPutText(CvArr * img,const char * text,CvPoint org,const CvFont * font,CvScalar color)
```

Комментарий исходника

```
@brief Renders text stroke with specified font and color at specified location.
CvFont should be initialized with cvInitFont
@see cvInitFont, cvGetTextSize, cvFont, cv::putText
```

<a id="sym-714951"></a>

## cvGetTextSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 1141 · prototype

```
void cvGetTextSize(const char * text_string,const CvFont * font,CvSize * text_size,int * baseline)
```

Комментарий исходника

```
@brief Calculates bounding box of text stroke (useful for alignment)
@see cv::getTextSize
```

<a id="sym-714952"></a>

## cvColorToScalar

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 1149 · prototype

```
CvScalar cvColorToScalar(double packed_color,int arrtype)
```

Комментарий исходника

```
@brief Unpacks color value

if arrtype is CV_8UC?, _color_ is treated as packed color value, otherwise the first channels
(depending on arrtype) of destination scalar are set to the same value = _color_
```

<a id="sym-714953"></a>

## cvEllipse2Poly

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/imgproc_c.h, строка 1159 · prototype

```
int cvEllipse2Poly(CvPoint center,CvSize axes,int angle,int arc_start,int arc_end,CvPoint * pts,int delta)
```

Комментарий исходника

```
@brief Returns the polygon points which make up the given ellipse.

The ellipse is define by the box of size 'axes' rotated 'angle' around the 'center'. A partial
sweep of the ellipse arc can be done by specifying arc_start and arc_end to be something other than
0 and 360, respectively. The input array 'pts' must be large enough to hold the result. The total
number of points stored into 'pts' is returned by this function.
@see cv::ellipse2Poly
```

<a id="sym-714954"></a>

## cv::segmentation::IntelligentScissorsMB::IntelligentScissorsMB

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/segmentation.hpp, строка 34 · prototype

```
CV_WRAP cv::segmentation::IntelligentScissorsMB::IntelligentScissorsMB()
```

Реализация для этой записи пока не установлена.

<a id="sym-714955"></a>

## cv::segmentation::IntelligentScissorsMB::setWeights

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/segmentation.hpp, строка 46 · prototype

```
CV_WRAP IntelligentScissorsMB & cv::segmentation::IntelligentScissorsMB::setWeights(float weight_non_edge,float weight_gradient_direction,float weight_gradient_magnitude)
```

Реализация для этой записи пока не установлена.

<a id="sym-714956"></a>

## cv::segmentation::IntelligentScissorsMB::setGradientMagnitudeMaxLimit

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/segmentation.hpp, строка 58 · prototype

```
CV_WRAP IntelligentScissorsMB & cv::segmentation::IntelligentScissorsMB::setGradientMagnitudeMaxLimit(float gradient_magnitude_threshold_max=0.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-714957"></a>

## cv::segmentation::IntelligentScissorsMB::setEdgeFeatureZeroCrossingParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/segmentation.hpp, строка 74 · prototype

```
CV_WRAP IntelligentScissorsMB & cv::segmentation::IntelligentScissorsMB::setEdgeFeatureZeroCrossingParameters(float gradient_magnitude_min_value=0.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-714958"></a>

## cv::segmentation::IntelligentScissorsMB::setEdgeFeatureCannyParameters

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/segmentation.hpp, строка 83 · prototype

```
CV_WRAP IntelligentScissorsMB & cv::segmentation::IntelligentScissorsMB::setEdgeFeatureCannyParameters(double threshold1,double threshold2,int apertureSize=3,bool L2gradient=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-714959"></a>

## cv::segmentation::IntelligentScissorsMB::applyImage

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/segmentation.hpp, строка 93 · prototype

```
CV_WRAP IntelligentScissorsMB & cv::segmentation::IntelligentScissorsMB::applyImage(InputArray image)
```

Реализация для этой записи пока не установлена.

<a id="sym-714960"></a>

## cv::segmentation::IntelligentScissorsMB::applyImageFeatures

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/segmentation.hpp, строка 105 · prototype

```
CV_WRAP IntelligentScissorsMB & cv::segmentation::IntelligentScissorsMB::applyImageFeatures(InputArray non_edge,InputArray gradient_direction,InputArray gradient_magnitude,InputArray image=noArray ())
```

Реализация для этой записи пока не установлена.

<a id="sym-714961"></a>

## cv::segmentation::IntelligentScissorsMB::buildMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/segmentation.hpp, строка 116 · prototype

```
CV_WRAP void cv::segmentation::IntelligentScissorsMB::buildMap(const Point & sourcePt)
```

Комментарий исходника

```
@brief Prepares a map of optimal paths for the given source point on the image

@note applyImage() / applyImageFeatures() must be called before this call

@param sourcePt The source point used to find the paths
```

<a id="sym-714962"></a>

## cv::segmentation::IntelligentScissorsMB::getContour

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/segmentation.hpp, строка 126 · prototype

```
CV_WRAP void cv::segmentation::IntelligentScissorsMB::getContour(const Point & targetPt,OutputArray contour,bool backward=false) const
```

Комментарий исходника

```
@brief Extracts optimal contour for the given target point on the image

@note buildMap() must be called before this call

@param targetPt The target point
@param[out] contour The list of pixels which contains optimal path between the source and the target points of the image. Type is CV_32SC2 (compatible with `std::vector<Point>`)
@param backward Flag to indicate reverse order of retrived pixels (use "true" value to fetch points from the target to the source point)
```

<a id="sym-714963"></a>

## cv::segmentation::IntelligentScissorsMB::getImpl

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/segmentation.hpp, строка 130 · function

```
Impl * cv::segmentation::IntelligentScissorsMB::getImpl() const
```

Возвращает результат impl.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает impl.get()
```

<a id="sym-714964"></a>

## CvMoments::CvMoments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/types_c.h, строка 414 · function

```
CvMoments::CvMoments()
```

AST · строки 414–414

```
414 Пустое тело функции.
```

<a id="sym-714965"></a>

## CvMoments::CvMoments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/types_c.h, строка 415 · function

```
CvMoments::CvMoments(const cv::Moments & m)
```

AST · строки 415–424

```
417 Записывает в m00 значение m.m00
417 Записывает в m10 значение m.m10
417 Записывает в m01 значение m.m01
418 Записывает в m20 значение m.m20
418 Записывает в m11 значение m.m11
418 Записывает в m02 значение m.m02
419 Записывает в m30 значение m.m30
419 Записывает в m21 значение m.m21
419 Записывает в m12 значение m.m12
419 Записывает в m03 значение m.m03
420 Записывает в mu20 значение m.mu20
420 Записывает в mu11 значение m.mu11
420 Записывает в mu02 значение m.mu02
421 Записывает в mu30 значение m.mu30
421 Записывает в mu21 значение m.mu21
421 Записывает в mu12 значение m.mu12
421 Записывает в mu03 значение m.mu03
422 Объявляет — double am00 = std::abs(m.m00);
423 Записывает в inv_sqrt_m00 значение am00 > DBL_EPSILON ? 1./std::sqrt(am00) : 0
```

<a id="sym-714966"></a>

## CvMoments::operator cv::Moments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/types_c.h, строка 425 · function

```
CvMoments::operator cv::Moments() const
```

Возвращает результат cv::Moments с аргументами m00, m10, m01, m20, m11, m02, m30, m21, m12, m03. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 425–428

```
427 Возвращает cv::Moments(m00, m10, m01, m20, m11, m02, m30, m21, m12, m03)
```

<a id="sym-714967"></a>

## cvMoments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/types_c.h, строка 436 · function

```
CV_INLINE CvMoments cvMoments()
```

AST · строки 436–443

```
438 Ветка препроцессора — #if !defined(CV__ENABLE_C_API_CTORS)
439   Объявляет — CvMoments self = CV_STRUCT_INITIALIZER;
439   Возвращает self
440   Ветка препроцессора — #else
441     Возвращает CvMoments()
```

<a id="sym-714968"></a>

## cvMoments

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/types_c.h, строка 445 · function

```
CV_INLINE CvMoments cvMoments(const cv::Moments & m)
```

AST · строки 445–458

```
447 Ветка препроцессора — #if !defined(CV__ENABLE_C_API_CTORS)
448   Объявляет — double am00 = std::abs(m.m00);
449   Объявляет — CvMoments self = { m.m00, m.m10, m.m01, m.m20, m.m11, m.m02, m.m30, m.m21, m.m12, m.m03, m.mu20, m.mu11, m.mu02, m.mu30, m.mu21, m.mu12, m.mu03, am00 > DBL_EPSILON ? 1./std::sqrt(am00) : 0 };
454   Возвращает self
455   Ветка препроцессора — #else
456     Возвращает CvMoments(m)
```

<a id="sym-714969"></a>

## CvChainPtReader::CV_SEQ_READER_FIELDS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/imgproc/types_c.h, строка 513 · prototype

```
CvChainPtReader::CV_SEQ_READER_FIELDS()
```

[Одноимённые определения макроса](macros.md#macro-214)

<a id="sym-714970"></a>

## cv::intensity_transform::logTransform

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/intensity_transform.hpp, строка 41 · prototype

```
CV_EXPORTS_W void cv::intensity_transform::logTransform(const Mat input,Mat & output)
```

Комментарий исходника

```
@brief Given an input bgr or grayscale image and constant c, apply log transformation to the image
on domain [0, 255] and return the resulting image.

@param input input bgr or grayscale image.
@param output resulting image of log transformations.
```

<a id="sym-714971"></a>

## cv::intensity_transform::gammaCorrection

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/intensity_transform.hpp, строка 51 · prototype

```
CV_EXPORTS_W void cv::intensity_transform::gammaCorrection(const Mat input,Mat & output,const float gamma)
```

Комментарий исходника

```
@brief Given an input bgr or grayscale image and constant gamma, apply power-law transformation,
a.k.a. gamma correction to the image on domain [0, 255] and return the resulting image.

@param input input bgr or grayscale image.
@param output resulting image of gamma corrections.
@param gamma constant in c*r^gamma where r is pixel value.
```

<a id="sym-714972"></a>

## cv::intensity_transform::autoscaling

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/intensity_transform.hpp, строка 60 · prototype

```
CV_EXPORTS_W void cv::intensity_transform::autoscaling(const Mat input,Mat & output)
```

Комментарий исходника

```
@brief Given an input bgr or grayscale image, apply autoscaling on domain [0, 255] to increase
the contrast of the input image and return the resulting image.

@param input input bgr or grayscale image.
@param output resulting image of autoscaling.
```

<a id="sym-714973"></a>

## cv::intensity_transform::contrastStretching

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/intensity_transform.hpp, строка 73 · prototype

```
CV_EXPORTS_W void cv::intensity_transform::contrastStretching(const Mat input,Mat & output,const int r1,const int s1,const int r2,const int s2)
```

Комментарий исходника

```
@brief Given an input bgr or grayscale image, apply linear contrast stretching on domain [0, 255]
and return the resulting image.

@param input input bgr or grayscale image.
@param output resulting image of contrast stretching.
@param r1 x coordinate of first point (r1, s1) in the transformation function.
@param s1 y coordinate of first point (r1, s1) in the transformation function.
@param r2 x coordinate of second point (r2, s2) in the transformation function.
@param s2 y coordinate of second point (r2, s2) in the transformation function.
```

<a id="sym-714974"></a>

## cv::intensity_transform::BIMEF

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/intensity_transform.hpp, строка 88 · prototype

```
CV_EXPORTS_W void cv::intensity_transform::BIMEF(InputArray input,OutputArray output,float mu=0.5f,float a=-0.3293f,float b=1.1258f)
```

Комментарий исходника

```
@brief Given an input color image, enhance low-light images using the BIMEF method (@cite ying2017bio @cite ying2017new).

@param input input color image.
@param output resulting image.
@param mu enhancement ratio.
@param a a-parameter in the Camera Response Function (CRF).
@param b b-parameter in the Camera Response Function (CRF).

@warning This is a C++ implementation of the [original MATLAB algorithm](https://github.com/baidut/BIMEF).
Compared to the original code, this implementation is a little bit slower and does not provide the same results.
In particular, quality of the image enhancement is degraded for the bright areas in certain conditions.
```

<a id="sym-714975"></a>

## cv::intensity_transform::CV_EXPORTS_AS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/intensity_transform.hpp, строка 106 · prototype

```
cv::intensity_transform::CV_EXPORTS_AS(BIMEF2)
```

[Одноимённые определения макроса](macros.md#macro-206)

Комментарий исходника

```
@brief Given an input color image, enhance low-light images using the BIMEF method (@cite ying2017bio @cite ying2017new).

This is an overloaded function with the exposure ratio given as parameter.

@param input input color image.
@param output resulting image.
@param k exposure ratio.
@param mu enhancement ratio.
@param a a-parameter in the Camera Response Function (CRF).
@param b b-parameter in the Camera Response Function (CRF).

@warning This is a C++ implementation of the [original MATLAB algorithm](https://github.com/baidut/BIMEF).
Compared to the original code, this implementation is a little bit slower and does not provide the same results.
In particular, quality of the image enhancement is degraded for the bright areas in certain conditions.
```

<a id="sym-714976"></a>

## cv::line_descriptor::KeyLine::getStartPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 146 · function

```
CV_WRAP Point2f cv::line_descriptor::KeyLine::getStartPoint() const
```

Возвращает результат Point2f с аргументами startPointX, startPointY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает Point2f(startPointX, startPointY)
```

<a id="sym-714977"></a>

## cv::line_descriptor::KeyLine::getEndPoint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 152 · function

```
CV_WRAP Point2f cv::line_descriptor::KeyLine::getEndPoint() const
```

Возвращает результат Point2f с аргументами endPointX, endPointY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает Point2f(endPointX, endPointY)
```

<a id="sym-714978"></a>

## cv::line_descriptor::KeyLine::getStartPointInOctave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 158 · function

```
CV_WRAP Point2f cv::line_descriptor::KeyLine::getStartPointInOctave() const
```

Возвращает результат Point2f с аргументами sPointInOctaveX, sPointInOctaveY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает Point2f(sPointInOctaveX, sPointInOctaveY)
```

<a id="sym-714979"></a>

## cv::line_descriptor::KeyLine::getEndPointInOctave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 164 · function

```
CV_WRAP Point2f cv::line_descriptor::KeyLine::getEndPointInOctave() const
```

Возвращает результат Point2f с аргументами ePointInOctaveX, ePointInOctaveY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает Point2f(ePointInOctaveX, ePointInOctaveY)
```

<a id="sym-714980"></a>

## cv::line_descriptor::KeyLine::KeyLine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 170 · function

```
CV_WRAP cv::line_descriptor::KeyLine::KeyLine()
```

AST · строки 170–172

```
171 Пустое тело функции.
```

<a id="sym-714981"></a>

## cv::line_descriptor::BinaryDescriptor::Params::Params

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 191 · prototype

```
cv::line_descriptor::BinaryDescriptor::Params::Params()
```

Комментарий исходника

```
CV_WRAP
```

<a id="sym-714982"></a>

## cv::line_descriptor::BinaryDescriptor::Params::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 207 · prototype

```
void cv::line_descriptor::BinaryDescriptor::Params::read(const FileNode & fn)
```

Комментарий исходника

```
read parameters from a FileNode object and store them (struct function)
```

<a id="sym-714983"></a>

## cv::line_descriptor::BinaryDescriptor::Params::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 210 · prototype

```
void cv::line_descriptor::BinaryDescriptor::Params::write(FileStorage & fs) const
```

Комментарий исходника

```
store parameters to a FileStorage object (struct function)
```

<a id="sym-714984"></a>

## cv::line_descriptor::BinaryDescriptor::BinaryDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 221 · prototype

```
cv::line_descriptor::BinaryDescriptor::BinaryDescriptor(const BinaryDescriptor::Params & parameters=BinaryDescriptor::Params ())
```

Комментарий исходника

```
@brief Constructor

@param parameters configuration parameters BinaryDescriptor::Params

If no argument is provided, constructor sets default values (see comments in the code snippet in
previous section). Default values are strongly recommended.
```

<a id="sym-714985"></a>

## cv::line_descriptor::BinaryDescriptor::createBinaryDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 226 · prototype

```
CV_WRAP Ptr<BinaryDescriptor> cv::line_descriptor::BinaryDescriptor::createBinaryDescriptor()
```

Комментарий исходника

```
@brief Create a BinaryDescriptor object with default parameters (or with the ones provided)
and return a smart pointer to it
```

<a id="sym-714986"></a>

## cv::line_descriptor::BinaryDescriptor::createBinaryDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 227 · prototype

```
Ptr<BinaryDescriptor> cv::line_descriptor::BinaryDescriptor::createBinaryDescriptor(Params parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-714987"></a>

## cv::line_descriptor::BinaryDescriptor::~BinaryDescriptor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 230 · prototype

```
cv::line_descriptor::BinaryDescriptor::~BinaryDescriptor()
```

Комментарий исходника

```
destructor
```

<a id="sym-714988"></a>

## cv::line_descriptor::BinaryDescriptor::getNumOfOctaves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 234 · prototype

```
CV_WRAP int cv::line_descriptor::BinaryDescriptor::getNumOfOctaves()
```

Комментарий исходника

```
@brief Get current number of octaves
```

<a id="sym-714989"></a>

## cv::line_descriptor::BinaryDescriptor::setNumOfOctaves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 238 · prototype

```
CV_WRAP void cv::line_descriptor::BinaryDescriptor::setNumOfOctaves(int octaves)
```

Комментарий исходника

```
@brief Set number of octaves
@param octaves number of octaves
```

<a id="sym-714990"></a>

## cv::line_descriptor::BinaryDescriptor::getWidthOfBand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 241 · prototype

```
CV_WRAP int cv::line_descriptor::BinaryDescriptor::getWidthOfBand()
```

Комментарий исходника

```
@brief Get current width of bands
```

<a id="sym-714991"></a>

## cv::line_descriptor::BinaryDescriptor::setWidthOfBand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 245 · prototype

```
CV_WRAP void cv::line_descriptor::BinaryDescriptor::setWidthOfBand(int width)
```

Комментарий исходника

```
@brief Set width of bands
@param width width of bands
```

<a id="sym-714992"></a>

## cv::line_descriptor::BinaryDescriptor::getReductionRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 248 · prototype

```
CV_WRAP int cv::line_descriptor::BinaryDescriptor::getReductionRatio()
```

Комментарий исходника

```
@brief Get current reduction ratio (used in Gaussian pyramids)
```

<a id="sym-714993"></a>

## cv::line_descriptor::BinaryDescriptor::setReductionRatio

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 252 · prototype

```
CV_WRAP void cv::line_descriptor::BinaryDescriptor::setReductionRatio(int rRatio)
```

Комментарий исходника

```
@brief Set reduction ratio (used in Gaussian pyramids)
@param rRatio reduction ratio
```

<a id="sym-714994"></a>

## cv::line_descriptor::BinaryDescriptor::read

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 258 · prototype

```
void cv::line_descriptor::BinaryDescriptor::read(const cv::FileNode & fn)
```

Комментарий исходника

```
@brief Read parameters from a FileNode object and store them

@param fn source FileNode file
```

<a id="sym-714995"></a>

## cv::line_descriptor::BinaryDescriptor::write

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 264 · prototype

```
void cv::line_descriptor::BinaryDescriptor::write(cv::FileStorage & fs) const
```

Комментарий исходника

```
@brief Store parameters to a FileStorage object

@param fs output FileStorage file
```

<a id="sym-714996"></a>

## cv::line_descriptor::BinaryDescriptor::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 272 · prototype

```
CV_WRAP void cv::line_descriptor::BinaryDescriptor::detect(const Mat & image,CV_OUT std::vector<KeyLine> & keypoints,const Mat & mask=Mat ())
```

Комментарий исходника

```
@brief Requires line detection

@param image input image
@param keypoints vector that will store extracted lines for one or more images
@param mask mask matrix to detect only KeyLines of interest
```

<a id="sym-714997"></a>

## cv::line_descriptor::BinaryDescriptor::detect

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 280 · prototype

```
void cv::line_descriptor::BinaryDescriptor::detect(const std::vector<Mat> & images,std::vector<std::vector<KeyLine>> & keylines,const std::vector<Mat> & masks=std::vector<Mat> ()) const
```

Комментарий исходника

```
@overload

@param images input images
@param keylines set of vectors that will store extracted lines for one or more images
@param masks vector of mask matrices to detect only KeyLines of interest from each input image
```

<a id="sym-714998"></a>

## cv::line_descriptor::BinaryDescriptor::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 290 · prototype

```
CV_WRAP void cv::line_descriptor::BinaryDescriptor::compute(const Mat & image,CV_OUT CV_IN_OUT std::vector<KeyLine> & keylines,CV_OUT Mat & descriptors,bool returnFloatDescr=false) const
```

Комментарий исходника

```
@brief Requires descriptors computation

@param image input image
@param keylines vector containing lines for which descriptors must be computed
@param descriptors
@param returnFloatDescr flag (when set to true, original non-binary descriptors are returned)
```

<a id="sym-714999"></a>

## cv::line_descriptor::BinaryDescriptor::compute

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 299 · prototype

```
void cv::line_descriptor::BinaryDescriptor::compute(const std::vector<Mat> & images,std::vector<std::vector<KeyLine>> & keylines,std::vector<Mat> & descriptors,bool returnFloatDescr=false) const
```

Комментарий исходника

```
@overload

@param images input images
@param keylines set of vectors containing lines for which descriptors must be computed
@param descriptors
@param returnFloatDescr flag (when set to true, original non-binary descriptors are returned)
```

<a id="sym-715000"></a>

## cv::line_descriptor::BinaryDescriptor::descriptorSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/line_descriptor/descriptor.hpp, строка 304 · prototype

```
int cv::line_descriptor::BinaryDescriptor::descriptorSize() const
```

Комментарий исходника

```
@brief Return descriptor size
```

