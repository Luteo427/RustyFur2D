# Записи 726001–727000

[По модулям](README.md) · [Предыдущий том](symbols-0726.md) · [Следующий том](symbols-0728.md)

<a id="sym-726001"></a>

## vraudio::ChannelView::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 107 · function

```
void vraudio::ChannelView::Clear()
```

AST · строки 107–110

```
108 Вызывает DCHECK(enabled_)
109 Вызывает memset(begin(), 0, sizeof(float) * size_)
```

<a id="sym-726002"></a>

## vraudio::ChannelView::SetEnabled

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 117 · function

```
void vraudio::ChannelView::SetEnabled(bool enabled)
```

Выполняет присваивание enabled_ из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–117

```
117 Записывает в enabled_ значение enabled
```

<a id="sym-726003"></a>

## vraudio::ChannelView::IsEnabled

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 122 · function

```
bool vraudio::ChannelView::IsEnabled() const
```

AST · строки 122–122

```
122 Возвращает enabled_
```

<a id="sym-726004"></a>

## vraudio::ChannelView::ChannelView

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/channel_view.h, строка 129 · function

```
vraudio::ChannelView::ChannelView(float * begin_itr,size_t size)
```

AST · строки 129–130

```
130 Инициализирует — : begin_itr_(begin_itr), size_(size), enabled_(true)
130 Пустое тело функции.
```

<a id="sym-726005"></a>

## NullLogger::GetStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/logging.h, строка 47 · function

```
std::ostream & NullLogger::GetStream()
```

Границы Ctags · строки 47–50

```
48 Объявляет — static std::ostream kNullStream(nullptr);
49 Возвращает kNullStream
```

<a id="sym-726006"></a>

## FatalLogger::FatalLogger

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/logging.h, строка 85 · function

```
FatalLogger::FatalLogger(const char * file,int line)
```

AST · строки 85–87

```
86 Операция — error_string_ << file << ":" << line << ": "
```

<a id="sym-726007"></a>

## FatalLogger::~FatalLogger

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/logging.h, строка 88 · function

```
FatalLogger::~FatalLogger()
```

AST · строки 88–94

```
89 Объявляет — const std::string error_string = error_string_.str();
90 Операция — std::cerr << error_string << std::endl
91 Ветка препроцессора — #if ABORT_ON_FATAL_LOG
92   Вызывает abort()
```

<a id="sym-726008"></a>

## FatalLogger::GetStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/logging.h, строка 95 · function

```
std::ostream & FatalLogger::GetStream()
```

Границы Ctags · строки 95–95

```
95 Возвращает error_string_
```

<a id="sym-726009"></a>

## CheckNotNull

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/logging.h, строка 116 · function

```
T CheckNotNull(T && t)
```

AST · строки 116–119

```
117 Вызывает assert(t != nullptr)
118 Возвращает std::forward<T>(t)
```

<a id="sym-726010"></a>

## vraudio::WorldPosition::WorldPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.cc, строка 21 · function

```
vraudio::WorldPosition::WorldPosition()
```

Передаёт управление setZero без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает setZero()
```

<a id="sym-726011"></a>

## vraudio::WorldRotation::WorldRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.cc, строка 23 · function

```
vraudio::WorldRotation::WorldRotation()
```

Передаёт управление setIdentity без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает setIdentity()
```

<a id="sym-726012"></a>

## vraudio::LinearLeastSquareFitting

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.cc, строка 25 · function

```
bool vraudio::LinearLeastSquareFitting(const std::vector<float> & x_array,const std::vector<float> & y_array,float * slope,float * intercept,float * r_squared)
```

AST · строки 25–92

```
29 Если (x_array.size() != y_array.size())
30   Возвращает false
34 Если (x_array.size() < 2)
35   Возвращает false
38 Объявляет — float x_sum = 0.0f;
39 Объявляет — float y_sum = 0.0f;
40 Объявляет — float x_square_sum = 0.0f;
41 Объявляет — float xy_sum = 0.0f;
43 Цикл — for (size_t i = 0; i < x_array.size(); ++i)
44   Объявляет — const float x = x_array[i];
45   Объявляет — const float y = y_array[i];
46   Обновляет x_sum операцией += с x
47   Обновляет y_sum операцией += с y
48   Обновляет x_square_sum операцией += с x * x
49   Обновляет xy_sum операцией += с x * y
52 Объявляет — const float n_inverse = 1.0f / static_cast<float>(x_array.size());
53 Объявляет — const float x_mean = x_sum * n_inverse;
54 Объявляет — const float y_mean = y_sum * n_inverse;
55 Объявляет — const float x_square_mean = x_square_sum * n_inverse;
56 Объявляет — const float xy_mean = xy_sum * n_inverse;
57 Объявляет — const float x_mean_square = x_mean * x_mean;
61 Если (x_square_mean == x_mean_square)
62   Возвращает false
65 Записывает в *slope значение (xy_mean - x_mean * y_mean) / (x_square_mean - x_mean_square)
66 Записывает в *intercept значение y_mean - *slope * x_mean
69 Объявляет — float total_sum_of_squares = 0.0f;
70 Объявляет — float residual_sum_of_squares = 0.0f;
71 Цикл — for (size_t i = 0; i < x_array.size(); ++i)
72   Объявляет — const float y_i = y_array[i];
73   Обновляет total_sum_of_squares операцией += с (y_i - y_mean) * (y_i - y_mean)
74   Объявляет — const float y_fit = *slope * x_array[i] + *intercept;
75   Обновляет residual_sum_of_squares операцией += с (y_fit - y_i) * (y_fit - y_i)
78 Если (total_sum_of_squares == 0.0f)
79   Если (residual_sum_of_squares == 0.0f)
82     Записывает в *r_squared значение 1.0f
83     Возвращает true
84   Иначе
86     Возвращает false
90 Записывает в *r_squared значение 1.0f - residual_sum_of_squares / total_sum_of_squares
91 Возвращает true
```

<a id="sym-726013"></a>

## vraudio::WorldPosition::WorldPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 43 · function

```
vraudio::WorldPosition::WorldPosition(const Arg1 & arg1,Args &&...args)
```

AST · строки 43–44

```
44 Инициализирует — : Matrix(arg1, std::forward<Args>(args)...)
44 Пустое тело функции.
```

<a id="sym-726014"></a>

## vraudio::WorldPosition::WorldPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 47 · prototype

```
vraudio::WorldPosition::WorldPosition()
```

[Разбор связанной реализации](symbols-0727.md#sym-726010)

Комментарий исходника

```
Constructs a zero vector.
```

<a id="sym-726015"></a>

## vraudio::WorldPosition::operator !=

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 50 · function

```
bool vraudio::WorldPosition::operator !=(const WorldPosition & other) const
```

AST · строки 50–54

```
51 Возвращает std::abs(this->x() - other.x()) > kEpsilonFloat || std::abs(this->y() - other.y()) > kEpsilonFloat || std::abs(this->z() - other.z()) > kEpsilonFloat
```

<a id="sym-726016"></a>

## vraudio::WorldRotation::WorldRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 62 · function

```
vraudio::WorldRotation::WorldRotation(const Arg1 & arg1,Args &&...args)
```

AST · строки 62–63

```
63 Инициализирует — : Quaternion(arg1, std::forward<Args>(args)...)
63 Пустое тело функции.
```

<a id="sym-726017"></a>

## vraudio::WorldRotation::WorldRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 66 · prototype

```
vraudio::WorldRotation::WorldRotation()
```

[Разбор связанной реализации](symbols-0727.md#sym-726011)

Комментарий исходника

```
Constructs an identity rotation.
```

<a id="sym-726018"></a>

## vraudio::WorldRotation::AngularDifferenceRad

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 69 · function

```
float vraudio::WorldRotation::AngularDifferenceRad(const WorldRotation & other) const
```

AST · строки 69–72

```
70 Объявляет — const Quaternion difference = this->inverse() * other;
71 Возвращает static_cast<float>(Eigen::AngleAxisf(difference).angle())
```

<a id="sym-726019"></a>

## vraudio::ConvertAudioFromWorldPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 91 · function

```
void vraudio::ConvertAudioFromWorldPosition(const WorldPosition & world_position,AudioPosition * audio_position)
```

AST · строки 91–97

```
93 Вызывает DCHECK(audio_position)
94 Записывает в (*audio_position)(0) значение -world_position[2]
95 Записывает в (*audio_position)(1) значение -world_position[0]
96 Записывает в (*audio_position)(2) значение world_position[1]
```

<a id="sym-726020"></a>

## vraudio::ConvertWorldFromAudioPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 109 · function

```
void vraudio::ConvertWorldFromAudioPosition(const AudioPosition & audio_position,AudioPosition * world_position)
```

AST · строки 109–115

```
111 Вызывает DCHECK(world_position)
112 Записывает в (*world_position)(0) значение -audio_position[1]
113 Записывает в (*world_position)(1) значение audio_position[2]
114 Записывает в (*world_position)(2) значение -audio_position[0]
```

<a id="sym-726021"></a>

## vraudio::ConvertAudioFromWorldRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 127 · function

```
void vraudio::ConvertAudioFromWorldRotation(const WorldRotation & world_rotation,AudioRotation * audio_rotation)
```

AST · строки 127–134

```
129 Вызывает DCHECK(audio_rotation)
130 Записывает в audio_rotation->w() значение world_rotation.w()
131 Записывает в audio_rotation->x() значение -world_rotation.x()
132 Записывает в audio_rotation->y() значение world_rotation.y()
133 Записывает в audio_rotation->z() значение -world_rotation.z()
```

<a id="sym-726022"></a>

## vraudio::GetRelativeDirection

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 143 · function

```
void vraudio::GetRelativeDirection(const WorldPosition & from_position,const WorldRotation & from_rotation,const WorldPosition & to_position,WorldPosition * relative_direction)
```

AST · строки 143–150

```
147 Вызывает DCHECK(relative_direction)
148 Записывает в *relative_direction значение from_rotation.conjugate() * (to_position - from_position)
```

<a id="sym-726023"></a>

## vraudio::GetClosestPositionInAabb

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 158 · function

```
void vraudio::GetClosestPositionInAabb(const WorldPosition & relative_position,const WorldPosition & aabb_dimensions,WorldPosition * closest_position)
```

AST · строки 158–169

```
161 Вызывает DCHECK(closest_position)
162 Объявляет — const WorldPosition aabb_offset = 0.5f * aabb_dimensions;
163 Записывает в (*closest_position)[0] значение std::min(std::max(relative_position[0], -aabb_offset[0]), aabb_offset[0])
165 Записывает в (*closest_position)[1] значение std::min(std::max(relative_position[1], -aabb_offset[1]), aabb_offset[1])
167 Записывает в (*closest_position)[2] значение std::min(std::max(relative_position[2], -aabb_offset[2]), aabb_offset[2])
```

<a id="sym-726024"></a>

## vraudio::IsPositionInAabb

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 177 · function

```
bool vraudio::IsPositionInAabb(const WorldPosition & position,const WorldPosition & aabb_center,const WorldPosition & aabb_dimensions)
```

AST · строки 177–183

```
180 Возвращает std::abs(position[0] - aabb_center[0]) <= 0.5f * aabb_dimensions[0] && std::abs(position[1] - aabb_center[1]) <= 0.5f * aabb_dimensions[1] && std::abs(position[2] - aabb_center[2]) <= 0.5f * aabb_dimensions[2]
```

<a id="sym-726025"></a>

## vraudio::DoesIntegerMultiplicationOverflow

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 193 · function

```
bool vraudio::DoesIntegerMultiplicationOverflow(T a,T b,T x)
```

AST · строки 193–197

```
196 Возвращает a == 0 ? false : (x / a != b)
```

<a id="sym-726026"></a>

## vraudio::DoesIntegerAdditionOverflow

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 206 · function

```
bool vraudio::DoesIntegerAdditionOverflow(T a,T b)
```

AST · строки 206–209

```
207 Объявляет — T x = a + b;
208 Возвращает x < b
```

<a id="sym-726027"></a>

## vraudio::DoesIntSafelyConvertToSizeT

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 216 · function

```
bool vraudio::DoesIntSafelyConvertToSizeT(int i,size_t * x)
```

AST · строки 216–222

```
217 Если (i < 0)
218   Возвращает false
220 Записывает в *x значение static_cast<size_t>(i)
221 Возвращает true
```

<a id="sym-726028"></a>

## vraudio::DoesSizeTSafelyConvertToInt

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 229 · function

```
bool vraudio::DoesSizeTSafelyConvertToInt(size_t i,int * x)
```

AST · строки 229–235

```
230 Если (i > static_cast<size_t>(std::numeric_limits<int>::max()))
231   Возвращает false
233 Записывает в *x значение static_cast<int>(i)
234 Возвращает true
```

<a id="sym-726029"></a>

## vraudio::FindGcd

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 243 · function

```
int vraudio::FindGcd(int a,int b)
```

AST · строки 243–253

```
244 Записывает в a значение std::abs(a)
245 Записывает в b значение std::abs(b)
246 Объявляет — int temp_value = 0;
247 Цикл с условием — while (b != 0)
248   Записывает в temp_value значение b
249   Записывает в b значение a % b
250   Записывает в a значение temp_value
252 Возвращает a
```

<a id="sym-726030"></a>

## vraudio::NextPowTwo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 260 · function

```
size_t vraudio::NextPowTwo(size_t input)
```

AST · строки 260–272

```
262 Вызывает DCHECK_LT(static_cast<uint64_t>(input), static_cast<uint64_t>(std::numeric_limits<uint32_t>::max()))
264 Объявляет — uint32_t number = static_cast<uint32_t>(--input);
265 Обновляет number операцией |= с number >> 1
266 Обновляет number операцией |= с number >> 2
267 Обновляет number операцией |= с number >> 4
268 Обновляет number операцией |= с number >> 8
269 Обновляет number операцией |= с number >> 16
270 Операция — number++
271 Возвращает static_cast<size_t>(number)
```

<a id="sym-726031"></a>

## vraudio::Factorial

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 275 · function

```
float vraudio::Factorial(int x)
```

AST · строки 275–280

```
276 Если (x < 0)
276   Возвращает 0.0f
277 Объявляет — float result = 1.0f;
278 Цикл — for (; x > 0; --x)
278   Обновляет result операцией *= с static_cast<float>(x)
279 Возвращает result
```

<a id="sym-726032"></a>

## vraudio::DoubleFactorial

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 286 · function

```
float vraudio::DoubleFactorial(int x)
```

AST · строки 286–291

```
287 Если (x < 0)
287   Возвращает 0.0f
288 Объявляет — float result = 1.0f;
289 Цикл — for (; x > 0; x -= 2)
289   Обновляет result операцией *= с static_cast<float>(x)
290 Возвращает result
```

<a id="sym-726033"></a>

## vraudio::EqualSafe

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 300 · function

```
bool vraudio::EqualSafe(const Iterator & lhs_begin,const Iterator & lhs_end,const Iterator & rhs_begin,const Iterator & rhs_end)
```

AST · строки 300–312

```
302 Объявляет — auto lhs_itr = lhs_begin;
303 Объявляет — auto rhs_itr = rhs_begin;
304 Цикл с условием — while (lhs_itr != lhs_end && rhs_itr != rhs_end)
305   Если (*lhs_itr != *rhs_itr)
306     Возвращает false
308   Операция — ++lhs_itr
309   Операция — ++rhs_itr
311 Возвращает lhs_itr == lhs_end && rhs_itr == rhs_end
```

<a id="sym-726034"></a>

## vraudio::FastReciprocalSqrt

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 318 · function

```
float vraudio::FastReciprocalSqrt(float input)
```

AST · строки 318–330

```
319 Объявляет — const float kThreeHalfs = 1.5f;
320 Объявляет — const uint32_t kMagicNumber = 0x5f3759df;
323 Объявляет — uint32_t integer = *reinterpret_cast<uint32_t*>(&input);
324 Записывает в integer значение kMagicNumber - (integer >> 1)
325 Объявляет — float approximation = *reinterpret_cast<float*>(&integer);
326 Объявляет — const float half_input = input * 0.5f;
328 Возвращает approximation * (kThreeHalfs - (half_input * approximation * approximation))
```

<a id="sym-726035"></a>

## vraudio::LinearLeastSquareFitting

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 345 · prototype

```
bool vraudio::LinearLeastSquareFitting(const std::vector<float> & x_array,const std::vector<float> & y_array,float * slope,float * intercept,float * r_squared)
```

[Разбор связанной реализации](symbols-0727.md#sym-726012)

Комментарий исходника

```
Finds the best-fitting line to a given set of 2D points by minimizing the
sum of the squares of the vertical (along y-axis) offsets. The slope and
intercept of the fitted line are recorded, as well as the coefficient of
determination, which gives the quality of the fitting.
See http://mathworld.wolfram.com/LeastSquaresFitting.html for how to compute
these values.

@param x_array Array of the x coordinates of the points.
@param y_array Array of the y coordinates of the points.
@param slope Output slope of the fitted line.
@param intercept Output slope of the fitted line.
@param r_squared Coefficient of determination.
@return False if the fitting fails.
```

<a id="sym-726036"></a>

## vraudio::IntegerPow

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/misc_math.h, строка 367 · function

```
T vraudio::IntegerPow(T base,int exp)
```

AST · строки 367–379

```
368 Вызывает DCHECK_GE(exp, 0)
369 Объявляет — T result = static_cast<T>(1);
370 Цикл с условием — while (true)
371   Если (exp & 1)
372     Обновляет result операцией *= с base
374   Обновляет exp операцией >>= с 1
375   Если (!exp)
375     Выходит из ближайшего цикла или switch — break;
376   Обновляет base операцией *= с base
378 Возвращает result
```

<a id="sym-726037"></a>

## vraudio::__anona49d277e0111::GetNumChunks

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 62 · function

```
size_t vraudio::__anona49d277e0111::GetNumChunks(size_t length)
```

AST · строки 62–62

```
62 Возвращает length / SIMD_LENGTH
```

<a id="sym-726038"></a>

## vraudio::__anona49d277e0111::GetLeftoverSamples

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 64 · function

```
size_t vraudio::__anona49d277e0111::GetLeftoverSamples(size_t length)
```

AST · строки 64–64

```
64 Возвращает length % SIMD_LENGTH
```

<a id="sym-726039"></a>

## vraudio::__anona49d277e0111::IsAlignedTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 67 · function

```
bool vraudio::__anona49d277e0111::IsAlignedTemplated(const T * pointer)
```

AST · строки 67–69

```
68 Возвращает reinterpret_cast<uintptr_t>(pointer) % kSimdSizeBytes == 0
```

<a id="sym-726040"></a>

## vraudio::__anona49d277e0111::ComplexMagnitude

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 73 · function

```
void vraudio::__anona49d277e0111::ComplexMagnitude(float real,float imaginary,float * output)
```

AST · строки 73–77

```
74 Записывает в *output значение real * real + imaginary * imaginary
76 Записывает в *output значение 1.0f / FastReciprocalSqrt(*output)
```

<a id="sym-726041"></a>

## vraudio::IsAligned

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 82 · function

```
bool vraudio::IsAligned(const float * pointer)
```

AST · строки 82–84

```
83 Возвращает IsAlignedTemplated<float>(pointer)
```

<a id="sym-726042"></a>

## vraudio::IsAligned

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 86 · function

```
bool vraudio::IsAligned(const int16_t * pointer)
```

AST · строки 86–88

```
87 Возвращает IsAlignedTemplated<int16_t>(pointer)
```

<a id="sym-726043"></a>

## vraudio::FindNextAlignedArrayIndex

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 90 · function

```
size_t vraudio::FindNextAlignedArrayIndex(size_t length,size_t type_size_bytes,size_t memory_alignment_bytes)
```

AST · строки 90–97

```
92 Объявляет — const size_t byte_length = type_size_bytes * length;
93 Объявляет — const size_t unaligned_bytes = byte_length % memory_alignment_bytes;
94 Объявляет — const size_t bytes_to_next_aligned = (unaligned_bytes == 0) ? 0 : memory_alignment_bytes - unaligned_bytes;
96 Возвращает (byte_length + bytes_to_next_aligned) / type_size_bytes
```

<a id="sym-726044"></a>

## vraudio::AddPointwise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 99 · function

```
void vraudio::AddPointwise(size_t length,const float * input_a,const float * input_b,float * output)
```

AST · строки 99–150

```
101 Вызывает DCHECK(input_a)
102 Вызывает DCHECK(input_b)
103 Вызывает DCHECK(output)
105 Объявляет — const SimdVector* input_a_vector = reinterpret_cast<const SimdVector*>(input_a);
107 Объявляет — const SimdVector* input_b_vector = reinterpret_cast<const SimdVector*>(input_b);
109 Объявляет — SimdVector* output_vector = reinterpret_cast<SimdVector*>(output);
110 Ветка препроцессора — #ifdef SIMD_SSE
111   Объявляет — const size_t num_chunks = GetNumChunks(length);
112   Объявляет — const bool inputs_aligned = IsAligned(input_a) && IsAligned(input_b);
113   Объявляет — const bool output_aligned = IsAligned(output);
114   Если (inputs_aligned && output_aligned)
115     Цикл — for (size_t i = 0; i < num_chunks; ++i)
116       Записывает в output_vector[i] значение SIMD_ADD(input_a_vector[i], input_b_vector[i])
118   Иначе
118     Если (inputs_aligned)
119       Цикл — for (size_t i = 0; i < num_chunks; ++i)
120         Объявляет — const SimdVector output_temp = SIMD_ADD(input_a_vector[i], input_b_vector[i]);
122         Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
124     Иначе
124       Если (output_aligned)
125         Цикл — for (size_t i = 0; i < num_chunks; ++i)
126           Объявляет — const SimdVector input_a_temp = _mm_load_ps(&input_a[i * SIMD_LENGTH]);
127           Объявляет — const SimdVector input_b_temp = _mm_load_ps(&input_b[i * SIMD_LENGTH]);
128           Записывает в output_vector[i] значение SIMD_ADD(input_a_temp, input_b_temp)
130       Иначе
131         Цикл — for (size_t i = 0; i < num_chunks; ++i)
132           Объявляет — const SimdVector input_a_temp = _mm_load_ps(&input_a[i * SIMD_LENGTH]);
133           Объявляет — const SimdVector input_b_temp = _mm_load_ps(&input_b[i * SIMD_LENGTH]);
134           Объявляет — const SimdVector output_temp = SIMD_ADD(input_a_temp, input_b_temp);
135           Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
138   Ветка препроцессора — #else
139     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
140       Записывает в output_vector[i] значение SIMD_ADD(input_a_vector[i], input_b_vector[i])
145 Объявляет — const size_t leftover_samples = GetLeftoverSamples(length);
146 Вызывает DCHECK_GE(length, leftover_samples)
147 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
148   Записывает в output[i] значение input_a[i] + input_b[i]
```

<a id="sym-726045"></a>

## vraudio::SubtractPointwise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 152 · function

```
void vraudio::SubtractPointwise(size_t length,const float * input_a,const float * input_b,float * output)
```

AST · строки 152–204

```
154 Вызывает DCHECK(input_a)
155 Вызывает DCHECK(input_b)
156 Вызывает DCHECK(output)
158 Объявляет — const SimdVector* input_a_vector = reinterpret_cast<const SimdVector*>(input_a);
160 Объявляет — const SimdVector* input_b_vector = reinterpret_cast<const SimdVector*>(input_b);
162 Объявляет — SimdVector* output_vector = reinterpret_cast<SimdVector*>(output);
164 Ветка препроцессора — #ifdef SIMD_SSE
165   Объявляет — const size_t num_chunks = GetNumChunks(length);
166   Объявляет — const bool inputs_aligned = IsAligned(input_a) && IsAligned(input_b);
167   Объявляет — const bool output_aligned = IsAligned(output);
168   Если (inputs_aligned && output_aligned)
169     Цикл — for (size_t i = 0; i < num_chunks; ++i)
170       Записывает в output_vector[i] значение SIMD_SUB(input_b_vector[i], input_a_vector[i])
172   Иначе
172     Если (inputs_aligned)
173       Цикл — for (size_t i = 0; i < num_chunks; ++i)
174         Объявляет — const SimdVector output_temp = SIMD_SUB(input_b_vector[i], input_a_vector[i]);
176         Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
178     Иначе
178       Если (output_aligned)
179         Цикл — for (size_t i = 0; i < num_chunks; ++i)
180           Объявляет — const SimdVector input_a_temp = _mm_load_ps(&input_a[i * SIMD_LENGTH]);
181           Объявляет — const SimdVector input_b_temp = _mm_load_ps(&input_b[i * SIMD_LENGTH]);
182           Записывает в output_vector[i] значение SIMD_SUB(input_b_temp, input_a_temp)
184       Иначе
185         Цикл — for (size_t i = 0; i < num_chunks; ++i)
186           Объявляет — const SimdVector input_a_temp = _mm_load_ps(&input_a[i * SIMD_LENGTH]);
187           Объявляет — const SimdVector input_b_temp = _mm_load_ps(&input_b[i * SIMD_LENGTH]);
188           Объявляет — const SimdVector output_temp = SIMD_SUB(input_b_temp, input_a_temp);
189           Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
192   Ветка препроцессора — #else
193     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
194       Записывает в output_vector[i] значение SIMD_SUB(input_b_vector[i], input_a_vector[i])
199 Объявляет — const size_t leftover_samples = GetLeftoverSamples(length);
200 Вызывает DCHECK_GE(length, leftover_samples)
201 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
202   Записывает в output[i] значение input_b[i] - input_a[i]
```

<a id="sym-726046"></a>

## vraudio::MultiplyPointwise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 206 · function

```
void vraudio::MultiplyPointwise(size_t length,const float * input_a,const float * input_b,float * output)
```

AST · строки 206–258

```
208 Вызывает DCHECK(input_a)
209 Вызывает DCHECK(input_b)
210 Вызывает DCHECK(output)
212 Объявляет — const SimdVector* input_a_vector = reinterpret_cast<const SimdVector*>(input_a);
214 Объявляет — const SimdVector* input_b_vector = reinterpret_cast<const SimdVector*>(input_b);
216 Объявляет — SimdVector* output_vector = reinterpret_cast<SimdVector*>(output);
218 Ветка препроцессора — #ifdef SIMD_SSE
219   Объявляет — const size_t num_chunks = GetNumChunks(length);
220   Объявляет — const bool inputs_aligned = IsAligned(input_a) && IsAligned(input_b);
221   Объявляет — const bool output_aligned = IsAligned(output);
222   Если (inputs_aligned && output_aligned)
223     Цикл — for (size_t i = 0; i < num_chunks; ++i)
224       Записывает в output_vector[i] значение SIMD_MULTIPLY(input_a_vector[i], input_b_vector[i])
226   Иначе
226     Если (inputs_aligned)
227       Цикл — for (size_t i = 0; i < num_chunks; ++i)
228         Объявляет — const SimdVector output_temp = SIMD_MULTIPLY(input_a_vector[i], input_b_vector[i]);
230         Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
232     Иначе
232       Если (output_aligned)
233         Цикл — for (size_t i = 0; i < num_chunks; ++i)
234           Объявляет — const SimdVector input_a_temp = _mm_loadu_ps(&input_a[i * SIMD_LENGTH]);
235           Объявляет — const SimdVector input_b_temp = _mm_loadu_ps(&input_b[i * SIMD_LENGTH]);
236           Записывает в output_vector[i] значение SIMD_MULTIPLY(input_a_temp, input_b_temp)
238       Иначе
239         Цикл — for (size_t i = 0; i < num_chunks; ++i)
240           Объявляет — const SimdVector input_a_temp = _mm_loadu_ps(&input_a[i * SIMD_LENGTH]);
241           Объявляет — const SimdVector input_b_temp = _mm_loadu_ps(&input_b[i * SIMD_LENGTH]);
242           Объявляет — const SimdVector output_temp = SIMD_MULTIPLY(input_a_temp, input_b_temp);
243           Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
246   Ветка препроцессора — #else
247     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
248       Записывает в output_vector[i] значение SIMD_MULTIPLY(input_a_vector[i], input_b_vector[i])
253 Объявляет — const size_t leftover_samples = GetLeftoverSamples(length);
254 Вызывает DCHECK_GE(length, leftover_samples)
255 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
256   Записывает в output[i] значение input_a[i] * input_b[i]
```

<a id="sym-726047"></a>

## vraudio::MultiplyAndAccumulatePointwise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 260 · function

```
void vraudio::MultiplyAndAccumulatePointwise(size_t length,const float * input_a,const float * input_b,float * accumulator)
```

AST · строки 260–319

```
262 Вызывает DCHECK(input_a)
263 Вызывает DCHECK(input_b)
264 Вызывает DCHECK(accumulator)
266 Объявляет — const SimdVector* input_a_vector = reinterpret_cast<const SimdVector*>(input_a);
268 Объявляет — const SimdVector* input_b_vector = reinterpret_cast<const SimdVector*>(input_b);
270 Объявляет — SimdVector* accumulator_vector = reinterpret_cast<SimdVector*>(accumulator);
272 Ветка препроцессора — #ifdef SIMD_SSE
273   Объявляет — const size_t num_chunks = GetNumChunks(length);
274   Объявляет — const bool inputs_aligned = IsAligned(input_a) && IsAligned(input_b);
275   Объявляет — const bool accumulator_aligned = IsAligned(accumulator);
276   Если (inputs_aligned && accumulator_aligned)
277     Цикл — for (size_t i = 0; i < num_chunks; ++i)
278       Записывает в accumulator_vector[i] значение SIMD_MULTIPLY_ADD( input_a_vector[i], input_b_vector[i], accumulator_vector[i])
281   Иначе
281     Если (inputs_aligned)
282       Цикл — for (size_t i = 0; i < num_chunks; ++i)
283         Объявляет — SimdVector accumulator_temp = _mm_loadu_ps(&accumulator[i * SIMD_LENGTH]);
284         Записывает в accumulator_temp значение SIMD_MULTIPLY_ADD(input_a_vector[i], input_b_vector[i], accumulator_temp)
286         Вызывает _mm_storeu_ps(&accumulator[i * SIMD_LENGTH], accumulator_temp)
288     Иначе
288       Если (accumulator_aligned)
289         Цикл — for (size_t i = 0; i < num_chunks; ++i)
290           Объявляет — const SimdVector input_a_temp = _mm_loadu_ps(&input_a[i * SIMD_LENGTH]);
291           Объявляет — const SimdVector input_b_temp = _mm_loadu_ps(&input_b[i * SIMD_LENGTH]);
292           Записывает в accumulator_vector[i] значение SIMD_MULTIPLY_ADD(input_a_temp, input_b_temp, accumulator_vector[i])
295       Иначе
296         Цикл — for (size_t i = 0; i < num_chunks; ++i)
297           Объявляет — const SimdVector input_a_temp = _mm_loadu_ps(&input_a[i * SIMD_LENGTH]);
298           Объявляет — const SimdVector input_b_temp = _mm_loadu_ps(&input_b[i * SIMD_LENGTH]);
299           Объявляет — SimdVector accumulator_temp = _mm_loadu_ps(&accumulator[i * SIMD_LENGTH]);
300           Записывает в accumulator_temp значение SIMD_MULTIPLY_ADD(input_a_temp, input_b_temp, accumulator_temp)
302           Вызывает _mm_storeu_ps(&accumulator[i * SIMD_LENGTH], accumulator_temp)
305   Ветка препроцессора — #else
306     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
307       Записывает в accumulator_vector[i] значение SIMD_MULTIPLY_ADD( input_a_vector[i], input_b_vector[i], accumulator_vector[i])
314 Объявляет — const size_t leftover_samples = GetLeftoverSamples(length);
315 Вызывает DCHECK_GE(length, leftover_samples)
316 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
317   Обновляет accumulator[i] операцией += с input_a[i] * input_b[i]
```

<a id="sym-726048"></a>

## vraudio::ScalarMultiply

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 321 · function

```
void vraudio::ScalarMultiply(size_t length,float gain,const float * input,float * output)
```

AST · строки 321–368

```
323 Вызывает DCHECK(input)
324 Вызывает DCHECK(output)
326 Объявляет — const SimdVector* input_vector = reinterpret_cast<const SimdVector*>(input);
327 Объявляет — SimdVector* output_vector = reinterpret_cast<SimdVector*>(output);
329 Объявляет — const SimdVector gain_vector = SIMD_LOAD_ONE_FLOAT(gain);
330 Ветка препроцессора — #ifdef SIMD_SSE
331   Объявляет — const size_t num_chunks = GetNumChunks(length);
332   Объявляет — const bool input_aligned = IsAligned(input);
333   Объявляет — const bool output_aligned = IsAligned(output);
334   Если (input_aligned && output_aligned)
335     Цикл — for (size_t i = 0; i < num_chunks; ++i)
336       Записывает в output_vector[i] значение SIMD_MULTIPLY(gain_vector, input_vector[i])
338   Иначе
338     Если (input_aligned)
339       Цикл — for (size_t i = 0; i < num_chunks; ++i)
340         Объявляет — const SimdVector output_temp = SIMD_MULTIPLY(gain_vector, input_vector[i]);
342         Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
344     Иначе
344       Если (output_aligned)
345         Цикл — for (size_t i = 0; i < num_chunks; ++i)
346           Объявляет — const SimdVector input_temp = _mm_loadu_ps(&input[i * SIMD_LENGTH]);
347           Записывает в output_vector[i] значение SIMD_MULTIPLY(gain_vector, input_temp)
349       Иначе
350         Цикл — for (size_t i = 0; i < num_chunks; ++i)
351           Объявляет — const SimdVector input_temp = _mm_loadu_ps(&input[i * SIMD_LENGTH]);
352           Объявляет — const SimdVector output_temp = SIMD_MULTIPLY(gain_vector, input_temp);
353           Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
356   Ветка препроцессора — #else
357     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
358       Записывает в output_vector[i] значение SIMD_MULTIPLY(gain_vector, input_vector[i])
363 Объявляет — const size_t leftover_samples = GetLeftoverSamples(length);
364 Вызывает DCHECK_GE(length, leftover_samples)
365 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
366   Записывает в output[i] значение input[i] * gain
```

<a id="sym-726049"></a>

## vraudio::ScalarMultiplyAndAccumulate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 370 · function

```
void vraudio::ScalarMultiplyAndAccumulate(size_t length,float gain,const float * input,float * accumulator)
```

AST · строки 370–424

```
372 Вызывает DCHECK(input)
373 Вызывает DCHECK(accumulator)
375 Объявляет — const SimdVector* input_vector = reinterpret_cast<const SimdVector*>(input);
376 Объявляет — SimdVector* accumulator_vector = reinterpret_cast<SimdVector*>(accumulator);
378 Объявляет — const SimdVector gain_vector = SIMD_LOAD_ONE_FLOAT(gain);
379 Ветка препроцессора — #ifdef SIMD_SSE
380   Объявляет — const size_t num_chunks = GetNumChunks(length);
381   Объявляет — const bool input_aligned = IsAligned(input);
382   Объявляет — const bool accumulator_aligned = IsAligned(accumulator);
383   Если (input_aligned && accumulator_aligned)
384     Цикл — for (size_t i = 0; i < num_chunks; ++i)
385       Записывает в accumulator_vector[i] значение SIMD_MULTIPLY_ADD(gain_vector, input_vector[i], accumulator_vector[i])
388   Иначе
388     Если (input_aligned)
389       Цикл — for (size_t i = 0; i < num_chunks; ++i)
390         Объявляет — SimdVector accumulator_temp = _mm_loadu_ps(&accumulator[i * SIMD_LENGTH]);
391         Записывает в accumulator_temp значение SIMD_MULTIPLY_ADD(gain_vector, input_vector[i], accumulator_temp)
393         Вызывает _mm_storeu_ps(&accumulator[i * SIMD_LENGTH], accumulator_temp)
395     Иначе
395       Если (accumulator_aligned)
396         Цикл — for (size_t i = 0; i < num_chunks; ++i)
397           Объявляет — const SimdVector input_temp = _mm_loadu_ps(&input[i * SIMD_LENGTH]);
398           Записывает в accumulator_vector[i] значение SIMD_MULTIPLY_ADD(gain_vector, input_temp, accumulator_vector[i])
401       Иначе
402         Цикл — for (size_t i = 0; i < num_chunks; ++i)
403           Объявляет — const SimdVector input_temp = _mm_loadu_ps(&input[i * SIMD_LENGTH]);
404           Объявляет — SimdVector accumulator_temp = _mm_loadu_ps(&accumulator[i * SIMD_LENGTH]);
405           Записывает в accumulator_temp значение SIMD_MULTIPLY_ADD(gain_vector, input_temp, accumulator_temp)
407           Вызывает _mm_storeu_ps(&accumulator[i * SIMD_LENGTH], accumulator_temp)
410   Ветка препроцессора — #else
411     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
412       Записывает в accumulator_vector[i] значение SIMD_MULTIPLY_ADD(gain_vector, input_vector[i], accumulator_vector[i])
419 Объявляет — const size_t leftover_samples = GetLeftoverSamples(length);
420 Вызывает DCHECK_GE(length, leftover_samples)
421 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
422   Обновляет accumulator[i] операцией += с input[i] * gain
```

<a id="sym-726050"></a>

## vraudio::ReciprocalSqrt

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 426 · function

```
void vraudio::ReciprocalSqrt(size_t length,const float * input,float * output)
```

AST · строки 426–472

```
427 Вызывает DCHECK(input)
428 Вызывает DCHECK(output)
430 Ветка препроцессора — #if !defined(SIMD_DISABLED)
431   Объявляет — const SimdVector* input_vector = reinterpret_cast<const SimdVector*>(input);
432   Объявляет — SimdVector* output_vector = reinterpret_cast<SimdVector*>(output);
435 Ветка препроцессора — #ifdef SIMD_SSE
436   Объявляет — const size_t num_chunks = GetNumChunks(length);
437   Объявляет — const bool input_aligned = IsAligned(input);
438   Объявляет — const bool output_aligned = IsAligned(output);
439   Если (input_aligned && output_aligned)
440     Цикл — for (size_t i = 0; i < num_chunks; ++i)
441       Записывает в output_vector[i] значение SIMD_RECIPROCAL_SQRT(input_vector[i])
443   Иначе
443     Если (input_aligned)
444       Цикл — for (size_t i = 0; i < num_chunks; ++i)
445         Объявляет — const SimdVector output_temp = SIMD_RECIPROCAL_SQRT(input_vector[i]);
446         Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
448     Иначе
448       Если (output_aligned)
449         Цикл — for (size_t i = 0; i < num_chunks; ++i)
450           Объявляет — const SimdVector input_temp = _mm_loadu_ps(&input[i * SIMD_LENGTH]);
451           Записывает в output_vector[i] значение SIMD_RECIPROCAL_SQRT(input_temp)
453       Иначе
454         Цикл — for (size_t i = 0; i < num_chunks; ++i)
455           Объявляет — const SimdVector input_temp = _mm_loadu_ps(&input[i * SIMD_LENGTH]);
456           Объявляет — const SimdVector output_temp = SIMD_RECIPROCAL_SQRT(input_temp);
457           Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
460   Ветка препроцессора — #elif defined SIMD_NEON
461     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
462       Записывает в output_vector[i] значение SIMD_RECIPROCAL_SQRT(input_vector[i])
467 Объявляет — const size_t leftover_samples = GetLeftoverSamples(length);
468 Вызывает DCHECK_GE(length, leftover_samples)
469 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
470   Записывает в output[i] значение FastReciprocalSqrt(input[i])
```

<a id="sym-726051"></a>

## vraudio::Sqrt

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 474 · function

```
void vraudio::Sqrt(size_t length,const float * input,float * output)
```

AST · строки 474–521

```
475 Вызывает DCHECK(input)
476 Вызывает DCHECK(output)
478 Ветка препроцессора — #if !defined(SIMD_DISABLED)
479   Объявляет — const SimdVector* input_vector = reinterpret_cast<const SimdVector*>(input);
480   Объявляет — SimdVector* output_vector = reinterpret_cast<SimdVector*>(output);
483 Ветка препроцессора — #ifdef SIMD_SSE
484   Объявляет — const size_t num_chunks = GetNumChunks(length);
485   Объявляет — const bool input_aligned = IsAligned(input);
486   Объявляет — const bool output_aligned = IsAligned(output);
487   Если (input_aligned && output_aligned)
488     Цикл — for (size_t i = 0; i < num_chunks; ++i)
489       Записывает в output_vector[i] значение SIMD_SQRT(input_vector[i])
491   Иначе
491     Если (input_aligned)
492       Цикл — for (size_t i = 0; i < num_chunks; ++i)
493         Объявляет — const SimdVector output_temp = SIMD_SQRT(input_vector[i]);
494         Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
496     Иначе
496       Если (output_aligned)
497         Цикл — for (size_t i = 0; i < num_chunks; ++i)
498           Объявляет — const SimdVector input_temp = _mm_loadu_ps(&input[i * SIMD_LENGTH]);
499           Записывает в output_vector[i] значение SIMD_SQRT(input_temp)
501       Иначе
502         Цикл — for (size_t i = 0; i < num_chunks; ++i)
503           Объявляет — const SimdVector input_temp = _mm_loadu_ps(&input[i * SIMD_LENGTH]);
504           Объявляет — const SimdVector output_temp = SIMD_SQRT(input_temp);
505           Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], output_temp)
508   Ветка препроцессора — #elif defined SIMD_NEON
509     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
511       Записывает в output_vector[i] значение SIMD_SQRT(input_vector[i])
516 Объявляет — const size_t leftover_samples = GetLeftoverSamples(length);
517 Вызывает DCHECK_GE(length, leftover_samples)
518 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
519   Записывает в output[i] значение 1.0f / FastReciprocalSqrt(input[i])
```

<a id="sym-726052"></a>

## vraudio::ApproxComplexMagnitude

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 523 · function

```
void vraudio::ApproxComplexMagnitude(size_t length,const float * input,float * output)
```

AST · строки 523–671

```
524 Вызывает DCHECK(input)
525 Вызывает DCHECK(output)
527 Ветка препроцессора — #if !defined(SIMD_DISABLED)
528   Объявляет — const SimdVector* input_vector = reinterpret_cast<const SimdVector*>(input);
529   Объявляет — SimdVector* output_vector = reinterpret_cast<SimdVector*>(output);
530   Объявляет — const size_t num_chunks = GetNumChunks(length);
531   Объявляет — const bool input_aligned = IsAligned(input);
532   Объявляет — const bool output_aligned = IsAligned(output);
535 Ветка препроцессора — #ifdef SIMD_SSE
536   Если (input_aligned && output_aligned)
537     Цикл — for (size_t out_index = 0; out_index < num_chunks; ++out_index)
538       Объявляет — const size_t first_index = out_index * 2;
539       Объявляет — const size_t second_index = first_index + 1;
540       Объявляет — const SimdVector squared_1 = SIMD_MULTIPLY(input_vector[first_index], input_vector[first_index]);
542       Объявляет — const SimdVector squared_2 = SIMD_MULTIPLY(input_vector[second_index], input_vector[second_index]);
544       Объявляет — const SimdVector unshuffled_1 = _mm_shuffle_ps(squared_1, squared_2, _MM_SHUFFLE(2, 0, 2, 0));
546       Объявляет — const SimdVector unshuffled_2 = _mm_shuffle_ps(squared_1, squared_2, _MM_SHUFFLE(3, 1, 3, 1));
548       Записывает в output_vector[out_index] значение SIMD_ADD(unshuffled_1, unshuffled_2)
549       Записывает в output_vector[out_index] значение SIMD_SQRT(output_vector[out_index])
551   Иначе
551     Если (input_aligned)
552       Цикл — for (size_t out_index = 0; out_index < num_chunks; ++out_index)
553         Объявляет — const size_t first_index = out_index * 2;
554         Объявляет — const size_t second_index = first_index + 1;
555         Объявляет — const SimdVector squared_1 = SIMD_MULTIPLY(input_vector[first_index], input_vector[first_index]);
557         Объявляет — const SimdVector squared_2 = SIMD_MULTIPLY(input_vector[second_index], input_vector[second_index]);
559         Объявляет — const SimdVector unshuffled_1 = _mm_shuffle_ps(squared_1, squared_2, _MM_SHUFFLE(2, 0, 2, 0));
561         Объявляет — const SimdVector unshuffled_2 = _mm_shuffle_ps(squared_1, squared_2, _MM_SHUFFLE(3, 1, 3, 1));
563         Объявляет — SimdVector output_temp = SIMD_ADD(unshuffled_1, unshuffled_2);
564         Записывает в output_vector[out_index] значение SIMD_SQRT(output_temp)
565         Вызывает _mm_storeu_ps(&output[out_index * SIMD_LENGTH], output_temp)
567     Иначе
567       Если (output_aligned)
568         Цикл — for (size_t out_index = 0; out_index < num_chunks; ++out_index)
569           Объявляет — const size_t first_index = out_index * 2;
570           Объявляет — const size_t second_index = first_index + 1;
571           Объявляет — const SimdVector first_temp = _mm_loadu_ps(&input[first_index * SIMD_LENGTH]);
573           Объявляет — const SimdVector second_temp = _mm_loadu_ps(&input[second_index * SIMD_LENGTH]);
575           Объявляет — const SimdVector squared_1 = SIMD_MULTIPLY(first_temp, first_temp);
576           Объявляет — const SimdVector squared_2 = SIMD_MULTIPLY(second_temp, second_temp);
577           Объявляет — const SimdVector unshuffled_1 = _mm_shuffle_ps(squared_1, squared_2, _MM_SHUFFLE(2, 0, 2, 0));
579           Объявляет — const SimdVector unshuffled_2 = _mm_shuffle_ps(squared_1, squared_2, _MM_SHUFFLE(3, 1, 3, 1));
581           Записывает в output_vector[out_index] значение SIMD_ADD(unshuffled_1, unshuffled_2)
582           Записывает в output_vector[out_index] значение SIMD_SQRT(output_vector[out_index])
584       Иначе
585         Цикл — for (size_t out_index = 0; out_index < num_chunks; ++out_index)
586           Объявляет — const size_t first_index = out_index * 2;
587           Объявляет — const size_t second_index = first_index + 1;
588           Объявляет — const SimdVector first_temp = _mm_loadu_ps(&input[first_index * SIMD_LENGTH]);
590           Объявляет — const SimdVector second_temp = _mm_loadu_ps(&input[second_index * SIMD_LENGTH]);
592           Объявляет — const SimdVector squared_1 = SIMD_MULTIPLY(first_temp, first_temp);
593           Объявляет — const SimdVector squared_2 = SIMD_MULTIPLY(second_temp, second_temp);
594           Объявляет — const SimdVector unshuffled_1 = _mm_shuffle_ps(squared_1, squared_2, _MM_SHUFFLE(2, 0, 2, 0));
596           Объявляет — const SimdVector unshuffled_2 = _mm_shuffle_ps(squared_1, squared_2, _MM_SHUFFLE(3, 1, 3, 1));
598           Объявляет — SimdVector output_temp = SIMD_ADD(unshuffled_1, unshuffled_2);
599           Записывает в output_temp значение SIMD_SQRT(output_temp)
600           Вызывает _mm_storeu_ps(&output[out_index * SIMD_LENGTH], output_temp)
603   Ветка препроцессора — #elif defined SIMD_NEON
604     Если (input_aligned && output_aligned)
605       Цикл — for (size_t out_index = 0; out_index < num_chunks; ++out_index)
606         Объявляет — const size_t first_index = out_index * 2;
607         Объявляет — const size_t second_index = first_index + 1;
608         Объявляет — const SimdVector squared_1 = SIMD_MULTIPLY(input_vector[first_index], input_vector[first_index]);
610         Объявляет — const SimdVector squared_2 = SIMD_MULTIPLY(input_vector[second_index], input_vector[second_index]);
612         Объявляет — const float32x4x2_t unshuffled = vuzpq_f32(squared_1, squared_2);
613         Записывает в output_vector[out_index] значение SIMD_ADD(unshuffled.val[0], unshuffled.val[1])
614         Записывает в output_vector[out_index] значение SIMD_SQRT(output_vector[out_index])
616     Иначе
616       Если (input_aligned)
617         Цикл — for (size_t out_index = 0; out_index < num_chunks; ++out_index)
618           Объявляет — const size_t first_index = out_index * 2;
619           Объявляет — const size_t second_index = first_index + 1;
620           Объявляет — const SimdVector squared_1 = SIMD_MULTIPLY(input_vector[first_index], input_vector[first_index]);
622           Объявляет — const SimdVector squared_2 = SIMD_MULTIPLY(input_vector[second_index], input_vector[second_index]);
624           Объявляет — const float32x4x2_t unshuffled = vuzpq_f32(squared_1, squared_2);
625           Объявляет — SimdVector output_temp = SIMD_ADD(unshuffled.val[0], unshuffled.val[1]);
626           Записывает в output_temp значение SIMD_SQRT(output_temp)
627           Вызывает vst1q_f32(&output[out_index * SIMD_LENGTH], output_temp)
629       Иначе
629         Если (output_aligned)
630           Цикл — for (size_t out_index = 0; out_index < num_chunks; ++out_index)
631             Объявляет — const size_t first_index = out_index * 2;
632             Объявляет — const size_t second_index = first_index + 1;
633             Объявляет — const SimdVector first_temp = vld1q_f32(&input[first_index * SIMD_LENGTH]);
635             Объявляет — const SimdVector second_temp = vld1q_f32(&input[second_index * SIMD_LENGTH]);
637             Объявляет — const SimdVector squared_1 = SIMD_MULTIPLY(first_temp, first_temp);
638             Объявляет — const SimdVector squared_2 = SIMD_MULTIPLY(second_temp, second_temp);
639             Объявляет — const float32x4x2_t unshuffled = vuzpq_f32(squared_1, squared_2);
640             Записывает в output_vector[out_index] значение SIMD_ADD(unshuffled.val[0], unshuffled.val[1])
641             Записывает в output_vector[out_index] значение SIMD_SQRT(output_vector[out_index])
643         Иначе
644           Цикл — for (size_t out_index = 0; out_index < num_chunks; ++out_index)
645             Объявляет — const size_t first_index = out_index * 2;
646             Объявляет — const size_t second_index = first_index + 1;
647             Объявляет — const SimdVector first_temp = vld1q_f32(&input[first_index * SIMD_LENGTH]);
649             Объявляет — const SimdVector second_temp = vld1q_f32(&input[second_index * SIMD_LENGTH]);
651             Объявляет — const SimdVector squared_1 = SIMD_MULTIPLY(first_temp, first_temp);
652             Объявляет — const SimdVector squared_2 = SIMD_MULTIPLY(second_temp, second_temp);
653             Объявляет — const float32x4x2_t unshuffled = vuzpq_f32(squared_1, squared_2);
654             Объявляет — SimdVector output_temp = SIMD_ADD(unshuffled.val[0], unshuffled.val[1]);
655             Записывает в output_temp значение SIMD_SQRT(output_temp)
656             Вызывает vst1q_f32(&output[out_index * SIMD_LENGTH], output_temp)
662 Объявляет — const size_t leftover_samples = GetLeftoverSamples(length);
663 Вызывает DCHECK_GE(length, leftover_samples)
664 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
665   Объявляет — const size_t real_index = i * 2;
666   Объявляет — const size_t imag_index = real_index + 1;
667   Объявляет — const float squared_sum = (input[real_index] * input[real_index]) + (input[imag_index] * input[imag_index]);
669   Записывает в output[i] значение 1.0f / FastReciprocalSqrt(squared_sum)
```

<a id="sym-726053"></a>

## vraudio::ComplexInterleavedFormatFromMagnitudeAndSinCosPhase

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 673 · function

```
void vraudio::ComplexInterleavedFormatFromMagnitudeAndSinCosPhase(size_t length,const float * magnitude,const float * cos_phase,const float * sin_phase,float * complex_interleaved_format_output)
```

AST · строки 673–709

```
676 Объявляет — size_t leftover_samples = 0;
677 Ветка препроцессора — #ifdef SIMD_NEON
678   Если (IsAligned(complex_interleaved_format_output) && IsAligned(cos_phase) && IsAligned(sin_phase) && IsAligned(magnitude))
680     Объявляет — const SimdVector* cos_vec = reinterpret_cast<const SimdVector*>(cos_phase);
681     Объявляет — const SimdVector* sin_vec = reinterpret_cast<const SimdVector*>(sin_phase);
682     Объявляет — const SimdVector* magnitude_vec = reinterpret_cast<const SimdVector*>(magnitude);
685     Объявляет — const size_t num_chunks = GetNumChunks(length);
686     Объявляет — float32x4x2_t interleaved_pair;
688     Объявляет — SimdVector* interleaved_vec = reinterpret_cast<SimdVector*>(complex_interleaved_format_output);
690     Цикл — for (size_t i = 0, j = 0; j < num_chunks; ++i, j += 2)
691       Записывает в interleaved_pair значение vzipq_f32(cos_vec[i], sin_vec[i])
692       Записывает в interleaved_vec[j] значение SIMD_MULTIPLY(interleaved_pair.val[0], magnitude_vec[i])
694       Записывает в interleaved_vec[j + 1] значение SIMD_MULTIPLY(interleaved_pair.val[1], magnitude_vec[i])
698     Записывает в leftover_samples значение GetLeftoverSamples(length)
701 Вызывает DCHECK_EQ(leftover_samples % 2U, 0U)
702 Цикл — for (size_t i = leftover_samples, j = leftover_samples / 2; i < length; i += 2, ++j)
704   Объявляет — const size_t imaginary_offset = i + 1;
705   Записывает в complex_interleaved_format_output[i] значение magnitude[j] * cos_phase[j]
706   Записывает в complex_interleaved_format_output[imaginary_offset] значение magnitude[j] * sin_phase[j]
```

<a id="sym-726054"></a>

## vraudio::StereoFromMonoSimd

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 711 · function

```
void vraudio::StereoFromMonoSimd(size_t length,const float * mono,float * left,float * right)
```

AST · строки 711–715

```
713 Вызывает ScalarMultiply(length, kInverseSqrtTwo, mono, left)
714 Вызывает std::copy_n(left, length, right)
```

<a id="sym-726055"></a>

## vraudio::MonoFromStereoSimd

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 717 · function

```
void vraudio::MonoFromStereoSimd(size_t length,const float * left,const float * right,float * mono)
```

AST · строки 717–771

```
719 Вызывает DCHECK(left)
720 Вызывает DCHECK(right)
721 Вызывает DCHECK(mono)
723 Объявляет — const SimdVector* left_vector = reinterpret_cast<const SimdVector*>(left);
724 Объявляет — const SimdVector* right_vector = reinterpret_cast<const SimdVector*>(right);
725 Объявляет — SimdVector* mono_vector = reinterpret_cast<SimdVector*>(mono);
727 Объявляет — const SimdVector inv_root_two_vec = SIMD_LOAD_ONE_FLOAT(kInverseSqrtTwo);
728 Ветка препроцессора — #ifdef SIMD_SSE
729   Объявляет — const size_t num_chunks = GetNumChunks(length);
730   Объявляет — const bool inputs_aligned = IsAligned(left) && IsAligned(right);
731   Объявляет — const bool mono_aligned = IsAligned(mono);
732   Если (inputs_aligned && mono_aligned)
733     Цикл — for (size_t i = 0; i < num_chunks; ++i)
734       Записывает в mono_vector[i] значение SIMD_MULTIPLY(inv_root_two_vec, SIMD_ADD(left_vector[i], right_vector[i]))
737   Иначе
737     Если (inputs_aligned)
738       Цикл — for (size_t i = 0; i < num_chunks; ++i)
739         Объявляет — const SimdVector mono_temp = SIMD_MULTIPLY( inv_root_two_vec, SIMD_ADD(left_vector[i], right_vector[i]));
741         Вызывает _mm_storeu_ps(&mono[i * SIMD_LENGTH], mono_temp)
743     Иначе
743       Если (mono_aligned)
744         Цикл — for (size_t i = 0; i < num_chunks; ++i)
745           Объявляет — const SimdVector left_temp = _mm_loadu_ps(&left[i * SIMD_LENGTH]);
746           Объявляет — const SimdVector right_temp = _mm_loadu_ps(&right[i * SIMD_LENGTH]);
747           Записывает в mono_vector[i] значение SIMD_MULTIPLY(inv_root_two_vec, SIMD_ADD(left_temp, right_temp))
750       Иначе
751         Цикл — for (size_t i = 0; i < num_chunks; ++i)
752           Объявляет — const SimdVector left_temp = _mm_loadu_ps(&left[i * SIMD_LENGTH]);
753           Объявляет — const SimdVector right_temp = _mm_loadu_ps(&right[i * SIMD_LENGTH]);
754           Объявляет — const SimdVector mono_temp = SIMD_MULTIPLY(inv_root_two_vec, SIMD_ADD(left_temp, right_temp));
756           Вызывает _mm_storeu_ps(&mono[i * SIMD_LENGTH], mono_temp)
759   Ветка препроцессора — #else
760     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
761       Записывает в mono_vector[i] значение SIMD_MULTIPLY(inv_root_two_vec, SIMD_ADD(left_vector[i], right_vector[i]))
765 Объявляет — const size_t leftover_samples = GetLeftoverSamples(length);
767 Вызывает DCHECK_GE(length, leftover_samples)
768 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
769   Записывает в mono[i] значение kInverseSqrtTwo * (left[i] + right[i])
```

<a id="sym-726056"></a>

## vraudio::Int16FromFloat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 775 · function

```
void vraudio::Int16FromFloat(size_t length,const float * input,int16_t * output)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef SIMD_NEON
```

AST · строки 775–805

```
776 Вызывает DCHECK(input)
777 Вызывает DCHECK(output)
780 Объявляет — const SimdVector* input_vector = reinterpret_cast<const SimdVector*>(input);
781 Объявляет — int16x4_t* output_vector = reinterpret_cast<int16x4_t*>(output);
785 Объявляет — int32x4_t temporary_wide_vector;
786 Объявляет — SimdVector temporary_float_vector;
788 Объявляет — const SimdVector scaling_vector = SIMD_LOAD_ONE_FLOAT(kInt16FromFloat);
790 Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
791   Записывает в temporary_float_vector значение SIMD_MULTIPLY(scaling_vector, input_vector[i])
792   Записывает в temporary_wide_vector значение vcvtq_s32_f32(temporary_float_vector)
793   Записывает в output_vector[i] значение vqmovn_s32(temporary_wide_vector)
797 Объявляет — const size_t leftover_samples = GetLeftoverSamples(length);
798 Вызывает DCHECK_GE(length, leftover_samples)
799 Объявляет — float temp_float;
800 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
801   Записывает в temp_float значение input[i] * kInt16FromFloat
802   Записывает в temp_float значение std::min(kInt16Max, std::max(kInt16Min, temp_float))
803   Записывает в output[i] значение static_cast<int16_t>(temp_float)
```

<a id="sym-726057"></a>

## vraudio::FloatFromInt16

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 807 · function

```
void vraudio::FloatFromInt16(size_t length,const int16_t * input,float * output)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef SIMD_NEON
```

AST · строки 807–852

```
808 Вызывает DCHECK(input)
809 Вызывает DCHECK(output)
811 Объявляет — size_t leftover_samples = length;
812 Объявляет — const bool input_aligned = IsAligned(input);
813 Объявляет — const bool output_aligned = IsAligned(output);
814 Если (input_aligned || output_aligned)
815   Объявляет — const int16x4_t* input_vector = reinterpret_cast<const int16x4_t*>(input);
816   Объявляет — SimdVector* output_vector = reinterpret_cast<SimdVector*>(output);
818   Объявляет — int16x4_t temporary_narrow_vector;
819   Объявляет — SimdVector temporary_float_vector;
820   Объявляет — int32x4_t temporary_wide_vector;
821   Объявляет — const SimdVector scaling_vector = SIMD_LOAD_ONE_FLOAT(kFloatFromInt16);
823   Если (input_aligned && output_aligned)
824     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
825       Записывает в temporary_wide_vector значение vmovl_s16(input_vector[i])
826       Записывает в output_vector[i] значение vcvtq_f32_s32(temporary_wide_vector)
827       Записывает в output_vector[i] значение SIMD_MULTIPLY(scaling_vector, output_vector[i])
829   Иначе
829     Если (input_aligned)
830       Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
831         Записывает в temporary_wide_vector значение vmovl_s16(input_vector[i])
832         Записывает в temporary_float_vector значение vcvtq_f32_s32(temporary_wide_vector)
833         Записывает в temporary_float_vector значение SIMD_MULTIPLY(scaling_vector, temporary_float_vector)
835         Вызывает vst1q_f32(&output[i * SIMD_LENGTH], temporary_float_vector)
837     Иначе
838       Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
839         Записывает в temporary_narrow_vector значение vld1_s16(&input[i * SIMD_LENGTH])
840         Записывает в temporary_wide_vector значение vmovl_s16(temporary_narrow_vector)
841         Записывает в output_vector[i] значение vcvtq_f32_s32(temporary_wide_vector)
842         Записывает в output_vector[i] значение SIMD_MULTIPLY(scaling_vector, output_vector[i])
845   Записывает в leftover_samples значение GetLeftoverSamples(length)
849 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
850   Записывает в output[i] значение static_cast<float>(input[i]) * kFloatFromInt16
```

<a id="sym-726058"></a>

## vraudio::Int16FromFloat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 856 · function

```
void vraudio::Int16FromFloat(size_t length,const float * input,int16_t * output)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef SIMD_NEON → #elif (defined SIMD_SSE && !defined(_MSC_VER))
```

AST · строки 856–902

```
857 Вызывает DCHECK(input)
858 Вызывает DCHECK(output)
860 Объявляет — size_t leftover_samples = length;
861 Объявляет — const bool input_aligned = IsAligned(input);
862 Объявляет — const bool output_aligned = IsAligned(output);
863 Если (output_aligned)
864   Объявляет — const SimdVector* input_vector = reinterpret_cast<const SimdVector*>(input);
865   Объявляет — __m64* output_vector = reinterpret_cast<__m64*>(output);
867   Объявляет — const SimdVector scaling_vector = SIMD_LOAD_ONE_FLOAT(kInt16FromFloat);
868   Объявляет — const SimdVector min_vector = SIMD_LOAD_ONE_FLOAT(kInt16Min);
869   Объявляет — const SimdVector max_vector = SIMD_LOAD_ONE_FLOAT(kInt16Max);
871   Объявляет — SimdVector temporary_float_vector;
873   Если (input_aligned)
874     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
875       Записывает в temporary_float_vector значение SIMD_MULTIPLY(scaling_vector, input_vector[i])
876       Записывает в temporary_float_vector значение _mm_max_ps(temporary_float_vector, min_vector)
877       Записывает в temporary_float_vector значение _mm_min_ps(temporary_float_vector, max_vector)
878       Записывает в output_vector[i] значение _mm_cvtps_pi16(temporary_float_vector)
880   Иначе
881     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
882       Записывает в temporary_float_vector значение _mm_loadu_ps(&input[i * SIMD_LENGTH])
883       Записывает в temporary_float_vector значение SIMD_MULTIPLY(scaling_vector, temporary_float_vector)
885       Записывает в temporary_float_vector значение _mm_max_ps(temporary_float_vector, min_vector)
886       Записывает в temporary_float_vector значение _mm_min_ps(temporary_float_vector, max_vector)
887       Записывает в output_vector[i] значение _mm_cvtps_pi16(temporary_float_vector)
892   Записывает в leftover_samples значение GetLeftoverSamples(length)
896 Объявляет — float temp_float;
897 Цикл — for (size_t i = length - GetLeftoverSamples(length); i < length; ++i)
898   Записывает в temp_float значение input[i] * kInt16FromFloat
899   Записывает в temp_float значение std::min(kInt16Max, std::max(kInt16Min, temp_float))
900   Записывает в output[i] значение static_cast<int16_t>(temp_float)
```

<a id="sym-726059"></a>

## vraudio::FloatFromInt16

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 904 · function

```
void vraudio::FloatFromInt16(size_t length,const int16_t * input,float * output)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef SIMD_NEON → #elif (defined SIMD_SSE && !defined(_MSC_VER))
```

AST · строки 904–940

```
905 Вызывает DCHECK(input)
906 Вызывает DCHECK(output)
908 Объявляет — size_t leftover_samples = length;
909 Объявляет — const bool input_aligned = IsAligned(input);
910 Объявляет — const bool output_aligned = IsAligned(output);
911 Если (input_aligned)
912   Объявляет — SimdVector* output_vector = reinterpret_cast<SimdVector*>(output);
913   Объявляет — const __m64* input_vector = reinterpret_cast<const __m64*>(input);
915   Объявляет — const SimdVector scaling_vector = SIMD_LOAD_ONE_FLOAT(kFloatFromInt16);
917   Если (output_aligned)
918     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
919       Записывает в output_vector[i] значение _mm_cvtpi16_ps(input_vector[i])
920       Записывает в output_vector[i] значение SIMD_MULTIPLY(scaling_vector, output_vector[i])
922   Иначе
923     Объявляет — SimdVector temporary_float_vector;
924     Цикл — for (size_t i = 0; i < GetNumChunks(length); ++i)
925       Записывает в temporary_float_vector значение _mm_cvtpi16_ps(input_vector[i])
926       Записывает в temporary_float_vector значение SIMD_MULTIPLY(scaling_vector, temporary_float_vector)
928       Вызывает _mm_storeu_ps(&output[i * SIMD_LENGTH], temporary_float_vector)
933   Записывает в leftover_samples значение GetLeftoverSamples(length)
937 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
938   Записывает в output[i] значение static_cast<float>(input[i]) * kFloatFromInt16
```

<a id="sym-726060"></a>

## vraudio::Int16FromFloat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 944 · function

```
void vraudio::Int16FromFloat(size_t length,const float * input,int16_t * output)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef SIMD_NEON → #elif (defined SIMD_SSE && !defined(_MSC_VER)) → #else // SIMD disabled or Windows build.
```

AST · строки 944–954

```
945 Вызывает DCHECK(input)
946 Вызывает DCHECK(output)
948 Объявляет — float temp_float;
949 Цикл — for (size_t i = 0; i < length; ++i)
950   Записывает в temp_float значение input[i] * kInt16FromFloat
951   Записывает в temp_float значение std::min(kInt16Max, std::max(kInt16Min, temp_float))
952   Записывает в output[i] значение static_cast<int16_t>(temp_float)
```

<a id="sym-726061"></a>

## vraudio::FloatFromInt16

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 956 · function

```
void vraudio::FloatFromInt16(size_t length,const int16_t * input,float * output)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef SIMD_NEON → #elif (defined SIMD_SSE && !defined(_MSC_VER)) → #else // SIMD disabled or Windows build.
```

AST · строки 956–963

```
957 Вызывает DCHECK(input)
958 Вызывает DCHECK(output)
960 Цикл — for (size_t i = 0; i < length; ++i)
961   Записывает в output[i] значение static_cast<float>(input[i]) * kFloatFromInt16
```

<a id="sym-726062"></a>

## vraudio::InterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 967 · function

```
void vraudio::InterleaveStereo(size_t length,const int16_t * channel_0,const int16_t * channel_1,int16_t * interleaved_buffer)
```

AST · строки 967–1001

```
969 Вызывает DCHECK(interleaved_buffer)
970 Вызывает DCHECK(channel_0)
971 Вызывает DCHECK(channel_1)
973 Объявляет — size_t leftover_samples = length;
974 Ветка препроцессора — #ifdef SIMD_NEON
975   Если (IsAligned(interleaved_buffer) && IsAligned(channel_0) && IsAligned(channel_1))
977     Объявляет — const int16x8_t* channel_0_vec = reinterpret_cast<const int16x8_t*>(channel_0);
979     Объявляет — const int16x8_t* channel_1_vec = reinterpret_cast<const int16x8_t*>(channel_1);
982     Объявляет — const size_t num_chunks = length / kSixteenBitSimdLength;
983     Объявляет — int16x8x2_t interleaved_pair;
985     Объявляет — int16x8_t* interleaved_vec = reinterpret_cast<int16x8_t*>(interleaved_buffer);
987     Цикл — for (size_t i = 0, j = 0; i < num_chunks; ++i, j += 2)
988       Записывает в interleaved_pair значение vzipq_s16(channel_0_vec[i], channel_1_vec[i])
989       Записывает в interleaved_vec[j] значение interleaved_pair.val[0]
990       Записывает в interleaved_vec[j + 1] значение interleaved_pair.val[1]
993     Записывает в leftover_samples значение length % kSixteenBitSimdLength
996 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
997   Объявляет — const size_t interleaved_index = kNumStereoChannels * i;
998   Записывает в interleaved_buffer[interleaved_index] значение channel_0[i]
999   Записывает в interleaved_buffer[interleaved_index + 1] значение channel_1[i]
```

<a id="sym-726063"></a>

## vraudio::InterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 1003 · function

```
void vraudio::InterleaveStereo(size_t length,const float * channel_0,const float * channel_1,float * interleaved_buffer)
```

AST · строки 1003–1037

```
1005 Вызывает DCHECK(interleaved_buffer)
1006 Вызывает DCHECK(channel_0)
1007 Вызывает DCHECK(channel_1)
1009 Объявляет — size_t leftover_samples = length;
1010 Ветка препроцессора — #ifdef SIMD_NEON
1011   Если (IsAligned(interleaved_buffer) && IsAligned(channel_0) && IsAligned(channel_1))
1013     Объявляет — const SimdVector* channel_0_vec = reinterpret_cast<const SimdVector*>(channel_0);
1015     Объявляет — const SimdVector* channel_1_vec = reinterpret_cast<const SimdVector*>(channel_1);
1018     Объявляет — const size_t num_chunks = GetNumChunks(length);
1019     Объявляет — float32x4x2_t interleaved_pair;
1021     Объявляет — SimdVector* interleaved_vec = reinterpret_cast<SimdVector*>(interleaved_buffer);
1023     Цикл — for (size_t i = 0, j = 0; i < num_chunks; ++i, j += 2)
1024       Записывает в interleaved_pair значение vzipq_f32(channel_0_vec[i], channel_1_vec[i])
1025       Записывает в interleaved_vec[j] значение interleaved_pair.val[0]
1026       Записывает в interleaved_vec[j + 1] значение interleaved_pair.val[1]
1029     Записывает в leftover_samples значение GetLeftoverSamples(length)
1032 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
1033   Объявляет — const size_t interleaved_index = kNumStereoChannels * i;
1034   Записывает в interleaved_buffer[interleaved_index] значение channel_0[i]
1035   Записывает в interleaved_buffer[interleaved_index + 1] значение channel_1[i]
```

<a id="sym-726064"></a>

## vraudio::InterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 1039 · function

```
void vraudio::InterleaveStereo(size_t length,const float * channel_0,const float * channel_1,int16_t * interleaved_buffer)
```

AST · строки 1039–1092

```
1041 Вызывает DCHECK(interleaved_buffer)
1042 Вызывает DCHECK(channel_0)
1043 Вызывает DCHECK(channel_1)
1045 Объявляет — size_t leftover_samples = length;
1046 Ветка препроцессора — #ifdef SIMD_NEON
1047   Если (IsAligned(interleaved_buffer) && IsAligned(channel_0) && IsAligned(channel_1))
1049     Объявляет — const SimdVector* channel_0_vec = reinterpret_cast<const SimdVector*>(channel_0);
1051     Объявляет — const SimdVector* channel_1_vec = reinterpret_cast<const SimdVector*>(channel_1);
1054     Объявляет — const size_t num_chunks = GetNumChunks(length);
1055     Объявляет — float32x4x2_t interleaved_pair;
1056     Объявляет — int32x4_t temporary_wide_vector;
1058     Объявляет — const SimdVector scaling_vector = SIMD_LOAD_ONE_FLOAT(kInt16FromFloat);
1059     Объявляет — const SimdVector min_vector = SIMD_LOAD_ONE_FLOAT(kInt16Min);
1060     Объявляет — const SimdVector max_vector = SIMD_LOAD_ONE_FLOAT(kInt16Max);
1062     Объявляет — int16x4_t* interleaved_vec = reinterpret_cast<int16x4_t*>(interleaved_buffer);
1064     Цикл — for (size_t i = 0; i < num_chunks; ++i)
1065       Объявляет — const size_t interleaved_index = kNumStereoChannels * i;
1066       Записывает в interleaved_pair значение vzipq_f32(channel_0_vec[i], channel_1_vec[i])
1067       Записывает в interleaved_pair.val[0] значение SIMD_MULTIPLY(scaling_vector, interleaved_pair.val[0])
1069       Записывает в interleaved_pair.val[0] значение vmaxq_f32(interleaved_pair.val[0], min_vector)
1070       Записывает в interleaved_pair.val[0] значение vminq_f32(interleaved_pair.val[0], max_vector)
1071       Записывает в temporary_wide_vector значение vcvtq_s32_f32(interleaved_pair.val[0])
1072       Записывает в interleaved_vec[interleaved_index] значение vqmovn_s32(temporary_wide_vector)
1073       Записывает в interleaved_pair.val[1] значение SIMD_MULTIPLY(scaling_vector, interleaved_pair.val[1])
1075       Записывает в interleaved_pair.val[1] значение vmaxq_f32(interleaved_pair.val[1], min_vector)
1076       Записывает в interleaved_pair.val[1] значение vminq_f32(interleaved_pair.val[1], max_vector)
1077       Записывает в temporary_wide_vector значение vcvtq_s32_f32(interleaved_pair.val[1])
1078       Записывает в interleaved_vec[interleaved_index + 1] значение vqmovn_s32(temporary_wide_vector)
1082     Записывает в leftover_samples значение GetLeftoverSamples(length)
1085 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
1086   Объявляет — const size_t interleaved_index = kNumStereoChannels * i;
1087   Записывает в interleaved_buffer[interleaved_index] значение static_cast<int16_t>(std::max( kInt16Min, std::min(kInt16Max, kInt16FromFloat * channel_0[i])))
1089   Записывает в interleaved_buffer[interleaved_index + 1] значение static_cast<int16_t>(std::max( kInt16Min, std::min(kInt16Max, kInt16FromFloat * channel_1[i])))
```

<a id="sym-726065"></a>

## vraudio::DeinterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 1094 · function

```
void vraudio::DeinterleaveStereo(size_t length,const int16_t * interleaved_buffer,int16_t * channel_0,int16_t * channel_1)
```

AST · строки 1094–1125

```
1096 Вызывает DCHECK(interleaved_buffer)
1097 Вызывает DCHECK(channel_0)
1098 Вызывает DCHECK(channel_1)
1100 Объявляет — size_t leftover_samples = length;
1101 Ветка препроцессора — #ifdef SIMD_NEON
1102   Если (IsAligned(interleaved_buffer) && IsAligned(channel_0) && IsAligned(channel_1))
1104     Объявляет — const size_t num_chunks = length / kSixteenBitSimdLength;
1105     Записывает в leftover_samples значение length % kSixteenBitSimdLength
1106     Объявляет — int16x8_t* channel_0_vec = reinterpret_cast<int16x8_t*>(channel_0);
1107     Объявляет — int16x8_t* channel_1_vec = reinterpret_cast<int16x8_t*>(channel_1);
1108     Объявляет — int16x8x2_t deinterleaved_pair;
1109     Объявляет — const int16x8_t* interleaved_vec = reinterpret_cast<const int16x8_t*>(interleaved_buffer);
1111     Цикл — for (size_t chunk = 0; chunk < num_chunks; ++chunk)
1112       Объявляет — const size_t interleaved_index = chunk * kNumStereoChannels;
1113       Записывает в deinterleaved_pair значение vuzpq_s16(interleaved_vec[interleaved_index], interleaved_vec[interleaved_index + 1])
1115       Записывает в channel_0_vec[chunk] значение deinterleaved_pair.val[0]
1116       Записывает в channel_1_vec[chunk] значение deinterleaved_pair.val[1]
1120 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
1121   Объявляет — const size_t interleaved_index = kNumStereoChannels * i;
1122   Записывает в channel_0[i] значение interleaved_buffer[interleaved_index]
1123   Записывает в channel_1[i] значение interleaved_buffer[interleaved_index + 1]
```

<a id="sym-726066"></a>

## vraudio::DeinterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 1127 · function

```
void vraudio::DeinterleaveStereo(size_t length,const float * interleaved_buffer,float * channel_0,float * channel_1)
```

AST · строки 1127–1159

```
1129 Вызывает DCHECK(interleaved_buffer)
1130 Вызывает DCHECK(channel_0)
1131 Вызывает DCHECK(channel_1)
1133 Объявляет — size_t leftover_samples = length;
1134 Ветка препроцессора — #ifdef SIMD_NEON
1135   Если (IsAligned(interleaved_buffer) && IsAligned(channel_0) && IsAligned(channel_1))
1137     Объявляет — const size_t num_chunks = GetNumChunks(length);
1138     Записывает в leftover_samples значение GetLeftoverSamples(length)
1139     Объявляет — SimdVector* channel_0_vec = reinterpret_cast<SimdVector*>(channel_0);
1140     Объявляет — SimdVector* channel_1_vec = reinterpret_cast<SimdVector*>(channel_1);
1141     Объявляет — float32x4x2_t deinterleaved_pair;
1143     Объявляет — const SimdVector* interleaved_vec = reinterpret_cast<const SimdVector*>(interleaved_buffer);
1145     Цикл — for (size_t chunk = 0; chunk < num_chunks; ++chunk)
1146       Объявляет — const size_t interleaved_index = chunk * kNumStereoChannels;
1147       Записывает в deinterleaved_pair значение vuzpq_f32(interleaved_vec[interleaved_index], interleaved_vec[interleaved_index + 1])
1149       Записывает в channel_0_vec[chunk] значение deinterleaved_pair.val[0]
1150       Записывает в channel_1_vec[chunk] значение deinterleaved_pair.val[1]
1154 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
1155   Объявляет — const size_t interleaved_index = kNumStereoChannels * i;
1156   Записывает в channel_0[i] значение interleaved_buffer[interleaved_index]
1157   Записывает в channel_1[i] значение interleaved_buffer[interleaved_index + 1]
```

<a id="sym-726067"></a>

## vraudio::DeinterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 1161 · function

```
void vraudio::DeinterleaveStereo(size_t length,const int16_t * interleaved_buffer,float * channel_0,float * channel_1)
```

AST · строки 1161–1204

```
1163 Вызывает DCHECK(interleaved_buffer)
1164 Вызывает DCHECK(channel_0)
1165 Вызывает DCHECK(channel_1)
1167 Объявляет — size_t leftover_samples = length;
1168 Ветка препроцессора — #ifdef SIMD_NEON
1169   Если (IsAligned(interleaved_buffer) && IsAligned(channel_0) && IsAligned(channel_1))
1171     Объявляет — const size_t num_chunks = GetNumChunks(length);
1172     Записывает в leftover_samples значение GetLeftoverSamples(length)
1173     Объявляет — SimdVector* channel_0_vec = reinterpret_cast<SimdVector*>(channel_0);
1174     Объявляет — SimdVector* channel_1_vec = reinterpret_cast<SimdVector*>(channel_1);
1175     Объявляет — int16x4x2_t deinterleaved_pair;
1176     Объявляет — int32x4_t temporary_wide;
1177     Объявляет — const SimdVector scaling_vector = SIMD_LOAD_ONE_FLOAT(kFloatFromInt16);
1179     Объявляет — const int16x4_t* interleaved_vec = reinterpret_cast<const int16x4_t*>(interleaved_buffer);
1181     Цикл — for (size_t chunk = 0; chunk < num_chunks; ++chunk)
1182       Объявляет — const size_t interleaved_index = chunk * kNumStereoChannels;
1183       Записывает в deinterleaved_pair значение vuzp_s16(interleaved_vec[interleaved_index], interleaved_vec[interleaved_index + 1])
1185       Записывает в temporary_wide значение vmovl_s16(deinterleaved_pair.val[0])
1186       Записывает в channel_0_vec[chunk] значение vcvtq_f32_s32(temporary_wide)
1187       Записывает в channel_0_vec[chunk] значение SIMD_MULTIPLY(scaling_vector, channel_0_vec[chunk])
1189       Записывает в temporary_wide значение vmovl_s16(deinterleaved_pair.val[1])
1190       Записывает в channel_1_vec[chunk] значение vcvtq_f32_s32(temporary_wide)
1191       Записывает в channel_1_vec[chunk] значение SIMD_MULTIPLY(scaling_vector, channel_1_vec[chunk])
1196 Цикл — for (size_t i = length - leftover_samples; i < length; ++i)
1197   Объявляет — const size_t interleaved_index = kNumStereoChannels * i;
1198   Записывает в channel_0[i] значение static_cast<float>(interleaved_buffer[interleaved_index]) * kFloatFromInt16
1200   Записывает в channel_1[i] значение static_cast<float>(interleaved_buffer[interleaved_index + 1]) * kFloatFromInt16
```

<a id="sym-726068"></a>

## vraudio::InterleaveQuad

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 1206 · function

```
void vraudio::InterleaveQuad(size_t length,const int16_t * channel_0,const int16_t * channel_1,const int16_t * channel_2,const int16_t * channel_3,int16_t * workspace,int16_t * interleaved_buffer)
```

AST · строки 1206–1229

```
1210 Ветка препроцессора — #ifdef SIMD_NEON
1211   Вызывает DCHECK(IsAligned(workspace))
1212   Объявляет — const size_t double_length = length * 2;
1213   Объявляет — int16_t* workspace_half_point = workspace + FindNextAlignedArrayIndex(double_length, sizeof(int16_t), kMemoryAlignmentBytes);
1216   Вызывает InterleaveStereo(length, channel_0, channel_2, workspace)
1217   Вызывает InterleaveStereo(length, channel_1, channel_3, workspace_half_point)
1218   Вызывает InterleaveStereo(double_length, workspace, workspace_half_point, interleaved_buffer)
1220   Ветка препроцессора — #else
1221     Цикл — for (size_t i = 0; i < length; ++i)
1222       Объявляет — const size_t interleaved_index = kNumFirstOrderAmbisonicChannels * i;
1223       Записывает в interleaved_buffer[interleaved_index] значение channel_0[i]
1224       Записывает в interleaved_buffer[interleaved_index + 1] значение channel_1[i]
1225       Записывает в interleaved_buffer[interleaved_index + 2] значение channel_2[i]
1226       Записывает в interleaved_buffer[interleaved_index + 3] значение channel_3[i]
```

<a id="sym-726069"></a>

## vraudio::InterleaveQuad

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 1231 · function

```
void vraudio::InterleaveQuad(size_t length,const float * channel_0,const float * channel_1,const float * channel_2,const float * channel_3,float * workspace,float * interleaved_buffer)
```

AST · строки 1231–1255

```
1235 Ветка препроцессора — #ifdef SIMD_NEON
1236   Вызывает DCHECK(IsAligned(workspace))
1237   Объявляет — const size_t double_length = length * 2;
1238   Объявляет — float* workspace_half_point = workspace + FindNextAlignedArrayIndex(double_length, sizeof(float), kMemoryAlignmentBytes);
1241   Вызывает DCHECK(IsAligned(workspace_half_point))
1242   Вызывает InterleaveStereo(length, channel_0, channel_2, workspace)
1243   Вызывает InterleaveStereo(length, channel_1, channel_3, workspace_half_point)
1244   Вызывает InterleaveStereo(double_length, workspace, workspace_half_point, interleaved_buffer)
1246   Ветка препроцессора — #else
1247     Цикл — for (size_t i = 0; i < length; ++i)
1248       Объявляет — const size_t interleaved_index = kNumFirstOrderAmbisonicChannels * i;
1249       Записывает в interleaved_buffer[interleaved_index] значение channel_0[i]
1250       Записывает в interleaved_buffer[interleaved_index + 1] значение channel_1[i]
1251       Записывает в interleaved_buffer[interleaved_index + 2] значение channel_2[i]
1252       Записывает в interleaved_buffer[interleaved_index + 3] значение channel_3[i]
```

<a id="sym-726070"></a>

## vraudio::DeinterleaveQuad

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 1257 · function

```
void vraudio::DeinterleaveQuad(size_t length,const int16_t * interleaved_buffer,int16_t * workspace,int16_t * channel_0,int16_t * channel_1,int16_t * channel_2,int16_t * channel_3)
```

AST · строки 1257–1281

```
1261 Ветка препроцессора — #ifdef SIMD_NEON
1262   Вызывает DCHECK(IsAligned(workspace))
1263   Объявляет — const size_t double_length = length * 2;
1264   Объявляет — int16_t* workspace_half_point = workspace + FindNextAlignedArrayIndex(double_length, sizeof(int16_t), kMemoryAlignmentBytes);
1267   Вызывает DCHECK(IsAligned(workspace_half_point))
1268   Вызывает DeinterleaveStereo(double_length, interleaved_buffer, workspace, workspace_half_point)
1270   Вызывает DeinterleaveStereo(length, workspace, channel_0, channel_2)
1271   Вызывает DeinterleaveStereo(length, workspace_half_point, channel_1, channel_3)
1272   Ветка препроцессора — #else
1273     Цикл — for (size_t i = 0; i < length; ++i)
1274       Объявляет — const size_t interleaved_index = kNumFirstOrderAmbisonicChannels * i;
1275       Записывает в channel_0[i] значение interleaved_buffer[interleaved_index]
1276       Записывает в channel_1[i] значение interleaved_buffer[interleaved_index + 1]
1277       Записывает в channel_2[i] значение interleaved_buffer[interleaved_index + 2]
1278       Записывает в channel_3[i] значение interleaved_buffer[interleaved_index + 3]
```

<a id="sym-726071"></a>

## vraudio::DeinterleaveQuad

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.cc, строка 1283 · function

```
void vraudio::DeinterleaveQuad(size_t length,const float * interleaved_buffer,float * workspace,float * channel_0,float * channel_1,float * channel_2,float * channel_3)
```

AST · строки 1283–1306

```
1286 Ветка препроцессора — #ifdef SIMD_NEON
1287   Вызывает DCHECK(IsAligned(workspace))
1288   Объявляет — const size_t double_length = length * 2;
1289   Объявляет — float* workspace_half_point = workspace + FindNextAlignedArrayIndex(double_length, sizeof(float), kMemoryAlignmentBytes);
1292   Вызывает DCHECK(IsAligned(workspace_half_point))
1293   Вызывает DeinterleaveStereo(double_length, interleaved_buffer, workspace, workspace_half_point)
1295   Вызывает DeinterleaveStereo(length, workspace, channel_0, channel_2)
1296   Вызывает DeinterleaveStereo(length, workspace_half_point, channel_1, channel_3)
1297   Ветка препроцессора — #else
1298     Цикл — for (size_t i = 0; i < length; ++i)
1299       Объявляет — const size_t interleaved_index = kNumFirstOrderAmbisonicChannels * i;
1300       Записывает в channel_0[i] значение interleaved_buffer[interleaved_index]
1301       Записывает в channel_1[i] значение interleaved_buffer[interleaved_index + 1]
1302       Записывает в channel_2[i] значение interleaved_buffer[interleaved_index + 2]
1303       Записывает в channel_3[i] значение interleaved_buffer[interleaved_index + 3]
```

<a id="sym-726072"></a>

## vraudio::IsAligned

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 29 · prototype

```
bool vraudio::IsAligned(const float * pointer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726041)

Комментарий исходника

```
Checks if the pointer provided is correctly aligned for SIMD.

@param pointer Pointer to check.
@return True if the pointer is correctly aligned.
```

<a id="sym-726073"></a>

## vraudio::IsAligned

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 30 · prototype

```
bool vraudio::IsAligned(const int16_t * pointer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726042)

<a id="sym-726074"></a>

## vraudio::FindNextAlignedArrayIndex

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 40 · prototype

```
size_t vraudio::FindNextAlignedArrayIndex(size_t length,size_t type_size_bytes,size_t memory_alignment_bytes)
```

[Разбор связанной реализации](symbols-0727.md#sym-726043)

Комментарий исходника

```
Rounds a number of frames up to the next aligned memory address
based on |memory_alignment_bytes|. This allows for aligning offset pointers
into a single chunk of allocated memory.

@param length Number of samples before the desired offset pointer.
@param type_size_bytes Size of the type of each entry in the array.
@param memory_alignment_bytes Number of bytes to which an address is aligned.
@return Number of samples into the memory chunk to ensure aligned memory.
```

<a id="sym-726075"></a>

## vraudio::AddPointwise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 50 · prototype

```
void vraudio::AddPointwise(size_t length,const float * input_a,const float * input_b,float * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726044)

Комментарий исходника

```
Adds a float array |input_a| to another float array |input_b| and stores the
result in |output|.

@param length Number of floats.
@param input_a Pointer to the first float in input_a array.
@param input_b Pointer to the first float in input_b array.
@param output Pointer to the first float in output array.
```

<a id="sym-726076"></a>

## vraudio::SubtractPointwise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 59 · prototype

```
void vraudio::SubtractPointwise(size_t length,const float * input_a,const float * input_b,float * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726045)

Комментарий исходника

```
Subtracts a float array |input|, pointwise from another float array |output|.

@param length Number of floats.
@param input Pointer to the first float in input_a array.
@param output Pointer to the first float in input_b array.
@param output Pointer to the first float in output array.
```

<a id="sym-726077"></a>

## vraudio::MultiplyPointwise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 69 · prototype

```
void vraudio::MultiplyPointwise(size_t length,const float * input_a,const float * input_b,float * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726046)

Комментарий исходника

```
Pointwise multiplies a float array |input_a| with another float array
|input_b| and stores the result in |output|.

@param length Number of floats.
@param input Pointer to the first float in input_a array.
@param input Pointer to the first float in input_b array.
@param output Pointer to the first float in output array.
```

<a id="sym-726078"></a>

## vraudio::MultiplyAndAccumulatePointwise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 79 · prototype

```
void vraudio::MultiplyAndAccumulatePointwise(size_t length,const float * input_a,const float * input_b,float * accumulator)
```

[Разбор связанной реализации](symbols-0727.md#sym-726047)

Комментарий исходника

```
Pointwise multiplies a float array |input_a| with another float array
|input_b| and adds the result onto |accumulator|.

@param length Number of floats.
@param input_a Pointer to the first float in input_a array.
@param input_b Pointer to the first float in input_b array.
@param accumulator Pointer to the first float in accumulator array.
```

<a id="sym-726079"></a>

## vraudio::ScalarMultiply

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 88 · prototype

```
void vraudio::ScalarMultiply(size_t length,float gain,const float * input,float * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726048)

Комментарий исходника

```
Multiplies a float array |input| by a scalar |gain| over |length| samples.

@param length Number of floats.
@param gain Scalar value with which to multiply the input.
@param input Pointer to the first float in input array.
@param output Pointer to the first float in output array.
```

<a id="sym-726080"></a>

## vraudio::ScalarMultiplyAndAccumulate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 98 · prototype

```
void vraudio::ScalarMultiplyAndAccumulate(size_t length,float gain,const float * input,float * accumulator)
```

[Разбор связанной реализации](symbols-0727.md#sym-726049)

Комментарий исходника

```
Multiplies a float array |input| by a scalar |gain| over |length| samples and
adds the result onto |accumulator|.

@param length Number of floats.
@param gain Scalar value with which to multiply the input.
@param input Pointer to the first float in input array.
@param output Pointer to the first float in accumulator array.
```

<a id="sym-726081"></a>

## vraudio::ReciprocalSqrt

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 106 · prototype

```
void vraudio::ReciprocalSqrt(size_t length,const float * input,float * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726050)

Комментарий исходника

```
Calculates an approximmate reciprocal square root.

@param length Number of floats.
@param input Pointer to the first float in input array.
@param output Pointer to the first float in output array.
```

<a id="sym-726082"></a>

## vraudio::Sqrt

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 113 · prototype

```
void vraudio::Sqrt(size_t length,const float * input,float * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726051)

Комментарий исходника

```
Calculates an approximate square root.

@param length Number of floats.
@param input Pointer to the first float in input array.
@param output Pointer to the first float in output array.
```

<a id="sym-726083"></a>

## vraudio::ApproxComplexMagnitude

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 121 · prototype

```
void vraudio::ApproxComplexMagnitude(size_t length,const float * input,float * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726052)

Комментарий исходника

```
Calculates the approximate magnitudes of interleaved complex numbers.

@param length Number of complex numbers in the input array,
(i.e. half its length).
@param input Pointer to the first float in input array. Length: 2 * |length|.
@param output Pointer to the first float in output array, Length: |length|.
```

<a id="sym-726084"></a>

## vraudio::ComplexInterleavedFormatFromMagnitudeAndSinCosPhase

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 135 · prototype

```
void vraudio::ComplexInterleavedFormatFromMagnitudeAndSinCosPhase(size_t length,const float * magnitude,const float * cos_phase,const float * sin_phase,float * complex_interleaved_format_output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726053)

Комментарий исходника

```
Calculates the complex values in interleaved format (real, imaginary), from a
vector of magnitudes and of sines and cosines of phase.

@param length Number of total entries (real & imaginary) in the input array.
@param magnitude Pointer to the first float in the magnitude array, Length:
|length| /  2
@param cos_phase Pointer to the first float in the cosine phase array,
Length: |length| /  2
@param sin_phase Pointer to the first float in the sine phase array, Length:
|length| /  2
@param complex_interleaved_format_output Pointer to the first float in the
output array. Length: |length|.
```

<a id="sym-726085"></a>

## vraudio::StereoFromMonoSimd

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 146 · prototype

```
void vraudio::StereoFromMonoSimd(size_t length,const float * mono,float * left,float * right)
```

[Разбор связанной реализации](symbols-0727.md#sym-726054)

Комментарий исходника

```
Generates an identical left and right pair of stereo channels from a mono
input channel, where each channel is the mono channel times 1/sqrt(2).

@param length Number of floats.
@param mono Pointer to the first float in an input mono array.
@param left Pointer to the first float in the left output array.
@param right Pointer to the first float in the right output array.
```

<a id="sym-726086"></a>

## vraudio::MonoFromStereoSimd

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 156 · prototype

```
void vraudio::MonoFromStereoSimd(size_t length,const float * left,const float * right,float * mono)
```

[Разбор связанной реализации](symbols-0727.md#sym-726055)

Комментарий исходника

```
Generates a mono downmix from a pair of stereo channels, where the output is
equal to the sum of the two inputs times 1/sqrt(2).

@param length Number of floats.
@param left Pointer to the first float in the left input array.
@param right Pointer to the first float in the right input array.
@param mono Pointer to the first float in an output mono array.
```

<a id="sym-726087"></a>

## vraudio::Int16FromFloat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 164 · prototype

```
void vraudio::Int16FromFloat(size_t length,const float * input,int16_t * output)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0727.md#sym-726056) · [вариант 2](symbols-0727.md#sym-726058) · [вариант 3](symbols-0727.md#sym-726060)

Комментарий исходника

```
Converts an array of 32 bit float input to clamped 16 bit int output.

@param length Number of floats in the input array and int16_ts in the output.
@param input Float array.
@param output Int array.
```

<a id="sym-726088"></a>

## vraudio::FloatFromInt16

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 171 · prototype

```
void vraudio::FloatFromInt16(size_t length,const int16_t * input,float * output)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0727.md#sym-726057) · [вариант 2](symbols-0727.md#sym-726059) · [вариант 3](symbols-0727.md#sym-726061)

Комментарий исходника

```
Converts an array of 16 bit int input to 32 bit float output.

@param length Number of int16_ts in the input array and floats in the output.
@param input Int array.
@param output Float array.
```

<a id="sym-726089"></a>

## vraudio::InterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 180 · prototype

```
void vraudio::InterleaveStereo(size_t length,const int16_t * channel_0,const int16_t * channel_1,int16_t * interleaved_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726062)

Комментарий исходника

```
Interleaves a pair of mono buffers of int_16 data into a stereo buffer.

@param length Number of frames per mono channel. The interleaved buffer must
be twice this size.
@param channel_0 Input buffer of mono data for the first channel.
@param channel_1 Input buffer of mono data for the second channel.
@param interleaved_buffer Output buffer of stereo interleaved data.
```

<a id="sym-726090"></a>

## vraudio::InterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 190 · prototype

```
void vraudio::InterleaveStereo(size_t length,const float * channel_0,const float * channel_1,float * interleaved_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726063)

Комментарий исходника

```
Interleaves a pair of mono buffers of float data into a stereo buffer.

@param length Number of frames per mono channel. The interleaved buffer must
be twice this size.
@param channel_0 Input buffer of mono data for the first channel.
@param channel_1 Input buffer of mono data for the second channel.
@param interleaved_buffer Output buffer of stereo interleaved data.
```

<a id="sym-726091"></a>

## vraudio::InterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 201 · prototype

```
void vraudio::InterleaveStereo(size_t length,const float * channel_0,const float * channel_1,int16_t * interleaved_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726064)

Комментарий исходника

```
Interleaves a pair of mono buffers of float data into a stereo buffer of
int16_t data.

@param length Number of frames per mono channel. The interleaved buffer must
be twice this size.
@param channel_0 Input buffer of mono data for the first channel (float).
@param channel_1 Input buffer of mono data for the second channel (float).
@param interleaved_buffer Output buffer of stereo interleaved data (int16_t).
```

<a id="sym-726092"></a>

## vraudio::DeinterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 211 · prototype

```
void vraudio::DeinterleaveStereo(size_t length,const int16_t * interleaved_buffer,int16_t * channel_0,int16_t * channel_1)
```

[Разбор связанной реализации](symbols-0727.md#sym-726065)

Комментарий исходника

```
Deinterleaves a stereo buffer of int16_t data into a pair of mono buffers.

@param length Number of frames per mono channel. The interleaved buffer must
be twice this size.
@param interleaved_buffer Input buffer of stereo interleaved data.
@param channel_0 Output buffer of mono data for the first channel.
@param channel_1 Output buffer of mono data for the second channel.
```

<a id="sym-726093"></a>

## vraudio::DeinterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 221 · prototype

```
void vraudio::DeinterleaveStereo(size_t length,const float * interleaved_buffer,float * channel_0,float * channel_1)
```

[Разбор связанной реализации](symbols-0727.md#sym-726066)

Комментарий исходника

```
Deinterleaves a stereo buffer of float data into a pair of mono buffers.

@param length Number of frames per mono channel. The interleaved buffer must
be twice this size.
@param interleaved_buffer Input buffer of stereo interleaved data.
@param channel_0 Output buffer of mono data for the first channel.
@param channel_1 Output buffer of mono data for the second channel.
```

<a id="sym-726094"></a>

## vraudio::DeinterleaveStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 232 · prototype

```
void vraudio::DeinterleaveStereo(size_t length,const int16_t * interleaved_buffer,float * channel_0,float * channel_1)
```

[Разбор связанной реализации](symbols-0727.md#sym-726067)

Комментарий исходника

```
Deinterleaves a stereo buffer of int16_t data into a pair of mono float
buffers, performing the int16 to floating point conversion.

@param length Number of frames per mono channel. The interleaved buffer must
be twice this size.
@param interleaved_buffer Input buffer of stereo interleaved data (int16_t).
@param channel_0 Output buffer of mono data for the first channel (float).
@param channel_1 Output buffer of mono data for the second channel (float).
```

<a id="sym-726095"></a>

## vraudio::InterleaveQuad

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 245 · prototype

```
void vraudio::InterleaveQuad(size_t length,const int16_t * channel_0,const int16_t * channel_1,const int16_t * channel_2,const int16_t * channel_3,int16_t * workspace,int16_t * interleaved_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726068)

Комментарий исходника

```
Interleaves four mono buffers of int16_t data into a quad buffer.

@param length Number of frames per mono channel. The interleaved buffer must
be four times this size and the workspace must be five times this size.
@param channel_0 Input buffer of mono data for the first channel.
@param channel_1 Input buffer of mono data for the second channel.
@param channel_2 Input buffer of mono data for the third channel.
@param channel_3 Input buffer of mono data for the fourth channel.
@param workspace Aligned buffer of 5 * |length| samples in length.
@param interleaved_buffer Output buffer of quad interleaved data.
```

<a id="sym-726096"></a>

## vraudio::InterleaveQuad

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 260 · prototype

```
void vraudio::InterleaveQuad(size_t length,const float * channel_0,const float * channel_1,const float * channel_2,const float * channel_3,float * workspace,float * interleaved_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726069)

Комментарий исходника

```
Interleaves four mono buffers of float data into a quad buffer.

@param length Number of frames per mono channel. The interleaved buffer must
be four times this size and the workspace must be five times this size.
@param channel_0 Input buffer of mono data for the first channel.
@param channel_1 Input buffer of mono data for the second channel.
@param channel_2 Input buffer of mono data for the third channel.
@param channel_3 Input buffer of mono data for the fourth channel.
@param workspace Aligned buffer of 5 * |length| samples in length.
@param interleaved_buffer Output buffer of quad interleaved data.
```

<a id="sym-726097"></a>

## vraudio::DeinterleaveQuad

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 275 · prototype

```
void vraudio::DeinterleaveQuad(size_t length,const int16_t * interleaved_buffer,int16_t * workspace,int16_t * channel_0,int16_t * channel_1,int16_t * channel_2,int16_t * channel_3)
```

[Разбор связанной реализации](symbols-0727.md#sym-726070)

Комментарий исходника

```
Deinterleaves a quad buffer of int16_t data into four mono buffers.

@param length Number of frames per mono channel. The interleaved buffer must
be four times this size and the workspace must be five times this size.
@param interleaved_buffer Input buffer of quad interleaved data.
@param workspace Aligned buffer of 5 * |length| samples in length.
@param channel_0 Output buffer of mono data for the first channel.
@param channel_1 Output buffer of mono data for the second channel.
@param channel_2 Output buffer of mono data for the third channel.
@param channel_3 Output buffer of mono data for the fourth channel.
```

<a id="sym-726098"></a>

## vraudio::DeinterleaveQuad

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/simd_utils.h, строка 290 · prototype

```
void vraudio::DeinterleaveQuad(size_t length,const float * interleaved_buffer,float * workspace,float * channel_0,float * channel_1,float * channel_2,float * channel_3)
```

[Разбор связанной реализации](symbols-0727.md#sym-726071)

Комментарий исходника

```
Deinterleaves a quad buffer of float data into four mono buffers.

@param length Number of frames per mono channel. The interleaved buffer must
be four times this size and the workspace must be five times this size.
@param interleaved_buffer Input buffer of quad interleaved data.
@param workspace Aligned buffer of 5 * |length| samples in length.
@param channel_0 Output buffer of mono data for the first channel.
@param channel_1 Output buffer of mono data for the second channel.
@param channel_2 Output buffer of mono data for the third channel.
@param channel_3 Output buffer of mono data for the fourth channel.
```

<a id="sym-726099"></a>

## vraudio::SphericalAngle::SphericalAngle

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.cc, строка 25 · function

```
vraudio::SphericalAngle::SphericalAngle(float azimuth,float elevation)
```

AST · строки 25–26

```
26 Инициализирует — : azimuth_(azimuth), elevation_(elevation)
26 Пустое тело функции.
```

<a id="sym-726100"></a>

## vraudio::SphericalAngle::SphericalAngle

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.cc, строка 28 · function

```
vraudio::SphericalAngle::SphericalAngle()
```

AST · строки 28–28

```
28 Инициализирует — : SphericalAngle(0.0f, 0.0f)
28 Пустое тело функции.
```

<a id="sym-726101"></a>

## vraudio::SphericalAngle::SphericalAngle

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.cc, строка 30 · function

```
vraudio::SphericalAngle::SphericalAngle(const SphericalAngle & other)
```

AST · строки 30–31

```
31 Инициализирует — : azimuth_(other.azimuth_), elevation_(other.elevation_)
31 Пустое тело функции.
```

<a id="sym-726102"></a>

## vraudio::SphericalAngle::operator =

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.cc, строка 33 · function

```
SphericalAngle & vraudio::SphericalAngle::operator =(const SphericalAngle other)
```

Границы Ctags · строки 33–40

```
34 Если (&other == this)
35   Возвращает *this
37 Записывает в this->azimuth_ значение other.azimuth_
38 Записывает в this->elevation_ значение other.elevation_
39 Возвращает *this
```

<a id="sym-726103"></a>

## vraudio::SphericalAngle::FromWorldPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.cc, строка 42 · function

```
SphericalAngle vraudio::SphericalAngle::FromWorldPosition(const WorldPosition & world_position)
```

AST · строки 42–49

```
44 Возвращает SphericalAngle( std::atan2(-world_position[0], -world_position[2]), std::atan2(world_position[1], std::sqrt(world_position[0] * world_position[0] + world_position[2] * world_position[2])))
```

<a id="sym-726104"></a>

## vraudio::SphericalAngle::FromDegrees

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.cc, строка 51 · function

```
SphericalAngle vraudio::SphericalAngle::FromDegrees(float azimuth_degrees,float elevation_degrees)
```

Возвращает результат SphericalAngle с аргументами azimuth_degrees * kRadiansFromDegrees, elevation_degrees * kRadiansFromDegrees. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–55

```
53 Возвращает SphericalAngle(azimuth_degrees * kRadiansFromDegrees, elevation_degrees * kRadiansFromDegrees)
```

<a id="sym-726105"></a>

## vraudio::SphericalAngle::FlipAzimuth

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.cc, строка 57 · function

```
SphericalAngle vraudio::SphericalAngle::FlipAzimuth() const
```

Возвращает результат SphericalAngle с аргументами -azimuth_, elevation_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–59

```
58 Возвращает SphericalAngle(-azimuth_, elevation_)
```

<a id="sym-726106"></a>

## vraudio::SphericalAngle::GetWorldPositionOnUnitSphere

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.cc, строка 61 · function

```
WorldPosition vraudio::SphericalAngle::GetWorldPositionOnUnitSphere() const
```

AST · строки 61–65

```
62 Возвращает WorldPosition(-std::cos(elevation_) * std::sin(azimuth_), std::sin(elevation_), -std::cos(elevation_) * std::cos(azimuth_))
```

<a id="sym-726107"></a>

## vraudio::SphericalAngle::Rotate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.cc, строка 67 · function

```
SphericalAngle vraudio::SphericalAngle::Rotate(const WorldRotation & rotation) const
```

AST · строки 67–72

```
68 Объявляет — const WorldPosition original_world_position = GetWorldPositionOnUnitSphere();
69 Объявляет — const WorldPosition rotated_world_position = rotation * original_world_position;
71 Возвращает FromWorldPosition(rotated_world_position)
```

<a id="sym-726108"></a>

## vraudio::SphericalAngle::operator ==

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.cc, строка 74 · function

```
bool vraudio::SphericalAngle::operator ==(const SphericalAngle & other) const
```

AST · строки 74–76

```
75 Возвращает (azimuth_ == other.azimuth_) && (elevation_ == other.elevation_)
```

<a id="sym-726109"></a>

## vraudio::SphericalAngle::SphericalAngle

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 28 · prototype

```
vraudio::SphericalAngle::SphericalAngle(float azimuth,float elevation)
```

[Разбор связанной реализации](symbols-0727.md#sym-726099)

Комментарий исходника

```
Constructs a spherical angle with the given azimuth and elevation.
```

<a id="sym-726110"></a>

## vraudio::SphericalAngle::SphericalAngle

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 31 · prototype

```
vraudio::SphericalAngle::SphericalAngle()
```

[Разбор связанной реализации](symbols-0727.md#sym-726100)

Комментарий исходника

```
Constructs a default spherical angle (azimuth = 0, elevation = 0).
```

<a id="sym-726111"></a>

## vraudio::SphericalAngle::SphericalAngle

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 34 · prototype

```
vraudio::SphericalAngle::SphericalAngle(const SphericalAngle & other)
```

[Разбор связанной реализации](symbols-0727.md#sym-726101)

Комментарий исходника

```
Constructs a spherical angle from a given one.
```

<a id="sym-726112"></a>

## vraudio::SphericalAngle::operator =

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 36 · prototype

```
SphericalAngle & vraudio::SphericalAngle::operator =(const SphericalAngle other)
```

[Разбор связанной реализации](symbols-0727.md#sym-726102)

<a id="sym-726113"></a>

## vraudio::SphericalAngle::FromWorldPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 43 · prototype

```
SphericalAngle vraudio::SphericalAngle::FromWorldPosition(const WorldPosition & world_position)
```

[Разбор связанной реализации](symbols-0727.md#sym-726103)

Комментарий исходника

```
Returns a spherical angle representation of given |world_position| (World
Space).

@param world_position 3D position in world space.
@return Spherical angle that represents the |world_position|.
```

<a id="sym-726114"></a>

## vraudio::SphericalAngle::FromDegrees

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 46 · prototype

```
SphericalAngle vraudio::SphericalAngle::FromDegrees(float azimuth_degrees,float elevation_degrees)
```

[Разбор связанной реализации](symbols-0727.md#sym-726104)

Комментарий исходника

```
Returns a spherical angle from azimuth and elevation in degrees.
```

<a id="sym-726115"></a>

## vraudio::SphericalAngle::FlipAzimuth

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 53 · prototype

```
SphericalAngle vraudio::SphericalAngle::FlipAzimuth() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726105)

Комментарий исходника

```
Returns another spherical angle with the same elevation but the azimuth
sign flipped.

@return Horizontally flipped version of the spherical angle.
```

<a id="sym-726116"></a>

## vraudio::SphericalAngle::GetWorldPositionOnUnitSphere

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 63 · prototype

```
WorldPosition vraudio::SphericalAngle::GetWorldPositionOnUnitSphere() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726106)

Комментарий исходника

```
Returns the |WorldPosition| coordinates (World Space) on the unit sphere
corresponding to this spherical angle. The transformation is
defined as such:
x = -cos(elevation) * sin(azimuth)
y = sin(elevation)
z = -cos(elevation) * cos(azimuth)

@return 3D position in world space.
```

<a id="sym-726117"></a>

## vraudio::SphericalAngle::Rotate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 70 · prototype

```
SphericalAngle vraudio::SphericalAngle::Rotate(const WorldRotation & rotation) const
```

[Разбор связанной реализации](symbols-0727.md#sym-726107)

Комментарий исходника

```
Returns the rotated version of the spherical angle using given
|WorldRotation|.

@param rotation Rotation to be applied to the spherical angle.
@return Rotated version of the spherical angle.
```

<a id="sym-726118"></a>

## vraudio::SphericalAngle::set_azimuth

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 72 · function

```
void vraudio::SphericalAngle::set_azimuth(float azimuth)
```

Выполняет присваивание azimuth_ из azimuth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в azimuth_ значение azimuth
```

<a id="sym-726119"></a>

## vraudio::SphericalAngle::set_elevation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 73 · function

```
void vraudio::SphericalAngle::set_elevation(float elevation)
```

Выполняет присваивание elevation_ из elevation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в elevation_ значение elevation
```

<a id="sym-726120"></a>

## vraudio::SphericalAngle::azimuth

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 75 · function

```
float vraudio::SphericalAngle::azimuth() const
```

AST · строки 75–75

```
75 Возвращает azimuth_
```

<a id="sym-726121"></a>

## vraudio::SphericalAngle::elevation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 76 · function

```
float vraudio::SphericalAngle::elevation() const
```

AST · строки 76–76

```
76 Возвращает elevation_
```

<a id="sym-726122"></a>

## vraudio::SphericalAngle::operator ==

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/spherical_angle.h, строка 78 · prototype

```
bool vraudio::SphericalAngle::operator ==(const SphericalAngle & other) const
```

[Разбор связанной реализации](symbols-0727.md#sym-726108)

<a id="sym-726123"></a>

## UniquePtrWrapper::UniquePtrWrapper

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/unique_ptr_wrapper.h, строка 26 · function

```
UniquePtrWrapper::UniquePtrWrapper(const UniquePtrWrapper & other)
```

AST · строки 26–26

```
26 Инициализирует — : ptr(std::move(other.ptr))
26 Пустое тело функции.
```

<a id="sym-726124"></a>

## UniquePtrWrapper::UniquePtrWrapper

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/unique_ptr_wrapper.h, строка 27 · function

```
UniquePtrWrapper::UniquePtrWrapper(UniquePtrWrapper && other)
```

AST · строки 27–27

```
27 Инициализирует — : ptr(std::move(other.ptr))
27 Пустое тело функции.
```

<a id="sym-726125"></a>

## UniquePtrWrapper::UniquePtrWrapper

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/base/unique_ptr_wrapper.h, строка 28 · function

```
UniquePtrWrapper::UniquePtrWrapper(std::unique_ptr<T> buffer)
```

AST · строки 28–29

```
29 Инициализирует — : ptr(std::move(buffer))
29 Пустое тело функции.
```

<a id="sym-726126"></a>

## vraudio::GlobalConfig

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/config/global_config.h, строка 24 · function

```
GraphManagerConfig vraudio::GlobalConfig()
```

AST · строки 24–33

```
25 Объявляет — GraphManagerConfig config;
26 Записывает в config.configuration_name значение "Global Config"
28 Записывает в config.max_ambisonic_order значение 3
29 Записывает в config.sh_hrir_filenames значение {{1, "WAV/Subject_002/SH/sh_hrir_order_1.wav"}, {2, "WAV/Subject_002/SH/sh_hrir_order_2.wav"}, {3, "WAV/Subject_002/SH/sh_hrir_order_3.wav"}}
32 Возвращает config
```

<a id="sym-726127"></a>

## vraudio::StereoPanningConfig

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/config/source_config.cc, строка 21 · function

```
SourceGraphConfig vraudio::StereoPanningConfig()
```

AST · строки 21–30

```
22 Объявляет — SourceGraphConfig config;
23 Записывает в config.configuration_name значение "Stereo Panning"
25 Записывает в config.ambisonic_order значение 1
26 Записывает в config.enable_hrtf значение false
27 Записывает в config.enable_direct_rendering значение true
29 Возвращает config
```

<a id="sym-726128"></a>

## vraudio::BinauralLowQualityConfig

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/config/source_config.cc, строка 32 · function

```
SourceGraphConfig vraudio::BinauralLowQualityConfig()
```

AST · строки 32–41

```
33 Объявляет — SourceGraphConfig config;
34 Записывает в config.configuration_name значение "Binaural Low Quality"
36 Записывает в config.ambisonic_order значение 1
37 Записывает в config.enable_hrtf значение true
38 Записывает в config.enable_direct_rendering значение true
40 Возвращает config
```

<a id="sym-726129"></a>

## vraudio::BinauralMediumQualityConfig

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/config/source_config.cc, строка 43 · function

```
SourceGraphConfig vraudio::BinauralMediumQualityConfig()
```

AST · строки 43–52

```
44 Объявляет — SourceGraphConfig config;
45 Записывает в config.configuration_name значение "Binaural Medium Quality"
47 Записывает в config.ambisonic_order значение 2
48 Записывает в config.enable_hrtf значение true
49 Записывает в config.enable_direct_rendering значение true
51 Возвращает config
```

<a id="sym-726130"></a>

## vraudio::BinauralHighQualityConfig

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/config/source_config.cc, строка 54 · function

```
SourceGraphConfig vraudio::BinauralHighQualityConfig()
```

AST · строки 54–63

```
55 Объявляет — SourceGraphConfig config;
56 Записывает в config.configuration_name значение "Binaural High Quality"
58 Записывает в config.ambisonic_order значение 3
59 Записывает в config.enable_hrtf значение true
60 Записывает в config.enable_direct_rendering значение true
62 Возвращает config
```

<a id="sym-726131"></a>

## vraudio::RoomEffectsOnlyConfig

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/config/source_config.cc, строка 65 · function

```
SourceGraphConfig vraudio::RoomEffectsOnlyConfig()
```

AST · строки 65–74

```
66 Объявляет — SourceGraphConfig config;
67 Записывает в config.configuration_name значение "Room Effects Only"
69 Записывает в config.ambisonic_order значение 1
70 Записывает в config.enable_hrtf значение false
71 Записывает в config.enable_direct_rendering значение false
73 Возвращает config
```

<a id="sym-726132"></a>

## vraudio::StereoPanningConfig

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/config/source_config.h, строка 24 · prototype

```
SourceGraphConfig vraudio::StereoPanningConfig()
```

[Разбор связанной реализации](symbols-0727.md#sym-726127)

<a id="sym-726133"></a>

## vraudio::BinauralLowQualityConfig

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/config/source_config.h, строка 25 · prototype

```
SourceGraphConfig vraudio::BinauralLowQualityConfig()
```

[Разбор связанной реализации](symbols-0727.md#sym-726128)

<a id="sym-726134"></a>

## vraudio::BinauralMediumQualityConfig

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/config/source_config.h, строка 26 · prototype

```
SourceGraphConfig vraudio::BinauralMediumQualityConfig()
```

[Разбор связанной реализации](symbols-0727.md#sym-726129)

<a id="sym-726135"></a>

## vraudio::BinauralHighQualityConfig

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/config/source_config.h, строка 27 · prototype

```
SourceGraphConfig vraudio::BinauralHighQualityConfig()
```

[Разбор связанной реализации](symbols-0727.md#sym-726130)

<a id="sym-726136"></a>

## vraudio::RoomEffectsOnlyConfig

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/config/source_config.h, строка 28 · prototype

```
SourceGraphConfig vraudio::RoomEffectsOnlyConfig()
```

[Разбор связанной реализации](symbols-0727.md#sym-726131)

<a id="sym-726137"></a>

## vraudio::BiquadFilter::BiquadFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.cc, строка 34 · function

```
vraudio::BiquadFilter::BiquadFilter(const BiquadCoefficients & coefficients,size_t frames_per_buffer)
```

AST · строки 34–48

```
36 Инициализирует — : biquad_delay_line_({{0.0f, 0.0f}}), interpolate_flag_(false), interpolate_counter_(0), old_delay_line_({{0.0f, 0.0f}}), samples_to_iterate_over_(frames_per_buffer > kIdealSamplesToIterate ? kIdealSamplesToIterate : frames_per_buffer), fade_scale_(1.0f / static_cast<float>(samples_to_iterate_over_)), old_coefficients_()
45 Вызывает DCHECK_GT(frames_per_buffer, 0U)
46 Вызывает CHECK_GT(coefficients_.a[0], kEpsilonFloat)
47 Вызывает SetCoefficients(coefficients)
```

<a id="sym-726138"></a>

## vraudio::BiquadFilter::SetCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.cc, строка 50 · function

```
void vraudio::BiquadFilter::SetCoefficients(const BiquadCoefficients & coefficients)
```

AST · строки 50–58

```
51 Записывает в coefficients_ значение coefficients
53 Обновляет coefficients_.a[1] операцией /= с coefficients_.a[0]
54 Обновляет coefficients_.a[2] операцией /= с coefficients_.a[0]
55 Обновляет coefficients_.b[0] операцией /= с coefficients_.a[0]
56 Обновляет coefficients_.b[1] операцией /= с coefficients_.a[0]
57 Обновляет coefficients_.b[2] операцией /= с coefficients_.a[0]
```

<a id="sym-726139"></a>

## vraudio::BiquadFilter::Filter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.cc, строка 60 · function

```
void vraudio::BiquadFilter::Filter(const AudioBuffer::Channel & input_channel,AudioBuffer::Channel * output_channel)
```

AST · строки 60–77

```
62 Вызывает DCHECK(output_channel)
63 Вызывает DCHECK_EQ(input_channel.size(), output_channel->size())
65 Если (interpolate_flag_)
66   Цикл — for (size_t frame = 0; frame < input_channel.size(); ++frame)
68     Вызывает UpdateInterpolate()
69     Записывает в (*output_channel)[frame] значение InterpolateFilterSample(input_channel[frame])
71 Иначе
72   Цикл — for (size_t frame = 0; frame < input_channel.size(); ++frame)
73     Записывает в (*output_channel)[frame] значение FilterSample( input_channel[frame], &biquad_delay_line_, coefficients_)
```

<a id="sym-726140"></a>

## vraudio::BiquadFilter::InterpolateToCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.cc, строка 79 · function

```
void vraudio::BiquadFilter::InterpolateToCoefficients(const BiquadCoefficients & coefficients)
```

AST · строки 79–90

```
81 Записывает в interpolate_flag_ значение true
84 Записывает в interpolate_counter_ значение 0
87 Записывает в old_coefficients_ значение coefficients_
88 Записывает в coefficients_ значение coefficients
89 Записывает в old_delay_line_ значение biquad_delay_line_
```

<a id="sym-726141"></a>

## vraudio::BiquadFilter::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.cc, строка 92 · function

```
void vraudio::BiquadFilter::Clear()
```

AST · строки 92–97

```
93 Записывает в biquad_delay_line_ значение {{0.0f, 0.0f}}
94 Записывает в interpolate_flag_ значение false
95 Записывает в interpolate_counter_ значение 0
96 Записывает в old_delay_line_ значение {{0.0f, 0.0f}}
```

<a id="sym-726142"></a>

## vraudio::BiquadFilter::FilterSample

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.cc, строка 99 · function

```
float vraudio::BiquadFilter::FilterSample(float input,std::array<float,2> * delay_line,const BiquadCoefficients & coefficients)
```

AST · строки 99–123

```
110 Объявляет — const float w = input - (*delay_line)[0] * coefficients.a[1] - (*delay_line)[1] * coefficients.a[2];
114 Объявляет — const float output = w * coefficients.b[0] + (*delay_line)[0] * coefficients.b[1] + (*delay_line)[1] * coefficients.b[2];
119 Записывает в (*delay_line)[1] значение (*delay_line)[0]
120 Записывает в (*delay_line)[0] значение w
122 Возвращает output
```

<a id="sym-726143"></a>

## vraudio::BiquadFilter::UpdateInterpolate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.cc, строка 125 · function

```
void vraudio::BiquadFilter::UpdateInterpolate()
```

AST · строки 125–129

```
126 Если (++interpolate_counter_ > samples_to_iterate_over_)
127   Записывает в interpolate_flag_ значение false
```

<a id="sym-726144"></a>

## vraudio::BiquadFilter::InterpolateFilterSample

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.cc, строка 131 · function

```
float vraudio::BiquadFilter::InterpolateFilterSample(float input)
```

AST · строки 131–147

```
132 Объявляет — const float new_filter_output = FilterSample(input, &biquad_delay_line_, coefficients_);
135 Если (!interpolate_flag_)
136   Возвращает new_filter_output
137 Иначе
139   Объявляет — const float old_filter_output = FilterSample(input, &old_delay_line_, old_coefficients_);
143   Объявляет — const float weight = fade_scale_ * static_cast<float>(interpolate_counter_);
144   Объявляет — const float sample_diff = new_filter_output - old_filter_output;
145   Возвращает weight * sample_diff + old_filter_output
```

<a id="sym-726145"></a>

## vraudio::BiquadCoefficients::BiquadCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.h, строка 34 · function

```
vraudio::BiquadCoefficients::BiquadCoefficients(float a0,float a1,float a2,float b0,float b1,float b2)
```

AST · строки 34–35

```
35 Инициализирует — : a({{a0, a1, a2}}), b({{b0, b1, b2}})
35 Пустое тело функции.
```

<a id="sym-726146"></a>

## vraudio::BiquadCoefficients::BiquadCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.h, строка 40 · function

```
vraudio::BiquadCoefficients::BiquadCoefficients()
```

AST · строки 40–40

```
40 Инициализирует — : BiquadCoefficients(1.0, 0.0, 0.0, 1.0, 0.0, 0.0)
40 Пустое тело функции.
```

<a id="sym-726147"></a>

## vraudio::BiquadFilter::BiquadFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.h, строка 59 · prototype

```
vraudio::BiquadFilter::BiquadFilter(const BiquadCoefficients & coefficients,size_t frames_per_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726137)

Комментарий исходника

```
Constructs a BiquadFilter using a BiquadCoefficients struct.

@param coefficients A BiquadCoefficients to set the internal
|coefficients_|.
@param frames_per_buffer The number of frames in each data buffer to be
processed. This is used to set the number of samples to iterate over
during a change of filter state.
```

<a id="sym-726148"></a>

## vraudio::BiquadFilter::Filter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.h, строка 66 · prototype

```
void vraudio::BiquadFilter::Filter(const AudioBuffer::Channel & input_channel,AudioBuffer::Channel * output_channel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726139)

Комментарий исходника

```
Filter method for use with AudioBuffer::Channel.

@param input_channel An AudioBuffer::Channel of input.
@param output_channel A pointer to an AudioBuffer::Channel for output.
```

<a id="sym-726149"></a>

## vraudio::BiquadFilter::SetCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.h, строка 73 · prototype

```
void vraudio::BiquadFilter::SetCoefficients(const BiquadCoefficients & coefficients)
```

[Разбор связанной реализации](symbols-0727.md#sym-726138)

Комментарий исходника

```
Sets the fiter's coefficents to those passed, with all
coefficients bar a0 scaled by 1/a0.

@param coefficients A set of BiquadCoefficients.
```

<a id="sym-726150"></a>

## vraudio::BiquadFilter::InterpolateToCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.h, строка 79 · prototype

```
void vraudio::BiquadFilter::InterpolateToCoefficients(const BiquadCoefficients & coefficients)
```

[Разбор связанной реализации](symbols-0727.md#sym-726140)

Комментарий исходника

```
Sets the target coefficients to be interpolated.

@param coefficents The BiquadCoefficients we wish to interpolate to over
samples_to_iterate_over_ samples of the next input buffer.
```

<a id="sym-726151"></a>

## vraudio::BiquadFilter::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.h, строка 82 · prototype

```
void vraudio::BiquadFilter::Clear()
```

[Разбор связанной реализации](symbols-0727.md#sym-726141)

Комментарий исходника

```
Clears the internal state of the filter, except for coefficients.
```

<a id="sym-726152"></a>

## vraudio::BiquadFilter::FilterSample

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.h, строка 93 · prototype

```
float vraudio::BiquadFilter::FilterSample(float input,std::array<float,2> * delay_line,const BiquadCoefficients & coefficients)
```

[Разбор связанной реализации](symbols-0727.md#sym-726142)

Комментарий исходника

```
Filters a single sample of input.

@param input A single input sample from a Planar or Interleaved buffer.
@param delay_line The delay_line to use (important for interpolation).
@param coefficients The biquad coeffients for use in filtering.
@return An output value to be placed in a Planar or Interleaved buffer.
```

<a id="sym-726153"></a>

## vraudio::BiquadFilter::UpdateInterpolate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.h, строка 100 · prototype

```
void vraudio::BiquadFilter::UpdateInterpolate()
```

[Разбор связанной реализации](symbols-0727.md#sym-726143)

Комментарий исходника

```
If InterpolateToState() has been called to assign new filter coefficients,
this function will be called samples_to_iterate_over_ times within the next
call of the Filter() function to slowly transition to the new coefficients
which were passed to InterpolateToState() previously.
```

<a id="sym-726154"></a>

## vraudio::BiquadFilter::InterpolateFilterSample

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/biquad_filter.h, строка 107 · prototype

```
float vraudio::BiquadFilter::InterpolateFilterSample(float input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726144)

Комментарий исходника

```
Filters a single sample of input while transitioning between coefficients.
Performs a linear crossfade over samples_to_iterate_over_ samples.

@param input A single input sample from a Planar or Interleaved buffer.
@return Output value to be placed in an audio buffer.
```

<a id="sym-726155"></a>

## vraudio::ConvertStereoFromMono

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/channel_converter.cc, строка 27 · function

```
void vraudio::ConvertStereoFromMono(const AudioBuffer & input,AudioBuffer * output)
```

AST · строки 27–34

```
28 Вызывает DCHECK(output)
29 Вызывает DCHECK_EQ(input.num_channels(), kNumMonoChannels)
30 Вызывает DCHECK_EQ(output->num_channels(), kNumStereoChannels)
31 Вызывает DCHECK_EQ(input.num_frames(), output->num_frames())
32 Вызывает StereoFromMonoSimd(input.num_frames(), &input[0][0], &(*output)[0][0], &(*output)[1][0])
```

<a id="sym-726156"></a>

## vraudio::ConvertMonoFromStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/channel_converter.cc, строка 36 · function

```
void vraudio::ConvertMonoFromStereo(const AudioBuffer & input,AudioBuffer * output)
```

AST · строки 36–43

```
37 Вызывает DCHECK(output)
38 Вызывает DCHECK_EQ(input.num_channels(), kNumStereoChannels)
39 Вызывает DCHECK_EQ(output->num_channels(), kNumMonoChannels)
40 Вызывает DCHECK_EQ(input.num_frames(), output->num_frames())
41 Вызывает MonoFromStereoSimd(input.num_frames(), &input[0][0], &input[1][0], &(*output)[0][0])
```

<a id="sym-726157"></a>

## vraudio::ConvertStereoFromMono

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/channel_converter.h, строка 29 · prototype

```
void vraudio::ConvertStereoFromMono(const AudioBuffer & input,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726155)

Комментарий исходника

```
Converts a mono |input| buffer to a stereo |output| buffer by preserving the
signal energy.

@param input Mono input buffer.
@param output Pointer to a stereo output buffer.
```

<a id="sym-726158"></a>

## vraudio::ConvertMonoFromStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/channel_converter.h, строка 36 · prototype

```
void vraudio::ConvertMonoFromStereo(const AudioBuffer & input,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726156)

Комментарий исходника

```
Converts a stereo |input| buffer to a mono |output| buffer by preserving the
signal energy.

@param input Stereo input buffer.
@param output Pointer to a mono output buffer.
```

<a id="sym-726159"></a>

## vraudio::CircularBuffer::CircularBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/circular_buffer.cc, строка 25 · function

```
vraudio::CircularBuffer::CircularBuffer(size_t buffer_length,size_t num_input_frames,size_t num_output_frames)
```

AST · строки 25–34

```
27 Инициализирует — : num_input_frames_(num_input_frames), num_output_frames_(num_output_frames), buffer_(kNumMonoChannels, buffer_length), write_cursor_(0), read_cursor_(0), num_valid_frames_(0)
33 Вызывает CHECK_GE(buffer_length, num_input_frames + num_output_frames)
```

<a id="sym-726160"></a>

## vraudio::CircularBuffer::InsertBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/circular_buffer.cc, строка 36 · function

```
bool vraudio::CircularBuffer::InsertBuffer(const AudioBuffer::Channel & input)
```

AST · строки 36–69

```
37 Вызывает DCHECK_EQ(input.size(), num_input_frames_)
39 Если (num_valid_frames_ + num_input_frames_ > buffer_.num_frames())
40   Возвращает false
43 Объявляет — const size_t forward_write_space = read_cursor_ <= write_cursor_ ? buffer_.num_frames() - write_cursor_ : read_cursor_ - write_cursor_;
48 Объявляет — AudioBuffer::Channel* buffer_channel = &buffer_[0];
49 Если (forward_write_space >= num_input_frames_)
50   Вызывает DCHECK_LE(buffer_channel->begin() + write_cursor_ + num_input_frames_, buffer_channel->end())
52   Вызывает std::copy(input.begin(), input.end(), buffer_channel->begin() + write_cursor_)
54 Иначе
55   Вызывает DCHECK_LE(buffer_channel->begin() + write_cursor_ + forward_write_space, buffer_channel->end())
57   Вызывает DCHECK_LT(input.begin() + forward_write_space, input.end())
58   Вызывает std::copy(input.begin(), input.begin() + forward_write_space, buffer_channel->begin() + write_cursor_)
60   Вызывает DCHECK_LE(buffer_channel->begin() + forward_write_space, buffer_channel->end())
62   Вызывает std::copy(input.begin() + forward_write_space, input.end(), buffer_channel->begin())
66 Записывает в write_cursor_ значение (write_cursor_ + num_input_frames_) % buffer_.num_frames()
67 Обновляет num_valid_frames_ операцией += с num_input_frames_
68 Возвращает true
```

<a id="sym-726161"></a>

## vraudio::CircularBuffer::RetrieveBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/circular_buffer.cc, строка 71 · function

```
bool vraudio::CircularBuffer::RetrieveBuffer(AudioBuffer::Channel * output)
```

Возвращает результат RetrieveBufferWithOffset с аргументами /*offset=*/0, output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает RetrieveBufferWithOffset(/*offset=*/0, output)
```

<a id="sym-726162"></a>

## vraudio::CircularBuffer::RetrieveBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/circular_buffer.cc, строка 75 · function

```
bool vraudio::CircularBuffer::RetrieveBufferWithOffset(size_t offset,AudioBuffer::Channel * output)
```

AST · строки 75–112

```
77 Вызывает DCHECK_LE(output->begin() + num_output_frames_ + offset, output->end())
79 Если (num_valid_frames_ < num_output_frames_)
80   Возвращает false
83 Объявляет — const size_t forward_read_space = read_cursor_ < write_cursor_ ? write_cursor_ - read_cursor_ : buffer_.num_frames() - read_cursor_;
88 Объявляет — AudioBuffer::Channel* buffer_channel = &buffer_[0];
89 Если (forward_read_space >= num_output_frames_)
90   Вызывает DCHECK_LE(buffer_channel->begin() + read_cursor_ + num_output_frames_, buffer_channel->end())
92   Вызывает std::copy(buffer_channel->begin() + read_cursor_, buffer_channel->begin() + read_cursor_ + num_output_frames_, output->begin() + offset)
95 Иначе
96   Вызывает DCHECK_LE(buffer_channel->begin() + read_cursor_ + forward_read_space, buffer_channel->end())
98   Вызывает DCHECK_LE(output->begin() + forward_read_space + offset, output->end())
99   Вызывает std::copy(buffer_channel->begin() + read_cursor_, buffer_channel->begin() + read_cursor_ + forward_read_space, output->begin() + offset)
102   Вызывает DCHECK_GE(buffer_channel->begin() + num_output_frames_ - forward_read_space, buffer_channel->begin())
104   Вызывает DCHECK_LE(output->begin() + offset + num_output_frames_, output->end())
105   Вызывает std::copy(buffer_channel->begin(), buffer_channel->begin() + num_output_frames_ - forward_read_space, output->begin() + offset + forward_read_space)
109 Записывает в read_cursor_ значение (read_cursor_ + num_output_frames_) % buffer_.num_frames()
110 Обновляет num_valid_frames_ операцией -= с num_output_frames_
111 Возвращает true
```

<a id="sym-726163"></a>

## vraudio::CircularBuffer::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/circular_buffer.cc, строка 114 · function

```
void vraudio::CircularBuffer::Clear()
```

AST · строки 114–118

```
115 Записывает в read_cursor_ значение 0
116 Записывает в write_cursor_ значение 0
117 Записывает в num_valid_frames_ значение 0
```

<a id="sym-726164"></a>

## vraudio::CircularBuffer::CircularBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/circular_buffer.h, строка 34 · prototype

```
vraudio::CircularBuffer::CircularBuffer(size_t buffer_length,size_t num_input_frames,size_t num_output_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726159)

Комментарий исходника

```
Constructs a circular buffer.

@param buffer_length The length of the Circular buffer. This value must be
at least |num_input_frames| + |num_output_frames| so that we can always
either add or remove data.
@param num_input_frames Length of the input buffers in frames.
@param num_output_frames Length of the output buffers in frames.
```

<a id="sym-726165"></a>

## vraudio::CircularBuffer::InsertBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/circular_buffer.h, строка 42 · prototype

```
bool vraudio::CircularBuffer::InsertBuffer(const AudioBuffer::Channel & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726160)

Комментарий исходника

```
Inserts a buffer of mono input into the |CircularBuffer| if space permits.

@param input A channel of input data |num_input_frames| in length.
@return True if there was space in the buffer and the input was
successfully inserted, false otherwise.
```

<a id="sym-726166"></a>

## vraudio::CircularBuffer::RetrieveBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/circular_buffer.h, строка 52 · prototype

```
bool vraudio::CircularBuffer::RetrieveBuffer(AudioBuffer::Channel * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726161)

Комментарий исходника

```
Retrieves a buffer of output from the |CircularBuffer| if it contains
sufficient data.

@param output A channel to hold |num_output_frames| of output data. The
channel may be greater in length than |num_output_frames|, in this
case only the first |num_output_frames| will be overwritten.
@return True if there was sufficient data in the buffer and the output was
successfully retrieved.
```

<a id="sym-726167"></a>

## vraudio::CircularBuffer::RetrieveBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/circular_buffer.h, строка 64 · prototype

```
bool vraudio::CircularBuffer::RetrieveBufferWithOffset(size_t offset,AudioBuffer::Channel * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726162)

Комментарий исходника

```
Retrieves a buffer of output from the |CircularBuffer| to an offset
location in an output channel, provided it contains sufficient data.

@param offset Number of samples of offset into the |output| channel.
@param output A channel to hold |num_output_frames| of output data. The
channel may be greater in length than |num_output_frames| + |offset|,
in this case only the first |num_output_frames| after |offset| will be
overwritten.
@return True if there was sufficient data in the buffer and the output was
successfully retrieved.
```

<a id="sym-726168"></a>

## vraudio::CircularBuffer::GetOccupancy

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/circular_buffer.h, строка 69 · function

```
size_t vraudio::CircularBuffer::GetOccupancy() const
```

AST · строки 69–69

```
69 Возвращает num_valid_frames_
```

<a id="sym-726169"></a>

## vraudio::CircularBuffer::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/circular_buffer.h, строка 72 · prototype

```
void vraudio::CircularBuffer::Clear()
```

[Разбор связанной реализации](symbols-0727.md#sym-726163)

Комментарий исходника

```
Resets the |CircularBuffer|.
```

<a id="sym-726170"></a>

## vraudio::DelayFilter::DelayFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/delay_filter.cc, строка 68 · function

```
vraudio::DelayFilter::DelayFilter(size_t max_delay_length,size_t frames_per_buffer)
```

AST · строки 68–74

```
69 Инициализирует — : frames_per_buffer_(frames_per_buffer), delay_line_(nullptr), write_cursor_(0)
72 Вызывает DCHECK_GT(frames_per_buffer_, 0U)
73 Вызывает SetMaximumDelay(max_delay_length)
```

<a id="sym-726171"></a>

## vraudio::DelayFilter::SetMaximumDelay

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/delay_filter.cc, строка 76 · function

```
void vraudio::DelayFilter::SetMaximumDelay(size_t max_delay_length)
```

AST · строки 76–107

```
77 Записывает в max_delay_length_ значение max_delay_length
78 Объявляет — const size_t new_buffer_size = frames_per_buffer_ + max_delay_length_;
80 Если (delay_line_ == nullptr)
81   Вызывает delay_line_.reset(new AudioBuffer(kNumMonoChannels, new_buffer_size))
82   Вызывает delay_line_->Clear()
83   Завершает вызов без значения
85 Объявляет — AudioBuffer::Channel* delay_channel = &(*delay_line_)[0];
87 Объявляет — const size_t current_buffer_size = delay_line_->num_frames();
88 Если (max_delay_length_ > current_buffer_size - frames_per_buffer_)
92   Объявляет — auto new_delay_line = std::unique_ptr<AudioBuffer>( new AudioBuffer(kNumMonoChannels, new_buffer_size));
94   Вызывает new_delay_line->Clear()
95   Вызывает std::copy(delay_channel->begin() + write_cursor_, delay_channel->end(), (*new_delay_line)[0].begin())
97   Если (write_cursor_ > 0)
100     Вызывает std::copy( delay_channel->begin(), delay_channel->begin() + write_cursor_, (*new_delay_line)[0].begin() + current_buffer_size - write_cursor_)
103     Записывает в write_cursor_ значение current_buffer_size
105   Записывает в delay_line_ значение std::move(new_delay_line)
```

<a id="sym-726172"></a>

## vraudio::DelayFilter::InsertData

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/delay_filter.cc, строка 109 · function

```
void vraudio::DelayFilter::InsertData(const AudioBuffer::Channel & input)
```

AST · строки 109–138

```
111 Вызывает DCHECK_EQ(input.size(), frames_per_buffer_)
113 Объявляет — const size_t delay_buffer_size = delay_line_->num_frames();
116 Объявляет — const size_t remaining_size_write = delay_buffer_size - write_cursor_;
117 Объявляет — AudioBuffer::Channel* delay_channel = &(*delay_line_)[0];
120 Если (remaining_size_write >= frames_per_buffer_)
121   Вызывает DCHECK_LE(delay_channel->begin() + write_cursor_ + frames_per_buffer_, delay_channel->end())
123   Вызывает std::copy(input.begin(), input.end(), delay_channel->begin() + write_cursor_)
125 Иначе
126   Вызывает DCHECK_LE(delay_channel->begin() + write_cursor_ + remaining_size_write, delay_channel->end())
128   Вызывает DCHECK_LE(input.begin() + remaining_size_write, input.end())
129   Вызывает std::copy(input.begin(), input.begin() + remaining_size_write, delay_channel->begin() + write_cursor_)
131   Вызывает DCHECK_LE(delay_channel->begin() + remaining_size_write, delay_channel->end())
133   Вызывает std::copy(input.begin() + remaining_size_write, input.end(), delay_channel->begin())
137 Записывает в write_cursor_ значение (write_cursor_ + frames_per_buffer_) % delay_buffer_size
```

<a id="sym-726173"></a>

## vraudio::DelayFilter::GetDelayedData

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/delay_filter.cc, строка 140 · function

```
void vraudio::DelayFilter::GetDelayedData(size_t delay_samples,AudioBuffer::Channel * buffer)
```

AST · строки 140–178

```
143 Вызывает DCHECK(buffer)
144 Вызывает DCHECK_GE(delay_samples, 0U)
145 Вызывает DCHECK_LE(delay_samples, max_delay_length_)
147 Объявляет — const size_t delay_buffer_size = delay_line_->num_frames();
149 Вызывает DCHECK_GE(write_cursor_ + delay_buffer_size, delay_samples + frames_per_buffer_)
151 Объявляет — const size_t read_cursor = (write_cursor_ + delay_buffer_size - delay_samples - frames_per_buffer_) % delay_buffer_size;
155 Объявляет — const size_t remaining_size_read = delay_buffer_size - read_cursor;
156 Объявляет — AudioBuffer::Channel* delay_channel = &(*delay_line_)[0];
159 Если (remaining_size_read >= frames_per_buffer_)
160   Вызывает DCHECK_LE(buffer->begin() + frames_per_buffer_, buffer->end())
161   Вызывает DCHECK_LE(delay_channel->begin() + read_cursor + frames_per_buffer_, delay_channel->end())
163   Вызывает std::copy(delay_channel->begin() + read_cursor, delay_channel->begin() + read_cursor + frames_per_buffer_, buffer->begin())
166 Иначе
167   Вызывает DCHECK_LE(buffer->begin() + delay_channel->size() - read_cursor, buffer->end())
169   Вызывает std::copy(delay_channel->begin() + read_cursor, delay_channel->end(), buffer->begin())
171   Вызывает DCHECK_LE(buffer->begin() + frames_per_buffer_, buffer->end())
172   Вызывает DCHECK_LE(delay_channel->begin() + frames_per_buffer_ - remaining_size_read, delay_channel->end())
174   Вызывает std::copy(delay_channel->begin(), delay_channel->begin() + frames_per_buffer_ - remaining_size_read, buffer->begin() + remaining_size_read)
```

<a id="sym-726174"></a>

## vraudio::DelayFilter::DelayFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/delay_filter.h, строка 39 · prototype

```
vraudio::DelayFilter::DelayFilter(size_t max_delay_length,size_t frames_per_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726170)

Комментарий исходника

```
Constructs a DelayFilter.

@param max_delay_length Maximum number of samples the input should be
delayed by.
@param frames_per_buffer Number of frames in each processed buffer.
```

<a id="sym-726175"></a>

## vraudio::DelayFilter::SetMaximumDelay

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/delay_filter.h, строка 45 · prototype

```
void vraudio::DelayFilter::SetMaximumDelay(size_t max_delay_length)
```

[Разбор связанной реализации](symbols-0727.md#sym-726171)

Комментарий исходника

```
Sets the maximum delay length. It will allocate more space in the
|delay_line_| if the new |max_delay_length| is more than doubled.

@param max_delay_length New maximum delay in samples.
```

<a id="sym-726176"></a>

## vraudio::DelayFilter::GetDelayBufferLength

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/delay_filter.h, строка 48 · function

```
size_t vraudio::DelayFilter::GetDelayBufferLength() const
```

Возвращает результат delay_line_->num_frames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает delay_line_->num_frames()
```

<a id="sym-726177"></a>

## vraudio::DelayFilter::GetMaximumDelayLength

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/delay_filter.h, строка 51 · function

```
size_t vraudio::DelayFilter::GetMaximumDelayLength() const
```

AST · строки 51–51

```
51 Возвращает max_delay_length_
```

<a id="sym-726178"></a>

## vraudio::DelayFilter::ClearBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/delay_filter.h, строка 54 · function

```
void vraudio::DelayFilter::ClearBuffer()
```

Передаёт управление delay_line_->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает delay_line_->Clear()
```

<a id="sym-726179"></a>

## vraudio::DelayFilter::InsertData

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/delay_filter.h, строка 59 · prototype

```
void vraudio::DelayFilter::InsertData(const AudioBuffer::Channel & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726172)

Комментарий исходника

```
Copies an |AudioBuffer::Channel| of data to the delay line.

@param input Input data.
```

<a id="sym-726180"></a>

## vraudio::DelayFilter::GetDelayedData

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/delay_filter.h, строка 67 · prototype

```
void vraudio::DelayFilter::GetDelayedData(size_t delay_samples,AudioBuffer::Channel * buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726173)

Комментарий исходника

```
Fills an |AudioBuffer::Channel| with data delayed by a specified amount
less than or equal to the delay line's set |max_delay_length_|.

@param delay_samples Requested delay to the data extraced from the delay
line. Must be less than or equal to |max_delay_length_|.
@param buffer Pointer to the output data, i.e., delayed input data.
```

<a id="sym-726181"></a>

## vraudio::ComputeLogarithmicDistanceAttenuation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/distance_attenuation.cc, строка 26 · function

```
float vraudio::ComputeLogarithmicDistanceAttenuation(const WorldPosition & listener_position,const WorldPosition & source_position,float min_distance,float max_distance)
```

AST · строки 26–52

```
30 Объявляет — const float distance = (listener_position - source_position).norm();
31 Если (distance > max_distance)
32   Возвращает 0.0f
35 Объявляет — const float min_distance_allowed = std::max(min_distance, kNearFieldThreshold);
37 Если (distance > min_distance_allowed)
38   Объявляет — const float attenuation_interval = max_distance - min_distance_allowed;
39   Если (attenuation_interval > kEpsilonFloat)
42     Объявляет — const float relative_distance = distance - min_distance_allowed;
43     Объявляет — const float attenuation = 1.0f / (relative_distance + 1.0f);
47     Объявляет — const float attenuation_max = 1.0f / (1.0f + attenuation_interval);
48     Возвращает (attenuation - attenuation_max) / (1.0f - attenuation_max)
51 Возвращает 1.0f
```

<a id="sym-726182"></a>

## vraudio::ComputeLinearDistanceAttenuation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/distance_attenuation.cc, строка 54 · function

```
float vraudio::ComputeLinearDistanceAttenuation(const WorldPosition & listener_position,const WorldPosition & source_position,float min_distance,float max_distance)
```

AST · строки 54–71

```
57 Объявляет — const float distance = (listener_position - source_position).norm();
58 Если (distance > max_distance)
59   Возвращает 0.0f
62 Объявляет — const float min_distance_allowed = std::max(min_distance, kNearFieldThreshold);
64 Если (distance > min_distance_allowed)
65   Объявляет — const float attenuation_interval = max_distance - min_distance_allowed;
66   Если (attenuation_interval > kEpsilonFloat)
67     Возвращает (max_distance - distance) / attenuation_interval
70 Возвращает 1.0f
```

<a id="sym-726183"></a>

## vraudio::ComputeNearFieldEffectGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/distance_attenuation.cc, строка 73 · function

```
float vraudio::ComputeNearFieldEffectGain(const WorldPosition & listener_position,const WorldPosition & source_position)
```

AST · строки 73–80

```
75 Объявляет — const float distance = (listener_position - source_position).norm();
76 Если (distance < kNearFieldThreshold)
77   Возвращает (1.0f / std::max(distance, kMinNearFieldDistance)) - 1.0f
79 Возвращает 0.0f
```

<a id="sym-726184"></a>

## vraudio::UpdateAttenuationParameters

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/distance_attenuation.cc, строка 82 · function

```
void vraudio::UpdateAttenuationParameters(float primary_gain,float reflections_gain,float reverb_gain,const WorldPosition & listener_position,SourceParameters * parameters)
```

AST · строки 82–119

```
87 Объявляет — const WorldPosition& source_position = parameters->object_transform.position;
88 Объявляет — const auto rolloff_model = parameters->distance_rolloff_model;
89 Объявляет — const float min_distance = parameters->minimum_distance;
90 Объявляет — const float max_distance = parameters->maximum_distance;
92 Объявляет — float distance_attenuation = 0.0f;
93 Выбор ветви — switch (rolloff_model)
94   Ветка DistanceRolloffModel::kLogarithmic
95     Записывает в distance_attenuation значение ComputeLogarithmicDistanceAttenuation( listener_position, source_position, min_distance, max_distance)
97     Выходит из ближайшего цикла или switch — break;
98   Ветка DistanceRolloffModel::kLinear
99     Записывает в distance_attenuation значение ComputeLinearDistanceAttenuation( listener_position, source_position, min_distance, max_distance)
101     Выходит из ближайшего цикла или switch — break;
102   Ветка DistanceRolloffModel::kNone
103   Ветка default
105     Записывает в distance_attenuation значение parameters->distance_attenuation
106     Выходит из ближайшего цикла или switch — break;
109 Объявляет — const float input_gain = primary_gain * parameters->gain;
110 Объявляет — const float direct_attenuation = input_gain * distance_attenuation;
111 Объявляет — const float room_effects_attenuation = parameters->room_effects_gain;
113 Записывает в parameters->attenuations[AttenuationType::kInput] значение input_gain
114 Записывает в parameters->attenuations[AttenuationType::kDirect] значение direct_attenuation
115 Записывает в parameters->attenuations[AttenuationType::kReflections] значение room_effects_attenuation * direct_attenuation * reflections_gain
117 Записывает в parameters->attenuations[AttenuationType::kReverb] значение room_effects_attenuation * input_gain * reverb_gain
```

<a id="sym-726185"></a>

## vraudio::ComputeLogarithmicDistanceAttenuation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/distance_attenuation.h, строка 37 · prototype

```
float vraudio::ComputeLogarithmicDistanceAttenuation(const WorldPosition & listener_position,const WorldPosition & source_position,float min_distance,float max_distance)
```

[Разбор связанной реализации](symbols-0727.md#sym-726181)

Комментарий исходника

```
Returns the distance attenuation for |source_position| with respect to
|listener_position|. The amplitude will decrease by approximately 6 dB every
time the distance is doubled, i.e., the sound pressure "p" (amplitude)
approximately falls inversely proportional to the distance "1/r".

@param listener_position World position of the listener.
@param source_position World position of the source.
@param min_distance The minimum distance at which distance attenuation is
applied.
@param max_distance The maximum distance at which the direct sound has a gain
of 0.0.
@return Attenuation (gain) value in range [0.0f, 1.0f].
```

<a id="sym-726186"></a>

## vraudio::ComputeLinearDistanceAttenuation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/distance_attenuation.h, строка 53 · prototype

```
float vraudio::ComputeLinearDistanceAttenuation(const WorldPosition & listener_position,const WorldPosition & source_position,float min_distance,float max_distance)
```

[Разбор связанной реализации](symbols-0727.md#sym-726182)

Комментарий исходника

```
Returns the distance attenuation for |source_position| with respect to
|listener_position|. The amplitude will decrease linearly between
|min_distance| and |max_distance| from 1.0 to 0.0.

@param listener_position World position of the listener.
@param source_position World position of the source.
@param min_distance The minimum distance at which distance attenuation is
applied.
@param max_distance The maximum distance at which the direct sound has a gain
of 0.0.
@return Attenuation (gain) value in range [0.0f, 1.0f].
```

<a id="sym-726187"></a>

## vraudio::ComputeNearFieldEffectGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/distance_attenuation.h, строка 65 · prototype

```
float vraudio::ComputeNearFieldEffectGain(const WorldPosition & listener_position,const WorldPosition & source_position)
```

[Разбор связанной реализации](symbols-0727.md#sym-726183)

Комментарий исходника

```
Calculates the gain to be applied to the near field compensating stereo mix.
This function will return 0.0f for all sources further away than one meter
and will return a value between 0.0 and 9.0 for sources as they approach
the listener's head location.

@param listener_position World position of the listener.
@param source_position World position of the source.
@return Gain value in range [0.0f, 9.0f].
```

<a id="sym-726188"></a>

## vraudio::UpdateAttenuationParameters

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/distance_attenuation.h, строка 75 · prototype

```
void vraudio::UpdateAttenuationParameters(float master_gain,float reflections_gain,float reverb_gain,const WorldPosition & listener_position,SourceParameters * parameters)
```

[Разбор связанной реализации](symbols-0727.md#sym-726184)

Комментарий исходника

```
Calculates and updates gain attenuations of the given source |parameters|.

@param master_gain Global gain adjustment in amplitude.
@param reflections_gain Reflections gain in amplitude.
@param reverb_gain Reverb gain in amplitude.
@param listener_position World position of the listener.
@param parameters Source parameters to apply the gain attenuations into.
```

<a id="sym-726189"></a>

## vraudio::FftManager::FftManager

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.cc, строка 45 · function

```
vraudio::FftManager::FftManager(size_t frames_per_buffer)
```

AST · строки 45–65

```
46 Инициализирует — : fft_size_(std::max(NextPowTwo(frames_per_buffer) * 2, kMinFftSize)), frames_per_buffer_(frames_per_buffer), inverse_fft_scale_(1.0f / static_cast<float>(fft_size_)), temp_zeropad_buffer_(kNumMonoChannels, fft_size_), temp_freq_buffer_(kNumMonoChannels, fft_size_)
51 Вызывает DCHECK_GT(frames_per_buffer, 0U)
52 Вызывает DCHECK_GE(fft_size_, kMinFftSize)
53 Вызывает DCHECK(!(fft_size_ & (fft_size_ - 1)))
55 Если (fft_size_ > kPffftMaxStackSize)
57   Объявляет — const size_t num_bytes = 2 * fft_size_ * sizeof(float);
58   Записывает в pffft_workspace_ значение reinterpret_cast<float*>(pffft_aligned_malloc(num_bytes))
62 Записывает в fft_ значение pffft_new_setup(static_cast<int>(fft_size_), PFFFT_REAL)
64 Вызывает temp_zeropad_buffer_.Clear()
```

<a id="sym-726190"></a>

## vraudio::FftManager::~FftManager

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.cc, строка 67 · function

```
vraudio::FftManager::~FftManager()
```

AST · строки 67–72

```
68 Вызывает pffft_destroy_setup(fft_)
69 Если (pffft_workspace_ != nullptr)
70   Вызывает pffft_aligned_free(pffft_workspace_)
```

<a id="sym-726191"></a>

## vraudio::FftManager::FreqFromTimeDomain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.cc, строка 74 · function

```
void vraudio::FftManager::FreqFromTimeDomain(const AudioBuffer::Channel & time_channel,AudioBuffer::Channel * freq_channel)
```

AST · строки 74–92

```
78 Вызывает DCHECK(freq_channel)
79 Вызывает DCHECK_EQ(freq_channel->size(), fft_size_)
80 Вызывает DCHECK_LE(time_channel.size(), fft_size_)
83 Если (time_channel.size() == fft_size_)
84   Вызывает pffft_transform(fft_, time_channel.begin(), freq_channel->begin(), pffft_workspace_, PFFFT_FORWARD)
86 Иначе
87   Вызывает std::copy_n(time_channel.begin(), frames_per_buffer_, temp_zeropad_buffer_[0].begin())
89   Вызывает pffft_transform(fft_, temp_zeropad_buffer_[0].begin(), freq_channel->begin(), pffft_workspace_, PFFFT_FORWARD)
```

<a id="sym-726192"></a>

## vraudio::FftManager::TimeFromFreqDomain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.cc, строка 94 · function

```
void vraudio::FftManager::TimeFromFreqDomain(const AudioBuffer::Channel & freq_channel,AudioBuffer::Channel * time_channel)
```

AST · строки 94–114

```
98 Вызывает DCHECK(time_channel)
99 Вызывает DCHECK_EQ(freq_channel.size(), fft_size_)
102 Объявляет — const size_t time_channel_size = time_channel->size();
103 Если (time_channel_size == fft_size_)
104   Вызывает pffft_transform(fft_, freq_channel.begin(), time_channel->begin(), pffft_workspace_, PFFFT_BACKWARD)
106 Иначе
107   Вызывает DCHECK_EQ(time_channel_size, frames_per_buffer_)
108   Объявляет — auto& temp_channel = temp_freq_buffer_[0];
109   Вызывает pffft_transform(fft_, freq_channel.begin(), temp_channel.begin(), pffft_workspace_, PFFFT_BACKWARD)
111   Вызывает std::copy_n(temp_channel.begin(), frames_per_buffer_, time_channel->begin())
```

<a id="sym-726193"></a>

## vraudio::FftManager::ApplyReverseFftScaling

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.cc, строка 116 · function

```
void vraudio::FftManager::ApplyReverseFftScaling(AudioBuffer::Channel * time_channel)
```

AST · строки 116–123

```
117 Вызывает DCHECK(time_channel->size() == frames_per_buffer_ || time_channel->size() == fft_size_)
121 Вызывает ScalarMultiply(time_channel->size(), inverse_fft_scale_, time_channel->begin(), time_channel->begin())
```

<a id="sym-726194"></a>

## vraudio::FftManager::GetCanonicalFormatFreqBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.cc, строка 125 · function

```
void vraudio::FftManager::GetCanonicalFormatFreqBuffer(const AudioBuffer::Channel & input,AudioBuffer::Channel * output)
```

AST · строки 125–130

```
127 Вызывает DCHECK_EQ(input.size(), fft_size_)
128 Вызывает DCHECK_EQ(output->size(), fft_size_)
129 Вызывает pffft_zreorder(fft_, input.begin(), output->begin(), PFFFT_FORWARD)
```

<a id="sym-726195"></a>

## vraudio::FftManager::GetPffftFormatFreqBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.cc, строка 132 · function

```
void vraudio::FftManager::GetPffftFormatFreqBuffer(const AudioBuffer::Channel & input,AudioBuffer::Channel * output)
```

AST · строки 132–137

```
134 Вызывает DCHECK_EQ(input.size(), fft_size_)
135 Вызывает DCHECK_EQ(output->size(), fft_size_)
136 Вызывает pffft_zreorder(fft_, input.begin(), output->begin(), PFFFT_BACKWARD)
```

<a id="sym-726196"></a>

## vraudio::FftManager::MagnitudeFromCanonicalFreqBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.cc, строка 139 · function

```
void vraudio::FftManager::MagnitudeFromCanonicalFreqBuffer(const AudioBuffer::Channel & freq_channel,AudioBuffer::Channel * magnitude_channel)
```

AST · строки 139–150

```
142 Вызывает DCHECK(magnitude_channel)
143 Вызывает DCHECK_EQ(freq_channel.size(), fft_size_)
144 Вызывает DCHECK_EQ(magnitude_channel->size(), frames_per_buffer_ + 1)
146 Записывает в (*magnitude_channel)[0] значение std::abs(freq_channel[0])
147 Вызывает ApproxComplexMagnitude(frames_per_buffer_ - 1, freq_channel.begin() + 2, magnitude_channel->begin() + 1)
149 Записывает в (*magnitude_channel)[frames_per_buffer_] значение std::abs(freq_channel[1])
```

<a id="sym-726197"></a>

## vraudio::FftManager::CanonicalFreqBufferFromMagnitudeAndPhase

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.cc, строка 152 · function

```
void vraudio::FftManager::CanonicalFreqBufferFromMagnitudeAndPhase(const AudioBuffer::Channel & magnitude_channel,const AudioBuffer::Channel & phase_channel,AudioBuffer::Channel * canonical_freq_channel)
```

AST · строки 152–169

```
156 Вызывает DCHECK(canonical_freq_channel)
157 Вызывает DCHECK_EQ(magnitude_channel.size(), frames_per_buffer_ + 1)
158 Вызывает DCHECK_EQ(phase_channel.size(), frames_per_buffer_ + 1)
159 Вызывает DCHECK_EQ(canonical_freq_channel->size(), fft_size_)
161 Записывает в (*canonical_freq_channel)[0] значение magnitude_channel[0]
162 Записывает в (*canonical_freq_channel)[1] значение -magnitude_channel[frames_per_buffer_]
163 Цикл — for (size_t i = 1, j = 2; i < frames_per_buffer_; ++i, j += 2)
164   Записывает в (*canonical_freq_channel)[j] значение magnitude_channel[i] * std::cos(phase_channel[i])
166   Записывает в (*canonical_freq_channel)[j + 1] значение magnitude_channel[i] * std::sin(phase_channel[i])
```

<a id="sym-726198"></a>

## vraudio::FftManager::CanonicalFreqBufferFromMagnitudeAndSinCosPhase

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.cc, строка 171 · function

```
void vraudio::FftManager::CanonicalFreqBufferFromMagnitudeAndSinCosPhase(size_t phase_offset,const AudioBuffer::Channel & magnitude_channel,const AudioBuffer::Channel & sin_phase_channel,const AudioBuffer::Channel & cos_phase_channel,AudioBuffer::Channel * canonical_freq_channel)
```

AST · строки 171–197

```
176 Объявляет — static const size_t kSimdLength = 4;
177 Вызывает DCHECK(canonical_freq_channel)
178 Вызывает DCHECK_EQ(magnitude_channel.size(), frames_per_buffer_ + 1)
179 Вызывает DCHECK_GE(sin_phase_channel.size() + phase_offset, frames_per_buffer_ + 1)
180 Вызывает DCHECK_GE(cos_phase_channel.size() + phase_offset, frames_per_buffer_ + 1)
181 Вызывает DCHECK_EQ(canonical_freq_channel->size(), fft_size_)
183 Записывает в (*canonical_freq_channel)[0] значение magnitude_channel[0]
184 Записывает в (*canonical_freq_channel)[1] значение -magnitude_channel[frames_per_buffer_]
186 Цикл — for (size_t i = 1, j = 2; i <= kSimdLength; ++i, j += 2)
187   Записывает в (*canonical_freq_channel)[j] значение magnitude_channel[i] * cos_phase_channel[i + phase_offset]
189   Записывает в (*canonical_freq_channel)[j + 1] значение magnitude_channel[i] * sin_phase_channel[i + phase_offset]
192 Вызывает ComplexInterleavedFormatFromMagnitudeAndSinCosPhase( 2 * (frames_per_buffer_ - kSimdLength), &magnitude_channel[kSimdLength], &cos_phase_channel[kSimdLength + phase_offset], &sin_phase_channel[kSimdLength + phase_offset], &(*canonical_freq_channel)[2 * kSimdLength])
```

<a id="sym-726199"></a>

## vraudio::FftManager::FreqDomainConvolution

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.cc, строка 199 · function

```
void vraudio::FftManager::FreqDomainConvolution(const AudioBuffer::Channel & input_a,const AudioBuffer::Channel & input_b,AudioBuffer::Channel * scaled_output)
```

AST · строки 199–207

```
202 Вызывает DCHECK_EQ(input_a.size(), fft_size_)
203 Вызывает DCHECK_EQ(input_b.size(), fft_size_)
204 Вызывает DCHECK_EQ(scaled_output->size(), fft_size_)
205 Вызывает pffft_zconvolve_accumulate(fft_, input_a.begin(), input_b.begin(), scaled_output->begin(), inverse_fft_scale_)
```

<a id="sym-726200"></a>

## vraudio::FftManager::FftManager

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 37 · prototype

```
vraudio::FftManager::FftManager(size_t frames_per_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726189)

Комментарий исходника

```
Constructs a FftManager insatnce. One instance of this class can be shared.
This class is not thread safe.

@param frames_per_buffer System's number of frames per buffer.
```

<a id="sym-726201"></a>

## vraudio::FftManager::~FftManager

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 40 · prototype

```
vraudio::FftManager::~FftManager()
```

[Разбор связанной реализации](symbols-0727.md#sym-726190)

Комментарий исходника

```
Destroys a FftManager instance freeing associated aligned memory.
```

<a id="sym-726202"></a>

## vraudio::FftManager::FreqFromTimeDomain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 48 · prototype

```
void vraudio::FftManager::FreqFromTimeDomain(const AudioBuffer::Channel & time_channel,AudioBuffer::Channel * freq_channel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726191)

Комментарий исходника

```
Transforms a single channel of time domain input data into a frequency
domain representation.

@param time_channel Time domain input. If the length is less than
|fft_size_|, the input is zeropadded. The max length is |fft_size_|.
@param freq_channel Frequency domain output, |fft_size| samples long.
```

<a id="sym-726203"></a>

## vraudio::FftManager::TimeFromFreqDomain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 61 · prototype

```
void vraudio::FftManager::TimeFromFreqDomain(const AudioBuffer::Channel & freq_channel,AudioBuffer::Channel * time_channel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726192)

Комментарий исходника

```
Transforms a single channel of frequency domain input data into a time
domain representation. Note: The input must be in pffft format see:
goo.gl/LYbgX7. This method can output to a buffer of either
|frames_per_buffer_| or |fft_size_| in length. This feature ensures an
additional copy is not needed where this method is to be used with an
overlap add.

@param freq_channel Frequency domain input, |fft_size| samples long.
@param time_channel Time domain output, |frames_per_buffer_| samples long
OR |fft_size_| samples long.
```

<a id="sym-726204"></a>

## vraudio::FftManager::ApplyReverseFftScaling

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 69 · prototype

```
void vraudio::FftManager::ApplyReverseFftScaling(AudioBuffer::Channel * time_channel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726193)

Комментарий исходника

```
Applies a 1/|fft_size_| scaling to time domain output. NOTE this need not
be applied where a convolution is taking place as the scaling will be
included therein.

@param time_channel Time domain data to be scaled.
```

<a id="sym-726205"></a>

## vraudio::FftManager::GetCanonicalFormatFreqBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 80 · prototype

```
void vraudio::FftManager::GetCanonicalFormatFreqBuffer(const AudioBuffer::Channel & input,AudioBuffer::Channel * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726194)

Комментарий исходника

```
Transforms a pffft frequency domain format buffer into canonical format
with alternating real and imaginary values with increasing frequency. The
first two entries of |output| are the real part of the DC and Nyquist
frequencies (imaginary part is zero). The alternating real and imaginary
parts start from the third entry in |output|. For more info on the pffft
format see: goo.gl/LYbgX7

@param input Frequency domain input channel, |fft_size| samples long.
@param output Frequency domain output channel,|fft_size| samples long.
```

<a id="sym-726206"></a>

## vraudio::FftManager::GetPffftFormatFreqBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 88 · prototype

```
void vraudio::FftManager::GetPffftFormatFreqBuffer(const AudioBuffer::Channel & input,AudioBuffer::Channel * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726195)

Комментарий исходника

```
Transforms a canonical frequency domain format buffer into pffft format.
For more info on the pffft format see: goo.gl/LYbgX7

@param input Frequency domain input channel, |fft_size| samples long.
@param output Frequency domain output channel, |fft_size| samples long.
```

<a id="sym-726207"></a>

## vraudio::FftManager::MagnitudeFromCanonicalFreqBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 99 · prototype

```
void vraudio::FftManager::MagnitudeFromCanonicalFreqBuffer(const AudioBuffer::Channel & freq_channel,AudioBuffer::Channel * magnitude_channel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726196)

Комментарий исходника

```
Genarates a buffer containing the single sided magnitude spectrum of a
frequency domain buffer. The input must be in Canonical format. The output
will have DC frequency as it's first entry and the Nyquist as it's last.

@param freq_channel Canonical format frequency domain buffer,
|fft_size_| samples long.
@param magnitude_channel Magnitude of the |freq_channel|.
|frames_per_buffer_| + 1 samples long.
```

<a id="sym-726208"></a>

## vraudio::FftManager::CanonicalFreqBufferFromMagnitudeAndPhase

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 113 · prototype

```
void vraudio::FftManager::CanonicalFreqBufferFromMagnitudeAndPhase(const AudioBuffer::Channel & magnitude_channel,const AudioBuffer::Channel & phase_channel,AudioBuffer::Channel * canonical_freq_channel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726197)

Комментарий исходника

```
Combines single sided magnitude and phase spectra into a canonical format
frequency domain buffer. The inputs must have DC frequency as their first
entry and the Nyquist as their last.

@param magnitude_channel Magnitude of the |frequency_buffer|.
|frames_per_buffer_| + 1 samples long.
@param phase_channel Phase of the |frequency_buffer|.
|frames_per_buffer_| + 1 samples long.
@param canonical_freq_channel Canonical format frequency domain buffer,
|fft_size_| samples long.
```

<a id="sym-726209"></a>

## vraudio::FftManager::CanonicalFreqBufferFromMagnitudeAndSinCosPhase

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 133 · prototype

```
void vraudio::FftManager::CanonicalFreqBufferFromMagnitudeAndSinCosPhase(size_t phase_offset,const AudioBuffer::Channel & magnitude_channel,const AudioBuffer::Channel & sin_phase_channel,const AudioBuffer::Channel & cos_phase_channel,AudioBuffer::Channel * canonical_freq_channel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726198)

Комментарий исходника

```
Combines single sided magnitude spectrum and the cosine and sine of a phase
spectrum into a canonical format frequency domain buffer. The inputs must
have DC frequency as their first entry and the Nyquist as their last.
The phase spectra channels can be offset by |phase_offset|. This feature
is specifically for use as an optimization in the |SpectralReverb|.

@param phase_offset An offset into the channels of the phase buffer.
@param magnitude_channel Magnitude of the |frequency_buffer|.
|frames_per_buffer_| + 1 samples long.
@param sin_phase_channel Sine of the phase of the |frequency_buffer|.
|frames_per_buffer_| + 1 samples long.
@param cos_phase_channel Cosine of the phase of the |frequency_buffer|.
|frames_per_buffer_| + 1 samples long.
@param canonical_freq_channel Canonical format frequency domain buffer,
|fft_size_| samples long.
```

<a id="sym-726210"></a>

## vraudio::FftManager::FreqDomainConvolution

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 147 · prototype

```
void vraudio::FftManager::FreqDomainConvolution(const AudioBuffer::Channel & input_a,const AudioBuffer::Channel & input_b,AudioBuffer::Channel * scaled_output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726199)

Комментарий исходника

```
Performs a pointwise complex multiplication of two frequency domain buffers
and applies tha inverse scaling factor of 1/|fft_size_|. This operation is
equivalent to a time domain circular convolution.

@param input_a Frequency domain input channel, |fft_size| samples long.
@param input_b Frequency domain input channel, |fft_size| samples long.
@param scaled_output Frequency domain output channel, |fft_size| samples
long.
```

<a id="sym-726211"></a>

## vraudio::FftManager::GetFftSize

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fft_manager.h, строка 152 · function

```
size_t vraudio::FftManager::GetFftSize() const
```

AST · строки 152–152

```
152 Возвращает fft_size_
```

<a id="sym-726212"></a>

## vraudio::ComputeBandPassBiquadCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/filter_coefficient_generators.cc, строка 48 · function

```
BiquadCoefficients vraudio::ComputeBandPassBiquadCoefficients(int sample_rate,float center_frequency,int bandwidth)
```

AST · строки 48–69

```
51 Вызывает DCHECK_GT(sample_rate, 0)
52 Вызывает DCHECK_GE(center_frequency, 0.0f)
53 Вызывает DCHECK_GT(bandwidth, 0)
56 Вызывает CHECK_LT(center_frequency, 0.5f * static_cast<float>(sample_rate))
59 Объявляет — const float w0 = kTwoPi * center_frequency / static_cast<float>(sample_rate);
61 Объявляет — const float cos_w0 = std::cos(w0);
62 Объявляет — const float sin_w0 = std::sin(w0);
63 Объявляет — const float alpha = sin_w0 * sinhf(kLn2over2 * static_cast<float>(bandwidth) * w0 / sin_w0);
67 Возвращает BiquadCoefficients(1.0f + alpha, -2.0f * cos_w0, 1.0f - alpha, alpha, 0.0f, -alpha)
```

<a id="sym-726213"></a>

## vraudio::ComputeDualBandBiquadCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/filter_coefficient_generators.cc, строка 71 · function

```
void vraudio::ComputeDualBandBiquadCoefficients(int sample_rate,float crossover_frequency,BiquadCoefficients * low_pass_coefficients,BiquadCoefficients * high_pass_coefficients)
```

AST · строки 71–114

```
75 Вызывает DCHECK_GT(sample_rate, 0)
76 Вызывает DCHECK_GE(crossover_frequency, 0.0f)
77 Вызывает DCHECK_LE(crossover_frequency, static_cast<float>(sample_rate) / 2.0f)
78 Вызывает DCHECK(low_pass_coefficients)
79 Вызывает DCHECK(high_pass_coefficients)
81 Объявляет — const float k = std::tan(static_cast<float>(M_PI) * crossover_frequency / static_cast<float>(sample_rate));
83 Объявляет — const float k_squared = k * k;
84 Объявляет — const float denominator = k_squared + 2.0f * k + 1.0f;
89 Вызывает DCHECK_GT(denominator, kEpsilonDouble)
93 Записывает в low_pass_coefficients->a[0] значение 1.0f
94 Записывает в low_pass_coefficients->a[1] значение 2.0f * (k_squared - 1.0f) / denominator
95 Записывает в low_pass_coefficients->a[2] значение (k_squared - 2.0f * k + 1.0f) / denominator
99 Объявляет — BiquadCoefficients high_pass;
100 Вызывает std::copy(low_pass_coefficients->a.begin(), low_pass_coefficients->a.end(), high_pass_coefficients->a.begin())
105 Записывает в low_pass_coefficients->b[0] значение k_squared / denominator
106 Записывает в low_pass_coefficients->b[1] значение 2.0f * low_pass_coefficients->b[0]
107 Записывает в low_pass_coefficients->b[2] значение low_pass_coefficients->b[0]
111 Записывает в high_pass_coefficients->b[0] значение 1.0f / denominator
112 Записывает в high_pass_coefficients->b[1] значение -2.0f * high_pass_coefficients->b[0]
113 Записывает в high_pass_coefficients->b[2] значение high_pass_coefficients->b[0]
```

<a id="sym-726214"></a>

## vraudio::ComputeLowPassBiquadCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/filter_coefficient_generators.cc, строка 116 · function

```
BiquadCoefficients vraudio::ComputeLowPassBiquadCoefficients(int sample_rate,float specification_frequency,float attenuation)
```

AST · строки 116–154

```
118 Вызывает DCHECK_GT(sample_rate, 0)
119 Вызывает DCHECK_GE(specification_frequency, 0.0f)
120 Вызывает DCHECK_LE(specification_frequency, static_cast<float>(sample_rate) / 2.0f)
121 Вызывает DCHECK_LT(attenuation, 0.0f)
124 Объявляет — const float w0 = kTwoPi * specification_frequency / static_cast<float>(sample_rate);
129 Объявляет — float Q = 0.0f;
133 Объявляет — float attenuation_to_a_power = 1.0f;
136 Цикл — for (int order = kPolynomialOrder; order >= 0; --order)
137   Обновляет Q операцией += с kPolynomialCoefficients[order] * attenuation_to_a_power
138   Обновляет attenuation_to_a_power операцией *= с attenuation
142 Объявляет — const float alpha = std::sin(w0) / (2.0f * Q);
143 Объявляет — const float cos_w0 = std::cos(w0);
146 Объявляет — float a0 = 1.0f + alpha;
147 Объявляет — float a1 = -2.0f * cos_w0;
148 Объявляет — float a2 = 1.0f - alpha;
150 Объявляет — float b0_b2 = (1.0f - cos_w0) / 2.0f;
151 Объявляет — float b1 = 1.0f - cos_w0;
153 Возвращает BiquadCoefficients(a0, a1, a2, b0_b2, b1, b0_b2)
```

<a id="sym-726215"></a>

## vraudio::ComputeLowPassMonoPoleCoefficient

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/filter_coefficient_generators.cc, строка 156 · function

```
float vraudio::ComputeLowPassMonoPoleCoefficient(float cuttoff_frequency,int sample_rate)
```

AST · строки 156–168

```
158 Объявляет — float coefficient = 0.0f;
161 Если (cuttoff_frequency > kTwentyHz)
162   Объявляет — const float inverse_time_constant = kTwoPi * cuttoff_frequency;
163   Объявляет — const float sample_rate_float = static_cast<float>(sample_rate);
164   Записывает в coefficient значение sample_rate_float / (inverse_time_constant + sample_rate_float)
167 Возвращает coefficient
```

<a id="sym-726216"></a>

## vraudio::ComputeBandPassBiquadCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/filter_coefficient_generators.h, строка 53 · prototype

```
BiquadCoefficients vraudio::ComputeBandPassBiquadCoefficients(int sample_rate,float centre_frequency,int bandwidth)
```

[Разбор связанной реализации](symbols-0727.md#sym-726212)

Комментарий исходника

```
Computes corresponding biquad coefficients for band pass filter with respect
to the centre frequency and the bandwidth between -3 dB frequencies.

b0 + b1*z^-1 + b2*z^-2
H(z) = ------------------------
a0 + a1*z^-1 + a2*z^-2

where:
w0 = 2*pi*center_frequency/sample_rate

alpha = sin(w0)*sinh( ln(2)/2 * bandwidth * w0/sin(w0) )

b0 =   alpha
b1 =   0
b2 =  -alpha
a0 =   1 + alpha
a1 =  -2*cos(w0)
a2 =   1 - alpha

@param sample_rate Sampling rate in Hz.
@param centre_frequency Centre frequency of passband.
@param bandwidth Bandwidth in octaves between -3 dB frequencies.
@return Output structure of band-pass BiquadCoefficients.
```

<a id="sym-726217"></a>

## vraudio::ComputeDualBandBiquadCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/filter_coefficient_generators.h, строка 103 · prototype

```
void vraudio::ComputeDualBandBiquadCoefficients(int sample_rate,float crossover_frequency,BiquadCoefficients * low_pass_coefficients,BiquadCoefficients * high_pass_coefficients)
```

[Разбор связанной реализации](symbols-0727.md#sym-726213)

Комментарий исходника

```
Computes two sets of transfer function coefficients to be used with a
pair of generic bi-quad filters. The coefficients are used to implement a
phase-matched low-pass |low_pass_state| and high-pass |high_pass_state|
filter pair with a cross-over frequency defined as |crossover_frequency|.

Implementation of the matched bi-quad filter pair as described in:
http://www.ai.sri.com/ajh/ambisonics/BLaH3.pdf

b0 + b1*z^-1 + b2*z^-2
H(z) = ------------------------
a0 + a1*z^-1 + a2*z^-2

where:

a0 = 1

2(k^2 − 1)
a1 = --------------
k^2 + 2k + 1

k^2 - 2k + 1
a2 = --------------
k^2 + 2k + 1

low-pass:                   high-pass:

k^2                          1
b0 = -------------          b0 = --------------
k^2 + 2k + 1                k^2 + 2k + 1

b1 = 2b0                    b1 = -2b0

b2 = b0                     b2 = b0

and

pi * crossover_frequency
k = tan --------------------------
sample_frequency

@param sample_rate Sampling rate in [Hz]
@param crossover_frequency Cross-over frequency in [Hz]
@param low_pass_coefficients Output structure of low-pass bi-quad
coefficients
@param high_pass_coefficients Output structure of high-pass bi-quad
coefficients.
```

<a id="sym-726218"></a>

## vraudio::ComputeLowPassBiquadCoefficients

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/filter_coefficient_generators.h, строка 145 · prototype

```
BiquadCoefficients vraudio::ComputeLowPassBiquadCoefficients(int sample_rate,float specification_frequency,float attenuation)
```

[Разбор связанной реализации](symbols-0727.md#sym-726214)

Комментарий исходника

```

@param sample_rate Sampling rate in Hz.
@param specification_frequency Frequency at which attenuation applies in Hz.
@param attenuation Attenuation at specification_frequency in negative dB.
@return low_pass Output structure of low-pass BiquadCoefficients.
```

<a id="sym-726219"></a>

## vraudio::ComputeLowPassMonoPoleCoefficient

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/filter_coefficient_generators.h, строка 172 · prototype

```
float vraudio::ComputeLowPassMonoPoleCoefficient(float cuttoff_frequency,int sample_rate)
```

[Разбор связанной реализации](symbols-0727.md#sym-726215)

Комментарий исходника

```
Generates a coefficient for the |MonoPoleFilterClass| based on a 3dB
bandwidth.

The Laplace transfer function of a first order low pass system is:

1
------------     where tau is the RC time constant of the system.
1 + tau * s

For a discrete moving average filter with input x[n] and output y[n],
the difference equation is:
y[n] =  a * y[n - 1] + (1 - a) * x[n]
tau
a = ----------   where T is the sample period.
tau + T
since the -3dB bandwith of a first order system can be
1       related to its time constant by
f3 = --------------
2 * pi * tau       we can obtain 'a' from cuttoff_frequency and
sample rate.

@param cuttoff_frequency The -3dB frequency in Hz of the low pass lobe.
@param sample_rate System sampling rate.
@return A |MonoPoleFilterClass| coefficient for the specified bandwidth.
```

<a id="sym-726220"></a>

## vraudio::FirFilter::FirFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fir_filter.cc, строка 30 · function

```
vraudio::FirFilter::FirFilter(const AudioBuffer::Channel & filter_coefficients,size_t frames_per_buffer)
```

AST · строки 30–57

```
32 Вызывает DCHECK_GE(filter_coefficients.size(), 1U)
35 Объявляет — const size_t coefficients_length = filter_coefficients.size();
36 Записывает в filter_length_ значение coefficients_length + ((coefficients_length % SIMD_LENGTH == 0) ? 0 : SIMD_LENGTH - (coefficients_length % SIMD_LENGTH))
40 Записывает в num_filter_chunks_ значение filter_length_ / SIMD_LENGTH
41 Вызывает DCHECK_EQ(filter_length_ % SIMD_LENGTH, 0)
42 Записывает в coefficients_ значение AudioBuffer(kNumMonoChannels, filter_length_ * SIMD_LENGTH)
43 Объявляет — AudioBuffer::Channel* coefficients = &(coefficients_[0]);
46 Цикл — for (size_t coeff = 0; coeff < coefficients_length; ++coeff)
47   Объявляет — auto coefficient_iter = coefficients->begin() + (coeff * SIMD_LENGTH);
48   Вызывает std::fill(coefficient_iter, coefficient_iter + SIMD_LENGTH, filter_coefficients[coeff])
51 Вызывает std::fill(coefficients->begin() + (coefficients_length * SIMD_LENGTH), coefficients->end(), 0.0f)
55 Записывает в state_ значение AudioBuffer(kNumMonoChannels, frames_per_buffer + filter_length_)
56 Вызывает state_.Clear()
```

<a id="sym-726221"></a>

## vraudio::FirFilter::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fir_filter.cc, строка 59 · function

```
void vraudio::FirFilter::Process(const AudioBuffer::Channel & input,AudioBuffer::Channel * output)
```

AST · строки 59–150

```
61 Вызывает DCHECK(output)
62 Вызывает DCHECK_EQ(input.size(), state_.num_frames() - filter_length_)
65 Объявляет — const size_t input_length = input.size();
66 Вызывает std::copy_n(state_[0].end() - filter_length_, filter_length_, state_[0].begin())
68 Вызывает std::copy_n(input.begin(), input_length, state_[0].begin() + filter_length_)
69 Ветка препроцессора — #if defined(SIMD_DISABLED)
70   Объявляет — AudioBuffer::Channel* coefficients = &(coefficients_[0]);
71   Объявляет — AudioBuffer::Channel* data = &(state_[0]);
72   Цикл — for (size_t frame = 0; frame < input_length; ++frame)
73     Цикл — for (size_t coeff = 0; coeff < filter_length_; ++coeff)
74       Обновляет (*output)[frame] операцией += с (*coefficients)[coeff] * (*data)[filter_length_ - coeff]
78   Ветка препроцессора — #else
79     Объявляет — const SimdVector* cptr_input = reinterpret_cast<const SimdVector*>(&(state_[0][0]));
81     Объявляет — const SimdVector* cptr_filter = reinterpret_cast<const SimdVector*>(&(coefficients_[0][0]));
83     Объявляет — SimdVector* ptr_output = reinterpret_cast<SimdVector*>(&((*output)[0]));
85     Объявляет — const size_t num_input_chunks = input_length / SIMD_LENGTH;
86     Вызывает DCHECK_EQ(input_length % SIMD_LENGTH, 0)
91     Объявляет — SimdVector input_use;
93     Ветка препроцессора — #if defined(SIMD_SSE)
94       Объявляет — SimdVector input_split;
97     Цикл — for (size_t input_position = num_filter_chunks_; input_position < num_input_chunks + num_filter_chunks_; ++input_position)
101       Объявляет — SimdVector* output_now = &ptr_output[input_position - num_filter_chunks_];
102       Вызывает DCHECK_GE(input_position, num_filter_chunks_)
104       Цикл — for (size_t chunk = 0; chunk < num_filter_chunks_; ++chunk)
105         Объявляет — const size_t filter_index_offset = chunk * SIMD_LENGTH;
106         Объявляет — const SimdVector* input_a = &cptr_input[input_position - (chunk + 1)];
107         Объявляет — const SimdVector* input_b = &cptr_input[input_position - chunk];
108         Ветка препроцессора — #if defined(SIMD_SSE)
112           Записывает в input_split значение _mm_shuffle_ps(*input_a, *input_b, _MM_SHUFFLE(1, 0, 3, 2))
115           Записывает в *output_now значение SIMD_MULTIPLY_ADD( *input_b, cptr_filter[filter_index_offset], *output_now)
118           Записывает в input_use значение _mm_shuffle_ps(input_split, *input_b, _MM_SHUFFLE(2, 1, 2, 1))
120           Записывает в *output_now значение SIMD_MULTIPLY_ADD( input_use, cptr_filter[1 + filter_index_offset], *output_now)
123           Записывает в *output_now значение SIMD_MULTIPLY_ADD( input_split, cptr_filter[2 + filter_index_offset], *output_now)
126           Записывает в input_use значение _mm_shuffle_ps(*input_a, input_split, _MM_SHUFFLE(2, 1, 2, 1))
128           Записывает в *output_now значение SIMD_MULTIPLY_ADD( input_use, cptr_filter[3 + filter_index_offset], *output_now)
130           Ветка препроцессора — #elif defined(SIMD_NEON)
132             Записывает в *output_now значение SIMD_MULTIPLY_ADD( *input_b, cptr_filter[filter_index_offset], *output_now)
135             Записывает в input_use значение vextq_f32(*input_a, *input_b, 3)
136             Записывает в *output_now значение SIMD_MULTIPLY_ADD( input_use, cptr_filter[1 + filter_index_offset], *output_now)
139             Записывает в input_use значение vextq_f32(*input_a, *input_b, 2)
140             Записывает в *output_now значение SIMD_MULTIPLY_ADD( input_use, cptr_filter[2 + filter_index_offset], *output_now)
143             Записывает в input_use значение vextq_f32(*input_a, *input_b, 1)
144             Записывает в *output_now значение SIMD_MULTIPLY_ADD( input_use, cptr_filter[3 + filter_index_offset], *output_now)
```

<a id="sym-726222"></a>

## vraudio::FirFilter::FirFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fir_filter.h, строка 30 · prototype

```
vraudio::FirFilter::FirFilter(const AudioBuffer::Channel & filter_coefficients,size_t frames_per_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726220)

Комментарий исходника

```
Constructs a |FirFilter| from a mono |AudioBuffer| of filter coefficients.

@param filter_coefficients FIR filter coefficients.
@param frames_per_buffer Number of frames of data in each audio buffer.
```

<a id="sym-726223"></a>

## vraudio::FirFilter::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fir_filter.h, строка 38 · prototype

```
void vraudio::FirFilter::Process(const AudioBuffer::Channel & input,AudioBuffer::Channel * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726221)

Комментарий исходника

```
Filters an array of input with a finite impulse response (FIR) filter in
the time domain. All pointers and lengths passed must be SIMD compatible.

@param input Pointer to an aray of input.
@param output Pointer to a cleared block of memory of the input length.
```

<a id="sym-726224"></a>

## vraudio::FirFilter::filter_length

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/fir_filter.h, строка 43 · function

```
size_t vraudio::FirFilter::filter_length() const
```

AST · строки 43–43

```
43 Возвращает filter_length_
```

<a id="sym-726225"></a>

## vraudio::LinearGainRamp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain.cc, строка 25 · function

```
float vraudio::LinearGainRamp(size_t ramp_length,float start_gain,float end_gain,const AudioBuffer::Channel & input_samples,AudioBuffer::Channel * output_samples,bool accumulate_output)
```

AST · строки 25–51

```
29 Вызывает DCHECK(output_samples)
30 Вызывает DCHECK_EQ(input_samples.size(), output_samples->size())
31 Вызывает DCHECK_GT(ramp_length, 0U)
33 Объявляет — const size_t process_length = std::min(ramp_length, input_samples.size());
34 Объявляет — const float gain_increment_per_sample = (end_gain - start_gain) / static_cast<float>(ramp_length);
37 Объявляет — float current_gain = start_gain;
38 Если (accumulate_output)
39   Цикл — for (size_t frame = 0; frame < process_length; ++frame)
40     Обновляет (*output_samples)[frame] операцией += с current_gain * input_samples[frame]
41     Обновляет current_gain операцией += с gain_increment_per_sample
43 Иначе
44   Цикл — for (size_t frame = 0; frame < process_length; ++frame)
45     Записывает в (*output_samples)[frame] значение current_gain * input_samples[frame]
46     Обновляет current_gain операцией += с gain_increment_per_sample
50 Возвращает current_gain
```

<a id="sym-726226"></a>

## vraudio::ConstantGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain.cc, строка 53 · function

```
void vraudio::ConstantGain(size_t offset_index,float gain,const AudioBuffer::Channel & input_samples,AudioBuffer::Channel * output_samples,bool accumulate_output)
```

AST · строки 53–92

```
57 Вызывает DCHECK(output_samples)
58 Объявляет — const size_t input_size = input_samples.size();
59 Вызывает DCHECK_EQ(input_size, output_samples->size())
60 Вызывает DCHECK_LT(offset_index, input_size)
63 Объявляет — const size_t unaligned_samples = SIMD_LENGTH - (offset_index % SIMD_LENGTH);
64 Объявляет — const size_t offset_index_simd = std::min(input_size, offset_index + unaligned_samples);
66 Если (accumulate_output)
67   Цикл — for (size_t i = offset_index; i < offset_index_simd; ++i)
68     Обновляет (*output_samples)[i] операцией += с input_samples[i] * gain
70 Иначе
71   Цикл — for (size_t i = offset_index; i < offset_index_simd; ++i)
72     Записывает в (*output_samples)[i] значение input_samples[i] * gain
76 Если (offset_index_simd == input_size)
78   Завершает вызов без значения
81 Объявляет — const size_t aligned_length = input_size - offset_index_simd;
82 Объявляет — const float* aligned_input = &(input_samples[offset_index_simd]);
83 Объявляет — float* aligned_output = &(*output_samples)[offset_index_simd];
86 Если (accumulate_output)
87   Вызывает ScalarMultiplyAndAccumulate(aligned_length, gain, aligned_input, aligned_output)
89 Иначе
90   Вызывает ScalarMultiply(aligned_length, gain, aligned_input, aligned_output)
```

<a id="sym-726227"></a>

## vraudio::IsGainNearZero

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain.cc, строка 94 · function

```
bool vraudio::IsGainNearZero(float gain)
```

AST · строки 94–96

```
95 Возвращает std::abs(gain) < kNegative60dbInAmplitude
```

<a id="sym-726228"></a>

## vraudio::IsGainNearUnity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain.cc, строка 98 · function

```
bool vraudio::IsGainNearUnity(float gain)
```

AST · строки 98–100

```
99 Возвращает std::abs(1.0f - gain) < kNegative60dbInAmplitude
```

<a id="sym-726229"></a>

## vraudio::LinearGainRamp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain.h, строка 35 · prototype

```
float vraudio::LinearGainRamp(size_t ramp_length,float start_gain,float end_gain,const AudioBuffer::Channel & input_samples,AudioBuffer::Channel * output_samples,bool accumulate_output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726225)

Комментарий исходника

```
Implements a linearly-interpolated application of gain to a buffer channel.

@param ramp_length Length of interpolation ramp in samples. Must be > 0.
@param start_gain Starting gain value for ramp.
@param end_gain Finishing gain value for ramp.
@param input_samples Channel buffer to which interpolated gain is applied.
@param output_samples Channel buffer to contain scaled output.
@param accumulate_output True if the processed input should be mixed into the
output. Otherwise, the output will be replaced by the processed input.
@return Next gain value to be applied to the buffer channel.
```

<a id="sym-726230"></a>

## vraudio::ConstantGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain.h, строка 48 · prototype

```
void vraudio::ConstantGain(size_t offset_index,float gain,const AudioBuffer::Channel & input_samples,AudioBuffer::Channel * output_samples,bool accumulate_output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726226)

Комментарий исходника

```
Applies a gain value to a vector of buffer samples starting at some offset.

@param offset_index Starting index for gain application in buffer.
@param gain Gain value applied to samples.
@param input_samples Channel buffer to which gain is applied.
@param output_samples Channel buffer to contain scaled output.
@param accumulate_output True if the processed input should be mixed into the
output. Otherwise, the output will be replaced by the processed input.
```

<a id="sym-726231"></a>

## vraudio::IsGainNearZero

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain.h, строка 56 · prototype

```
bool vraudio::IsGainNearZero(float gain)
```

[Разбор связанной реализации](symbols-0727.md#sym-726227)

Комментарий исходника

```
Checks if the gain factor is close enough to zero (less than -60 decibels).

@param gain Gain value to be tested.
@return true if the current gain factors are near zero, false otherwise.
```

<a id="sym-726232"></a>

## vraudio::IsGainNearUnity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain.h, строка 63 · prototype

```
bool vraudio::IsGainNearUnity(float gain)
```

[Разбор связанной реализации](symbols-0727.md#sym-726228)

Комментарий исходника

```
Checks if the gain state is close enough to Unity (less than -60 decibels
below or above).

@param gain Gain value to be tested.
@return true if the current gain factors are near unity, false otherwise.
```

<a id="sym-726233"></a>

## vraudio::GainMixer::GainMixer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.cc, строка 25 · function

```
vraudio::GainMixer::GainMixer(size_t num_channels,size_t frames_per_buffer)
```

AST · строки 25–31

```
26 Инициализирует — : num_channels_(num_channels), output_(num_channels_, frames_per_buffer), is_empty_(false)
29 Вызывает DCHECK_NE(num_channels_, 0U)
30 Вызывает Reset()
```

<a id="sym-726234"></a>

## vraudio::GainMixer::AddInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.cc, строка 33 · function

```
void vraudio::GainMixer::AddInput(const AudioBuffer & input,const std::vector<float> & gains)
```

AST · строки 33–51

```
35 Вызывает DCHECK_EQ(gains.size(), num_channels_)
36 Вызывает DCHECK_EQ(input.num_channels(), num_channels_)
37 Вызывает DCHECK_EQ(input.num_frames(), output_.num_frames())
39 Объявляет — auto* gain_processors = GetOrCreateProcessors(input.source_id());
41 Цикл — for (size_t i = 0; i < num_channels_; ++i)
42   Если (input[i].IsEnabled())
43     Вызывает (*gain_processors)[i].ApplyGain(gains[i], input[i], &output_[i], true /* accumulate_output */)
45   Иначе
47     Вызывает (*gain_processors)[i].Reset(gains[i])
50 Записывает в is_empty_ значение false
```

<a id="sym-726235"></a>

## vraudio::GainMixer::AddInputChannel

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.cc, строка 53 · function

```
void vraudio::GainMixer::AddInputChannel(const AudioBuffer::Channel & input,SourceId source_id,const std::vector<float> & gains)
```

AST · строки 53–71

```
56 Вызывает DCHECK_EQ(gains.size(), num_channels_)
57 Вызывает DCHECK_EQ(input.size(), output_.num_frames())
59 Объявляет — auto* gain_processors = GetOrCreateProcessors(source_id);
61 Цикл — for (size_t i = 0; i < num_channels_; ++i)
62   Если (input.IsEnabled())
63     Вызывает (*gain_processors)[i].ApplyGain(gains[i], input, &output_[i], true /* accumulate_output */)
65   Иначе
67     Вызывает (*gain_processors)[i].Reset(gains[i])
70 Записывает в is_empty_ значение false
```

<a id="sym-726236"></a>

## vraudio::GainMixer::GetOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.cc, строка 73 · function

```
const AudioBuffer * vraudio::GainMixer::GetOutput() const
```

AST · строки 73–78

```
74 Если (is_empty_)
75   Возвращает nullptr
77 Возвращает &output_
```

<a id="sym-726237"></a>

## vraudio::GainMixer::Reset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.cc, строка 80 · function

```
void vraudio::GainMixer::Reset()
```

AST · строки 80–97

```
81 Если (!is_empty_)
83   Цикл — for (auto it = source_gain_processors_.begin(); it != source_gain_processors_.end(); /* no increment */)
86     Если (it->second.processors_active)
87       Записывает в it->second.processors_active значение false
88       Операция — ++it
89     Иначе
90       Вызывает source_gain_processors_.erase(it++)
94   Вызывает output_.Clear()
96 Записывает в is_empty_ значение true
```

<a id="sym-726238"></a>

## vraudio::GainMixer::GainProcessors::GainProcessors

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.cc, строка 99 · function

```
vraudio::GainMixer::GainProcessors::GainProcessors(size_t num_channels)
```

Границы Ctags · строки 99–100

```
100 Пустое тело функции.
```

<a id="sym-726239"></a>

## vraudio::GainMixer::GetOrCreateProcessors

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.cc, строка 102 · function

```
std::vector<GainProcessor> * vraudio::GainMixer::GetOrCreateProcessors(SourceId source_id)
```

AST · строки 102–113

```
107 Если (source_gain_processors_.find(source_id) == source_gain_processors_.end())
109   Вызывает source_gain_processors_.insert({source_id, GainProcessors(num_channels_)})
111 Записывает в source_gain_processors_.at(source_id).processors_active значение true
112 Возвращает &(source_gain_processors_.at(source_id).processors)
```

<a id="sym-726240"></a>

## vraudio::GainMixer::GainMixer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.h, строка 32 · prototype

```
vraudio::GainMixer::GainMixer(size_t num_channels,size_t frames_per_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726233)

<a id="sym-726241"></a>

## vraudio::GainMixer::AddInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.h, строка 40 · prototype

```
void vraudio::GainMixer::AddInput(const AudioBuffer & input,const std::vector<float> & gains)
```

[Разбор связанной реализации](symbols-0727.md#sym-726234)

Комментарий исходника

```
Adds a separately scaled version of each channel of the input buffer to the
output buffer's corresponding channels.

@param input Input buffer to be added.
@param gains Gains to be applied to the buffers channels. Must be equal in
length to the number of channels in |input|.
```

<a id="sym-726242"></a>

## vraudio::GainMixer::AddInputChannel

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.h, строка 49 · prototype

```
void vraudio::GainMixer::AddInputChannel(const AudioBuffer::Channel & input,SourceId source_id,const std::vector<float> & gains)
```

[Разбор связанной реализации](symbols-0727.md#sym-726235)

Комментарий исходника

```
Adds a single input channel to each of the output buffer's channels, with
a separate gain applied to the input channel per output channel.

@param input Input channel to be added.
@param source_id Identifier corresponding to the input.
@param gains Gains to be applied to the buffers channels. Must be equal in
length to the number of channels in the output buffer.
```

<a id="sym-726243"></a>

## vraudio::GainMixer::GetOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.h, строка 56 · prototype

```
const AudioBuffer * vraudio::GainMixer::GetOutput() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726236)

Комментарий исходника

```
Returns a pointer to the accumulator.

@return Pointer to the processed (mixed) output buffer, or nullptr if no
input has been added to the accumulator.
```

<a id="sym-726244"></a>

## vraudio::GainMixer::Reset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.h, строка 59 · prototype

```
void vraudio::GainMixer::Reset()
```

[Разбор связанной реализации](symbols-0727.md#sym-726237)

Комментарий исходника

```
Resets the state of the accumulator.
```

<a id="sym-726245"></a>

## vraudio::GainMixer::GainProcessors::GainProcessors

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.h, строка 65 · prototype

```
vraudio::GainMixer::GainProcessors::GainProcessors(size_t num_channels)
```

[Разбор связанной реализации](symbols-0727.md#sym-726238)

<a id="sym-726246"></a>

## vraudio::GainMixer::GetOrCreateProcessors

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_mixer.h, строка 79 · prototype

```
std::vector<GainProcessor> * vraudio::GainMixer::GetOrCreateProcessors(SourceId source_id)
```

[Разбор связанной реализации](symbols-0727.md#sym-726239)

Комментарий исходника

```
Returns the |GainProcessor|s associated with a |source_id| (or creates
one if needed) and sets the corresponding |processors_active| flag to true.

@param source_id Identifier for a given input.
@return The corresponding |ScalingAccumulators|.
```

<a id="sym-726247"></a>

## vraudio::GainProcessor::GainProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_processor.cc, строка 29 · function

```
vraudio::GainProcessor::GainProcessor()
```

AST · строки 29–29

```
29 Инициализирует — : current_gain_(0.0f), is_initialized_(false)
29 Пустое тело функции.
```

<a id="sym-726248"></a>

## vraudio::GainProcessor::GainProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_processor.cc, строка 31 · function

```
vraudio::GainProcessor::GainProcessor(float initial_gain)
```

AST · строки 31–32

```
32 Инициализирует — : current_gain_(initial_gain), is_initialized_(true)
32 Пустое тело функции.
```

<a id="sym-726249"></a>

## vraudio::GainProcessor::ApplyGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_processor.cc, строка 34 · function

```
void vraudio::GainProcessor::ApplyGain(float target_gain,const AudioBuffer::Channel & input,AudioBuffer::Channel * output,bool accumulate_output)
```

AST · строки 34–85

```
39 Вызывает DCHECK(output)
41 Если (!is_initialized_)
42   Вызывает Reset(target_gain)
46 Объявляет — const size_t input_length = input.size();
47 Вызывает DCHECK_GT(input_length, 0U)
48 Вызывает DCHECK_EQ(input_length, output->size())
51 Объявляет — size_t ramp_length = static_cast<size_t>(std::abs(target_gain - current_gain_) * static_cast<float>(kUnitRampLength));
56 Если (ramp_length > 0)
58   Записывает в current_gain_ значение LinearGainRamp(ramp_length, current_gain_, target_gain, input, output, accumulate_output)
60 Иначе
62   Записывает в current_gain_ значение target_gain
66 Если (ramp_length < input_length)
67   Если (IsGainNearZero(current_gain_))
69     Если (!accumulate_output)
71       Вызывает std::fill(output->begin() + ramp_length, output->end(), 0.0f)
73     Завершает вызов без значения
74   Иначе
74     Если (IsGainNearUnity(current_gain_) && !accumulate_output)
76       Если (&input != output)
78         Вызывает std::copy(input.begin() + ramp_length, input.end(), output->begin() + ramp_length)
81       Завершает вызов без значения
83   Вызывает ConstantGain(ramp_length, current_gain_, input, output, accumulate_output)
```

<a id="sym-726250"></a>

## vraudio::GainProcessor::GetGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_processor.cc, строка 87 · function

```
float vraudio::GainProcessor::GetGain() const
```

AST · строки 87–87

```
87 Возвращает current_gain_
```

<a id="sym-726251"></a>

## vraudio::GainProcessor::Reset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_processor.cc, строка 89 · function

```
void vraudio::GainProcessor::Reset(float gain)
```

AST · строки 89–92

```
90 Записывает в current_gain_ значение gain
91 Записывает в is_initialized_ значение true
```

<a id="sym-726252"></a>

## vraudio::GainProcessor::GainProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_processor.h, строка 35 · prototype

```
vraudio::GainProcessor::GainProcessor()
```

[Разбор связанной реализации](symbols-0727.md#sym-726247)

Комментарий исходника

```
Default constructor keeps the gain state uninitialized. The first call to
|ApplyGain| sets the internal gain state.
```

<a id="sym-726253"></a>

## vraudio::GainProcessor::GainProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_processor.h, строка 41 · prototype

```
vraudio::GainProcessor::GainProcessor(float initial_gain)
```

[Разбор связанной реализации](symbols-0727.md#sym-726248)

Комментарий исходника

```
Constructs |GainProcessor| with some initial gain value.

@param initial_gain Gain value used as starting point for first processing
period's gain ramping.
```

<a id="sym-726254"></a>

## vraudio::GainProcessor::ApplyGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_processor.h, строка 51 · prototype

```
void vraudio::GainProcessor::ApplyGain(float target_gain,const AudioBuffer::Channel & input,AudioBuffer::Channel * output,bool accumulate_output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726249)

Комментарий исходника

```
Applies gain supplied to the input samples.

@param target_gain Target gain value.
@param input Samples to which gain will be applied.
@param output Samples to which gain has been applied.
@param accumulate_output True if the processed input should be mixed into
the output. Otherwise, the output will be replaced by the processed
input.
```

<a id="sym-726255"></a>

## vraudio::GainProcessor::GetGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_processor.h, строка 57 · prototype

```
float vraudio::GainProcessor::GetGain() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726250)

Комментарий исходника

```
Returns the |current_gain_| value.

@return Current gain applied by the |GainProcessor|.
```

<a id="sym-726256"></a>

## vraudio::GainProcessor::Reset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/gain_processor.h, строка 62 · prototype

```
void vraudio::GainProcessor::Reset(float gain)
```

[Разбор связанной реализации](symbols-0727.md#sym-726251)

Комментарий исходника

```
Resets the gain processor to a new gain factor.

@param gain Gain value.
```

<a id="sym-726257"></a>

## vraudio::Mixer::Mixer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mixer.cc, строка 23 · function

```
vraudio::Mixer::Mixer(size_t target_num_channels,size_t frames_per_buffer)
```

AST · строки 23–26

```
24 Инициализирует — : output_(target_num_channels, frames_per_buffer), is_empty_(false)
25 Вызывает Reset()
```

<a id="sym-726258"></a>

## vraudio::Mixer::AddInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mixer.cc, строка 28 · function

```
void vraudio::Mixer::AddInput(const AudioBuffer & input)
```

AST · строки 28–40

```
29 Вызывает DCHECK_EQ(input.num_frames(), output_.num_frames())
32 Объявляет — const size_t num_channels = std::min(input.num_channels(), output_.num_channels());
34 Цикл — for (size_t n = 0; n < num_channels; ++n)
35   Если (input[n].IsEnabled())
36     Обновляет output_[n] операцией += с input[n]
39 Записывает в is_empty_ значение false
```

<a id="sym-726259"></a>

## vraudio::Mixer::GetOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mixer.cc, строка 42 · function

```
const AudioBuffer * vraudio::Mixer::GetOutput() const
```

AST · строки 42–47

```
43 Если (is_empty_)
44   Возвращает nullptr
46 Возвращает &output_
```

<a id="sym-726260"></a>

## vraudio::Mixer::Reset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mixer.cc, строка 49 · function

```
void vraudio::Mixer::Reset()
```

AST · строки 49–54

```
50 Если (!is_empty_)
51   Вызывает output_.Clear()
53 Записывает в is_empty_ значение true
```

<a id="sym-726261"></a>

## vraudio::Mixer::Mixer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mixer.h, строка 36 · prototype

```
vraudio::Mixer::Mixer(size_t target_num_channels,size_t frames_per_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726257)

Комментарий исходника

```
Constructor.

@param target_num_channels Target number of channels in accumulator buffer.
@param frames_per_buffer Number of frames in accumulator buffer.
```

<a id="sym-726262"></a>

## vraudio::Mixer::AddInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mixer.h, строка 41 · prototype

```
void vraudio::Mixer::AddInput(const AudioBuffer & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726258)

Комментарий исходника

```
Adds an input buffer to the mixer, updates the output buffer accordingly.

@param input Input buffer to be added.
```

<a id="sym-726263"></a>

## vraudio::Mixer::GetOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mixer.h, строка 47 · prototype

```
const AudioBuffer * vraudio::Mixer::GetOutput() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726259)

Комментарий исходника

```
Returns a pointer to the accumulator.

@return Pointer to the processed (mixed) output buffer, or nullptr if no
input has been added to the accumulator.
```

<a id="sym-726264"></a>

## vraudio::Mixer::Reset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mixer.h, строка 50 · prototype

```
void vraudio::Mixer::Reset()
```

[Разбор связанной реализации](symbols-0727.md#sym-726260)

Комментарий исходника

```
Resets the state of the accumulator.
```

<a id="sym-726265"></a>

## vraudio::MonoPoleFilter::MonoPoleFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mono_pole_filter.cc, строка 26 · function

```
vraudio::MonoPoleFilter::MonoPoleFilter(float coefficient)
```

AST · строки 26–28

```
26 Инициализирует — : previous_output_(0.0f)
27 Вызывает SetCoefficient(coefficient)
```

<a id="sym-726266"></a>

## vraudio::MonoPoleFilter::SetCoefficient

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mono_pole_filter.cc, строка 30 · function

```
void vraudio::MonoPoleFilter::SetCoefficient(float coefficient)
```

AST · строки 30–32

```
31 Записывает в coefficient_ значение std::max(std::min(coefficient, 1.0f), 0.0f)
```

<a id="sym-726267"></a>

## vraudio::MonoPoleFilter::Filter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mono_pole_filter.cc, строка 34 · function

```
bool vraudio::MonoPoleFilter::Filter(const AudioBuffer::Channel & input,AudioBuffer::Channel * output)
```

AST · строки 34–57

```
37 Вызывает DCHECK(output)
38 Объявляет — const size_t num_frames = input.size();
39 Вызывает DCHECK_EQ(num_frames, output->size())
43 Если (coefficient_ < kEpsilonFloat)
44   Записывает в previous_output_ значение input[num_frames - 1]
45   Возвращает false
51 Цикл — for (size_t frame = 0; frame < num_frames; ++frame)
52   Записывает в (*output)[frame] значение coefficient_ * (previous_output_ - input[frame]) + input[frame]
54   Записывает в previous_output_ значение (*output)[frame]
56 Возвращает true
```

<a id="sym-726268"></a>

## vraudio::MonoPoleFilter::MonoPoleFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mono_pole_filter.h, строка 30 · prototype

```
vraudio::MonoPoleFilter::MonoPoleFilter(float coefficient)
```

[Разбор связанной реализации](symbols-0727.md#sym-726265)

Комментарий исходника

```
Constructs a |MonoPoleFilter| given a single coefficient.

@param coefficient A single coefficient between 0.0f and 1.0f.
```

<a id="sym-726269"></a>

## vraudio::MonoPoleFilter::Filter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mono_pole_filter.h, строка 39 · prototype

```
bool vraudio::MonoPoleFilter::Filter(const AudioBuffer::Channel & input,AudioBuffer::Channel * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726267)

Комментарий исходника

```
Filter method for use with AudioBuffer::Channel.

@param input |AudioBuffer::Channel| of input to be processed.
@param output Pointer to output |AudioBuffer::Channel|.
@return Returns false if the filter has an allpass configuration. This
helps to avoid copies whenever the output is expected to be identical
to the input.
```

<a id="sym-726270"></a>

## vraudio::MonoPoleFilter::SetCoefficient

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/mono_pole_filter.h, строка 44 · prototype

```
void vraudio::MonoPoleFilter::SetCoefficient(float coefficient)
```

[Разбор связанной реализации](symbols-0727.md#sym-726266)

Комментарий исходника

```
Sets the filter's coefficent.

@param coefficient A mono pole filter coefficient.
```

<a id="sym-726271"></a>

## vraudio::MultiChannelIir::Create

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/multi_channel_iir.cc, строка 29 · function

```
std::unique_ptr<MultiChannelIir> vraudio::MultiChannelIir::Create(size_t num_channels,size_t frames_per_buffer,const std::vector<std::vector<float>> & numerators,const std::vector<std::vector<float>> & denominators)
```

AST · строки 29–66

```
33 Вызывает CHECK_EQ(denominators.size(), numerators.size())
34 Вызывает CHECK_EQ(denominators.size(), num_channels)
35 Вызывает CHECK_EQ(num_channels % SIMD_LENGTH, 0U)
36 Вызывает CHECK_GT(num_channels, 0U)
37 Цикл — for (size_t channel = 0; channel < num_channels; ++channel)
38   Вызывает CHECK_GT(denominators[channel].size(), 0U)
39   Вызывает CHECK_GT(std::abs(denominators[channel][0]), std::numeric_limits<float>::epsilon())
41   Вызывает CHECK_EQ(denominators[channel].size(), numerators[channel].size())
44 Объявляет — std::unique_ptr<MultiChannelIir> multi_channel_iir(new MultiChannelIir( num_channels, frames_per_buffer, numerators[0].size()));
46 Вызывает CHECK(multi_channel_iir)
48 Цикл — for (size_t channel = 0; channel < num_channels; ++channel)
49   Объявляет — size_t interleaved_index = channel;
50   Цикл — for (size_t i = 0; i < numerators[channel].size(); ++i)
55     Записывает в multi_channel_iir->numerator_[0][interleaved_index] значение numerators[channel][i] / denominators[channel][0]
57     Записывает в multi_channel_iir->denominator_[0][interleaved_index] значение denominators[channel][i] / ((i > 0) ? -denominators[channel][0] : denominators[channel][0])
60     Обновляет interleaved_index операцией += с num_channels
64 Вызывает multi_channel_iir->delay_line_.Clear()
65 Возвращает multi_channel_iir
```

<a id="sym-726272"></a>

## vraudio::MultiChannelIir::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/multi_channel_iir.cc, строка 68 · function

```
void vraudio::MultiChannelIir::Process(AudioBuffer::Channel * interleaved_buffer)
```

AST · строки 68–140

```
70 Вызывает DCHECK(interleaved_buffer)
71 Вызывает DCHECK_EQ(interleaved_buffer->size(), num_channels_ * frames_per_buffer_)
72 Объявляет — const SimdVector* simd_numerator = reinterpret_cast<SimdVector*>(&(numerator_[0][0]));
74 Объявляет — const SimdVector* simd_denominator = reinterpret_cast<SimdVector*>(&(denominator_[0][0]));
76 Объявляет — SimdVector* simd_delay_line = reinterpret_cast<SimdVector*>(&(delay_line_[0][0]));
78 Объявляет — SimdVector* simd_buffer = reinterpret_cast<SimdVector*>(&((*interleaved_buffer)[0]));
81 Объявляет — const size_t num_channel_chunks = num_channels_ / SIMD_LENGTH;
82 Объявляет — const size_t num_buffer_chunks = interleaved_buffer->size() / SIMD_LENGTH;
83 Объявляет — const size_t delay_length_in_chunks = std::max(static_cast<size_t>(1), num_channel_chunks * num_coefficients_);
85 Цикл — for (size_t current_frame = 0, individual_frame = 0; current_frame < num_buffer_chunks; current_frame += num_channel_chunks, individual_frame += num_channels_)
88   Вызывает DCHECK_LT(individual_frame, interleaved_buffer->size())
91   Вызывает std::copy_n(interleaved_buffer->begin() + individual_frame, num_channels_, delay_line_[0].begin() + (delay_line_front_ * SIMD_LENGTH))
102   Цикл — for (size_t channel_chunk = 0; channel_chunk < num_channel_chunks; ++channel_chunk)
107     Объявляет — const float kZerof = 0.0f;
108     Записывает в simd_buffer[current_frame + channel_chunk] значение SIMD_LOAD_ONE_FLOAT(kZerof)
109     Цикл — for (size_t coeff_offset = num_channel_chunks; coeff_offset < delay_length_in_chunks; coeff_offset += num_channel_chunks)
113       Объявляет — const size_t multiplication_index = channel_chunk + coeff_offset;
114       Объявляет — const size_t delay_multiplication_index = (multiplication_index + delay_line_front_) % delay_length_in_chunks;
116       Объявляет — const size_t delay_write_index = channel_chunk + delay_line_front_;
117       Записывает в simd_delay_line[delay_write_index] значение SIMD_MULTIPLY_ADD(simd_denominator[multiplication_index], simd_delay_line[delay_multiplication_index], simd_delay_line[delay_write_index])
122     Цикл — for (size_t coeff_offset = 0; coeff_offset < delay_length_in_chunks; coeff_offset += num_channel_chunks)
125       Объявляет — const size_t multiplication_index = channel_chunk + coeff_offset;
126       Объявляет — const size_t write_index = current_frame + channel_chunk;
127       Объявляет — const size_t delay_multiplication_index = (multiplication_index + delay_line_front_) % delay_length_in_chunks;
129       Записывает в simd_buffer[write_index] значение SIMD_MULTIPLY_ADD(simd_numerator[multiplication_index], simd_delay_line[delay_multiplication_index], simd_buffer[write_index])
136   Записывает в delay_line_front_ значение ((static_cast<int>(delay_line_front_) - num_channel_chunks + delay_length_in_chunks) % delay_length_in_chunks)
```

<a id="sym-726273"></a>

## vraudio::MultiChannelIir::MultiChannelIir

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/multi_channel_iir.cc, строка 142 · function

```
vraudio::MultiChannelIir::MultiChannelIir(size_t num_channels,size_t frames_per_buffer,size_t num_coefficients)
```

AST · строки 142–152

```
144 Инициализирует — : num_channels_(num_channels), #if !DISABLE_CHECKS frames_per_buffer_(frames_per_buffer), #endif num_coefficients_(num_coefficients), delay_line_front_(0), numerator_(kNumMonoChannels, num_coefficients_ * num_channels_), denominator_(kNumMonoChannels, num_coefficients_ * num_channels_), delay_line_(kNumMonoChannels, num_coefficients_ * num_channels_)
152 Пустое тело функции.
```

<a id="sym-726274"></a>

## vraudio::MultiChannelIir::Create

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/multi_channel_iir.h, строка 41 · prototype

```
std::unique_ptr<MultiChannelIir> vraudio::MultiChannelIir::Create(size_t num_channels,size_t frames_per_buffer,const std::vector<std::vector<float>> & numerators,const std::vector<std::vector<float>> & denominators)
```

[Разбор связанной реализации](symbols-0727.md#sym-726271)

Комментарий исходника

```
Returns a |MultiChannelIir| given valid parameters.

@param num_channels Number of channels in each input buffer. The number of
channels must be divisible by |SIMD_LENGTH|.
@param frames_per_buffer Number of frames in each input buffer.
@param numerators Numerator coefficients, one set per channel.
@param denominators Denominator coefficients, should be equal in length to
the |numerator| vector, one set per channel.
@return A |MultiChannelIir| instance.
```

<a id="sym-726275"></a>

## vraudio::MultiChannelIir::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/multi_channel_iir.h, строка 51 · prototype

```
void vraudio::MultiChannelIir::Process(AudioBuffer::Channel * interleaved_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726272)

Комментарий исходника

```
Processes an interleaved buffer of input data with the given IIR filter.

@param interleaved_buffer A single channel of data containing input in
interleaved format, this will contain output data in interleaved format
on return.
```

<a id="sym-726276"></a>

## vraudio::MultiChannelIir::MultiChannelIir

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/multi_channel_iir.h, строка 61 · prototype

```
vraudio::MultiChannelIir::MultiChannelIir(size_t num_channels,size_t frames_per_buffer,size_t num_coefficients)
```

[Разбор связанной реализации](symbols-0727.md#sym-726273)

Комментарий исходника

```
Constructs a |MultiChannelIir|.

@param num_channels Number of channels in each input buffer. The number of
channels must be divisible by |SIMD_LENGTH|.
@param frames_per_buffer Number of frames in each input buffer.
@param num_coefficients Number of coefficients in the numerator, which
equals the number in the denominator.
```

<a id="sym-726277"></a>

## vraudio::NearFieldProcessor::NearFieldProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/near_field_processor.cc, строка 42 · function

```
vraudio::NearFieldProcessor::NearFieldProcessor(int sample_rate,size_t frames_per_buffer)
```

AST · строки 42–67

```
44 Инициализирует — : frames_per_buffer_(frames_per_buffer), delay_compensation_(static_cast<size_t>(kMeanHrtfGroupDelaySeconds * static_cast<float>(sample_rate)) - kMeanShelfFilterGroupDelaySamples), lo_pass_filter_(BiquadCoefficients(), frames_per_buffer_), hi_pass_filter_(BiquadCoefficients(), frames_per_buffer_), low_passed_buffer_(kNumMonoChannels, frames_per_buffer_), delay_filter_(delay_compensation_, frames_per_buffer_)
52 Вызывает DCHECK_GT(sample_rate, 0)
53 Вызывает DCHECK_GT(frames_per_buffer, 0)
54 Вызывает DCHECK_LT(kCrossOverFrequencyHz, 0.5f * static_cast<float>(sample_rate))
58 Объявляет — BiquadCoefficients lo_pass_coefficients;
59 Объявляет — BiquadCoefficients hi_pass_coefficients;
60 Вызывает ComputeDualBandBiquadCoefficients(sample_rate, kCrossOverFrequencyHz, &lo_pass_coefficients, &hi_pass_coefficients)
65 Вызывает lo_pass_filter_.SetCoefficients(lo_pass_coefficients)
66 Вызывает hi_pass_filter_.SetCoefficients(hi_pass_coefficients)
```

<a id="sym-726278"></a>

## vraudio::NearFieldProcessor::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/near_field_processor.cc, строка 69 · function

```
void vraudio::NearFieldProcessor::Process(const AudioBuffer::Channel & input,AudioBuffer::Channel * output,bool enable_hrtf)
```

AST · строки 69–95

```
73 Вызывает DCHECK(output)
74 Вызывает DCHECK_EQ(input.size(), frames_per_buffer_)
75 Вызывает DCHECK_EQ(output->size(), frames_per_buffer_)
78 Объявляет — auto* low_passed_channel = &low_passed_buffer_[0];
79 Вызывает lo_pass_filter_.Filter(input, low_passed_channel)
82 Вызывает hi_pass_filter_.Filter(input, output)
87 Вызывает ConstantGain(/*offset_index=*/0, -kBassBoost, *low_passed_channel, output, /*accumulate_output=*/true)
90 Если (enable_hrtf)
92   Вызывает delay_filter_.InsertData(*output)
93   Вызывает delay_filter_.GetDelayedData(delay_compensation_, output)
```

<a id="sym-726279"></a>

## vraudio::NearFieldProcessor::NearFieldProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/near_field_processor.h, строка 39 · prototype

```
vraudio::NearFieldProcessor::NearFieldProcessor(int sample_rate,size_t frames_per_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726277)

Комментарий исходника

```
Constructor of the |NearFieldProcessor|, uses the following parameters:

@param sample_rate Sampling rate in [Hz].
@param frames_per_buffer Number of frames per buffer in the input/output
signal.
```

<a id="sym-726280"></a>

## vraudio::NearFieldProcessor::GetDelayCompensation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/near_field_processor.h, строка 42 · function

```
size_t vraudio::NearFieldProcessor::GetDelayCompensation() const
```

AST · строки 42–42

```
42 Возвращает delay_compensation_
```

<a id="sym-726281"></a>

## vraudio::NearFieldProcessor::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/near_field_processor.h, строка 49 · prototype

```
void vraudio::NearFieldProcessor::Process(const AudioBuffer::Channel & input,AudioBuffer::Channel * output,bool enable_hrtf)
```

[Разбор связанной реализации](symbols-0727.md#sym-726278)

Комментарий исходника

```
Applies approximate near field effect to the source mono input signal.

@param input Mono input channel.
@param output Pointer to mono output channel.
@param enable_hrtf Whether to enable delay compensation for HRTF filtering.
```

<a id="sym-726282"></a>

## vraudio::CalculateDirectivity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/occlusion_calculator.cc, строка 26 · function

```
float vraudio::CalculateDirectivity(float alpha,float order,const SphericalAngle & spherical_angle)
```

AST · строки 26–41

```
29 Объявляет — const float alpha_clamped = std::min(std::max(alpha, 0.0f), 1.0f);
32 Если (alpha_clamped < std::numeric_limits<float>::epsilon())
33   Возвращает 1.0f
34 Иначе
35   Объявляет — const float gain = (1.0f - alpha_clamped) + alpha_clamped * (std::cos(spherical_angle.azimuth()) * std::cos(spherical_angle.elevation()));
39   Возвращает std::pow(std::abs(gain), std::max(order, 1.0f))
```

<a id="sym-726283"></a>

## vraudio::CalculateOcclusionFilterCoefficient

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/occlusion_calculator.cc, строка 43 · function

```
float vraudio::CalculateOcclusionFilterCoefficient(float directivity,float occlusion_intensity)
```

AST · строки 43–50

```
45 Вызывает DCHECK_GE(occlusion_intensity, 0.0f)
47 Объявляет — const float occlusion_factor = 1.0f / IntegerPow(occlusion_intensity + 1.0f, 4);
49 Возвращает std::max(0.0f, 1.0f - directivity * occlusion_factor)
```

<a id="sym-726284"></a>

## vraudio::CalculateDirectivity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/occlusion_calculator.h, строка 38 · prototype

```
float vraudio::CalculateDirectivity(float alpha,float order,const SphericalAngle & spherical_angle)
```

[Разбор связанной реализации](symbols-0727.md#sym-726282)

Комментарий исходника

```
Calculates directivity gain value for supplied source and listener
parameters.

@param alpha Balance between dipole pattern and omnidirectional pattern for
source emission. By varying this value, differing directivity patterns
can be formed. Value in range [0, 1]. 2D visualization for several
values: http://goo.gl/GhKvoc.
@param order Order of directivity function. Higher values will result in
increased directivity. Value in range [1, +inf]. 2D visualization for
several orders:
http://goo.gl/sNrm1a.
@param spherical_angle Spherical angle of the listener relative to the
audio source which is being shaped.
@return Gain value in range [0, 1].
```

<a id="sym-726285"></a>

## vraudio::CalculateOcclusionFilterCoefficient

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/occlusion_calculator.h, строка 49 · prototype

```
float vraudio::CalculateOcclusionFilterCoefficient(float directivity,float occlusion_intensity)
```

[Разбор связанной реализации](symbols-0727.md#sym-726283)

Комментарий исходника

```
This function calculates a |MonoPoleFilter| coefficient based upon the
directivity and occlusion values. The coefficient calculation was designed
via empirical methods.

@param directivity Gain value calculated based upon the directivity.
@param occlusion_intensity Gain value calculated based upon the degree of
occlusion.
@return Filter coefficient for a mono pole low pass filter.
```

<a id="sym-726286"></a>

## vraudio::clamp_to_non_zero

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.cc, строка 36 · function

```
size_t vraudio::clamp_to_non_zero(const size_t & val)
```

AST · строки 36–36

```
36 Возвращает (val < 1)? 1 : val
```

<a id="sym-726287"></a>

## vraudio::PartitionedFftFilter::PartitionedFftFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.cc, строка 38 · function

```
vraudio::PartitionedFftFilter::PartitionedFftFilter(size_t filter_size,size_t frames_per_buffer,FftManager * fft_manager)
```

AST · строки 38–42

```
41 Инициализирует — : PartitionedFftFilter(filter_size, frames_per_buffer, filter_size, fft_manager)
42 Пустое тело функции.
```

<a id="sym-726288"></a>

## vraudio::PartitionedFftFilter::PartitionedFftFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.cc, строка 44 · function

```
vraudio::PartitionedFftFilter::PartitionedFftFilter(size_t filter_size,size_t frames_per_buffer,size_t max_filter_size,FftManager * fft_manager)
```

AST · строки 44–79

```
48 Инициализирует — : fft_manager_(fft_manager), fft_size_(fft_manager_->GetFftSize()), chunk_size_(fft_size_ / 2), frames_per_buffer_(frames_per_buffer), max_filter_size_( CeilToMultipleOfFramesPerBuffer(max_filter_size, frames_per_buffer_)), max_num_partitions_(max_filter_size_ / frames_per_buffer_), filter_size_( CeilToMultipleOfFramesPerBuffer(filter_size, frames_per_buffer_)), num_partitions_(filter_size_ / frames_per_buffer_), kernel_freq_domain_buffer_(max_num_partitions_, fft_size_), buffer_selector_(0), curr_front_buffer_(0), freq_domain_buffer_(max_num_partitions_, fft_size_), filtered_time_domain_buffers_(kNumStereoChannels, fft_size_), freq_domain_accumulator_(kNumMonoChannels, fft_size_), temp_zeropad_buffer_(kNumMonoChannels, chunk_size_), temp_kernel_chunk_buffer_(kNumMonoChannels, frames_per_buffer_)
68 Вызывает CHECK(fft_manager_)
69 Вызывает CHECK_LE(frames_per_buffer_, chunk_size_)
70 Вызывает CHECK_GE(filter_size_, filter_size)
71 Вызывает CHECK_GE(max_filter_size_, max_filter_size)
73 Вызывает CHECK_LE(filter_size, max_filter_size_)
75 Вызывает CHECK_EQ(num_partitions_ * frames_per_buffer_, filter_size_)
76 Вызывает CHECK_EQ(max_num_partitions_ * frames_per_buffer_, max_filter_size_)
78 Вызывает Clear()
```

<a id="sym-726289"></a>

## vraudio::PartitionedFftFilter::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.cc, строка 81 · function

```
void vraudio::PartitionedFftFilter::Clear()
```

AST · строки 81–89

```
83 Цикл — for (size_t i = 0; i < num_partitions_; ++i)
84   Вызывает kernel_freq_domain_buffer_[i].Clear()
85   Вызывает freq_domain_buffer_[i].Clear()
88 Вызывает filtered_time_domain_buffers_.Clear()
```

<a id="sym-726290"></a>

## vraudio::PartitionedFftFilter::ResetFreqDomainBuffers

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.cc, строка 91 · function

```
void vraudio::PartitionedFftFilter::ResetFreqDomainBuffers(size_t new_filter_size)
```

AST · строки 91–124

```
94 Вызывает DCHECK_GT(new_filter_size, 0U)
95 Записывает в filter_size_ значение CeilToMultipleOfFramesPerBuffer(new_filter_size, frames_per_buffer_)
97 Вызывает DCHECK_LE(filter_size_, max_filter_size_)
99 Объявляет — const size_t old_num_partitions = num_partitions_;
100 Записывает в num_partitions_ значение std::max(static_cast<size_t>(1), filter_size_ / frames_per_buffer_)
101 Объявляет — const size_t min_num_partitions = std::min(old_num_partitions, num_partitions_);
104 Если (curr_front_buffer_ > 0)
106   Объявляет — FreqDomainBuffer temp_freq_domain_buffer(min_num_partitions, fft_size_);
110   Цикл — for (size_t i = 0; i < min_num_partitions; ++i)
111     Записывает в temp_freq_domain_buffer[i] значение freq_domain_buffer_[(curr_front_buffer_ + i) % old_num_partitions]
115   Цикл — for (size_t i = 0; i < min_num_partitions; ++i)
116     Записывает в freq_domain_buffer_[i] значение temp_freq_domain_buffer[i]
118   Записывает в curr_front_buffer_ значение 0
121 Цикл — for (size_t i = old_num_partitions; i < num_partitions_; ++i)
122   Вызывает freq_domain_buffer_[i].Clear()
```

<a id="sym-726291"></a>

## vraudio::PartitionedFftFilter::ReplacePartition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.cc, строка 126 · function

```
void vraudio::PartitionedFftFilter::ReplacePartition(size_t partition_index,const AudioBuffer::Channel & kernel_chunk)
```

AST · строки 126–134

```
128 Вызывает DCHECK_GE(partition_index, 0U)
129 Вызывает DCHECK_LT(partition_index, num_partitions_)
130 Вызывает DCHECK_EQ(kernel_chunk.size(), frames_per_buffer_)
132 Вызывает fft_manager_->FreqFromTimeDomain( kernel_chunk, &kernel_freq_domain_buffer_[partition_index])
```

<a id="sym-726292"></a>

## vraudio::PartitionedFftFilter::SetFilterLength

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.cc, строка 136 · function

```
void vraudio::PartitionedFftFilter::SetFilterLength(size_t new_filter_size)
```

AST · строки 136–152

```
137 Вызывает DCHECK_GT(new_filter_size, 0U)
138 Записывает в new_filter_size значение CeilToMultipleOfFramesPerBuffer(new_filter_size, frames_per_buffer_)
140 Вызывает DCHECK_LE(new_filter_size, max_filter_size_)
142 Объявляет — const size_t new_num_partitions = new_filter_size / frames_per_buffer_;
143 Вызывает DCHECK_LE(new_num_partitions, max_num_partitions_)
146 Цикл — for (size_t i = num_partitions_; i < new_num_partitions; ++i)
147   Вызывает kernel_freq_domain_buffer_[i].Clear()
151 Вызывает ResetFreqDomainBuffers(new_filter_size)
```

<a id="sym-726293"></a>

## vraudio::PartitionedFftFilter::SetTimeDomainKernel

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.cc, строка 154 · function

```
void vraudio::PartitionedFftFilter::SetTimeDomainKernel(const AudioBuffer::Channel & kernel)
```

AST · строки 154–193

```
168 Объявляет — const size_t new_num_partitions = CeilToMultipleOfFramesPerBuffer(kernel.size(), frames_per_buffer_) / frames_per_buffer_;
172 Объявляет — auto& padded_channel = temp_kernel_chunk_buffer_[0];
174 Цикл — for (size_t partition = 0; partition < new_num_partitions; ++partition)
175   Вызывает DCHECK_LE(partition * frames_per_buffer_, kernel.size())
176   Объявляет — const float* chunk_begin_itr = kernel.begin() + partition * frames_per_buffer_;
178   Объявляет — const size_t num_frames_to_copy = std::min<size_t>(frames_per_buffer_, kernel.end() - chunk_begin_itr);
181   Вызывает std::copy_n(chunk_begin_itr, num_frames_to_copy, padded_channel.begin())
183   Вызывает std::fill(padded_channel.begin() + num_frames_to_copy, padded_channel.end(), 0.0f)
185   Вызывает fft_manager_->FreqFromTimeDomain(padded_channel, &kernel_freq_domain_buffer_[partition])
189 Если (new_num_partitions != num_partitions_)
190   Объявляет — const size_t new_filter_size = new_num_partitions * frames_per_buffer_;
191   Вызывает ResetFreqDomainBuffers(new_filter_size)
```

<a id="sym-726294"></a>

## vraudio::PartitionedFftFilter::SetFreqDomainKernel

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.cc, строка 195 · function

```
void vraudio::PartitionedFftFilter::SetFreqDomainKernel(const FreqDomainBuffer & kernel)
```

AST · строки 195–207

```
196 Вызывает DCHECK_LE(kernel.num_channels(), max_num_partitions_)
197 Вызывает DCHECK_EQ(kernel.num_frames(), fft_size_)
199 Объявляет — const size_t new_num_partitions = kernel.num_channels();
200 Цикл — for (size_t i = 0; i < new_num_partitions; ++i)
201   Записывает в kernel_freq_domain_buffer_[i] значение kernel[i]
203 Если (new_num_partitions != num_partitions_)
204   Объявляет — const size_t new_filter_size = new_num_partitions * frames_per_buffer_;
205   Вызывает ResetFreqDomainBuffers(new_filter_size)
```

<a id="sym-726295"></a>

## vraudio::PartitionedFftFilter::Filter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.cc, строка 209 · function

```
void vraudio::PartitionedFftFilter::Filter(const FreqDomainBuffer::Channel & input)
```

AST · строки 209–235

```
212 Вызывает DCHECK_EQ(input.size(), fft_size_)
213 Вызывает std::copy_n(input.begin(), fft_size_, freq_domain_buffer_[curr_front_buffer_].begin())
215 Записывает в buffer_selector_ значение !buffer_selector_
216 Вызывает freq_domain_accumulator_.Clear()
217 Объявляет — auto* accumulator_channel = &freq_domain_accumulator_[0];
219 Цикл — for (size_t i = 0; i < num_partitions_; ++i)
221   Объявляет — const size_t modulo_index = (curr_front_buffer_ + i) % num_partitions_;
224   Вызывает fft_manager_->FreqDomainConvolution(freq_domain_buffer_[modulo_index], kernel_freq_domain_buffer_[i], accumulator_channel)
229 Записывает в curr_front_buffer_ значение (curr_front_buffer_ + num_partitions_ - 1) % clamp_to_non_zero(num_partitions_)
233 Вызывает fft_manager_->TimeFromFreqDomain( *accumulator_channel, &filtered_time_domain_buffers_[buffer_selector_])
```

<a id="sym-726296"></a>

## vraudio::PartitionedFftFilter::GetFilteredSignal

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.cc, строка 237 · function

```
void vraudio::PartitionedFftFilter::GetFilteredSignal(AudioBuffer::Channel * output)
```

AST · строки 237–267

```
239 Вызывает DCHECK(output)
240 Вызывает DCHECK_EQ(output->size(), frames_per_buffer_)
242 Объявляет — const size_t curr_buffer = buffer_selector_;
243 Объявляет — const size_t prev_buffer = !buffer_selector_;
246 Если (frames_per_buffer_ == chunk_size_)
247   Вызывает AddPointwise(chunk_size_, &(filtered_time_domain_buffers_[curr_buffer][0]), &filtered_time_domain_buffers_[prev_buffer][chunk_size_], &((*output)[0]))
250 Иначе
257   Объявляет — const auto& first_channel = filtered_time_domain_buffers_[curr_buffer];
258   Объявляет — const auto& second_channel = filtered_time_domain_buffers_[prev_buffer];
259   Объявляет — auto& output_channel = temp_zeropad_buffer_[0];
260   Цикл — for (size_t i = 0; i < frames_per_buffer_; ++i)
261     Записывает в output_channel[i] значение first_channel[i] + second_channel[i + frames_per_buffer_]
264   Вызывает std::copy_n(temp_zeropad_buffer_[0].begin(), frames_per_buffer_, output->begin())
```

<a id="sym-726297"></a>

## vraudio::PartitionedFftFilter::PartitionedFftFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.h, строка 47 · prototype

```
vraudio::PartitionedFftFilter::PartitionedFftFilter(size_t filter_size,size_t frames_per_buffer,FftManager * fft_manager)
```

[Разбор связанной реализации](symbols-0727.md#sym-726287)

Комментарий исходника

```
Constructor preallocates memory based on the |filter_size|. This can be
used for simplicity if the filter size will be constant after creation.

@param filter_size Length of the time domain filter in samples. This will
be increased such that it becomes a multiple of |chunk_size_|.
@param frames_per_buffer Number of points in each time domain input buffer.
@param fft_manager Pointer to a manager to perform FFT transformations.
```

<a id="sym-726298"></a>

## vraudio::PartitionedFftFilter::PartitionedFftFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.h, строка 59 · prototype

```
vraudio::PartitionedFftFilter::PartitionedFftFilter(size_t filter_size,size_t frames_per_buffer,size_t max_filter_size,FftManager * fft_manager)
```

[Разбор связанной реализации](symbols-0727.md#sym-726288)

Комментарий исходника

```
Constructor preallocates memory based on the |max_filter_size|. The
|fft_size_| will be twice |frames_per_buffer| if this is a power of two and
twice the next larger power of two if it is not.

@param filter_size Length of the time domain filter in samples. This will
be increased such that it becomes a multiple of |chunk_size_|.
@param frames_per_buffer Number of points in each time domain input buffer.
@param max_filter_size Maximum length that |filter_size| can get.
@param fft_manager Pointer to a manager for all fft related functionality.
```

<a id="sym-726299"></a>

## vraudio::PartitionedFftFilter::SetTimeDomainKernel

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.h, строка 65 · prototype

```
void vraudio::PartitionedFftFilter::SetTimeDomainKernel(const AudioBuffer::Channel & kernel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726293)

Комментарий исходника

```
Initializes the FIR filter from a time domain kernel.

@parem kernel Time domain filter to be used for processing.
```

<a id="sym-726300"></a>

## vraudio::PartitionedFftFilter::SetFreqDomainKernel

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.h, строка 70 · prototype

```
void vraudio::PartitionedFftFilter::SetFreqDomainKernel(const FreqDomainBuffer & kernel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726294)

Комментарий исходника

```
Initializes the FIR filter from a precomputed frequency domain kernel.

@param kernel Frequency domain filter to be used for processing.
```

<a id="sym-726301"></a>

## vraudio::PartitionedFftFilter::ReplacePartition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.h, строка 79 · prototype

```
void vraudio::PartitionedFftFilter::ReplacePartition(size_t partition_index,const AudioBuffer::Channel & kernel_chunk)
```

[Разбор связанной реализации](symbols-0727.md#sym-726291)

Комментарий исходника

```
Replaces a partition indicated by the |partition_index| with
|kernel_chunk|'s frequency domain equivalent.

@param partition_index Location (partition) of the time domain filter we
wish to replace.
@param kernel_chunk |fft_size_|/2 length chunk of a filter used to
replace the |partition_index|th partition.
```

<a id="sym-726302"></a>

## vraudio::PartitionedFftFilter::SetFilterLength

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.h, строка 88 · prototype

```
void vraudio::PartitionedFftFilter::SetFilterLength(size_t new_filter_size)
```

[Разбор связанной реализации](symbols-0727.md#sym-726292)

Комментарий исходника

```
Alters the filter length by adding or removing partitions in the frequency
domain. If |new_filter_size| is not a multiple of |chunk_size_| (i.e.
frames per buffer), then the time domain filter kernel will be zeropadded
to a multiple of |chunk_size_|.

@param new_filter_size New length of the time domain filter kernel.
```

<a id="sym-726303"></a>

## vraudio::PartitionedFftFilter::Filter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.h, строка 94 · prototype

```
void vraudio::PartitionedFftFilter::Filter(const FreqDomainBuffer::Channel & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726295)

Комментарий исходника

```
Processes a block of frequency domain samples. The size of the input
block must be |fft_size_|.

@param Frequency domain input buffer.
```

<a id="sym-726304"></a>

## vraudio::PartitionedFftFilter::GetFilteredSignal

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.h, строка 99 · prototype

```
void vraudio::PartitionedFftFilter::GetFilteredSignal(AudioBuffer::Channel * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726296)

Комментарий исходника

```
Returns block of filtered signal output of size |fft_size_|/2.

@param output Time domain block filtered with the given kernel.
```

<a id="sym-726305"></a>

## vraudio::PartitionedFftFilter::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.h, строка 102 · prototype

```
void vraudio::PartitionedFftFilter::Clear()
```

[Разбор связанной реализации](symbols-0727.md#sym-726289)

Комментарий исходника

```
Resets the filter state.
```

<a id="sym-726306"></a>

## vraudio::PartitionedFftFilter::ResetFreqDomainBuffers

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/partitioned_fft_filter.h, строка 112 · prototype

```
void vraudio::PartitionedFftFilter::ResetFreqDomainBuffers(size_t new_kernel_size)
```

[Разбор связанной реализации](symbols-0727.md#sym-726290)

Комментарий исходника

```
Adjusts the |num_partitions_| and the size of |freq_domain_buffers_| for
use with a new time domain filter kernel greater in length than the
previous kernel.

@param new_kernel_size Length of the time domain filter kernel.
```

<a id="sym-726307"></a>

## vraudio::__anonafbdaf8a0111::FindMaxReflectionDelayTime

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.cc, строка 37 · function

```
float vraudio::__anonafbdaf8a0111::FindMaxReflectionDelayTime(const std::vector<Reflection> & reflections)
```

AST · строки 37–43

```
38 Объявляет — float max_delay_time = 0.0f;
39 Перебор — for (const auto& reflection : reflections)
40   Записывает в max_delay_time значение std::max(max_delay_time, reflection.delay_time_seconds)
42 Возвращает max_delay_time
```

<a id="sym-726308"></a>

## vraudio::ReflectionsProcessor::ReflectionsProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.cc, строка 47 · function

```
vraudio::ReflectionsProcessor::ReflectionsProcessor(int sample_rate,size_t frames_per_buffer)
```

AST · строки 47–69

```
49 Инициализирует — : sample_rate_(sample_rate), frames_per_buffer_(frames_per_buffer), max_delay_samples_(kMaxDelayTimeSeconds * sample_rate_), low_pass_filter_(0.0f), temp_mono_buffer_(kNumMonoChannels, frames_per_buffer_), current_reflection_buffer_(kNumFirstOrderAmbisonicChannels, frames_per_buffer), target_reflection_buffer_(kNumFirstOrderAmbisonicChannels, frames_per_buffer), target_reflections_(kNumRoomSurfaces), crossfade_(false), crossfader_(frames_per_buffer_), num_frames_to_process_on_empty_input_(0), delays_(kNumRoomSurfaces), delay_filter_(max_delay_samples_, frames_per_buffer), delay_buffer_(kNumRoomSurfaces, frames_per_buffer), gains_(kNumRoomSurfaces), gain_processors_(kNumRoomSurfaces)
67 Вызывает DCHECK_GT(sample_rate_, 0)
68 Вызывает DCHECK_GT(frames_per_buffer_, 0U)
```

<a id="sym-726309"></a>

## vraudio::ReflectionsProcessor::Update

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.cc, строка 71 · function

```
void vraudio::ReflectionsProcessor::Update(const ReflectionProperties & reflection_properties,const WorldPosition & listener_position)
```

AST · строки 71–96

```
76 Объявляет — const float low_pass_coefficient = ComputeLowPassMonoPoleCoefficient( reflection_properties.cutoff_frequency, sample_rate_);
78 Вызывает low_pass_filter_.SetCoefficient(low_pass_coefficient)
80 Объявляет — WorldPosition relative_listener_position;
81 Вызывает GetRelativeDirection( WorldPosition(reflection_properties.room_position), WorldRotation(reflection_properties.room_rotation).conjugate(), listener_position, &relative_listener_position)
85 Вызывает ComputeReflections(relative_listener_position, WorldPosition(reflection_properties.room_dimensions), reflection_properties.coefficients, &target_reflections_)
90 Записывает в num_frames_to_process_on_empty_input_ значение frames_per_buffer_ + static_cast<size_t>(FindMaxReflectionDelayTime(target_reflections_) * static_cast<float>(sample_rate_))
95 Записывает в crossfade_ значение true
```

<a id="sym-726310"></a>

## vraudio::ReflectionsProcessor::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.cc, строка 98 · function

```
void vraudio::ReflectionsProcessor::Process(const AudioBuffer & input,AudioBuffer * output)
```

AST · строки 98–124

```
100 Вызывает DCHECK_EQ(input.num_channels(), kNumMonoChannels)
101 Вызывает DCHECK_EQ(input.num_frames(), frames_per_buffer_)
102 Вызывает DCHECK(output)
103 Вызывает DCHECK_GE(output->num_channels(), kNumFirstOrderAmbisonicChannels)
104 Вызывает DCHECK_EQ(output->num_frames(), frames_per_buffer_)
106 Объявляет — const AudioBuffer::Channel& input_channel = input[0];
107 Объявляет — AudioBuffer::Channel* temp_channel = &temp_mono_buffer_[0];
108 Объявляет — const bool filter_success = low_pass_filter_.Filter(input_channel, temp_channel);
110 Объявляет — const AudioBuffer::Channel& low_pass_channel = filter_success ? *temp_channel : input_channel;
112 Вызывает delay_filter_.InsertData(low_pass_channel)
114 Если (crossfade_)
115   Вызывает ApplyReflections(&current_reflection_buffer_)
116   Вызывает UpdateGainsAndDelays()
117   Вызывает ApplyReflections(&target_reflection_buffer_)
118   Вызывает crossfader_.ApplyLinearCrossfade(target_reflection_buffer_, current_reflection_buffer_, output)
120   Записывает в crossfade_ значение false
121 Иначе
122   Вызывает ApplyReflections(output)
```

<a id="sym-726311"></a>

## vraudio::ReflectionsProcessor::UpdateGainsAndDelays

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.cc, строка 126 · function

```
void vraudio::ReflectionsProcessor::UpdateGainsAndDelays()
```

AST · строки 126–134

```
127 Цикл — for (size_t i = 0; i < kNumRoomSurfaces; ++i)
128   Записывает в delays_[i] значение std::min(max_delay_samples_, static_cast<size_t>(target_reflections_[i].delay_time_seconds * static_cast<float>(sample_rate_)))
132   Записывает в gains_[i] значение target_reflections_[i].magnitude
```

<a id="sym-726312"></a>

## vraudio::ReflectionsProcessor::ApplyReflections

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.cc, строка 136 · function

```
void vraudio::ReflectionsProcessor::ApplyReflections(AudioBuffer * output)
```

AST · строки 136–175

```
137 Вызывает DCHECK(output)
138 Вызывает DCHECK_GE(output->num_channels(), kNumFirstOrderAmbisonicChannels)
139 Вызывает (*output).Clear()
140 Цикл — for (size_t i = 0; i < kNumRoomSurfaces; ++i)
141   Объявляет — auto* delay_channel = &delay_buffer_[i];
142   Вызывает delay_filter_.GetDelayedData(delays_[i], delay_channel)
143   Объявляет — const bool zero_gain = IsGainNearZero(gains_[i]) && IsGainNearZero(gain_processors_[i].GetGain());
145   Если (!zero_gain)
146     Вызывает gain_processors_[i].ApplyGain(gains_[i], *delay_channel, delay_channel, false /* accumulate_output */)
149     Обновляет (*output)[0] операцией += с *delay_channel
150     Выбор ветви — switch (i)
151       Ветка 0
152         Обновляет (*output)[1] операцией += с *delay_channel
153         Выходит из ближайшего цикла или switch — break;
154       Ветка 1
155         Обновляет (*output)[1] операцией -= с *delay_channel
156         Выходит из ближайшего цикла или switch — break;
157       Ветка 2
158         Обновляет (*output)[2] операцией -= с *delay_channel
159         Выходит из ближайшего цикла или switch — break;
160       Ветка 3
161         Обновляет (*output)[2] операцией += с *delay_channel
162         Выходит из ближайшего цикла или switch — break;
163       Ветка 4
164         Обновляет (*output)[3] операцией += с *delay_channel
165         Выходит из ближайшего цикла или switch — break;
166       Ветка 5
167         Обновляет (*output)[3] операцией -= с *delay_channel
168         Выходит из ближайшего цикла или switch — break;
170   Иначе
172     Вызывает gain_processors_[i].Reset(0.0f)
```

<a id="sym-726313"></a>

## vraudio::ReflectionsProcessor::ReflectionsProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.h, строка 47 · prototype

```
vraudio::ReflectionsProcessor::ReflectionsProcessor(int sample_rate,size_t frames_per_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726308)

Комментарий исходника

```
Constructs a |ReflectionsProcessor|.

@param sample_rate System sampling rate.
@param frames_per_buffer System frames per buffer.
```

<a id="sym-726314"></a>

## vraudio::ReflectionsProcessor::Update

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.h, строка 53 · prototype

```
void vraudio::ReflectionsProcessor::Update(const ReflectionProperties & reflection_properties,const WorldPosition & listener_position)
```

[Разбор связанной реализации](symbols-0727.md#sym-726309)

Комментарий исходника

```
Updates reflections according to the new |ReflectionProperties|.

@param reflection_properties New reflection properties.
@param listener_position New listener position.
```

<a id="sym-726315"></a>

## vraudio::ReflectionsProcessor::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.h, строка 60 · prototype

```
void vraudio::ReflectionsProcessor::Process(const AudioBuffer & input,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726310)

Комментарий исходника

```
Processes a mono |AudioBuffer| into an ambisonic |AudioBuffer|.

@param input Mono input buffer.
@param output Ambisonic output buffer.
```

<a id="sym-726316"></a>

## vraudio::ReflectionsProcessor::num_frames_to_process_on_empty_input

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.h, строка 65 · function

```
size_t vraudio::ReflectionsProcessor::num_frames_to_process_on_empty_input() const
```

AST · строки 65–67

```
66 Возвращает num_frames_to_process_on_empty_input_
```

<a id="sym-726317"></a>

## vraudio::ReflectionsProcessor::UpdateGainsAndDelays

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.h, строка 71 · prototype

```
void vraudio::ReflectionsProcessor::UpdateGainsAndDelays()
```

[Разбор связанной реализации](symbols-0727.md#sym-726311)

Комментарий исходника

```
Updates |gains_| and |delays_| vectors of the |ReflectionsProcessor|.
```

<a id="sym-726318"></a>

## vraudio::ReflectionsProcessor::ApplyReflections

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reflections_processor.h, строка 77 · prototype

```
void vraudio::ReflectionsProcessor::ApplyReflections(AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726312)

Комментарий исходника

```
Applies |target_reflections_| and fast-encodes them into first order
ambisonics.

@param output Ambisonic output buffer.
```

<a id="sym-726319"></a>

## vraudio::Resampler::Resampler

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.cc, строка 51 · function

```
vraudio::Resampler::Resampler()
```

AST · строки 51–62

```
52 Инициализирует — : up_rate_(0), down_rate_(0), time_modulo_up_rate_(0), last_processed_sample_(0), num_channels_(0), coeffs_per_phase_(0), transposed_filter_coeffs_(kNumMonoChannels, kMaxSupportedNumFrames), temporary_filter_coeffs_(kNumMonoChannels, kMaxSupportedNumFrames), state_(kMaxNumChannels, kMaxSupportedNumFrames)
61 Вызывает state_.Clear()
```

<a id="sym-726320"></a>

## vraudio::Resampler::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.cc, строка 64 · function

```
void vraudio::Resampler::Process(const AudioBuffer & input,AudioBuffer * output)
```

AST · строки 64–152

```
68 Вызывает DCHECK_EQ(input.num_channels(), num_channels_)
69 Объявляет — const size_t input_length = input.num_frames();
70 Вызывает DCHECK_GE(output->num_frames(), GetNextOutputLength(input_length))
71 Вызывает DCHECK_LE(output->num_frames(), GetMaxOutputLength(input_length))
72 Вызывает DCHECK_EQ(output->num_channels(), num_channels_)
73 Вызывает output->Clear()
75 Если (up_rate_ == down_rate_)
76   Записывает в *output значение input
77   Завершает вызов без значения
81 Объявляет — size_t input_sample = last_processed_sample_;
83 Объявляет — size_t output_sample = 0;
85 Объявляет — const auto& filter_coefficients = transposed_filter_coeffs_[0];
87 Цикл с условием — while (input_sample < input_length)
88   Объявляет — size_t filter_index = time_modulo_up_rate_ * coeffs_per_phase_;
89   Объявляет — size_t offset_input_index = input_sample - coeffs_per_phase_ + 1;
90   Объявляет — const int offset = -static_cast<int>(offset_input_index);
92   Если (offset > 0)
94     Объявляет — const int state_num_frames = static_cast<int>(coeffs_per_phase_ - 1);
95     Объявляет — int state_index = state_num_frames - offset;
96     Цикл с условием — while (state_index < state_num_frames)
97       Цикл — for (size_t channel = 0; channel < num_channels_; ++channel)
98         Обновляет (*output)[channel][output_sample] операцией += с state_[channel][state_index] * filter_coefficients[filter_index]
101       Операция — state_index++
102       Операция — filter_index++
105     Обновляет offset_input_index операцией += с offset
109   Цикл с условием — while (offset_input_index <= input_sample)
110     Цикл — for (size_t channel = 0; channel < num_channels_; ++channel)
111       Обновляет (*output)[channel][output_sample] операцией += с input[channel][offset_input_index] * filter_coefficients[filter_index]
115     Операция — offset_input_index++
116     Операция — filter_index++
118   Операция — output_sample++
120   Обновляет time_modulo_up_rate_ операцией += с down_rate_
122   Обновляет input_sample операцией += с time_modulo_up_rate_ / up_rate_
124   Обновляет time_modulo_up_rate_ операцией %= с up_rate_
126 Вызывает DCHECK_GE(input_sample, input_length)
127 Записывает в last_processed_sample_ значение input_sample - input_length
130 Объявляет — const int samples_left_in_input = static_cast<int>(coeffs_per_phase_) - 1 - static_cast<int>(input_length);
132 Если (samples_left_in_input > 0)
133   Цикл — for (size_t channel = 0; channel < num_channels_; ++channel)
135     Объявляет — auto& state_channel = state_[channel];
136     Вызывает DCHECK_GE(static_cast<int>(state_channel.size()), samples_left_in_input)
137     Вызывает std::copy_n(state_channel.end() - samples_left_in_input, samples_left_in_input, state_channel.begin())
140     Вызывает std::copy_n(input[channel].begin(), input_length, state_channel.end() - input_length)
143 Иначе
144   Цикл — for (size_t channel = 0; channel < num_channels_; ++channel)
146     Вызывает DCHECK_GT(coeffs_per_phase_, 0U)
147     Вызывает DCHECK_GT(input[channel].size(), coeffs_per_phase_ - 1)
148     Вызывает std::copy_n(input[channel].end() - (coeffs_per_phase_ - 1), coeffs_per_phase_ - 1, state_[channel].begin())
```

<a id="sym-726321"></a>

## vraudio::Resampler::GetMaxOutputLength

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.cc, строка 154 · function

```
size_t vraudio::Resampler::GetMaxOutputLength(size_t input_length) const
```

AST · строки 154–164

```
155 Если (up_rate_ == down_rate_)
156   Возвращает input_length
158 Вызывает DCHECK_GT(down_rate_, 0U)
163 Возвращает (input_length * up_rate_) / down_rate_ + 1
```

<a id="sym-726322"></a>

## vraudio::Resampler::GetNextOutputLength

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.cc, строка 166 · function

```
size_t vraudio::Resampler::GetNextOutputLength(size_t input_length) const
```

AST · строки 166–176

```
167 Если (up_rate_ == down_rate_)
168   Возвращает input_length
170 Объявляет — const size_t max_length = GetMaxOutputLength(input_length);
171 Если ((time_modulo_up_rate_ + up_rate_ * last_processed_sample_) >= ((input_length * up_rate_) % down_rate_))
173   Возвращает max_length - 1
175 Возвращает max_length
```

<a id="sym-726323"></a>

## vraudio::Resampler::SetRateAndNumChannels

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.cc, строка 178 · function

```
void vraudio::Resampler::SetRateAndNumChannels(int source_frequency,int destination_frequency,size_t num_channels)
```

AST · строки 178–215

```
183 Вызывает DCHECK_GT(source_frequency, 0)
184 Вызывает DCHECK_GT(destination_frequency, 0)
185 Вызывает DCHECK_GT(num_channels, 0U)
186 Объявляет — const int greatest_common_divisor = FindGcd(destination_frequency, source_frequency);
188 Объявляет — const size_t destination = static_cast<size_t>(destination_frequency / greatest_common_divisor);
190 Объявляет — const size_t source = static_cast<size_t>(source_frequency / greatest_common_divisor);
195 Объявляет — const size_t old_state_size = coeffs_per_phase_ > 0 ? coeffs_per_phase_ - 1 : 0;
197 Если ((destination != up_rate_) || (source != down_rate_))
198   Записывает в up_rate_ значение destination
199   Записывает в down_rate_ значение source
200   Если (up_rate_ == down_rate_)
201     Завершает вызов без значения
204   Вызывает GenerateInterpolatingFilter(source_frequency)
207   Записывает в time_modulo_up_rate_ значение 0
211 Если (num_channels_ != num_channels)
212   Записывает в num_channels_ значение num_channels
213   Вызывает InitializeStateBuffer(old_state_size)
```

<a id="sym-726324"></a>

## vraudio::Resampler::AreSampleRatesSupported

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.cc, строка 217 · function

```
bool vraudio::Resampler::AreSampleRatesSupported(int source,int destination)
```

AST · строки 217–228

```
218 Вызывает DCHECK_GT(source, 0)
219 Вызывает DCHECK_GT(destination, 0)
223 Объявляет — const int max_rate = std::max(source, destination) / FindGcd(source, destination);
225 Объявляет — size_t filter_length = max_rate * kTransitionBandwidthRatio;
226 Обновляет filter_length операцией += с filter_length % 2
227 Возвращает filter_length <= kMaxSupportedNumFrames
```

<a id="sym-726325"></a>

## vraudio::Resampler::ResetState

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.cc, строка 230 · function

```
void vraudio::Resampler::ResetState()
```

AST · строки 230–235

```
232 Записывает в time_modulo_up_rate_ значение 0
233 Записывает в last_processed_sample_ значение 0
234 Вызывает state_.Clear()
```

<a id="sym-726326"></a>

## vraudio::Resampler::InitializeStateBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.cc, строка 237 · function

```
void vraudio::Resampler::InitializeStateBuffer(size_t old_state_num_frames)
```

AST · строки 237–260

```
240 Если (up_rate_ == down_rate_ || num_channels_ == 0)
241   Завершает вызов без значения
246 Объявляет — const size_t new_state_num_frames = coeffs_per_phase_ > 0 ? coeffs_per_phase_ - 1 : 0;
248 Если (old_state_num_frames != new_state_num_frames)
249   Объявляет — const size_t min_size = std::min(new_state_num_frames, old_state_num_frames);
251   Объявляет — const size_t max_size = std::max(new_state_num_frames, old_state_num_frames);
253   Цикл — for (size_t channel = 0; channel < num_channels_; ++channel)
254     Объявляет — auto& state_channel = state_[channel];
255     Вызывает DCHECK_LT(state_channel.begin() + max_size, state_channel.end())
256     Вызывает std::fill(state_channel.begin() + min_size, state_channel.begin() + max_size, 0.0f)
```

<a id="sym-726327"></a>

## vraudio::Resampler::GenerateInterpolatingFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.cc, строка 262 · function

```
void vraudio::Resampler::GenerateInterpolatingFilter(int sample_rate)
```

AST · строки 262–280

```
265 Объявляет — const size_t max_rate = std::max(up_rate_, down_rate_);
266 Объявляет — const float cutoff_frequency = static_cast<float>(sample_rate) / static_cast<float>(2 * max_rate);
268 Объявляет — size_t filter_length = max_rate * kTransitionBandwidthRatio;
269 Обновляет filter_length операцией += с filter_length % 2
270 Объявляет — auto* filter_channel = &temporary_filter_coeffs_[0];
271 Вызывает filter_channel->Clear()
272 Вызывает GenerateSincFilter(cutoff_frequency, static_cast<float>(sample_rate), filter_length, filter_channel)
276 Объявляет — const size_t transposed_length = filter_length + max_rate - (filter_length % max_rate);
278 Записывает в coeffs_per_phase_ значение transposed_length / max_rate
279 Вызывает ArrangeFilterAsPolyphase(filter_length, *filter_channel)
```

<a id="sym-726328"></a>

## vraudio::Resampler::ArrangeFilterAsPolyphase

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.cc, строка 282 · function

```
void vraudio::Resampler::ArrangeFilterAsPolyphase(size_t filter_length,const AudioBuffer::Channel & filter)
```

AST · строки 282–302

```
291 Вызывает transposed_filter_coeffs_.Clear()
292 Объявляет — auto& transposed_coefficients_channel = transposed_filter_coeffs_[0];
293 Цикл — for (size_t i = 0; i < up_rate_; ++i)
294   Цикл — for (size_t j = 0; j < coeffs_per_phase_; ++j)
295     Если (j * up_rate_ + i < filter_length)
296       Объявляет — const size_t coeff_index = (coeffs_per_phase_ - 1 - j) + i * coeffs_per_phase_;
298       Записывает в transposed_coefficients_channel[coeff_index] значение filter[j * up_rate_ + i]
```

<a id="sym-726329"></a>

## vraudio::Resampler::GenerateSincFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.cc, строка 304 · function

```
void vraudio::Resampler::GenerateSincFilter(float cutoff_frequency,float sample_rate,size_t filter_length,AudioBuffer::Channel * buffer)
```

AST · строки 304–333

```
308 Вызывает DCHECK_GT(sample_rate, 0.0f)
309 Объявляет — const float angular_cutoff_frequency = kTwoPi * cutoff_frequency / sample_rate;
312 Объявляет — const size_t half_filter_length = filter_length / 2;
313 Вызывает GenerateHannWindow(true /* Full Window */, filter_length, buffer)
314 Объявляет — auto* buffer_channel = &buffer[0];
316 Цикл — for (size_t i = 0; i < filter_length; ++i)
317   Если (i == half_filter_length)
318     Обновляет (*buffer_channel)[half_filter_length] операцией *= с angular_cutoff_frequency
319   Иначе
320     Объявляет — const float denominator = static_cast<float>(i) - (static_cast<float>(filter_length) / 2.0f);
322     Вызывает DCHECK_GT(std::abs(denominator), kEpsilonFloat)
323     Обновляет (*buffer_channel)[i] операцией *= с std::sin(angular_cutoff_frequency * denominator) / denominator
328 Объявляет — const float normalizing_factor = static_cast<float>(up_rate_) / std::accumulate(buffer_channel->begin(), buffer_channel->end(), 0.0f);
331 Вызывает ScalarMultiply(filter_length, normalizing_factor, buffer_channel->begin(), buffer_channel->begin())
```

<a id="sym-726330"></a>

## vraudio::Resampler::Resampler

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.h, строка 27 · prototype

```
vraudio::Resampler::Resampler()
```

[Разбор связанной реализации](symbols-0727.md#sym-726319)

<a id="sym-726331"></a>

## vraudio::Resampler::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.h, строка 34 · prototype

```
void vraudio::Resampler::Process(const AudioBuffer & input,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726320)

Комментарий исходника

```
Resamples an |AudioBuffer| of input data sampled at |source_frequency| to
|destination_frequency|.

@param input Input data to be resampled.
@param output Resampled output data.
```

<a id="sym-726332"></a>

## vraudio::Resampler::GetMaxOutputLength

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.h, строка 42 · prototype

```
size_t vraudio::Resampler::GetMaxOutputLength(size_t input_length) const
```

[Разбор связанной реализации](symbols-0727.md#sym-726321)

Комментарий исходника

```
Returns the maximum length which the output buffer will be, given the
current source and destination frequencies and input length. The actual
output length will either be this or one less.

@param input_length Length of the input.
@return Maximum length of the output.
```

<a id="sym-726333"></a>

## vraudio::Resampler::GetNextOutputLength

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.h, строка 49 · prototype

```
size_t vraudio::Resampler::GetNextOutputLength(size_t input_length) const
```

[Разбор связанной реализации](symbols-0727.md#sym-726322)

Комментарий исходника

```
Returns the next length which the output buffer will be, given the
current source and destination frequencies and input length.

@param input_length Length of the input.
@return Next length of the output.
```

<a id="sym-726334"></a>

## vraudio::Resampler::SetRateAndNumChannels

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.h, строка 58 · prototype

```
void vraudio::Resampler::SetRateAndNumChannels(int source_frequency,int destination_frequency,size_t num_channels)
```

[Разбор связанной реализации](symbols-0727.md#sym-726323)

Комментарий исходника

```
Sets the source and destination sampling rate as well as the number of
channels. Note this method only resets the filter state number of channel
changes.

@param source_frequency Sampling rate of input data.
@param destination_frequency Desired output sampling rate.
@param num_channels Number of channels to process.
```

<a id="sym-726335"></a>

## vraudio::Resampler::AreSampleRatesSupported

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.h, строка 66 · prototype

```
bool vraudio::Resampler::AreSampleRatesSupported(int source,int destination)
```

[Разбор связанной реализации](symbols-0727.md#sym-726324)

Комментарий исходника

```
Returns whether the sampling rates provided are supported by the resampler.

@param source Source sampling rate.
@param destination Destination sampling rate.
@return True if the sampling rate pair are supported.
```

<a id="sym-726336"></a>

## vraudio::Resampler::ResetState

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.h, строка 70 · prototype

```
void vraudio::Resampler::ResetState()
```

[Разбор связанной реализации](symbols-0727.md#sym-726325)

Комментарий исходника

```
Resets the inner state of the |Resampler| allowing its use repeatedly on
different data streams.
```

<a id="sym-726337"></a>

## vraudio::Resampler::InitializeStateBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.h, строка 79 · prototype

```
void vraudio::Resampler::InitializeStateBuffer(size_t old_state_num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726326)

Комментарий исходника

```
Initializes the |state_| buffer. Called when sampling rate is changed or
the state is reset.

@param size_t old_state_num_frames Number of frames in the |state_| buffer
previous to the most recent call to |GenerateInterpolatingFilter|.
```

<a id="sym-726338"></a>

## vraudio::Resampler::GenerateInterpolatingFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.h, строка 84 · prototype

```
void vraudio::Resampler::GenerateInterpolatingFilter(int sample_rate)
```

[Разбор связанной реализации](symbols-0727.md#sym-726327)

Комментарий исходника

```
Generates a windowed sinc to act as the interpolating/anti-aliasing filter.

@param sample_rate The system sampling rate.
```

<a id="sym-726339"></a>

## vraudio::Resampler::ArrangeFilterAsPolyphase

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.h, строка 91 · prototype

```
void vraudio::Resampler::ArrangeFilterAsPolyphase(size_t filter_length,const AudioBuffer::Channel & filter)
```

[Разбор связанной реализации](symbols-0727.md#sym-726328)

Комментарий исходника

```
Arranges the anti aliasing filter coefficients in polyphase filter format.

@param filter_length Number of frames in |filter| containing filter
coefficients.
@param filter Vector of filter coefficients.
```

<a id="sym-726340"></a>

## vraudio::Resampler::GenerateSincFilter

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/resampler.h, строка 101 · prototype

```
void vraudio::Resampler::GenerateSincFilter(float cutoff_frequency,float sample_rate,size_t filter_length,AudioBuffer::Channel * buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726329)

Комментарий исходника

```
Generates Hann windowed sinc function anti aliasing filters.

@param cutoff_frequency Transition band (-3dB) frequency of the filter.
@param sample_rate The system sampling rate.
@param filter_length Number of frames in |buffer| containing filter
coefficients.
@param buffer |AudioBuffer::Channel| to contain the filter coefficients.
```

<a id="sym-726341"></a>

## vraudio::ReverbOnsetCompensator::ReverbOnsetCompensator

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_compensator.cc, строка 37 · function

```
vraudio::ReverbOnsetCompensator::ReverbOnsetCompensator(int sampling_rate,size_t frames_per_buffer,FftManager * fft_manager)
```

AST · строки 37–72

```
40 Инициализирует — : fft_manager_(fft_manager), sampling_rate_(sampling_rate), frames_per_buffer_(frames_per_buffer), base_curves_(kNumStereoChannels, kCorrectionCurveLength), adder_curves_(kNumStereoChannels, kCorrectionCurveLength), left_filter_(CeilToMultipleOfFramesPerBuffer(kCorrectionCurveLength, frames_per_buffer_), frames_per_buffer_, fft_manager_), right_filter_(CeilToMultipleOfFramesPerBuffer(kCorrectionCurveLength, frames_per_buffer_), frames_per_buffer_, fft_manager_), delay_filter_(CeilToMultipleOfFramesPerBuffer(kCorrectionCurveLength, frames_per_buffer_), frames_per_buffer_), num_active_processors_(0), temp_kernel_buffer_(kNumStereoChannels, frames_per_buffer_), temp_freq_buffer_(kNumMonoChannels, fft_manager_->GetFftSize())
57 Вызывает CHECK(fft_manager_)
58 Вызывает DCHECK_GT(sampling_rate_, 0)
59 Вызывает DCHECK_GT(frames_per_buffer_, 0U)
61 Вызывает temp_kernel_buffer_.Clear()
62 Вызывает temp_freq_buffer_.Clear()
64 Вызывает GenerateNoiseVectors()
65 Вызывает GenerateCorrectionCurves()
68 Цикл — for (size_t i = 0; i < kNumReverbUpdaters; ++i)
69   Вызывает update_processors_.emplace_front(new ReverbOnsetUpdateProcessor( frames_per_buffer_, sampling_rate_, &base_curves_, &adder_curves_))
```

<a id="sym-726342"></a>

## vraudio::ReverbOnsetCompensator::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_compensator.cc, строка 74 · function

```
void vraudio::ReverbOnsetCompensator::Process(const AudioBuffer & input,AudioBuffer * output)
```

AST · строки 74–118

```
76 Вызывает DCHECK(output)
77 Вызывает DCHECK_EQ(kNumMonoChannels, input.num_channels())
78 Вызывает DCHECK_EQ(frames_per_buffer_, input.num_frames())
79 Вызывает DCHECK_EQ(kNumStereoChannels, output->num_channels())
80 Вызывает DCHECK_EQ(frames_per_buffer_, output->num_frames())
82 Вызывает delay_filter_.InsertData(input[0])
83 Вызывает delay_filter_.GetDelayedData(kCompensationOnsetLength, &(*output)[0])
86 Объявляет — AudioBuffer::Channel* kernel_channel_left = &temp_kernel_buffer_[0];
87 Объявляет — AudioBuffer::Channel* kernel_channel_right = &temp_kernel_buffer_[1];
89 Объявляет — size_t processor_index = 0;
90 Цикл с условием — while (processor_index < num_active_processors_)
91   Объявляет — auto current_processor = update_processors_.begin();
92   Вызывает std::advance(current_processor, processor_index)
93   Объявляет — const size_t partition_index = (*current_processor)->GetCurrentPartitionIndex();
95   Если ((*current_processor) ->Process(bandpassed_noise_left_, bandpassed_noise_right_, kernel_channel_left, kernel_channel_right))
98     Вызывает left_filter_.ReplacePartition(partition_index, *kernel_channel_left)
99     Вызывает right_filter_.ReplacePartition(partition_index, *kernel_channel_right)
100     Операция — ++processor_index
101   Иначе
104     Вызывает update_processors_.splice(update_processors_.end(), update_processors_, current_processor)
106     Операция — --num_active_processors_
111 Вызывает fft_manager_->FreqFromTimeDomain((*output)[0], &temp_freq_buffer_[0])
113 Вызывает left_filter_.Filter(temp_freq_buffer_[0])
114 Вызывает right_filter_.Filter(temp_freq_buffer_[0])
116 Вызывает left_filter_.GetFilteredSignal(&(*output)[0])
117 Вызывает right_filter_.GetFilteredSignal(&(*output)[1])
```

<a id="sym-726343"></a>

## vraudio::ReverbOnsetCompensator::Update

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_compensator.cc, строка 120 · function

```
void vraudio::ReverbOnsetCompensator::Update(const float * rt60_values,float gain)
```

AST · строки 120–150

```
121 Вызывает DCHECK(rt60_values)
125 Объявляет — std::list<std::unique_ptr<ReverbOnsetUpdateProcessor>>::iterator new_processor;
127 Если (num_active_processors_ < kNumReverbUpdaters)
128   Записывает в new_processor значение update_processors_.end()
129   Вызывает std::advance(new_processor, -1)
130 Иначе
131   Записывает в new_processor значение update_processors_.begin()
134 Вызывает (*new_processor)->SetReverbTimes(rt60_values)
135 Вызывает (*new_processor)->SetGain(gain)
137 Если (new_processor != update_processors_.begin())
138   Объявляет — auto list_item = update_processors_.begin();
139   Вызывает std::advance(list_item, num_active_processors_)
140   Если (list_item != new_processor)
141     Вызывает update_processors_.splice(list_item, update_processors_, new_processor, std::next(new_processor))
144   Операция — ++num_active_processors_
145 Иначе
146   Вызывает std::rotate(update_processors_.begin(), std::next(update_processors_.begin()), update_processors_.end())
```

<a id="sym-726344"></a>

## vraudio::ReverbOnsetCompensator::GenerateCorrectionCurves

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_compensator.cc, строка 152 · function

```
void vraudio::ReverbOnsetCompensator::GenerateCorrectionCurves()
```

AST · строки 152–178

```
154 Вызывает std::copy(kLowCorrectionCurve, kLowCorrectionCurve + kCorrectionCurveLength, adder_curves_[0].begin())
156 Вызывает std::copy(kHighCorrectionCurve, kHighCorrectionCurve + kCorrectionCurveLength, adder_curves_[1].begin())
161 Объявляет — AudioBuffer::Channel* low_channel = &base_curves_[0];
162 Объявляет — AudioBuffer::Channel* high_channel = &base_curves_[1];
163 Цикл — for (size_t i = 0; i < kCorrectionCurveLength; ++i)
165   Объявляет — const float conditioning_scalar = (static_cast<float>(i) - kCurveOffset) * kCurveScale;
167   Записывает в (*low_channel)[i] значение kLowReverberationCorrectionCurve[0]
168   Записывает в (*high_channel)[i] значение kHighReverberationCorrectionCurve[0]
169   Объявляет — float power = conditioning_scalar;
170   Цикл — for (size_t k = 1; k < kCurvePolynomialLength; ++k)
171     Обновляет (*low_channel)[i] операцией += с power * kLowReverberationCorrectionCurve[k]
172     Обновляет (*high_channel)[i] операцией += с power * kHighReverberationCorrectionCurve[k]
173     Обновляет power операцией *= с conditioning_scalar
175   Записывает в (*low_channel)[i] значение std::max((*low_channel)[i], 0.0f)
176   Записывает в (*high_channel)[i] значение std::max((*high_channel)[i], 0.0f)
```

<a id="sym-726345"></a>

## vraudio::ReverbOnsetCompensator::GenerateNoiseVectors

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_compensator.cc, строка 180 · function

```
void vraudio::ReverbOnsetCompensator::GenerateNoiseVectors()
```

AST · строки 180–212

```
181 Объявляет — const size_t num_octave_bands = GetNumReverbOctaveBands(sampling_rate_);
182 Объявляет — const size_t noise_length = CeilToMultipleOfFramesPerBuffer( kCorrectionCurveLength, frames_per_buffer_);
184 Цикл — for (size_t band = 0; band < num_octave_bands; ++band)
186   Вызывает bandpassed_noise_left_.emplace_back(kNumMonoChannels, noise_length)
187   Вызывает GenerateBandLimitedGaussianNoise(kOctaveBandCentres[band], sampling_rate_, /*seed=*/1U, &bandpassed_noise_left_[band])
190   Вызывает bandpassed_noise_right_.emplace_back(kNumMonoChannels, noise_length)
191   Вызывает GenerateBandLimitedGaussianNoise(kOctaveBandCentres[band], sampling_rate_, /*seed=*/2U, &bandpassed_noise_right_[band])
195   Объявляет — auto min_max = std::minmax_element(bandpassed_noise_left_[band][0].begin(), bandpassed_noise_left_[band][0].end());
197   Объявляет — const float left_scale = std::max(std::fabs(*min_max.first), std::fabs(*min_max.second));
199   Записывает в min_max значение std::minmax_element(bandpassed_noise_right_[band][0].begin(), bandpassed_noise_right_[band][0].end())
201   Объявляет — const float right_scale = std::max(std::fabs(*min_max.first), std::fabs(*min_max.second));
204   Объявляет — const float scale = std::max(left_scale, right_scale);
206   Вызывает ScalarMultiply(noise_length, scale, bandpassed_noise_left_[band][0].begin(), bandpassed_noise_left_[band][0].begin())
208   Вызывает ScalarMultiply(noise_length, scale, bandpassed_noise_right_[band][0].begin(), bandpassed_noise_right_[band][0].begin())
```

<a id="sym-726346"></a>

## vraudio::ReverbOnsetCompensator::ReverbOnsetCompensator

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_compensator.h, строка 39 · prototype

```
vraudio::ReverbOnsetCompensator::ReverbOnsetCompensator(int sampling_rate,size_t frames_per_buffer,FftManager * fft_manager)
```

[Разбор связанной реализации](symbols-0727.md#sym-726341)

Комментарий исходника

```
Constructs a |ReverbOnsetCompensator|.

@param sampling_rate The sampling rate in Hz.
@param frames_per_buffer The number of frames per buffer in the system.
@param fft_manager Pointer to a FftManager to perform FFT transformations.
```

<a id="sym-726347"></a>

## vraudio::ReverbOnsetCompensator::Update

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_compensator.h, строка 49 · prototype

```
void vraudio::ReverbOnsetCompensator::Update(const float * rt60_values,float gain)
```

[Разбор связанной реализации](symbols-0727.md#sym-726343)

Комментарий исходника

```
Resets the reverb with a new set of reverberation times. The new tail is
generated by replacing the current tail buffer by buffer.

@param rt60_values |kNumReverbOctaveBands| values denoting the
reverberation decay time to -60dB in octave bands starting at
|kLowestOctaveBand|.
@param gain Gain to be applied across all frequencies.
```

<a id="sym-726348"></a>

## vraudio::ReverbOnsetCompensator::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_compensator.h, строка 55 · prototype

```
void vraudio::ReverbOnsetCompensator::Process(const AudioBuffer & input,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726342)

Комментарий исходника

```
Processes a mono |AudioBuffer| with a reverberant tail.

@param input A mono |AudioBuffer| of input data.
@param output Pointer to stereo output buffer.
```

<a id="sym-726349"></a>

## vraudio::ReverbOnsetCompensator::GenerateCorrectionCurves

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_compensator.h, строка 62 · prototype

```
void vraudio::ReverbOnsetCompensator::GenerateCorrectionCurves()
```

[Разбор связанной реализации](symbols-0727.md#sym-726344)

Комментарий исходника

```
Generates the constituent curves which are combined to make up the
correction curve envelopes. These envelopes ensure the initial part of the
specral reverb's impulse response, which exhibits 'growing' behaviour,
follows the desired exponential decay.
```

<a id="sym-726350"></a>

## vraudio::ReverbOnsetCompensator::GenerateNoiseVectors

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_compensator.h, строка 65 · prototype

```
void vraudio::ReverbOnsetCompensator::GenerateNoiseVectors()
```

[Разбор связанной реализации](symbols-0727.md#sym-726345)

Комментарий исходника

```
Generates a pair of |kNumOctaveBands| band, octave filtered, noise buffers.
```

<a id="sym-726351"></a>

## vraudio::__anon49af0c5c0111::absdiff

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_update_processor.cc, строка 31 · function

```
size_t vraudio::__anon49af0c5c0111::absdiff(size_t lhs,size_t rhs)
```

AST · строки 31–33

```
32 Возвращает lhs > rhs ? lhs - rhs : rhs - lhs
```

<a id="sym-726352"></a>

## vraudio::ReverbOnsetUpdateProcessor::ReverbOnsetUpdateProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_update_processor.cc, строка 37 · function

```
vraudio::ReverbOnsetUpdateProcessor::ReverbOnsetUpdateProcessor(size_t frames_per_buffer,int sampling_rate,AudioBuffer * base_curves,AudioBuffer * adder_curves)
```

AST · строки 37–51

```
40 Инициализирует — : sampling_rate_(sampling_rate), tail_update_cursor_(0), tail_length_(CeilToMultipleOfFramesPerBuffer(kCorrectionCurveLength, frames_per_buffer)), gain_(1.0f), curve_indices_(GetNumReverbOctaveBands(sampling_rate_), kInvalidIndex), pure_decay_coefficients_(curve_indices_.size(), 0.0f), pure_decay_exponents_(curve_indices_.size(), 0.0f), band_buffer_(kNumStereoChannels, frames_per_buffer), envelope_buffer_(kNumMonoChannels, frames_per_buffer), base_curves_(base_curves), adder_curves_(adder_curves)
51 Пустое тело функции.
```

<a id="sym-726353"></a>

## vraudio::ReverbOnsetUpdateProcessor::SetReverbTimes

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_update_processor.cc, строка 53 · function

```
void vraudio::ReverbOnsetUpdateProcessor::SetReverbTimes(const float * rt60_values)
```

AST · строки 53–77

```
54 Вызывает DCHECK(rt60_values)
55 Объявляет — const size_t num_octave_bands = curve_indices_.size();
56 Объявляет — const float sampling_rate_float = static_cast<float>(sampling_rate_);
57 Записывает в tail_update_cursor_ значение 0
59 Цикл — for (size_t band = 0; band < num_octave_bands; ++band)
60   Записывает в curve_indices_[band] значение GetFeedbackIndexFromRt60(rt60_values[band], sampling_rate_float)
63   Если (curve_indices_[band] == kInvalidIndex)
64     Объявляет — const float min_reverb_time = kMinReverbTimeForFeedback48kHz * (sampling_rate_float / kDefaultSpectralReverbSampleRate);
67     Объявляет — const float effective_rt = rt60_values[band] <= min_reverb_time ? rt60_values[band] : 0.0f;
69     Записывает в pure_decay_exponents_[band] значение std::abs(effective_rt) > kEpsilonFloat ? std::exp(kNegativeLog1000 / (sampling_rate_float * effective_rt)) : 0.0f
74     Записывает в pure_decay_coefficients_[band] значение pure_decay_exponents_[band]
```

<a id="sym-726354"></a>

## vraudio::ReverbOnsetUpdateProcessor::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_update_processor.cc, строка 79 · function

```
bool vraudio::ReverbOnsetUpdateProcessor::Process(const std::vector<AudioBuffer> & bandpassed_noise_left,const std::vector<AudioBuffer> & bandpassed_noise_right,AudioBuffer::Channel * kernel_channel_left,AudioBuffer::Channel * kernel_channel_right)
```

AST · строки 79–182

```
84 Если (tail_update_cursor_ >= tail_length_)
86   Записывает в tail_update_cursor_ значение 0
87   Возвращает false
89 Объявляет — const size_t frames_per_buffer = band_buffer_.num_frames();
90 Вызывает DCHECK(kernel_channel_left)
91 Вызывает DCHECK(kernel_channel_right)
92 Вызывает DCHECK_EQ(bandpassed_noise_left.size(), curve_indices_.size())
93 Вызывает DCHECK_EQ(bandpassed_noise_right.size(), curve_indices_.size())
94 Вызывает DCHECK_EQ(bandpassed_noise_left[0].num_frames(), tail_length_)
95 Вызывает DCHECK_EQ(bandpassed_noise_right[0].num_frames(), tail_length_)
96 Вызывает DCHECK_GE(tail_length_, kCorrectionCurveLength)
97 Вызывает DCHECK_EQ(kernel_channel_left->size(), frames_per_buffer)
98 Вызывает DCHECK_EQ(kernel_channel_right->size(), frames_per_buffer)
101 Вызывает kernel_channel_left->Clear()
102 Вызывает kernel_channel_right->Clear()
104 Объявляет — AudioBuffer::Channel& band_channel_left = band_buffer_[0];
105 Объявляет — AudioBuffer::Channel& band_channel_right = band_buffer_[1];
108 Объявляет — const size_t copy_length = frames_per_buffer + tail_update_cursor_ <= kCorrectionCurveLength ? frames_per_buffer : absdiff(kCorrectionCurveLength, tail_update_cursor_);
112 Объявляет — AudioBuffer::Channel* envelope_channel = &envelope_buffer_[0];
114 Цикл — for (size_t band = 0; band < curve_indices_.size(); ++band)
115   Объявляет — const AudioBuffer::Channel& noise_channel_left = bandpassed_noise_left[band][0];
117   Объявляет — const AudioBuffer::Channel& noise_channel_right = bandpassed_noise_right[band][0];
120   Вызывает ScalarMultiply(frames_per_buffer, gain_, noise_channel_left.begin() + tail_update_cursor_, band_channel_left.begin())
123   Вызывает ScalarMultiply(frames_per_buffer, gain_, noise_channel_right.begin() + tail_update_cursor_, band_channel_right.begin())
127   Объявляет — const int curve_index = curve_indices_[band];
128   Если (curve_index != kInvalidIndex)
130     Объявляет — const float scale = kCurveCorrectionMultipliers[curve_index];
131     Объявляет — AudioBuffer::Channel* adder_curve_channel;
132     Если (tail_update_cursor_ < kCorrectionCurveLength)
134       Если (static_cast<size_t>(curve_index) >= kCurveChangeoverIndex)
135         Записывает в adder_curve_channel значение &(*adder_curves_)[1]
136         Вызывает std::copy_n((*base_curves_)[1].begin() + tail_update_cursor_, copy_length, envelope_channel->begin())
138       Иначе
139         Записывает в adder_curve_channel значение &(*adder_curves_)[0]
140         Вызывает std::copy_n((*base_curves_)[0].begin() + tail_update_cursor_, copy_length, envelope_channel->begin())
144       Вызывает ScalarMultiplyAndAccumulate( copy_length, scale, adder_curve_channel->begin() + tail_update_cursor_, envelope_channel->begin())
149       Вызывает std::fill(envelope_channel->begin() + copy_length, envelope_channel->end(), 0.0f)
151     Иначе
154       Вызывает envelope_channel->Clear()
158     Вызывает MultiplyAndAccumulatePointwise( frames_per_buffer, envelope_channel->begin(), band_channel_left.begin(), kernel_channel_left->begin())
161     Вызывает MultiplyAndAccumulatePointwise( frames_per_buffer, envelope_channel->begin(), band_channel_right.begin(), kernel_channel_right->begin())
164   Иначе
168     Цикл — for (size_t frame = 0; frame < frames_per_buffer; ++frame)
169       Обновляет (*kernel_channel_left)[frame] операцией += с pure_decay_coefficients_[band] * band_channel_left[frame]
171       Обновляет (*kernel_channel_right)[frame] операцией += с pure_decay_coefficients_[band] * band_channel_right[frame]
174       Обновляет pure_decay_coefficients_[band] операцией *= с pure_decay_exponents_[band]
179 Обновляет tail_update_cursor_ операцией += с frames_per_buffer
181 Возвращает true
```

<a id="sym-726355"></a>

## vraudio::ReverbOnsetUpdateProcessor::ReverbOnsetUpdateProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_update_processor.h, строка 35 · prototype

```
vraudio::ReverbOnsetUpdateProcessor::ReverbOnsetUpdateProcessor(size_t frames_per_buffer,int sampling_rate,AudioBuffer * base_curves,AudioBuffer * adder_curves)
```

[Разбор связанной реализации](symbols-0727.md#sym-726352)

Комментарий исходника

```
Constructs a update processor for the sprectral reverb onset compensator.

@param frames_per_buffer_ System buffer length in frames.
@param sampling_rate System sample rate.
@param base_curves Constituent curve used for envelope generation.
@param ader_curves Constituent curve used for envelope generation.
```

<a id="sym-726356"></a>

## vraudio::ReverbOnsetUpdateProcessor::SetReverbTimes

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_update_processor.h, строка 44 · prototype

```
void vraudio::ReverbOnsetUpdateProcessor::SetReverbTimes(const float * rt60_values)
```

[Разбор связанной реализации](symbols-0727.md#sym-726353)

Комментарий исходника

```
Sets reverberation times in different frequency bands.

@param rt60_values |kNumReverbOctaveBands| values denoting the
reverberation decay time to -60dB in octave bands starting at
|kLowestOctaveBand|.
```

<a id="sym-726357"></a>

## vraudio::ReverbOnsetUpdateProcessor::SetGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_update_processor.h, строка 49 · function

```
void vraudio::ReverbOnsetUpdateProcessor::SetGain(float gain)
```

Выполняет присваивание gain_ из gain. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в gain_ значение gain
```

<a id="sym-726358"></a>

## vraudio::ReverbOnsetUpdateProcessor::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_update_processor.h, строка 58 · prototype

```
bool vraudio::ReverbOnsetUpdateProcessor::Process(const std::vector<AudioBuffer> & bandpassed_noise_left,const std::vector<AudioBuffer> & bandpassed_noise_right,AudioBuffer::Channel * kernel_channel_left,AudioBuffer::Channel * kernel_channel_right)
```

[Разбор связанной реализации](symbols-0727.md#sym-726354)

Комментарий исходника

```
Processes the next tail update.

@param bandpassed_noise_left Pre-computed bandpassed noise buffer.
@param bandpassed_noise_right Pre-computed bandpassed noise buffer.
@param kernel_channel_left Kernel channel to fill in the processed output.
@param kernel_channel_right Kernel channel to fill in the processed output.
@return True if the tail update continues.
```

<a id="sym-726359"></a>

## vraudio::ReverbOnsetUpdateProcessor::GetCurrentPartitionIndex

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_update_processor.h, строка 66 · function

```
size_t vraudio::ReverbOnsetUpdateProcessor::GetCurrentPartitionIndex() const
```

AST · строки 66–70

```
67 Объявляет — const size_t frames_per_buffer = band_buffer_.num_frames();
68 Вызывает DCHECK_NE(frames_per_buffer, 0U)
69 Возвращает tail_update_cursor_ / frames_per_buffer
```

<a id="sym-726360"></a>

## vraudio::ReverbOnsetUpdateProcessor::ReverbOnsetUpdateProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_update_processor.h, строка 73 · prototype

```
vraudio::ReverbOnsetUpdateProcessor::ReverbOnsetUpdateProcessor(ReverbOnsetUpdateProcessor const &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-726361"></a>

## vraudio::ReverbOnsetUpdateProcessor::operator =

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/reverb_onset_update_processor.h, строка 74 · prototype

```
void vraudio::ReverbOnsetUpdateProcessor::operator =(ReverbOnsetUpdateProcessor const &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-726362"></a>

## vraudio::CreateShHrirsFromWav

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/sh_hrir_creator.cc, строка 27 · function

```
std::unique_ptr<AudioBuffer> vraudio::CreateShHrirsFromWav(const Wav & wav,int target_sample_rate_hz,Resampler * resampler)
```

AST · строки 27–58

```
30 Вызывает DCHECK(resampler)
31 Объявляет — const size_t num_channels = wav.GetNumChannels();
32 Вызывает CHECK(IsValidAmbisonicOrder(num_channels))
34 Объявляет — const size_t sh_hrir_length = wav.interleaved_samples().size() / num_channels;
35 Объявляет — std::unique_ptr<AudioBuffer> sh_hrirs( new AudioBuffer(num_channels, sh_hrir_length));
37 Вызывает FillAudioBuffer(wav.interleaved_samples(), num_channels, sh_hrirs.get())
39 Объявляет — const int wav_sample_rate_hz = wav.GetSampleRateHz();
40 Вызывает CHECK_GT(wav_sample_rate_hz, 0)
41 Вызывает CHECK_GT(target_sample_rate_hz, 0)
42 Если (wav_sample_rate_hz != target_sample_rate_hz)
43   Если (!Resampler::AreSampleRatesSupported(wav_sample_rate_hz, target_sample_rate_hz))
45     Операция — LOG(FATAL) << "Unsupported sampling rates for loading HRIRs: " << wav_sample_rate_hz << ", " << target_sample_rate_hz
48   Вызывает resampler->ResetState()
50   Вызывает resampler->SetRateAndNumChannels(wav_sample_rate_hz, target_sample_rate_hz, num_channels)
52   Объявляет — std::unique_ptr<AudioBuffer> resampled_sh_hrirs(new AudioBuffer( num_channels, resampler->GetNextOutputLength(sh_hrir_length)));
54   Вызывает resampler->Process(*sh_hrirs, resampled_sh_hrirs.get())
55   Возвращает resampled_sh_hrirs
57 Возвращает sh_hrirs
```

<a id="sym-726363"></a>

## vraudio::CreateShHrirsFromAssets

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/sh_hrir_creator.cc, строка 60 · function

```
std::unique_ptr<AudioBuffer> vraudio::CreateShHrirsFromAssets(const std::string & filename,int target_sample_rate_hz,Resampler * resampler)
```

AST · строки 60–71

```
64 Объявляет — size_t sh_hrir_data_size = 0;
65 Объявляет — const unsigned char* sh_hrir_data = sadie::HrtfAssets::GetFile(filename, sh_hrir_data_size);
66 Вызывает CHECK_NOTNULL(sh_hrir_data)
68 Объявляет — std::unique_ptr<const Wav> wav = Wav::CreateOrNull(sh_hrir_data, sh_hrir_data_size);
69 Вызывает CHECK_NOTNULL(wav.get())
70 Возвращает CreateShHrirsFromWav(*wav, target_sample_rate_hz, resampler)
```

<a id="sym-726364"></a>

## vraudio::CreateShHrirsFromWav

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/sh_hrir_creator.h, строка 37 · prototype

```
std::unique_ptr<AudioBuffer> vraudio::CreateShHrirsFromWav(const Wav & wav,int target_sample_rate_hz,Resampler * resampler)
```

[Разбор связанной реализации](symbols-0727.md#sym-726362)

Комментарий исходника

```
Creates a multichannel audio buffer of Spherical Harmonic-encoded Head
Related Impulse Responses (SH HRIRs) from Wav SH HRIR assets. It also
checks if the channel count of the SH HRIR file is correct and resamples the
SH HRIRs if necessary to match the system (target) sampling rate.

@param wav |Wav| instance that contains SH HRIRs.
@param target_sample_rate_hz Target sampling rate in Hertz.
@param resampler Pointer to a resampler used to convert HRIRs to the system
rate,
(This resampler's internal state will be reset on each function call).
@return Unique pointer to |AudioBuffer| where the SH HRIRs will be written.
```

<a id="sym-726365"></a>

## vraudio::CreateShHrirsFromAssets

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/sh_hrir_creator.h, строка 48 · prototype

```
std::unique_ptr<AudioBuffer> vraudio::CreateShHrirsFromAssets(const std::string & filename,int target_sample_rate_hz,Resampler * resampler)
```

[Разбор связанной реализации](symbols-0727.md#sym-726363)

Комментарий исходника

```
Creates a SH HRIR multichannel audio buffer from assets.

@param filename Name of the Wav file that contains SH HRIRs.
@param target_sample_rate_hz Target sampling rate in Hertz.
@param resampler Pointer to a resampler used to convert HRIRs to the system
rate.
@return Unique pointer to |AudioBuffer| where the SH HRIRs will be written.
```

<a id="sym-726366"></a>

## vraudio::ComputeReflections

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/shoe_box_room.cc, строка 23 · function

```
void vraudio::ComputeReflections(const WorldPosition & relative_listener_position,const WorldPosition & room_dimensions,const float * reflection_coefficients,std::vector<Reflection> * reflections)
```

AST · строки 23–59

```
27 Вызывает DCHECK(reflection_coefficients)
28 Вызывает DCHECK(reflections)
29 Вызывает DCHECK_EQ(reflections->size(), kNumRoomSurfaces)
30 Объявляет — const WorldPosition kOrigin(0.0f, 0.0f, 0.0f);
31 Если (!IsPositionInAabb(relative_listener_position, kOrigin, room_dimensions))
33   Вызывает std::fill(reflections->begin(), reflections->end(), Reflection())
34   Завершает вызов без значения
41 Объявляет — const WorldPosition offsets = 0.5f * room_dimensions;
42 Объявляет — const float distances_travelled[kNumRoomSurfaces] = { offsets[0] + relative_listener_position[0] + 1.0f, offsets[0] - relative_listener_position[0] + 1.0f, offsets[1] + relative_listener_position[1] + 1.0f, offsets[1] - relative_listener_position[1] + 1.0f, offsets[2] + relative_listener_position[2] + 1.0f, offsets[2] - relative_listener_position[2] + 1.0f};
50 Цикл — for (size_t i = 0; i < kNumRoomSurfaces; ++i)
52   Записывает в (*reflections)[i].delay_time_seconds значение distances_travelled[i] / kSpeedOfSound
56   Записывает в (*reflections)[i].magnitude значение reflection_coefficients[i] / distances_travelled[i]
```

<a id="sym-726367"></a>

## vraudio::ComputeReflections

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/shoe_box_room.h, строка 37 · prototype

```
void vraudio::ComputeReflections(const WorldPosition & relative_listener_position,const WorldPosition & room_dimensions,const float * reflection_coefficients,std::vector<Reflection> * reflections)
```

[Разбор связанной реализации](symbols-0727.md#sym-726366)

Комментарий исходника

```
Computes a set of reflections from each surface of a shoe-box room model.
Uses a simplified calculation method which assumes that all the sources are
'attached' to the listener. Also, assumes that the listener is inside the
shoe-box room.

@param relative_listener_position Relative listener position to the center of
the room.
@param room_dimensions Dimensions of the room.
@param reflection_coefficients Reflection coefficients.
@return List of computed reflections by the image source method.
```

<a id="sym-726368"></a>

## vraudio::__anon3c916a300111::GetRandomIntegerInRange

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.cc, строка 67 · function

```
size_t vraudio::__anon3c916a300111::GetRandomIntegerInRange(size_t min,size_t max)
```

AST · строки 67–70

```
68 Вызывает DCHECK_GE(max, min)
69 Возвращает min + static_cast<size_t>(std::rand()) % (max - min)
```

<a id="sym-726369"></a>

## vraudio::SpectralReverb::SpectralReverb

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.cc, строка 74 · function

```
vraudio::SpectralReverb::SpectralReverb(int sample_rate,size_t frames_per_buffer)
```

AST · строки 74–106

```
75 Инициализирует — : sample_rate_(sample_rate), frames_per_buffer_(frames_per_buffer), magnitude_delay_index_(0), overlap_add_index_(0), fft_manager_(kFftSize / 2), sin_cos_random_phase_buffer_(kNumStereoChannels, kNoiseLength), unscaled_window_(kNumMonoChannels, kFftSize), window_(kNumMonoChannels, kFftSize), feedback_(kNumMonoChannels, kMagnitudeLength), magnitude_compensation_(kNumMonoChannels, kMagnitudeLength), magnitude_delay_(kMagnitudeDelay, kMagnitudeLength), fft_size_input_(kNumMonoChannels, kFftSize), input_circular_buffer_(kFftSize + frames_per_buffer_, frames_per_buffer_, kOverlapLength), output_circular_buffers_(kNumStereoChannels), out_time_buffer_(kNumQuadChannels, kFftSize), temp_freq_buffer_(kNumStereoChannels, kFftSize), scaled_magnitude_buffer_(kNumMonoChannels, kMagnitudeLength), temp_magnitude_buffer_(kNumMonoChannels, kMagnitudeLength), temp_phase_buffer_(kNumStereoChannels, kMagnitudeLength), output_accumulator_(kNumStereoChannels), is_gain_near_zero_(false), is_feedback_near_zero_(false)
98 Вызывает DCHECK_GT(sample_rate, 0)
99 Вызывает DCHECK_GT(frames_per_buffer_, 0U)
101 Вызывает GenerateRandomPhaseBuffer()
102 Вызывает GenerateAnalysisWindow()
103 Вызывает InitializeCircularBuffersAndAccumulators()
104 Вызывает fft_size_input_.Clear()
105 Вызывает magnitude_compensation_.Clear()
```

<a id="sym-726370"></a>

## vraudio::SpectralReverb::SetGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.cc, строка 108 · function

```
void vraudio::SpectralReverb::SetGain(float gain)
```

AST · строки 108–119

```
109 Вызывает DCHECK_GE(gain, 0.0f)
110 Вызывает ScalarMultiply(window_.num_frames(), gain, &unscaled_window_[0][0], &window_[0][0])
113 Записывает в is_gain_near_zero_ значение gain <= kNegative60dbInAmplitude
116 Если (is_gain_near_zero_ || is_feedback_near_zero_)
117   Вызывает input_circular_buffer_.Clear()
```

<a id="sym-726371"></a>

## vraudio::SpectralReverb::SetRt60PerOctaveBand

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.cc, строка 121 · function

```
void vraudio::SpectralReverb::SetRt60PerOctaveBand(const float * rt60_values)
```

AST · строки 121–173

```
122 Вызывает DCHECK(rt60_values)
123 Объявляет — const float sample_rate_float = static_cast<float>(sample_rate_);
129 Объявляет — AudioBuffer::Channel* feedback_channel = &feedback_[0];
130 Вызывает feedback_channel->Clear()
131 Объявляет — AudioBuffer::Channel* magnitude_compensation_channel = &magnitude_compensation_[0];
133 Вызывает magnitude_compensation_channel->Clear()
134 Объявляет — const float frequency_step = sample_rate_float / static_cast<float>(kFftSize);
135 Объявляет — int index = GetFeedbackIndexFromRt60(rt60_values[0], sample_rate_float);
136 Объявляет — float current_feedback = index == kInvalidIndex ? 0.0f : kSpectralReverbFeedback[index];
138 Объявляет — float magnitude_compensation_value = index == kInvalidIndex ? 0.0f : kMagnitudeCompensation[index];
140 Объявляет — const size_t max_frequency_bin = std::min(static_cast<size_t>( (kOctaveBandCentres[kNumReverbOctaveBands - 1] * kSqrtTwo) / frequency_step), feedback_channel->size());
147 Объявляет — float upper_octave_band_edge = kOctaveBandCentres[0] * kSqrtTwo;
148 Цикл — for (size_t i = 0, j = 0; i < max_frequency_bin; ++i)
149   Объявляет — const float current_freq = static_cast<float>(i) * frequency_step;
150   Если (current_freq > upper_octave_band_edge)
151     Операция — ++j
152     Вызывает DCHECK_LT(j, kNumReverbOctaveBands)
153     Записывает в upper_octave_band_edge значение kOctaveBandCentres[j] * kSqrtTwo
154     Записывает в index значение GetFeedbackIndexFromRt60(rt60_values[j], sample_rate_float)
155     Записывает в current_feedback значение index == kInvalidIndex ? 0.0f : kSpectralReverbFeedback[index]
157     Записывает в magnitude_compensation_value значение index == kInvalidIndex ? 0.0f : kMagnitudeCompensation[index]
160   Записывает в (*feedback_channel)[i] значение current_feedback
161   Записывает в (*magnitude_compensation_channel)[i] значение magnitude_compensation_value
165 Записывает в is_feedback_near_zero_ значение std::accumulate(feedback_channel->begin(), feedback_channel->end(), 0.0f) < kSpectralReverbFeedback[0]
170 Если (is_gain_near_zero_ || is_feedback_near_zero_)
171   Вызывает input_circular_buffer_.Clear()
```

<a id="sym-726372"></a>

## vraudio::SpectralReverb::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.cc, строка 175 · function

```
void vraudio::SpectralReverb::Process(const AudioBuffer::Channel & input,AudioBuffer::Channel * left_out,AudioBuffer::Channel * right_out)
```

AST · строки 175–237

```
178 Вызывает DCHECK_EQ(input.size(), left_out->size())
179 Вызывает DCHECK_EQ(input.size(), right_out->size())
180 Вызывает DCHECK_EQ(input.size(), frames_per_buffer_)
183 Если (is_gain_near_zero_ || is_feedback_near_zero_)
184   Вызывает left_out->Clear()
185   Вызывает right_out->Clear()
186   Завершает вызов без значения
195 Вызывает input_circular_buffer_.InsertBuffer(input)
196 Цикл с условием — while (input_circular_buffer_.GetOccupancy() >= kOverlapLength)
197   Вызывает std::copy_n(&fft_size_input_[0][kOverlapLength], kThreeQuarterFftSize, &fft_size_input_[0][0])
199   Вызывает input_circular_buffer_.RetrieveBufferWithOffset(kThreeQuarterFftSize, &fft_size_input_[0])
201   Вызывает fft_manager_.FreqFromTimeDomain(fft_size_input_[0], &temp_freq_buffer_[0])
202   Вызывает fft_manager_.GetCanonicalFormatFreqBuffer(temp_freq_buffer_[0], &temp_freq_buffer_[1])
204   Вызывает fft_manager_.MagnitudeFromCanonicalFreqBuffer(temp_freq_buffer_[1], &scaled_magnitude_buffer_[0])
208   Вызывает MultiplyPointwise(kMagnitudeLength, magnitude_compensation_[0].begin(), scaled_magnitude_buffer_[0].begin(), scaled_magnitude_buffer_[0].begin())
212   Вызывает GetNextReverbBlock(magnitude_delay_index_, &out_time_buffer_[0], &out_time_buffer_[1])
214   Записывает в magnitude_delay_index_ значение (magnitude_delay_index_ + 1) % kMagnitudeDelay
215   Вызывает GetNextReverbBlock(magnitude_delay_index_, &out_time_buffer_[2], &out_time_buffer_[3])
219   Вызывает AddPointwise(kFftSize, out_time_buffer_[0].begin(), out_time_buffer_[2].begin(), out_time_buffer_[0].begin())
221   Вызывает AddPointwise(kFftSize, out_time_buffer_[1].begin(), out_time_buffer_[3].begin(), out_time_buffer_[1].begin())
225   Вызывает MultiplyPointwise(kFftSize, out_time_buffer_[0].begin(), window_[0].begin(), out_time_buffer_[0].begin())
227   Вызывает MultiplyPointwise(kFftSize, out_time_buffer_[1].begin(), window_[0].begin(), out_time_buffer_[1].begin())
231   Вызывает AccumulateOverlap(0 /*channel*/, out_time_buffer_[0])
232   Вызывает AccumulateOverlap(1 /*channel*/, out_time_buffer_[1])
233   Записывает в overlap_add_index_ значение (overlap_add_index_ + 1) % kNumOverlap
235 Вызывает output_circular_buffers_[0]->RetrieveBuffer(left_out)
236 Вызывает output_circular_buffers_[1]->RetrieveBuffer(right_out)
```

<a id="sym-726373"></a>

## vraudio::SpectralReverb::AccumulateOverlap

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.cc, строка 239 · function

```
void vraudio::SpectralReverb::AccumulateOverlap(size_t channel_index,const AudioBuffer::Channel & buffer)
```

AST · строки 239–253

```
243 Цикл — for (size_t i = 0, index = overlap_add_index_; i < kNumOverlap; ++i, index = (index + 1) % kNumOverlap)
245   Объявляет — float* accumulator_start_point = output_accumulator_[channel_index][index].begin();
247   Вызывает AddPointwise(kOverlapLength, buffer.begin() + i * kOverlapLength, accumulator_start_point, accumulator_start_point)
250 Вызывает output_circular_buffers_[channel_index]->InsertBuffer( output_accumulator_[channel_index][overlap_add_index_])
252 Вызывает output_accumulator_[channel_index][overlap_add_index_].Clear()
```

<a id="sym-726374"></a>

## vraudio::SpectralReverb::GenerateAnalysisWindow

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.cc, строка 255 · function

```
void vraudio::SpectralReverb::GenerateAnalysisWindow()
```

AST · строки 255–273

```
258 Объявляет — AudioBuffer::Channel* window_channel = &window_[0];
260 Вызывает GenerateHannWindow(true /* full */, kMagnitudeLength, &unscaled_window_[0])
261 Объявляет — float* hann_window = &unscaled_window_[0][0];
263 Объявляет — const float kThreeQuarters = 0.75f;
264 Вызывает ScalarMultiply(kMagnitudeLength, kThreeQuarters, hann_window, hann_window)
265 Цикл — for (size_t offset = 0; offset < kThreeQuarterFftSize; offset += kOverlapLength)
267   Объявляет — float* tripple_hann_window = &(*window_channel)[offset];
268   Вызывает AddPointwise(kMagnitudeLength, hann_window, tripple_hann_window, tripple_hann_window)
271 Вызывает fft_manager_.ApplyReverseFftScaling(window_channel)
272 Записывает в unscaled_window_[0] значение *window_channel
```

<a id="sym-726375"></a>

## vraudio::SpectralReverb::GenerateRandomPhaseBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.cc, строка 275 · function

```
void vraudio::SpectralReverb::GenerateRandomPhaseBuffer()
```

AST · строки 275–287

```
276 Объявляет — AudioBuffer::Channel* sin_phase_channel = &sin_cos_random_phase_buffer_[0];
277 Объявляет — AudioBuffer::Channel* cos_phase_channel = &sin_cos_random_phase_buffer_[1];
280 Вызывает GenerateUniformNoise(/*min=*/0.0f, /*max=*/kPi, /*seed=*/1U, sin_phase_channel)
282 Цикл — for (size_t i = 0; i < sin_cos_random_phase_buffer_.num_frames(); ++i)
284   Записывает в (*cos_phase_channel)[i] значение std::cos((*sin_phase_channel)[i])
285   Записывает в (*sin_phase_channel)[i] значение std::sin((*sin_phase_channel)[i])
```

<a id="sym-726376"></a>

## vraudio::SpectralReverb::GetNextReverbBlock

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.cc, строка 289 · function

```
void vraudio::SpectralReverb::GetNextReverbBlock(size_t delay_index,AudioBuffer::Channel * left_channel,AudioBuffer::Channel * right_channel)
```

AST · строки 289–323

```
292 Вызывает DCHECK(left_channel)
293 Вызывает DCHECK(right_channel)
297 Объявляет — AudioBuffer::Channel* temp_magnitude_channel = &temp_magnitude_buffer_[0];
298 Записывает в *temp_magnitude_channel значение scaled_magnitude_buffer_[0]
299 Вызывает MultiplyAndAccumulatePointwise( kMagnitudeLength, magnitude_delay_[delay_index].begin(), feedback_[0].begin(), temp_magnitude_channel->begin())
303 Записывает в magnitude_delay_[delay_index] значение *temp_magnitude_channel
305 Цикл — for (size_t i = 0; i < kNumStereoChannels; ++i)
307   Объявляет — const size_t random_offset = GetRandomIntegerInRange(0, kAvailableNoiselength);
310   Объявляет — const size_t phase_offset = FindNextAlignedArrayIndex( random_offset, sizeof(float), kMemoryAlignmentBytes);
313   Вызывает fft_manager_.CanonicalFreqBufferFromMagnitudeAndSinCosPhase( phase_offset, (*temp_magnitude_channel), sin_cos_random_phase_buffer_[0], sin_cos_random_phase_buffer_[1], &temp_freq_buffer_[0])
318   Объявляет — AudioBuffer::Channel* out_channel = i == 0 ? left_channel : right_channel;
319   Вызывает fft_manager_.GetPffftFormatFreqBuffer(temp_freq_buffer_[0], &temp_freq_buffer_[1])
321   Вызывает fft_manager_.TimeFromFreqDomain(temp_freq_buffer_[1], out_channel)
```

<a id="sym-726377"></a>

## vraudio::SpectralReverb::InitializeCircularBuffersAndAccumulators

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.cc, строка 325 · function

```
void vraudio::SpectralReverb::InitializeCircularBuffersAndAccumulators()
```

AST · строки 325–346

```
326 Объявляет — AudioBuffer zeros(kNumMonoChannels, kOverlapLength);
327 Вызывает zeros.Clear()
328 Цикл — for (size_t channel = 0; channel < kNumStereoChannels; ++channel)
331   Вызывает output_circular_buffers_[channel].reset( new CircularBuffer(kOverlapLength + frames_per_buffer_, kOverlapLength, frames_per_buffer_))
339   Объявляет — const size_t zeroed_buffers_of_output = kOverlapLength / frames_per_buffer_;
340   Цикл — for (size_t i = 0; i < zeroed_buffers_of_output; ++i)
341     Вызывает output_circular_buffers_[channel]->InsertBuffer(zeros[0])
343   Записывает в output_accumulator_[channel] значение AudioBuffer(kNumOverlap, kOverlapLength)
344   Вызывает output_accumulator_[channel].Clear()
```

<a id="sym-726378"></a>

## vraudio::SpectralReverb::SpectralReverb

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.h, строка 40 · prototype

```
vraudio::SpectralReverb::SpectralReverb(int sample_rate,size_t frames_per_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726369)

Комментарий исходника

```
Constructs a spectral reverb.

@param sample_rate The system sample rate.
@param frames_per_buffer System frames per buffer of input and output.
Note that this class expects power of two buffers of input and output.
```

<a id="sym-726379"></a>

## vraudio::SpectralReverb::SetGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.h, строка 45 · prototype

```
void vraudio::SpectralReverb::SetGain(float gain)
```

[Разбор связанной реализации](symbols-0727.md#sym-726370)

Комментарий исходника

```
Sets the overall gain to be applied to the output of the reverb.

@param gain Gain to be applied to the reverb output, min value 0.0f.
```

<a id="sym-726380"></a>

## vraudio::SpectralReverb::SetRt60PerOctaveBand

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.h, строка 54 · prototype

```
void vraudio::SpectralReverb::SetRt60PerOctaveBand(const float * rt60_values)
```

[Разбор связанной реализации](symbols-0727.md#sym-726371)

Комментарий исходника

```
Sets the |SpectralReverb|'s reverberation times in different frequency
bands. Supports times between:
(0.15 * 48000 / |sample_rate|)s and (25 * 48000 / |sample_rate|)s.

@param rt60_values |kNumReverbOctaveBands| values denoting the
reverberation decay time to -60dB in octave bands starting at
|kLowestOctaveBand|.
```

<a id="sym-726381"></a>

## vraudio::SpectralReverb::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.h, строка 62 · prototype

```
void vraudio::SpectralReverb::Process(const AudioBuffer::Channel & input,AudioBuffer::Channel * left_out,AudioBuffer::Channel * right_out)
```

[Разбор связанной реализации](symbols-0727.md#sym-726372)

Комментарий исходника

```
Applies reverb to an input channel of audio data and produces a stereo
output.

@param input Mono inpu data.
@param left_out Left channel of reverberated output.
@param right_out Right channel of reverberated output.
```

<a id="sym-726382"></a>

## vraudio::SpectralReverb::AccumulateOverlap

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.h, строка 71 · prototype

```
void vraudio::SpectralReverb::AccumulateOverlap(size_t channel_index,const AudioBuffer::Channel & buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726373)

Комментарий исходника

```
Uses an AudioBuffer with four channels to overlap add and insert the final
reverb into the output circular buffers.

@param channel_index Denotes the (left or right) channel to output to.
@param buffer The buffer to be added onto the pre-existing reverb output.
```

<a id="sym-726383"></a>

## vraudio::SpectralReverb::GenerateAnalysisWindow

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.h, строка 77 · prototype

```
void vraudio::SpectralReverb::GenerateAnalysisWindow()
```

[Разбор связанной реализации](symbols-0727.md#sym-726374)

Комментарий исходника

```
Generates a window function which is a normalized sum of three overlapping
(50%) hann windows of length (|kFftSize| / 2) that also incorporates the
inverse fft scaling.
```

<a id="sym-726384"></a>

## vraudio::SpectralReverb::GenerateRandomPhaseBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.h, строка 82 · prototype

```
void vraudio::SpectralReverb::GenerateRandomPhaseBuffer()
```

[Разбор связанной реализации](symbols-0727.md#sym-726375)

Комментарий исходника

```
Generates a large buffer of sines and cosines of random noise between 0 and
pi to be randomly indexed into in order to cheaply generate highly
decorrelated phase buffers,
```

<a id="sym-726385"></a>

## vraudio::SpectralReverb::GetNextReverbBlock

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.h, строка 91 · prototype

```
void vraudio::SpectralReverb::GetNextReverbBlock(size_t delay_index,AudioBuffer::Channel * left_channel,AudioBuffer::Channel * right_channel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726376)

Комментарий исходника

```
Obtains the next stero pair of time domain reverb blocks which can then be
summed together in an overlap add fashion to provide the reverb output.

@param delay_index An index into the frequency domain magnitude ring
buffer.
@param left_channel Channel to contain the left partial reverb output.
@param right_channel Channel to contain the right partial reverb output.
```

<a id="sym-726386"></a>

## vraudio::SpectralReverb::InitializeCircularBuffersAndAccumulators

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb.h, строка 99 · prototype

```
void vraudio::SpectralReverb::InitializeCircularBuffersAndAccumulators()
```

[Разбор связанной реализации](symbols-0727.md#sym-726377)

Комментарий исходника

```
Initializes the output circular buffers such that they contain zeros if the
value of |frames_per_buffer_| is sufficiently smaller than that of
|kOverlapLength| that buffering of input will be required prior to
processing. Also allocates memory for the output accumulators.
```

<a id="sym-726387"></a>

## vraudio::GetFeedbackIndexFromRt60

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/spectral_reverb_constants_and_tables.h, строка 84 · function

```
int vraudio::GetFeedbackIndexFromRt60(float reverberation_time,float sample_rate)
```

AST · строки 84–97

```
88 Объявляет — const float scale_factor = sample_rate / kDefaultSpectralReverbSampleRate;
89 Если (reverberation_time * scale_factor < kMinReverbTimeForFeedback48kHz)
90   Возвращает kInvalidIndex
92 Возвращает static_cast<int>( std::min(kNumFeedbackValues - 1, static_cast<size_t>((reverberation_time * scale_factor) / kTimeStepSizeForFeedback48kHz) - kReverbLookupOffset))
```

<a id="sym-726388"></a>

## vraudio::CalculateStereoPanGains

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/stereo_panner.cc, строка 28 · function

```
void vraudio::CalculateStereoPanGains(const SphericalAngle & source_direction,std::vector<float> * stereo_gains)
```

AST · строки 28–44

```
32 Вызывает DCHECK(stereo_gains)
33 Вызывает stereo_gains->resize(kNumStereoChannels)
35 Объявляет — const float cos_direction_elevation = std::cos(source_direction.elevation());
37 Записывает в (*stereo_gains)[0] значение 0.5f * (1.0f + std::cos(kStereoLeftRadians - source_direction.azimuth()) * cos_direction_elevation)
40 Записывает в (*stereo_gains)[1] значение 0.5f * (1.0f + std::cos(kStereoRightRadians - source_direction.azimuth()) * cos_direction_elevation)
```

<a id="sym-726389"></a>

## vraudio::CalculateStereoPanGains

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/stereo_panner.h, строка 30 · prototype

```
void vraudio::CalculateStereoPanGains(const SphericalAngle & source_direction,std::vector<float> * stereo_gains)
```

[Разбор связанной реализации](symbols-0727.md#sym-726388)

Комментарий исходника

```
Computes a pair of stereo panner gains based on the |source_direction|.

@param source_direction Azimuth and elevation of the sound source.
@param stereo_gains A pointer to vector of stereo loudspeaker gains.
```

<a id="sym-726390"></a>

## vraudio::GenerateGaussianNoise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.cc, строка 60 · function

```
void vraudio::GenerateGaussianNoise(float mean,float std_deviation,unsigned seed,AudioBuffer::Channel * noise_channel)
```

AST · строки 60–82

```
62 Вызывает DCHECK(noise_channel)
64 Вызывает GenerateUniformNoise(0.0f, 1.0f, seed, noise_channel)
65 Объявляет — const size_t length = noise_channel->size();
70 Цикл — for (size_t i = 0; i < length - 1; i += 2)
71   Объявляет — const float part_one = std::sqrt(-2.0f * std::log((*noise_channel)[i]));
72   Объявляет — const float part_two = kTwoPi * (*noise_channel)[i + 1];
73   Объявляет — const float z0 = part_one * std::cos(part_two);
74   Объявляет — const float z1 = part_one * std::sin(part_two);
75   Записывает в (*noise_channel)[i] значение std_deviation * z0 + mean
76   Записывает в (*noise_channel)[i + 1] значение std_deviation * z1 + mean
79 Если (length % 2 > 0)
80   Записывает в (*noise_channel)[length - 1] значение (*noise_channel)[0]
```

<a id="sym-726391"></a>

## vraudio::GenerateUniformNoise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.cc, строка 84 · function

```
void vraudio::GenerateUniformNoise(float min,float max,unsigned seed,AudioBuffer::Channel * noise_channel)
```

AST · строки 84–96

```
88 Вызывает DCHECK(noise_channel)
89 Вызывает DCHECK_LT(min, max)
90 Объявляет — const float scaled_conversion_factor = kInt32ToFloat * (max - min);
91 Объявляет — uint32 state = static_cast<uint32>(seed);
92 Перебор — for (float& sample : *noise_channel)
93   Записывает в state значение static_cast<uint32>(state * kMultiplier + kIncrement)
94   Записывает в sample значение min + static_cast<float>(state) * scaled_conversion_factor
```

<a id="sym-726392"></a>

## vraudio::GenerateBandLimitedGaussianNoise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.cc, строка 98 · function

```
void vraudio::GenerateBandLimitedGaussianNoise(float center_frequency,int sampling_rate,unsigned seed,AudioBuffer * noise_buffer)
```

AST · строки 98–117

```
103 Вызывает DCHECK(noise_buffer)
104 Вызывает DCHECK_GT(sampling_rate, 0)
105 Вызывает DCHECK_LT(center_frequency, static_cast<float>(sampling_rate) / 2.0f)
106 Объявляет — const size_t num_frames = noise_buffer->num_frames();
108 Объявляет — BiquadCoefficients bandpass_coefficients = ComputeBandPassBiquadCoefficients( sampling_rate, center_frequency, /*bandwidth=*/1);
110 Объявляет — BiquadFilter bandpass_filter(bandpass_coefficients, num_frames);
112 Перебор — for (auto& channel : *noise_buffer)
113   Вызывает GenerateGaussianNoise(kMean, kStandardDeviation, seed, &channel)
114   Вызывает bandpass_filter.Filter(channel, &channel)
115   Вызывает bandpass_filter.Clear()
```

<a id="sym-726393"></a>

## vraudio::GenerateDecorrelationFilters

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.cc, строка 119 · function

```
std::unique_ptr<AudioBuffer> vraudio::GenerateDecorrelationFilters(int sampling_rate)
```

AST · строки 119–149

```
121 Объявляет — const int kMaxGroupDelaySamples = static_cast<int>( roundf(kMaxGroupDelaySeconds * static_cast<float>(sampling_rate)));
127 Объявляет — const float g0 = 1.0f - 0.25f * IntegerPow(kPhaseModulationDepth, 2);
128 Объявляет — const float g1 = 0.5f * kPhaseModulationDepth - 0.0625f * IntegerPow(kPhaseModulationDepth, 3);
130 Объявляет — const float g2 = 0.1250f * IntegerPow(kPhaseModulationDepth, 2);
131 Объявляет — std::vector<float> filter1_coefficients{g2, g1, g0, -g1, g2};
132 Объявляет — std::vector<float> filter2_coefficients{g2, -g1, g0, g1, g2};
134 Объявляет — const size_t filter_length = filter1_coefficients.size() * kMaxGroupDelaySamples;
136 Объявляет — std::unique_ptr<AudioBuffer> decorrelation_filters( new AudioBuffer(kNumStereoChannels, filter_length));
138 Вызывает decorrelation_filters->Clear()
140 Цикл — for (size_t coefficient = 0; coefficient < filter1_coefficients.size(); ++coefficient)
142   Записывает в (*decorrelation_filters)[0][coefficient * kMaxGroupDelaySamples] значение filter1_coefficients[coefficient]
144   Записывает в (*decorrelation_filters)[1][coefficient * kMaxGroupDelaySamples] значение filter2_coefficients[coefficient]
148 Возвращает decorrelation_filters
```

<a id="sym-726394"></a>

## vraudio::GetNumReverbOctaveBands

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.cc, строка 151 · function

```
size_t vraudio::GetNumReverbOctaveBands(int sampling_rate)
```

AST · строки 151–157

```
152 Вызывает DCHECK_GT(sampling_rate, 0)
154 Объявляет — const float max_band = log2f(0.5f * static_cast<float>(sampling_rate) / kLowestOctaveBandHz);
156 Возвращает std::min(kNumReverbOctaveBands, static_cast<size_t>(roundf(max_band)))
```

<a id="sym-726395"></a>

## vraudio::GetNumSamplesFromMilliseconds

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.cc, строка 159 · function

```
size_t vraudio::GetNumSamplesFromMilliseconds(float milliseconds,int sampling_rate)
```

AST · строки 159–164

```
160 Вызывает DCHECK_GE(milliseconds, 0.0f)
161 Вызывает DCHECK_GT(sampling_rate, 0)
162 Возвращает static_cast<size_t>(milliseconds * kSecondsFromMilliseconds * static_cast<float>(sampling_rate))
```

<a id="sym-726396"></a>

## vraudio::CeilToMultipleOfFramesPerBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.cc, строка 166 · function

```
size_t vraudio::CeilToMultipleOfFramesPerBuffer(size_t size,size_t frames_per_buffer)
```

AST · строки 166–171

```
167 Вызывает DCHECK_NE(frames_per_buffer, 0U)
168 Объявляет — const size_t remainder = size % frames_per_buffer;
169 Возвращает remainder == 0 ? std::max(size, frames_per_buffer) : size + frames_per_buffer - remainder
```

<a id="sym-726397"></a>

## vraudio::GenerateHannWindow

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.cc, строка 173 · function

```
void vraudio::GenerateHannWindow(bool full_window,size_t window_length,AudioBuffer::Channel * buffer)
```

AST · строки 173–188

```
176 Вызывает DCHECK(buffer)
177 Вызывает DCHECK_LE(window_length, buffer->size())
178 Объявляет — const float full_window_scaling_factor = kTwoPi / (static_cast<float>(window_length) - 1.0f);
180 Объявляет — const float half_window_scaling_factor = kTwoPi / (2.0f * static_cast<float>(window_length) - 1.0f);
182 Объявляет — const float scaling_factor = (full_window) ? full_window_scaling_factor : half_window_scaling_factor;
184 Цикл — for (size_t i = 0; i < window_length; ++i)
185   Записывает в (*buffer)[i] значение 0.5f * (1.0f - std::cos(scaling_factor * static_cast<float>(i)))
```

<a id="sym-726398"></a>

## vraudio::GenerateGaussianNoise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.h, строка 30 · prototype

```
void vraudio::GenerateGaussianNoise(float mean,float std_deviation,unsigned seed,AudioBuffer::Channel * noise_channel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726390)

Комментарий исходника

```
Generates a gaussian white noise signal.

@param mean The mean distribution parameter.
@param std_deviation The standard deviation distribution parameter.
@param seed A seed for the random generator.
@param noise_channel Buffer channel in which to store the noise.
```

<a id="sym-726399"></a>

## vraudio::GenerateUniformNoise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.h, строка 39 · prototype

```
void vraudio::GenerateUniformNoise(float min,float max,unsigned seed,AudioBuffer::Channel * noise_channel)
```

[Разбор связанной реализации](symbols-0727.md#sym-726391)

Комментарий исходника

```
Generates  a gaussian white noise signal.

@param min The lowest value in the distribution.
@param max The highest value in te distribution, must be > min.
@param seed A seed for the random generator.
@param noise_channel Buffer channel in which to store the noise.
```

<a id="sym-726400"></a>

## vraudio::GenerateBandLimitedGaussianNoise

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.h, строка 48 · prototype

```
void vraudio::GenerateBandLimitedGaussianNoise(float center_frequency,int sampling_rate,unsigned seed,AudioBuffer * noise_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726392)

Комментарий исходника

```
Generates a band limited gaussian white noise signal, one octave band wide.

@param center_frequency Center frequency of the given octave band in Hz.
@param sampling_rate System sampling rate in Hz.
@param seed A seed for the random generator.
@param noise_buffer Buffer in which to store the band limited noise.
```

<a id="sym-726401"></a>

## vraudio::GenerateDecorrelationFilters

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.h, строка 56 · prototype

```
std::unique_ptr<AudioBuffer> vraudio::GenerateDecorrelationFilters(int sampling_rate)
```

[Разбор связанной реализации](symbols-0727.md#sym-726393)

Комментарий исходника

```
Genarates a pair of decorrelation filters (for use in low quality/high
effiency mode reverb).

@param sampling_rate System sampling rate in Hz.
@return Buffer containing the stereo filters.
```

<a id="sym-726402"></a>

## vraudio::GetNumReverbOctaveBands

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.h, строка 62 · prototype

```
size_t vraudio::GetNumReverbOctaveBands(int sampling_rate)
```

[Разбор связанной реализации](symbols-0727.md#sym-726394)

Комментарий исходника

```
Returns the number of octave bands necessary for the given |sampling_rate|.

@param sampling_rate Sampling rate in Hertz.
@return Number of reverb octave bands.
```

<a id="sym-726403"></a>

## vraudio::GetNumSamplesFromMilliseconds

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.h, строка 71 · prototype

```
size_t vraudio::GetNumSamplesFromMilliseconds(float milliseconds,int sampling_rate)
```

[Разбор связанной реализации](symbols-0727.md#sym-726395)

Комментарий исходника

```
Converts the given |milliseconds| to number of samples with the given
|sampling_rate|. This method should *not* be used when more precise
(double-precission) value is desired.

@param milliseconds Milliseconds in single-precission floating point.
@param sampling_rate Sampling rate in Hertz.
@return Number of samples.
```

<a id="sym-726404"></a>

## vraudio::CeilToMultipleOfFramesPerBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.h, строка 78 · prototype

```
size_t vraudio::CeilToMultipleOfFramesPerBuffer(size_t size,size_t frames_per_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726396)

Комментарий исходника

```
Ceils the given |size| to the next multiple of given |frames_per_buffer|.

@param size Input size in frames.
@param frames_per_buffer Frames per buffer.
@return Ceiled size in frames.
```

<a id="sym-726405"></a>

## vraudio::GenerateHannWindow

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/dsp/utils.h, строка 88 · prototype

```
void vraudio::GenerateHannWindow(bool full_window,size_t window_length,AudioBuffer::Channel * buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726397)

Комментарий исходника

```
Generates a Hann window (used for smooth onset and tapering of the generated
reverb response tails).

@param full_window True to generate a full window, false to generate a half.
@param window_length Length of the window to be generated. Must be less than
or equal to the number of frames in the |buffer|.
@param buffer AudioBuffer::Channel to which the window is written, the number
of frames will be the length in samples of the generated Hann window.
```

<a id="sym-726406"></a>

## vraudio::AmbisonicBinauralDecoderNode::AmbisonicBinauralDecoderNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/ambisonic_binaural_decoder_node.cc, строка 27 · function

```
vraudio::AmbisonicBinauralDecoderNode::AmbisonicBinauralDecoderNode(const SystemSettings & system_settings,int ambisonic_order,const std::string & sh_hrir_filename,FftManager * fft_manager,Resampler * resampler)
```

AST · строки 27–52

```
31 Инициализирует — : system_settings_(system_settings), num_ambisonic_channels_(GetNumPeriphonicComponents(ambisonic_order)), is_stereo_speaker_mode_(system_settings_.IsStereoSpeakerModeEnabled()), num_frames_processed_on_empty_input_( system_settings_.GetFramesPerBuffer()), stereo_output_buffer_(kNumStereoChannels, system_settings.GetFramesPerBuffer()), silence_input_buffer_(num_ambisonic_channels_, system_settings.GetFramesPerBuffer()), crossfader_(system_settings_.GetFramesPerBuffer()), crossfaded_output_buffer_(kNumStereoChannels, system_settings.GetFramesPerBuffer()), temp_crossfade_buffer_(kNumStereoChannels, system_settings.GetFramesPerBuffer())
45 Вызывает silence_input_buffer_.Clear()
46 Вызывает EnableProcessOnEmptyInput(true)
47 Объявляет — std::unique_ptr<AudioBuffer> sh_hrirs = CreateShHrirsFromAssets( sh_hrir_filename, system_settings_.GetSampleRateHz(), resampler);
49 Вызывает CHECK_EQ(sh_hrirs->num_channels(), num_ambisonic_channels_)
50 Вызывает ambisonic_binaural_decoder_.reset(new AmbisonicBinauralDecoder( *sh_hrirs, system_settings_.GetFramesPerBuffer(), fft_manager))
```

<a id="sym-726407"></a>

## vraudio::AmbisonicBinauralDecoderNode::~AmbisonicBinauralDecoderNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/ambisonic_binaural_decoder_node.cc, строка 54 · function

```
vraudio::AmbisonicBinauralDecoderNode::~AmbisonicBinauralDecoderNode()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-726408"></a>

## vraudio::AmbisonicBinauralDecoderNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/ambisonic_binaural_decoder_node.cc, строка 56 · function

```
const AudioBuffer * vraudio::AmbisonicBinauralDecoderNode::AudioProcess(const NodeInput & input)
```

AST · строки 56–109

```
60 Объявляет — const bool was_stereo_speaker_mode_enabled = is_stereo_speaker_mode_;
61 Записывает в is_stereo_speaker_mode_ значение system_settings_.IsStereoSpeakerModeEnabled()
63 Объявляет — const size_t num_frames = system_settings_.GetFramesPerBuffer();
64 Объявляет — const AudioBuffer* input_buffer = input.GetSingleInput();
65 Если (input_buffer == nullptr)
66   Если (num_frames_processed_on_empty_input_ < num_frames && !was_stereo_speaker_mode_enabled)
70     Обновляет num_frames_processed_on_empty_input_ операцией += с num_frames
71     Вызывает ambisonic_binaural_decoder_->Process(silence_input_buffer_, &stereo_output_buffer_)
73     Возвращает &stereo_output_buffer_
74   Иначе
76     Возвращает nullptr
80 Записывает в num_frames_processed_on_empty_input_ значение 0
82 Вызывает DCHECK_EQ(input_buffer->num_channels(), num_ambisonic_channels_)
83 Вызывает DCHECK_EQ(input_buffer->num_frames(), num_frames)
87 Если (is_stereo_speaker_mode_)
88   Вызывает StereoFromSoundfield(*input_buffer, &stereo_output_buffer_)
89 Иначе
90   Вызывает ambisonic_binaural_decoder_->Process(*input_buffer, &stereo_output_buffer_)
93 Если (is_stereo_speaker_mode_ != was_stereo_speaker_mode_enabled)
95   Если (was_stereo_speaker_mode_enabled)
96     Вызывает StereoFromSoundfield(*input_buffer, &temp_crossfade_buffer_)
97   Иначе
98     Вызывает ambisonic_binaural_decoder_->Process(*input_buffer, &temp_crossfade_buffer_)
101   Вызывает crossfader_.ApplyLinearCrossfade(stereo_output_buffer_, temp_crossfade_buffer_, &crossfaded_output_buffer_)
104   Возвращает &crossfaded_output_buffer_
108 Возвращает &stereo_output_buffer_
```

<a id="sym-726409"></a>

## vraudio::AmbisonicBinauralDecoderNode::AmbisonicBinauralDecoderNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/ambisonic_binaural_decoder_node.h, строка 44 · prototype

```
vraudio::AmbisonicBinauralDecoderNode::AmbisonicBinauralDecoderNode(const SystemSettings & system_settings,int ambisonic_order,const std::string & sh_hrir_filename,FftManager * fft_manager,Resampler * resampler)
```

[Разбор связанной реализации](symbols-0727.md#sym-726406)

Комментарий исходника

```
Initializes AmbisonicBinauralDecoderNode class.

@param system_settings Global system configuration.
@param ambisonic_order Ambisonic order.
@param sh_hrir_filename Filename to load the HRIR data from.
@param fft_manager Pointer to a manager to perform FFT transformations.
@resampler Pointer to a resampler used to convert HRIRs to the system rate.
```

<a id="sym-726410"></a>

## vraudio::AmbisonicBinauralDecoderNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/ambisonic_binaural_decoder_node.h, строка 53 · prototype

```
const AudioBuffer * vraudio::AmbisonicBinauralDecoderNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726408)

Комментарий исходника

```
Implements ProcessingNode.
```

<a id="sym-726411"></a>

## vraudio::AmbisonicMixingEncoderNode::AmbisonicMixingEncoderNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/ambisonic_mixing_encoder_node.cc, строка 26 · function

```
vraudio::AmbisonicMixingEncoderNode::AmbisonicMixingEncoderNode(const SystemSettings & system_settings,const AmbisonicLookupTable & lookup_table,int ambisonic_order)
```

AST · строки 26–34

```
29 Инициализирует — : system_settings_(system_settings), lookup_table_(lookup_table), ambisonic_order_(ambisonic_order), gain_mixer_(GetNumPeriphonicComponents(ambisonic_order_), system_settings_.GetFramesPerBuffer()), coefficients_(GetNumPeriphonicComponents(ambisonic_order_))
34 Пустое тело функции.
```

<a id="sym-726412"></a>

## vraudio::AmbisonicMixingEncoderNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/ambisonic_mixing_encoder_node.cc, строка 36 · function

```
const AudioBuffer * vraudio::AmbisonicMixingEncoderNode::AudioProcess(const NodeInput & input)
```

AST · строки 36–67

```
40 Объявляет — const WorldPosition& listener_position = system_settings_.GetHeadPosition();
41 Объявляет — const WorldRotation& listener_rotation = system_settings_.GetHeadRotation();
43 Вызывает gain_mixer_.Reset()
44 Перебор — for (auto& input_buffer : input.GetInputBuffers())
45   Объявляет — const int source_id = input_buffer->source_id();
46   Объявляет — const auto source_parameters = system_settings_.GetSourceParameters(source_id);
48   Вызывает DCHECK_NE(source_id, kInvalidSourceId)
49   Вызывает DCHECK_EQ(input_buffer->num_channels(), 1U)
52   Объявляет — const ObjectTransform& source_transform = source_parameters->object_transform;
54   Объявляет — WorldPosition relative_direction;
55   Вызывает GetRelativeDirection(listener_position, listener_rotation, source_transform.position, &relative_direction)
57   Объявляет — const SphericalAngle source_direction = SphericalAngle::FromWorldPosition(relative_direction);
60   Вызывает lookup_table_.GetEncodingCoeffs(ambisonic_order_, source_direction, source_parameters->spread_deg, &coefficients_)
64   Вызывает gain_mixer_.AddInputChannel((*input_buffer)[0], source_id, coefficients_)
66 Возвращает gain_mixer_.GetOutput()
```

<a id="sym-726413"></a>

## vraudio::AmbisonicMixingEncoderNode::AmbisonicMixingEncoderNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/ambisonic_mixing_encoder_node.h, строка 40 · prototype

```
vraudio::AmbisonicMixingEncoderNode::AmbisonicMixingEncoderNode(const SystemSettings & system_settings,const AmbisonicLookupTable & lookup_table,int ambisonic_order)
```

[Разбор связанной реализации](symbols-0727.md#sym-726411)

Комментарий исходника

```
Initializes AmbisonicMixingEncoderNode class.

@param system_settings Global system configuration.
@param lookup_table Ambisonic encoding lookup table.
@param ambisonic_order Order of Ambisonic sources.
```

<a id="sym-726414"></a>

## vraudio::AmbisonicMixingEncoderNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/ambisonic_mixing_encoder_node.h, строка 45 · function

```
bool vraudio::AmbisonicMixingEncoderNode::CleanUp()
```

AST · строки 45–49

```
46 Вызывает CallCleanUpOnInputNodes()
48 Возвращает false
```

<a id="sym-726415"></a>

## vraudio::AmbisonicMixingEncoderNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/ambisonic_mixing_encoder_node.h, строка 53 · prototype

```
const AudioBuffer * vraudio::AmbisonicMixingEncoderNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726412)

Комментарий исходника

```
Implements ProcessingNode.
```

<a id="sym-726416"></a>

## vraudio::BinauralSurroundRendererImpl::BinauralSurroundRendererImpl

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 42 · function

```
vraudio::BinauralSurroundRendererImpl::BinauralSurroundRendererImpl(size_t frames_per_buffer,int sample_rate_hz)
```

AST · строки 42–54

```
44 Инициализирует — : resonance_audio_api_(nullptr), frames_per_buffer_(frames_per_buffer), sample_rate_hz_(sample_rate_hz), surround_format_(kInvalid), num_input_channels_(0), output_buffer_(kNumStereoChannels, frames_per_buffer), total_frames_buffered_(0), num_zero_padded_frames_(0), output_gain_(1.0f)
53 Пустое тело функции.
```

<a id="sym-726417"></a>

## vraudio::BinauralSurroundRendererImpl::Init

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 56 · function

```
bool vraudio::BinauralSurroundRendererImpl::Init(SurroundFormat surround_format)
```

AST · строки 56–112

```
57 Записывает в surround_format_ значение surround_format
58 Записывает в num_input_channels_ значение GetExpectedNumChannelsFromSurroundFormat(surround_format)
61 Вызывает temp_planar_buffer_ptrs_.resize(num_input_channels_)
63 Вызывает input_audio_buffer_queue_.reset(new ThreadsafeFifo<AudioBuffer>( kNumMaxBuffers, AudioBuffer(num_input_channels_, frames_per_buffer_)))
66 Вызывает buffer_partitioner_.reset(new BufferPartitioner( num_input_channels_, frames_per_buffer_, std::bind(&BinauralSurroundRendererImpl::BufferPartitionerCallback, this, std::placeholders::_1)))
71 Вызывает buffer_unpartitioner_.reset(new BufferUnpartitioner( kNumStereoChannels, frames_per_buffer_, std::bind(&BinauralSurroundRendererImpl::ProcessBuffer, this)))
75 Вызывает resonance_audio_api_.reset(CreateResonanceAudioApi( kNumStereoChannels, frames_per_buffer_, sample_rate_hz_))
78 Если (surround_format == kSurroundMono || surround_format == kSurroundStereo || surround_format == kSurroundFiveDotOne || surround_format == kSurroundSevenDotOne)
81   Вызывает InitializeRoomReverb()
84 Выбор ветви — switch (surround_format)
85   Ветка kSurroundMono
86     Вызывает InitializeBinauralMono()
87     Выходит из ближайшего цикла или switch — break;
88   Ветка kSurroundStereo
89     Вызывает InitializeBinauralStereo()
90     Выходит из ближайшего цикла или switch — break;
91   Ветка kSurroundFiveDotOne
92     Вызывает InitializeBinauralSurround5dot1()
93     Выходит из ближайшего цикла или switch — break;
94   Ветка kSurroundSevenDotOne
95     Вызывает InitializeBinauralSurround7dot1()
96     Выходит из ближайшего цикла или switch — break;
97   Ветка kFirstOrderAmbisonics
98   Ветка kSecondOrderAmbisonics
99   Ветка kThirdOrderAmbisonics
100     Вызывает InitializeAmbisonics()
101     Выходит из ближайшего цикла или switch — break;
102   Ветка kFirstOrderAmbisonicsWithNonDiegeticStereo
103   Ветка kSecondOrderAmbisonicsWithNonDiegeticStereo
104   Ветка kThirdOrderAmbisonicsWithNonDiegeticStereo
105     Вызывает InitializeAmbisonicsWithNonDiegeticStereo()
106     Выходит из ближайшего цикла или switch — break;
107   Ветка default
108     Операция — LOG(FATAL) << "Undefined rendering mode"
109     Возвращает false
111 Возвращает true
```

<a id="sym-726418"></a>

## vraudio::BinauralSurroundRendererImpl::BinauralSurroundRendererImpl

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 114 · function

```
vraudio::BinauralSurroundRendererImpl::BinauralSurroundRendererImpl()
```

AST · строки 114–124

```
115 Инициализирует — : resonance_audio_api_(nullptr), frames_per_buffer_(0), sample_rate_hz_(0), surround_format_(SurroundFormat::kInvalid), num_input_channels_(0), total_frames_buffered_(0), num_zero_padded_frames_(0), output_gain_(0.0f)
123 Пустое тело функции.
```

<a id="sym-726419"></a>

## vraudio::BinauralSurroundRendererImpl::BufferPartitionerCallback

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 126 · function

```
AudioBuffer * vraudio::BinauralSurroundRendererImpl::BufferPartitionerCallback(AudioBuffer * processed_buffer)
```

AST · строки 126–133

```
128 Если (processed_buffer != nullptr)
129   Вызывает input_audio_buffer_queue_->ReleaseInputObject(processed_buffer)
131 Вызывает DCHECK(!input_audio_buffer_queue_->Full())
132 Возвращает input_audio_buffer_queue_->AcquireInputObject()
```

<a id="sym-726420"></a>

## vraudio::BinauralSurroundRendererImpl::SetStereoSpeakerMode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 135 · function

```
void vraudio::BinauralSurroundRendererImpl::SetStereoSpeakerMode(bool enabled)
```

Передаёт управление resonance_audio_api_->SetStereoSpeakerMode с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 135–137

```
136 Вызывает resonance_audio_api_->SetStereoSpeakerMode(enabled)
```

<a id="sym-726421"></a>

## vraudio::BinauralSurroundRendererImpl::GetExpectedNumChannelsFromSurroundFormat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 139 · function

```
size_t vraudio::BinauralSurroundRendererImpl::GetExpectedNumChannelsFromSurroundFormat(SurroundFormat surround_format)
```

AST · строки 139–168

```
141 Выбор ветви — switch (surround_format)
142   Ветка kSurroundMono
143     Возвращает kNumMonoChannels
144   Ветка kSurroundStereo
145     Возвращает kNumStereoChannels
146   Ветка kSurroundFiveDotOne
147     Возвращает kNumSurroundFiveDotOneChannels
148   Ветка kSurroundSevenDotOne
149     Возвращает kNumSurroundSevenDotOneChannels
150   Ветка kFirstOrderAmbisonics
151     Возвращает kNumFirstOrderAmbisonicChannels
152   Ветка kSecondOrderAmbisonics
153     Возвращает kNumSecondOrderAmbisonicChannels
154   Ветка kThirdOrderAmbisonics
155     Возвращает kNumThirdOrderAmbisonicChannels
156   Ветка kFirstOrderAmbisonicsWithNonDiegeticStereo
157     Возвращает kNumFirstOrderAmbisonicChannels + kNumStereoChannels
158   Ветка kSecondOrderAmbisonicsWithNonDiegeticStereo
159     Возвращает kNumSecondOrderAmbisonicChannels + kNumStereoChannels
160   Ветка kThirdOrderAmbisonicsWithNonDiegeticStereo
161     Возвращает kNumThirdOrderAmbisonicChannels + kNumStereoChannels
162   Ветка default
163     Операция — LOG(FATAL) << "Undefined surround format mode"
164     Выходит из ближайшего цикла или switch — break;
167 Возвращает 0
```

<a id="sym-726422"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeBinauralMono

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 170 · function

```
void vraudio::BinauralSurroundRendererImpl::InitializeBinauralMono()
```

AST · строки 170–175

```
171 Вызывает source_ids_.resize(kNumMonoChannels)
173 Записывает в source_ids_[0] значение CreateSoundObject(0.0f)
174 Записывает в output_gain_ значение kGain
```

<a id="sym-726423"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeBinauralStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 177 · function

```
void vraudio::BinauralSurroundRendererImpl::InitializeBinauralStereo()
```

AST · строки 177–185

```
179 Вызывает source_ids_.resize(kNumStereoChannels)
181 Записывает в source_ids_[0] значение CreateSoundObject(30.0f)
183 Записывает в source_ids_[1] значение CreateSoundObject(-30.0f)
184 Записывает в output_gain_ значение kGain
```

<a id="sym-726424"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeBinauralSurround5dot1

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 187 · function

```
void vraudio::BinauralSurroundRendererImpl::InitializeBinauralSurround5dot1()
```

AST · строки 187–202

```
188 Вызывает source_ids_.resize(kNumSurroundFiveDotOneChannels)
190 Записывает в source_ids_[0] значение CreateSoundObject(30.0f)
192 Записывает в source_ids_[1] значение CreateSoundObject(-30.0f)
194 Записывает в source_ids_[2] значение CreateSoundObject(0.0f)
196 Записывает в source_ids_[3] значение CreateSoundObject(0.0f)
198 Записывает в source_ids_[4] значение CreateSoundObject(110.0f)
200 Записывает в source_ids_[5] значение CreateSoundObject(-110.0f)
201 Записывает в output_gain_ значение kGain
```

<a id="sym-726425"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeBinauralSurround7dot1

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 204 · function

```
void vraudio::BinauralSurroundRendererImpl::InitializeBinauralSurround7dot1()
```

AST · строки 204–223

```
205 Вызывает source_ids_.resize(kNumSurroundSevenDotOneChannels)
207 Записывает в source_ids_[0] значение CreateSoundObject(30.0f)
209 Записывает в source_ids_[1] значение CreateSoundObject(-30.0f)
211 Записывает в source_ids_[2] значение CreateSoundObject(0.0f)
213 Записывает в source_ids_[3] значение CreateSoundObject(0.0f)
215 Записывает в source_ids_[4] значение CreateSoundObject(90.0f)
217 Записывает в source_ids_[5] значение CreateSoundObject(-90.0f)
219 Записывает в source_ids_[6] значение CreateSoundObject(150.0f)
221 Записывает в source_ids_[7] значение CreateSoundObject(-150.0f)
222 Записывает в output_gain_ значение kGain
```

<a id="sym-726426"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeAmbisonics

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 225 · function

```
void vraudio::BinauralSurroundRendererImpl::InitializeAmbisonics()
```

AST · строки 225–229

```
226 Вызывает source_ids_.resize(1)
227 Записывает в source_ids_[0] значение resonance_audio_api_->CreateAmbisonicSource(num_input_channels_)
```

<a id="sym-726427"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeAmbisonicsWithNonDiegeticStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 231 · function

```
void vraudio::BinauralSurroundRendererImpl::InitializeAmbisonicsWithNonDiegeticStereo()
```

AST · строки 231–237

```
232 Вызывает source_ids_.resize(2)
233 Вызывает CHECK_GT(num_input_channels_, kNumStereoChannels)
234 Записывает в source_ids_[0] значение resonance_audio_api_->CreateAmbisonicSource( num_input_channels_ - kNumStereoChannels)
236 Записывает в source_ids_[1] значение resonance_audio_api_->CreateStereoSource(kNumStereoChannels)
```

<a id="sym-726428"></a>

## vraudio::BinauralSurroundRendererImpl::CreateSoundObject

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 239 · function

```
SourceId vraudio::BinauralSurroundRendererImpl::CreateSoundObject(float azimuth_deg)
```

AST · строки 239–249

```
240 Объявляет — static const float kZeroElevation = 0.0f;
241 Объявляет — auto speaker_position = vraudio::SphericalAngle::FromDegrees(azimuth_deg, kZeroElevation) .GetWorldPositionOnUnitSphere();
244 Объявляет — const SourceId source_id = resonance_audio_api_->CreateSoundObjectSource( RenderingMode::kBinauralHighQuality);
246 Вызывает resonance_audio_api_->SetSourcePosition( source_id, speaker_position[0], speaker_position[1], speaker_position[2])
248 Возвращает source_id
```

<a id="sym-726429"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeRoomReverb

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 251 · function

```
void vraudio::BinauralSurroundRendererImpl::InitializeRoomReverb()
```

AST · строки 251–269

```
253 Объявляет — RoomProperties room_properties;
254 Записывает в room_properties.dimensions[0] значение 9.54f
255 Записывает в room_properties.dimensions[1] значение 6.0f
256 Записывает в room_properties.dimensions[2] значение 15.12f
257 Записывает в room_properties.reverb_brightness значение 0.0f
258 Записывает в room_properties.reflection_scalar значение 1.0f
260 Записывает в room_properties.reverb_gain значение output_gain_
261 Цикл — for (size_t i = 0; i < kNumRoomSurfaces; ++i)
262   Записывает в room_properties.material_names[i] значение MaterialName::kUniform
264 Вызывает resonance_audio_api_->SetReflectionProperties( ComputeReflectionProperties(room_properties))
266 Вызывает resonance_audio_api_->SetReverbProperties( ComputeReverbProperties(room_properties))
268 Вызывает resonance_audio_api_->EnableRoomEffects(true)
```

<a id="sym-726430"></a>

## vraudio::BinauralSurroundRendererImpl::GetNumAvailableFramesInInputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 271 · function

```
size_t vraudio::BinauralSurroundRendererImpl::GetNumAvailableFramesInInputBuffer() const
```

AST · строки 271–293

```
273 Вызывает DCHECK_NE(surround_format_, kInvalid)
274 Если (num_zero_padded_frames_ > 0)
277   Возвращает 0
279 Если (input_audio_buffer_queue_->Full())
280   Возвращает 0
285 Объявляет — const size_t num_frames_available_in_input_slots = (kNumMaxBuffers - input_audio_buffer_queue_->Size() - 2) * frames_per_buffer_;
288 Вызывает DCHECK_GT(frames_per_buffer_, buffer_partitioner_->GetNumBufferedFrames())
289 Объявляет — const size_t num_frames_available_in_buffer_partitioner = frames_per_buffer_ - buffer_partitioner_->GetNumBufferedFrames();
291 Возвращает num_frames_available_in_input_slots + num_frames_available_in_buffer_partitioner
```

<a id="sym-726431"></a>

## vraudio::BinauralSurroundRendererImpl::AddInterleavedInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 295 · function

```
size_t vraudio::BinauralSurroundRendererImpl::AddInterleavedInput(const int16 * input_buffer_ptr,size_t num_channels,size_t num_frames)
```

AST · строки 295–299

```
297 Возвращает AddInputBufferTemplated<const int16*>(input_buffer_ptr, num_channels, num_frames)
```

<a id="sym-726432"></a>

## vraudio::BinauralSurroundRendererImpl::AddInterleavedInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 301 · function

```
size_t vraudio::BinauralSurroundRendererImpl::AddInterleavedInput(const float * input_buffer_ptr,size_t num_channels,size_t num_frames)
```

AST · строки 301–305

```
303 Возвращает AddInputBufferTemplated<const float*>(input_buffer_ptr, num_channels, num_frames)
```

<a id="sym-726433"></a>

## vraudio::BinauralSurroundRendererImpl::AddPlanarInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 307 · function

```
size_t vraudio::BinauralSurroundRendererImpl::AddPlanarInput(const int16 * const * input_buffer_ptrs,size_t num_channels,size_t num_frames)
```

AST · строки 307–312

```
310 Возвращает AddInputBufferTemplated<const int16* const*>(input_buffer_ptrs, num_channels, num_frames)
```

<a id="sym-726434"></a>

## vraudio::BinauralSurroundRendererImpl::AddPlanarInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 314 · function

```
size_t vraudio::BinauralSurroundRendererImpl::AddPlanarInput(const float * const * input_buffer_ptrs,size_t num_channels,size_t num_frames)
```

AST · строки 314–319

```
317 Возвращает AddInputBufferTemplated<const float* const*>(input_buffer_ptrs, num_channels, num_frames)
```

<a id="sym-726435"></a>

## vraudio::BinauralSurroundRendererImpl::AddInputBufferTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 322 · function

```
size_t vraudio::BinauralSurroundRendererImpl::AddInputBufferTemplated(const BufferType input_buffer_ptr,size_t num_channels,size_t num_frames)
```

AST · строки 322–342

```
324 Вызывает DCHECK_NE(surround_format_, kInvalid)
325 Если (num_channels != num_input_channels_)
326   Операция — LOG(WARNING) << "Invalid number of input channels"
327   Возвращает 0
330 Если (num_zero_padded_frames_ > 0)
331   Операция — LOG(WARNING) << "Zero padded output buffers must be consumed prior to " "|AddInterleavedBuffer| calls"
333   Возвращает 0
335 Объявляет — const size_t num_available_input_frames = std::min(num_frames, GetNumAvailableFramesInInputBuffer());
338 Вызывает buffer_partitioner_->AddBuffer(input_buffer_ptr, num_input_channels_, num_available_input_frames)
340 Обновляет total_frames_buffered_ операцией += с num_available_input_frames
341 Возвращает num_available_input_frames
```

<a id="sym-726436"></a>

## vraudio::BinauralSurroundRendererImpl::GetAvailableFramesInStereoOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 344 · function

```
size_t vraudio::BinauralSurroundRendererImpl::GetAvailableFramesInStereoOutputBuffer() const
```

AST · строки 344–350

```
346 Объявляет — const size_t num_available_samples_in_buffers = (input_audio_buffer_queue_->Size() * frames_per_buffer_) + buffer_unpartitioner_->GetNumBufferedFrames();
349 Возвращает std::min(total_frames_buffered_, num_available_samples_in_buffers)
```

<a id="sym-726437"></a>

## vraudio::BinauralSurroundRendererImpl::GetInterleavedStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 352 · function

```
size_t vraudio::BinauralSurroundRendererImpl::GetInterleavedStereoOutput(int16 * output_buffer_ptr,size_t num_frames)
```

AST · строки 352–355

```
354 Возвращает GetStereoOutputBufferTemplated<int16*>(output_buffer_ptr, num_frames)
```

<a id="sym-726438"></a>

## vraudio::BinauralSurroundRendererImpl::GetInterleavedStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 357 · function

```
size_t vraudio::BinauralSurroundRendererImpl::GetInterleavedStereoOutput(float * output_buffer_ptr,size_t num_frames)
```

AST · строки 357–360

```
359 Возвращает GetStereoOutputBufferTemplated<float*>(output_buffer_ptr, num_frames)
```

<a id="sym-726439"></a>

## vraudio::BinauralSurroundRendererImpl::GetPlanarStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 362 · function

```
size_t vraudio::BinauralSurroundRendererImpl::GetPlanarStereoOutput(int16 ** output_buffer_ptrs,size_t num_frames)
```

AST · строки 362–366

```
364 Возвращает GetStereoOutputBufferTemplated<int16**>(output_buffer_ptrs, num_frames)
```

<a id="sym-726440"></a>

## vraudio::BinauralSurroundRendererImpl::GetPlanarStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 368 · function

```
size_t vraudio::BinauralSurroundRendererImpl::GetPlanarStereoOutput(float ** output_buffer_ptrs,size_t num_frames)
```

AST · строки 368–372

```
370 Возвращает GetStereoOutputBufferTemplated<float**>(output_buffer_ptrs, num_frames)
```

<a id="sym-726441"></a>

## vraudio::BinauralSurroundRendererImpl::GetStereoOutputBufferTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 375 · function

```
size_t vraudio::BinauralSurroundRendererImpl::GetStereoOutputBufferTemplated(BufferType output_buffer_ptr,size_t num_frames)
```

AST · строки 375–400

```
377 Вызывает DCHECK_NE(surround_format_, kInvalid)
378 Объявляет — const size_t num_frames_available = GetAvailableFramesInStereoOutputBuffer();
379 Объявляет — size_t num_frames_to_be_processed = std::min(num_frames_available, num_frames);
381 Если (num_frames_to_be_processed > total_frames_buffered_)
384   Записывает в num_frames_to_be_processed значение total_frames_buffered_
387 Объявляет — const size_t num_frames_written = buffer_unpartitioner_->GetBuffer( output_buffer_ptr, kNumStereoChannels, num_frames_to_be_processed);
390 Вызывает DCHECK_GE(total_frames_buffered_, num_frames_written)
391 Обновляет total_frames_buffered_ операцией -= с num_frames_written
393 Если (total_frames_buffered_ == 0)
395   Вызывает buffer_unpartitioner_->Clear()
396   Записывает в num_zero_padded_frames_ значение 0
399 Возвращает num_frames_written
```

<a id="sym-726442"></a>

## vraudio::BinauralSurroundRendererImpl::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 402 · function

```
void vraudio::BinauralSurroundRendererImpl::Clear()
```

AST · строки 402–408

```
403 Вызывает input_audio_buffer_queue_->Clear()
404 Вызывает buffer_partitioner_->Clear()
405 Вызывает buffer_unpartitioner_->Clear()
406 Записывает в total_frames_buffered_ значение 0
407 Записывает в num_zero_padded_frames_ значение 0
```

<a id="sym-726443"></a>

## vraudio::BinauralSurroundRendererImpl::TriggerProcessing

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 410 · function

```
bool vraudio::BinauralSurroundRendererImpl::TriggerProcessing()
```

AST · строки 410–418

```
411 Если (num_zero_padded_frames_ > 0)
412   Операция — LOG(WARNING) << "Zero padded output buffers must be consumed prior to " "|TriggerProcessing| calls"
414   Возвращает false
416 Записывает в num_zero_padded_frames_ значение buffer_partitioner_->Flush()
417 Возвращает num_zero_padded_frames_ > 0
```

<a id="sym-726444"></a>

## vraudio::BinauralSurroundRendererImpl::SetHeadRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 420 · function

```
void vraudio::BinauralSurroundRendererImpl::SetHeadRotation(float w,float x,float y,float z)
```

Передаёт управление resonance_audio_api_->SetHeadRotation с аргументами x, y, z, w. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает resonance_audio_api_->SetHeadRotation(x, y, z, w)
```

<a id="sym-726445"></a>

## vraudio::BinauralSurroundRendererImpl::ProcessBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.cc, строка 425 · function

```
AudioBuffer * vraudio::BinauralSurroundRendererImpl::ProcessBuffer()
```

AST · строки 425–495

```
426 Если (input_audio_buffer_queue_->Size() == 0)
427   Операция — LOG(WARNING) << "Buffer underflow detected"
428   Возвращает nullptr
431 Объявляет — const AudioBuffer* input = input_audio_buffer_queue_->AcquireOutputObject();
432 Вызывает DCHECK_EQ(input->num_frames(), frames_per_buffer_)
433 Вызывает DCHECK_EQ(num_input_channels_, input->num_channels())
434 Вызывает GetRawChannelDataPointersFromAudioBuffer(*input, &temp_planar_buffer_ptrs_)
436 Объявляет — const float* planar_ptr;
438 Выбор ветви — switch (surround_format_)
439   Ветка kSurroundMono
440   Ветка kSurroundStereo
441   Ветка kSurroundFiveDotOne
442   Ветка kSurroundSevenDotOne
443     Вызывает DCHECK_EQ(input->num_channels(), source_ids_.size())
444     Цикл — for (size_t source_itr = 0; source_itr < source_ids_.size(); ++source_itr)
446       Записывает в planar_ptr значение (*input)[source_itr].begin()
447       Вызывает resonance_audio_api_->SetPlanarBuffer(source_ids_[source_itr], &planar_ptr, kNumMonoChannels, input->num_frames())
451     Выходит из ближайшего цикла или switch — break;
452   Ветка kFirstOrderAmbisonics
453   Ветка kSecondOrderAmbisonics
454   Ветка kThirdOrderAmbisonics
455     Вызывает DCHECK_EQ(source_ids_.size(), 1U)
456     Вызывает resonance_audio_api_->SetPlanarBuffer( source_ids_[0], temp_planar_buffer_ptrs_.data(), input->num_channels(), input->num_frames())
459     Выходит из ближайшего цикла или switch — break;
460   Ветка kFirstOrderAmbisonicsWithNonDiegeticStereo
461   Ветка kSecondOrderAmbisonicsWithNonDiegeticStereo
462   Ветка kThirdOrderAmbisonicsWithNonDiegeticStereo
463     Вызывает DCHECK_EQ(source_ids_.size(), 2U)
464     Вызывает DCHECK_GT(input->num_channels(), kNumStereoChannels)
465     Вызывает static_cast<ResonanceAudioApiImpl*>(resonance_audio_api_.get()) ->SetPlanarBuffer(source_ids_[0], temp_planar_buffer_ptrs_.data(), input->num_channels() - kNumStereoChannels, input->num_frames())
469     Вызывает static_cast<ResonanceAudioApiImpl*>(resonance_audio_api_.get()) ->SetPlanarBuffer(source_ids_[1], temp_planar_buffer_ptrs_.data() + (input->num_channels() - kNumStereoChannels), kNumStereoChannels, input->num_frames())
474     Выходит из ближайшего цикла или switch — break;
475   Ветка default
476     Операция — LOG(FATAL) << "Undefined surround format"
477     Выходит из ближайшего цикла или switch — break;
482 Объявляет — auto* const vraudio_api_impl = static_cast<ResonanceAudioApiImpl*>(resonance_audio_api_.get());
484 Вызывает vraudio_api_impl->ProcessNextBuffer()
485 Записывает в output_buffer_ значение *vraudio_api_impl->GetStereoOutputBuffer()
487 Если (output_gain_ != 1.0f)
488   Перебор — for (AudioBuffer::Channel& channel : output_buffer_)
489     Вызывает ScalarMultiply(output_buffer_.num_frames(), output_gain_, channel.begin(), channel.begin())
493 Вызывает input_audio_buffer_queue_->ReleaseOutputObject(input)
494 Возвращает &output_buffer_
```

<a id="sym-726446"></a>

## vraudio::BinauralSurroundRendererImpl::BinauralSurroundRendererImpl

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 40 · prototype

```
vraudio::BinauralSurroundRendererImpl::BinauralSurroundRendererImpl(size_t frames_per_buffer,int sample_rate_hz)
```

[Разбор связанной реализации](symbols-0727.md#sym-726416)

Комментарий исходника

```
Constructor.

@param frames_per_buffer Number of frames in output buffer.
@param sample_rate_hz Sample rate of audio buffers.
```

<a id="sym-726447"></a>

## vraudio::BinauralSurroundRendererImpl::~BinauralSurroundRendererImpl

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 42 · prototype

```
vraudio::BinauralSurroundRendererImpl::~BinauralSurroundRendererImpl()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-726448"></a>

## vraudio::BinauralSurroundRendererImpl::Init

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 48 · prototype

```
bool vraudio::BinauralSurroundRendererImpl::Init(SurroundFormat surround_format)
```

[Разбор связанной реализации](symbols-0727.md#sym-726417)

Комментарий исходника

```
Initializes surround sound decoding.

@param surround_format Surround sound input format.
@return True on success.
```

<a id="sym-726449"></a>

## vraudio::BinauralSurroundRendererImpl::SetStereoSpeakerMode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 51 · prototype

```
void vraudio::BinauralSurroundRendererImpl::SetStereoSpeakerMode(bool enabled)
```

[Разбор связанной реализации](symbols-0727.md#sym-726420)

Комментарий исходника

```
Implements |AudioRenderer| interface.
```

<a id="sym-726450"></a>

## vraudio::BinauralSurroundRendererImpl::GetNumAvailableFramesInInputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 52 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::GetNumAvailableFramesInInputBuffer() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726430)

<a id="sym-726451"></a>

## vraudio::BinauralSurroundRendererImpl::AddInterleavedInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 53 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::AddInterleavedInput(const int16 * input_buffer_ptr,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726431)

<a id="sym-726452"></a>

## vraudio::BinauralSurroundRendererImpl::AddInterleavedInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 55 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::AddInterleavedInput(const float * input_buffer_ptr,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726432)

<a id="sym-726453"></a>

## vraudio::BinauralSurroundRendererImpl::AddPlanarInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 57 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::AddPlanarInput(const int16 * const * input_buffer_ptrs,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726433)

<a id="sym-726454"></a>

## vraudio::BinauralSurroundRendererImpl::AddPlanarInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 59 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::AddPlanarInput(const float * const * input_buffer_ptrs,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726434)

<a id="sym-726455"></a>

## vraudio::BinauralSurroundRendererImpl::GetAvailableFramesInStereoOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 61 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::GetAvailableFramesInStereoOutputBuffer() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726436)

<a id="sym-726456"></a>

## vraudio::BinauralSurroundRendererImpl::GetInterleavedStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 62 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::GetInterleavedStereoOutput(int16 * output_buffer_ptr,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726437)

<a id="sym-726457"></a>

## vraudio::BinauralSurroundRendererImpl::GetInterleavedStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 64 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::GetInterleavedStereoOutput(float * output_buffer_ptr,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726438)

<a id="sym-726458"></a>

## vraudio::BinauralSurroundRendererImpl::GetPlanarStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 66 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::GetPlanarStereoOutput(int16 ** output_buffer_ptrs,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726439)

<a id="sym-726459"></a>

## vraudio::BinauralSurroundRendererImpl::GetPlanarStereoOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 68 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::GetPlanarStereoOutput(float ** output_buffer_ptrs,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726440)

<a id="sym-726460"></a>

## vraudio::BinauralSurroundRendererImpl::TriggerProcessing

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 70 · prototype

```
bool vraudio::BinauralSurroundRendererImpl::TriggerProcessing()
```

[Разбор связанной реализации](symbols-0727.md#sym-726443)

<a id="sym-726461"></a>

## vraudio::BinauralSurroundRendererImpl::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 71 · prototype

```
void vraudio::BinauralSurroundRendererImpl::Clear()
```

[Разбор связанной реализации](symbols-0727.md#sym-726442)

<a id="sym-726462"></a>

## vraudio::BinauralSurroundRendererImpl::SetHeadRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 72 · prototype

```
void vraudio::BinauralSurroundRendererImpl::SetHeadRotation(float w,float x,float y,float z)
```

[Разбор связанной реализации](symbols-0727.md#sym-726444)

<a id="sym-726463"></a>

## vraudio::BinauralSurroundRendererImpl::BinauralSurroundRendererImpl

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 76 · prototype

```
vraudio::BinauralSurroundRendererImpl::BinauralSurroundRendererImpl()
```

[Разбор связанной реализации](symbols-0727.md#sym-726418)

Комментарий исходника

```
Protected default constructor for mock tests.
```

<a id="sym-726464"></a>

## vraudio::BinauralSurroundRendererImpl::BufferPartitionerCallback

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 84 · prototype

```
AudioBuffer * vraudio::BinauralSurroundRendererImpl::BufferPartitionerCallback(AudioBuffer * processed_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726419)

Комментарий исходника

```
Callback triggered by |buffer_partitioner_| whenever a new |AudioBuffer|
has been generated.

@param processed_buffer Pointer to processed buffer.
@return Pointer to next |AudioBuffer| to be filled up.
```

<a id="sym-726465"></a>

## vraudio::BinauralSurroundRendererImpl::AddInputBufferTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 95 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::AddInputBufferTemplated(const BufferType input_buffer_ptr,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726435)

Комментарий исходника

```
Helper method to implement |AddInterleavedInput| independently from the
sample type.

@tparam BufferType Input buffer type.
@param input_buffer_ptr Pointer to interleaved input data.
@param num_channels Number of channels in input buffer.
@param num_frames Number of frames in input buffer.
@return The number of consumed samples.
```

<a id="sym-726466"></a>

## vraudio::BinauralSurroundRendererImpl::GetStereoOutputBufferTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 106 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::GetStereoOutputBufferTemplated(BufferType output_buffer_ptr,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726441)

Комментарий исходника

```
Helper method to implement |GetInterleavedOutput| independently from the
sample type.

@tparam BufferType Output buffer type.
@param output_buffer_ptr Pointer to allocated interleaved output buffer.
@param num_frames Size of output buffer in frames.
@return The number of consumed frames.
```

<a id="sym-726467"></a>

## vraudio::BinauralSurroundRendererImpl::GetExpectedNumChannelsFromSurroundFormat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 114 · prototype

```
size_t vraudio::BinauralSurroundRendererImpl::GetExpectedNumChannelsFromSurroundFormat(SurroundFormat surround_format)
```

[Разбор связанной реализации](symbols-0727.md#sym-726421)

Комментарий исходника

```
Helper method to obtain the expected number of audio channels for a given
surround format.

@param surround_format Surround format query.
@return Number of audio channels.
```

<a id="sym-726468"></a>

## vraudio::BinauralSurroundRendererImpl::ProcessBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 118 · prototype

```
AudioBuffer * vraudio::BinauralSurroundRendererImpl::ProcessBuffer()
```

[Разбор связанной реализации](symbols-0727.md#sym-726445)

Комментарий исходника

```
Process method executed by |buffer_unpartitioner_|.
```

<a id="sym-726469"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeBinauralMono

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 121 · prototype

```
void vraudio::BinauralSurroundRendererImpl::InitializeBinauralMono()
```

[Разбор связанной реализации](symbols-0727.md#sym-726422)

Комментарий исходника

```
Initializes binaural mono rendering.
```

<a id="sym-726470"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeBinauralStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 124 · prototype

```
void vraudio::BinauralSurroundRendererImpl::InitializeBinauralStereo()
```

[Разбор связанной реализации](symbols-0727.md#sym-726423)

Комментарий исходника

```
Initializes binaural stereo rendering.
```

<a id="sym-726471"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeBinauralSurround5dot1

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 127 · prototype

```
void vraudio::BinauralSurroundRendererImpl::InitializeBinauralSurround5dot1()
```

[Разбор связанной реализации](symbols-0727.md#sym-726424)

Комментарий исходника

```
Initializes binaural 5.1 rendering.
```

<a id="sym-726472"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeBinauralSurround7dot1

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 130 · prototype

```
void vraudio::BinauralSurroundRendererImpl::InitializeBinauralSurround7dot1()
```

[Разбор связанной реализации](symbols-0727.md#sym-726425)

Комментарий исходника

```
Initializes binaural 7.1 rendering.
```

<a id="sym-726473"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeAmbisonics

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 133 · prototype

```
void vraudio::BinauralSurroundRendererImpl::InitializeAmbisonics()
```

[Разбор связанной реализации](symbols-0727.md#sym-726426)

Комментарий исходника

```
Initializes binaural ambisonic rendering.
```

<a id="sym-726474"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeAmbisonicsWithNonDiegeticStereo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 136 · prototype

```
void vraudio::BinauralSurroundRendererImpl::InitializeAmbisonicsWithNonDiegeticStereo()
```

[Разбор связанной реализации](symbols-0727.md#sym-726427)

Комментарий исходника

```
Initializes binaural ambisonic rendering with non-diegetic stereo.
```

<a id="sym-726475"></a>

## vraudio::BinauralSurroundRendererImpl::CreateSoundObject

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 139 · prototype

```
SourceId vraudio::BinauralSurroundRendererImpl::CreateSoundObject(float azimuth_deg)
```

[Разбор связанной реализации](symbols-0727.md#sym-726428)

Комментарий исходника

```
Creates a sound object at given angle within the horizontal listener plane.
```

<a id="sym-726476"></a>

## vraudio::BinauralSurroundRendererImpl::InitializeRoomReverb

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/binaural_surround_renderer_impl.h, строка 142 · prototype

```
void vraudio::BinauralSurroundRendererImpl::InitializeRoomReverb()
```

[Разбор связанной реализации](symbols-0727.md#sym-726429)

Комментарий исходника

```
Initializes room reverb for virtual surround sound rendering.
```

<a id="sym-726477"></a>

## vraudio::BufferedSourceNode::BufferedSourceNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/buffered_source_node.cc, строка 24 · function

```
vraudio::BufferedSourceNode::BufferedSourceNode(SourceId source_id,size_t num_channels,size_t frames_per_buffer)
```

AST · строки 24–30

```
26 Инициализирует — : source_id_(source_id), input_audio_buffer_(num_channels, frames_per_buffer), new_buffer_flag_(false)
29 Вызывает input_audio_buffer_.Clear()
```

<a id="sym-726478"></a>

## vraudio::BufferedSourceNode::GetMutableAudioBufferAndSetNewBufferFlag

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/buffered_source_node.cc, строка 32 · function

```
AudioBuffer * vraudio::BufferedSourceNode::GetMutableAudioBufferAndSetNewBufferFlag()
```

AST · строки 32–35

```
33 Записывает в new_buffer_flag_ значение true
34 Возвращает &input_audio_buffer_
```

<a id="sym-726479"></a>

## vraudio::BufferedSourceNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/buffered_source_node.cc, строка 37 · function

```
const AudioBuffer * vraudio::BufferedSourceNode::AudioProcess()
```

AST · строки 37–44

```
38 Если (!new_buffer_flag_)
39   Возвращает nullptr
41 Записывает в new_buffer_flag_ значение false
42 Вызывает input_audio_buffer_.set_source_id(source_id_)
43 Возвращает &input_audio_buffer_
```

<a id="sym-726480"></a>

## vraudio::BufferedSourceNode::BufferedSourceNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/buffered_source_node.h, строка 35 · prototype

```
vraudio::BufferedSourceNode::BufferedSourceNode(SourceId source_id,size_t num_channels,size_t frames_per_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726477)

Комментарий исходника

```
Constructor.

@param source_id Source id.
@param num_channel Number of channels in output buffers.
```

<a id="sym-726481"></a>

## vraudio::BufferedSourceNode::GetMutableAudioBufferAndSetNewBufferFlag

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/buffered_source_node.h, строка 43 · prototype

```
AudioBuffer * vraudio::BufferedSourceNode::GetMutableAudioBufferAndSetNewBufferFlag()
```

[Разбор связанной реализации](symbols-0727.md#sym-726478)

Комментарий исходника

```
Returns a mutable pointer to the internal |AudioBuffer| and sets a flag to
process the buffer in the next graph processing iteration. Calls to this
method must be synchronized with the audio graph processing.

@return Mutable audio buffer pointer.
```

<a id="sym-726482"></a>

## vraudio::BufferedSourceNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/buffered_source_node.h, строка 47 · prototype

```
const AudioBuffer * vraudio::BufferedSourceNode::AudioProcess()
```

[Разбор связанной реализации](symbols-0727.md#sym-726479)

Комментарий исходника

```
Implements SourceNode.
```

<a id="sym-726483"></a>

## vraudio::FoaRotatorNode::FoaRotatorNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/foa_rotator_node.cc, строка 24 · function

```
vraudio::FoaRotatorNode::FoaRotatorNode(SourceId source_id,const SystemSettings & system_settings)
```

AST · строки 24–31

```
26 Инициализирует — : system_settings_(system_settings), output_buffer_(kNumFirstOrderAmbisonicChannels, system_settings.GetFramesPerBuffer())
29 Вызывает output_buffer_.Clear()
30 Вызывает output_buffer_.set_source_id(source_id)
```

<a id="sym-726484"></a>

## vraudio::FoaRotatorNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/foa_rotator_node.cc, строка 33 · function

```
const AudioBuffer * vraudio::FoaRotatorNode::AudioProcess(const NodeInput & input)
```

AST · строки 33–65

```
37 Объявляет — const AudioBuffer* input_buffer = input.GetSingleInput();
38 Вызывает DCHECK(input_buffer)
39 Вызывает DCHECK_GT(input_buffer->num_frames(), 0U)
40 Вызывает DCHECK_EQ(input_buffer->num_channels(), 4U)
41 Вызывает DCHECK_EQ(input_buffer->source_id(), output_buffer_.source_id())
44 Объявляет — const auto source_parameters = system_settings_.GetSourceParameters(input_buffer->source_id());
46 Если (source_parameters == nullptr)
47   Операция — LOG(WARNING) << "Could not find source parameters"
48   Возвращает nullptr
51 Объявляет — const WorldRotation& source_rotation = source_parameters->object_transform.rotation;
53 Объявляет — const WorldRotation inverse_head_rotation = system_settings_.GetHeadRotation().conjugate();
55 Объявляет — const WorldRotation rotation = inverse_head_rotation * source_rotation;
56 Объявляет — const bool rotation_applied = foa_rotator_.Process(rotation, *input_buffer, &output_buffer_);
59 Если (!rotation_applied)
60   Возвращает input_buffer
64 Возвращает &output_buffer_
```

<a id="sym-726485"></a>

## vraudio::FoaRotatorNode::FoaRotatorNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/foa_rotator_node.h, строка 35 · prototype

```
vraudio::FoaRotatorNode::FoaRotatorNode(SourceId source_id,const SystemSettings & system_settings)
```

[Разбор связанной реализации](symbols-0727.md#sym-726483)

<a id="sym-726486"></a>

## vraudio::FoaRotatorNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/foa_rotator_node.h, строка 40 · prototype

```
const AudioBuffer * vraudio::FoaRotatorNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726484)

Комментарий исходника

```
Implements ProcessingNode. Returns a null pointer if we are in stereo
loudspeaker or stereo pan mode.
```

<a id="sym-726487"></a>

## vraudio::GainMixerNode::GainMixerNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_mixer_node.cc, строка 26 · function

```
vraudio::GainMixerNode::GainMixerNode(const AttenuationType & attenuation_type,const SystemSettings & system_settings,size_t num_channels)
```

AST · строки 26–32

```
29 Инициализирует — : mute_enabled_(false), attenuation_type_(attenuation_type), gain_mixer_(num_channels, system_settings.GetFramesPerBuffer()), system_settings_(system_settings)
32 Пустое тело функции.
```

<a id="sym-726488"></a>

## vraudio::GainMixerNode::SetMute

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_mixer_node.cc, строка 34 · function

```
void vraudio::GainMixerNode::SetMute(bool mute_enabled)
```

Выполняет присваивание mute_enabled_ из mute_enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в mute_enabled_ значение mute_enabled
```

<a id="sym-726489"></a>

## vraudio::GainMixerNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_mixer_node.cc, строка 36 · function

```
bool vraudio::GainMixerNode::CleanUp()
```

AST · строки 36–40

```
37 Вызывает CallCleanUpOnInputNodes()
39 Возвращает false
```

<a id="sym-726490"></a>

## vraudio::GainMixerNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_mixer_node.cc, строка 42 · function

```
const AudioBuffer * vraudio::GainMixerNode::AudioProcess(const NodeInput & input)
```

AST · строки 42–64

```
45 Если (mute_enabled_)
47   Возвращает nullptr
51 Вызывает gain_mixer_.Reset()
52 Перебор — for (auto input_buffer : input.GetInputBuffers())
53   Объявляет — const auto source_parameters = system_settings_.GetSourceParameters(input_buffer->source_id());
55   Если (source_parameters != nullptr)
56     Объявляет — const float target_gain = source_parameters->attenuations[attenuation_type_];
58     Объявляет — const size_t num_channels = input_buffer->num_channels();
59     Вызывает gain_mixer_.AddInput(*input_buffer, std::vector<float>(num_channels, target_gain))
63 Возвращает gain_mixer_.GetOutput()
```

<a id="sym-726491"></a>

## vraudio::GainMixerNode::GainMixerNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_mixer_node.h, строка 38 · prototype

```
vraudio::GainMixerNode::GainMixerNode(const AttenuationType & attenuation_type,const SystemSettings & system_settings,size_t num_channels)
```

[Разбор связанной реализации](symbols-0727.md#sym-726487)

Комментарий исходника

```
Constructs |GainMixerNode| with given gain calculation method.

@param attenuation_type Gain attenuation type to be used.
@param system_settings Global system settings.
@param num_channels Number of channels.
```

<a id="sym-726492"></a>

## vraudio::GainMixerNode::SetMute

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_mixer_node.h, строка 43 · prototype

```
void vraudio::GainMixerNode::SetMute(bool mute_enabled)
```

[Разбор связанной реализации](symbols-0727.md#sym-726488)

Комментарий исходника

```
Mute the mixer node by skipping the audio processing and outputting nullptr
buffers.
```

<a id="sym-726493"></a>

## vraudio::GainMixerNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_mixer_node.h, строка 46 · prototype

```
bool vraudio::GainMixerNode::CleanUp()
```

[Разбор связанной реализации](symbols-0727.md#sym-726489)

Комментарий исходника

```
Node implementation.
```

<a id="sym-726494"></a>

## vraudio::GainMixerNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_mixer_node.h, строка 50 · prototype

```
const AudioBuffer * vraudio::GainMixerNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726490)

Комментарий исходника

```
Implements ProcessingNode.
```

<a id="sym-726495"></a>

## vraudio::GainNode::GainNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_node.cc, строка 26 · function

```
vraudio::GainNode::GainNode(SourceId source_id,size_t num_channels,const AttenuationType & attenuation_type,const SystemSettings & system_settings)
```

AST · строки 26–36

```
29 Инициализирует — : num_channels_(num_channels), attenuation_type_(attenuation_type), gain_processors_(num_channels_), system_settings_(system_settings), output_buffer_(num_channels, system_settings.GetFramesPerBuffer())
34 Вызывает DCHECK_GT(num_channels, 0U)
35 Вызывает output_buffer_.set_source_id(source_id)
```

<a id="sym-726496"></a>

## vraudio::GainNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_node.cc, строка 38 · function

```
const AudioBuffer * vraudio::GainNode::AudioProcess(const NodeInput & input)
```

AST · строки 38–80

```
41 Объявляет — const AudioBuffer* input_buffer = input.GetSingleInput();
42 Вызывает DCHECK(input_buffer)
43 Вызывает DCHECK_EQ(input_buffer->num_channels(), num_channels_)
44 Вызывает DCHECK_EQ(input_buffer->source_id(), output_buffer_.source_id())
46 Объявляет — const auto source_parameters = system_settings_.GetSourceParameters(input_buffer->source_id());
48 Если (source_parameters == nullptr)
49   Операция — LOG(WARNING) << "Could not find source parameters"
50   Возвращает nullptr
53 Объявляет — const float current_gain = gain_processors_[0].GetGain();
54 Объявляет — const float target_gain = source_parameters->attenuations[attenuation_type_];
55 Если (IsGainNearZero(target_gain) && IsGainNearZero(current_gain))
57   Цикл — for (size_t i = 0; i < num_channels_; ++i)
58     Вызывает gain_processors_[i].Reset(0.0f)
61   Возвращает nullptr
63 Если (IsGainNearUnity(target_gain) && IsGainNearUnity(current_gain))
65   Цикл — for (size_t i = 0; i < num_channels_; ++i)
66     Вызывает gain_processors_[i].Reset(1.0f)
69   Возвращает input_buffer
73 Цикл — for (size_t i = 0; i < num_channels_; ++i)
74   Вызывает gain_processors_[i].ApplyGain(target_gain, (*input_buffer)[i], &output_buffer_[i], false /* accumulate_output */)
79 Возвращает &output_buffer_
```

<a id="sym-726497"></a>

## vraudio::GainNode::GainNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_node.h, строка 42 · prototype

```
vraudio::GainNode::GainNode(SourceId source_id,size_t num_channels,const AttenuationType & attenuation_type,const SystemSettings & system_settings)
```

[Разбор связанной реализации](symbols-0727.md#sym-726495)

Комментарий исходника

```
Constructs |GainNode| with given gain attenuation method.

@param source_id Output buffer source id.
@param num_channels Number of channels in the input buffer.
@param attenuation_type Gain attenuation type to be used.
@param system_settings Global system settings.
```

<a id="sym-726498"></a>

## vraudio::GainNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/gain_node.h, строка 48 · prototype

```
const AudioBuffer * vraudio::GainNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726496)

Комментарий исходника

```
Implements ProcessingNode.
```

<a id="sym-726499"></a>

## vraudio::GraphManager::GraphManager

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 33 · function

```
vraudio::GraphManager::GraphManager(const SystemSettings & system_settings)
```

AST · строки 33–73

```
34 Инициализирует — : room_effects_enabled_(true), config_(GlobalConfig()), system_settings_(system_settings), fft_manager_(system_settings.GetFramesPerBuffer()), output_node_(std::make_shared<SinkNode>())
40 Вызывает CHECK_LE(system_settings.GetFramesPerBuffer(), kMaxSupportedNumFrames)
42 Записывает в stereo_mixer_node_ значение std::make_shared<MixerNode>(system_settings_, kNumStereoChannels)
44 Вызывает output_node_->Connect(stereo_mixer_node_)
47 Вызывает lookup_table_.reset(new AmbisonicLookupTable(config_.max_ambisonic_order))
49 Перебор — for (const auto& sh_hrir_filename_itr : config_.sh_hrir_filenames)
50   Объявляет — const int ambisonic_order = sh_hrir_filename_itr.first;
51   Объявляет — const auto& sh_hrir_filename = sh_hrir_filename_itr.second;
52   Вызывает InitializeAmbisonicRendererGraph(ambisonic_order, sh_hrir_filename)
54   Записывает в ambisonic_mixing_encoder_nodes_[ambisonic_order] значение std::make_shared<AmbisonicMixingEncoderNode>( system_settings_, *lookup_table_, ambisonic_order)
57   Вызывает ambisonic_mixer_nodes_[ambisonic_order]->Connect( ambisonic_mixing_encoder_nodes_[ambisonic_order])
62 Записывает в stereo_mixing_panner_node_ значение std::make_shared<StereoMixingPannerNode>(system_settings_)
64 Вызывает stereo_mixer_node_->Connect(stereo_mixing_panner_node_)
67 Вызывает InitializeReflectionsGraph()
68 Вызывает InitializeReverbGraph()
70 Вызывает ambisonic_output_mixer_.reset( new Mixer(GetNumPeriphonicComponents(config_.max_ambisonic_order), system_settings.GetFramesPerBuffer()))
```

<a id="sym-726500"></a>

## vraudio::GraphManager::CreateAmbisonicSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 75 · function

```
void vraudio::GraphManager::CreateAmbisonicSource(SourceId ambisonic_source_id,size_t num_channels)
```

AST · строки 75–108

```
77 Вызывает DCHECK(source_nodes_.find(ambisonic_source_id) == source_nodes_.end())
79 Объявляет — auto ambisonic_source_node = std::make_shared<BufferedSourceNode>( ambisonic_source_id, num_channels, system_settings_.GetFramesPerBuffer());
81 Записывает в source_nodes_[ambisonic_source_id] значение ambisonic_source_node
84 Объявляет — const int ambisonic_order = GetPeriphonicAmbisonicOrder(num_channels);
85 Объявляет — auto direct_attenuation_node = std::make_shared<GainNode>(ambisonic_source_id, num_channels, AttenuationType::kDirect, system_settings_);
88 Вызывает direct_attenuation_node->Connect(ambisonic_source_node)
89 Если (ambisonic_order == 1)
91   Объявляет — auto foa_rotator_node = std::make_shared<FoaRotatorNode>(ambisonic_source_id, system_settings_);
93   Вызывает foa_rotator_node->Connect(direct_attenuation_node)
94   Вызывает ambisonic_mixer_nodes_[ambisonic_order]->Connect(foa_rotator_node)
95 Иначе
97   Объявляет — auto hoa_rotator_node = std::make_shared<HoaRotatorNode>( ambisonic_source_id, system_settings_, ambisonic_order);
99   Вызывает hoa_rotator_node->Connect(direct_attenuation_node)
100   Вызывает ambisonic_mixer_nodes_[ambisonic_order]->Connect(hoa_rotator_node)
103 Объявляет — auto mono_from_soundfield_node = std::make_shared<MonoFromSoundfieldNode>( ambisonic_source_id, system_settings_);
105 Вызывает mono_from_soundfield_node->Connect(ambisonic_source_node)
106 Вызывает reflections_gain_mixer_node_->Connect(mono_from_soundfield_node)
107 Вызывает reverb_gain_mixer_node_->Connect(mono_from_soundfield_node)
```

<a id="sym-726501"></a>

## vraudio::GraphManager::CreateSoundObjectSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 110 · function

```
void vraudio::GraphManager::CreateSoundObjectSource(SourceId sound_object_source_id,int ambisonic_order,bool enable_hrtf,bool enable_direct_rendering)
```

AST · строки 110–146

```
114 Вызывает DCHECK(source_nodes_.find(sound_object_source_id) == source_nodes_.end())
116 Объявляет — auto sound_object_source_node = std::make_shared<BufferedSourceNode>( sound_object_source_id, kNumMonoChannels, system_settings_.GetFramesPerBuffer());
119 Записывает в source_nodes_[sound_object_source_id] значение sound_object_source_node
122 Если (enable_direct_rendering)
123   Объявляет — auto direct_attenuation_node = std::make_shared<GainNode>(sound_object_source_id, kNumMonoChannels, AttenuationType::kDirect, system_settings_);
126   Вызывает direct_attenuation_node->Connect(sound_object_source_node)
127   Объявляет — auto occlusion_node = std::make_shared<OcclusionNode>( sound_object_source_id, system_settings_);
129   Вызывает occlusion_node->Connect(direct_attenuation_node)
130   Объявляет — auto near_field_effect_node = std::make_shared<NearFieldEffectNode>( sound_object_source_id, system_settings_);
133   Если (enable_hrtf)
134     Вызывает ambisonic_mixing_encoder_nodes_[ambisonic_order]->Connect(occlusion_node)
135   Иначе
136     Вызывает stereo_mixing_panner_node_->Connect(occlusion_node)
139   Вызывает near_field_effect_node->Connect(occlusion_node)
140   Вызывает stereo_mixer_node_->Connect(near_field_effect_node)
144 Вызывает reflections_gain_mixer_node_->Connect(sound_object_source_node)
145 Вызывает reverb_gain_mixer_node_->Connect(sound_object_source_node)
```

<a id="sym-726502"></a>

## vraudio::GraphManager::EnableRoomEffects

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 148 · function

```
void vraudio::GraphManager::EnableRoomEffects(bool enable)
```

AST · строки 148–152

```
149 Записывает в room_effects_enabled_ значение enable
150 Вызывает reflections_gain_mixer_node_->SetMute(!room_effects_enabled_)
151 Вызывает reverb_gain_mixer_node_->SetMute(!room_effects_enabled_)
```

<a id="sym-726503"></a>

## vraudio::GraphManager::GetAmbisonicBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 154 · function

```
const AudioBuffer * vraudio::GraphManager::GetAmbisonicBuffer() const
```

AST · строки 154–164

```
155 Вызывает ambisonic_output_mixer_->Reset()
156 Перебор — for (const auto& ambisonic_mixer_node_itr : ambisonic_mixer_nodes_)
157   Объявляет — const auto* ambisonic_buffer = ambisonic_mixer_node_itr.second->GetOutputBuffer();
159   Если (ambisonic_buffer != nullptr)
160     Вызывает ambisonic_output_mixer_->AddInput(*ambisonic_buffer)
163 Возвращает ambisonic_output_mixer_->GetOutput()
```

<a id="sym-726504"></a>

## vraudio::GraphManager::GetStereoBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 166 · function

```
const AudioBuffer * vraudio::GraphManager::GetStereoBuffer() const
```

Возвращает результат stereo_mixer_node_->GetOutputBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–168

```
167 Возвращает stereo_mixer_node_->GetOutputBuffer()
```

<a id="sym-726505"></a>

## vraudio::GraphManager::GetNumMaxAmbisonicChannels

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 170 · function

```
size_t vraudio::GraphManager::GetNumMaxAmbisonicChannels() const
```

Возвращает результат GetNumPeriphonicComponents с аргументами config_.max_ambisonic_order. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает GetNumPeriphonicComponents(config_.max_ambisonic_order)
```

<a id="sym-726506"></a>

## vraudio::GraphManager::GetRoomEffectsEnabled

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 174 · function

```
bool vraudio::GraphManager::GetRoomEffectsEnabled() const
```

AST · строки 174–176

```
175 Возвращает room_effects_enabled_
```

<a id="sym-726507"></a>

## vraudio::GraphManager::UpdateRoomReflections

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 178 · function

```
void vraudio::GraphManager::UpdateRoomReflections()
```

Передаёт управление reflections_node_->Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–178

```
178 Вызывает reflections_node_->Update()
```

<a id="sym-726508"></a>

## vraudio::GraphManager::UpdateRoomReverb

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 180 · function

```
void vraudio::GraphManager::UpdateRoomReverb()
```

Передаёт управление reverb_node_->Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–180

```
180 Вызывает reverb_node_->Update()
```

<a id="sym-726509"></a>

## vraudio::GraphManager::InitializeReverbGraph

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 182 · function

```
void vraudio::GraphManager::InitializeReverbGraph()
```

AST · строки 182–188

```
183 Записывает в reverb_gain_mixer_node_ значение std::make_shared<GainMixerNode>( AttenuationType::kReverb, system_settings_, kNumMonoChannels)
185 Записывает в reverb_node_ значение std::make_shared<ReverbNode>(system_settings_, &fft_manager_)
186 Вызывает reverb_node_->Connect(reverb_gain_mixer_node_)
187 Вызывает stereo_mixer_node_->Connect(reverb_node_)
```

<a id="sym-726510"></a>

## vraudio::GraphManager::InitializeReflectionsGraph

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 190 · function

```
void vraudio::GraphManager::InitializeReflectionsGraph()
```

AST · строки 190–198

```
191 Записывает в reflections_gain_mixer_node_ значение std::make_shared<GainMixerNode>( AttenuationType::kReflections, system_settings_, kNumMonoChannels)
193 Записывает в reflections_node_ значение std::make_shared<ReflectionsNode>(system_settings_)
194 Вызывает reflections_node_->Connect(reflections_gain_mixer_node_)
196 Объявляет — const int kAmbisonicOrder1 = 1;
197 Вызывает ambisonic_mixer_nodes_[kAmbisonicOrder1]->Connect(reflections_node_)
```

<a id="sym-726511"></a>

## vraudio::GraphManager::CreateAmbisonicPannerSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 200 · function

```
void vraudio::GraphManager::CreateAmbisonicPannerSource(SourceId sound_object_source_id,bool enable_hrtf)
```

AST · строки 200–215

```
202 Вызывает DCHECK(source_nodes_.find(sound_object_source_id) == source_nodes_.end())
204 Объявляет — auto sound_object_source_node = std::make_shared<BufferedSourceNode>( sound_object_source_id, kNumMonoChannels, system_settings_.GetFramesPerBuffer());
207 Записывает в source_nodes_[sound_object_source_id] значение sound_object_source_node
209 Если (enable_hrtf)
210   Вызывает ambisonic_mixing_encoder_nodes_[config_.max_ambisonic_order]->Connect( sound_object_source_node)
212 Иначе
213   Вызывает stereo_mixing_panner_node_->Connect(sound_object_source_node)
```

<a id="sym-726512"></a>

## vraudio::GraphManager::CreateStereoSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 217 · function

```
void vraudio::GraphManager::CreateStereoSource(SourceId stereo_source_id)
```

AST · строки 217–231

```
218 Вызывает DCHECK(source_nodes_.find(stereo_source_id) == source_nodes_.end())
220 Объявляет — auto stereo_source_node = std::make_shared<BufferedSourceNode>( stereo_source_id, kNumStereoChannels, system_settings_.GetFramesPerBuffer());
223 Записывает в source_nodes_[stereo_source_id] значение stereo_source_node
226 Объявляет — auto gain_node = std::make_shared<GainNode>(stereo_source_id, kNumStereoChannels, AttenuationType::kInput, system_settings_);
229 Вызывает gain_node->Connect(stereo_source_node)
230 Вызывает stereo_mixer_node_->Connect(gain_node)
```

<a id="sym-726513"></a>

## vraudio::GraphManager::DestroySource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 233 · function

```
void vraudio::GraphManager::DestroySource(SourceId source_id)
```

AST · строки 233–242

```
234 Объявляет — auto source_node = LookupSourceNode(source_id);
235 Если (source_node != nullptr)
237   Вызывает source_node->MarkEndOfStream()
238   Вызывает output_node_->CleanUp()
240   Вызывает source_nodes_.erase(source_id)
```

<a id="sym-726514"></a>

## vraudio::GraphManager::GetSinkNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 244 · function

```
std::shared_ptr<SinkNode> vraudio::GraphManager::GetSinkNode()
```

AST · строки 244–244

```
244 Возвращает output_node_
```

<a id="sym-726515"></a>

## vraudio::GraphManager::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 246 · function

```
void vraudio::GraphManager::Process()
```

Передаёт управление output_node_->ReadInputs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает output_node_->ReadInputs()
```

<a id="sym-726516"></a>

## vraudio::GraphManager::GetMutableAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 251 · function

```
AudioBuffer * vraudio::GraphManager::GetMutableAudioBuffer(SourceId source_id)
```

AST · строки 251–257

```
252 Объявляет — auto source_node = LookupSourceNode(source_id);
253 Если (source_node == nullptr)
254   Возвращает nullptr
256 Возвращает source_node->GetMutableAudioBufferAndSetNewBufferFlag()
```

<a id="sym-726517"></a>

## vraudio::GraphManager::InitializeAmbisonicRendererGraph

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 259 · function

```
void vraudio::GraphManager::InitializeAmbisonicRendererGraph(int ambisonic_order,const std::string & sh_hrir_filename)
```

AST · строки 259–268

```
261 Вызывает CHECK_LE(ambisonic_order, config_.max_ambisonic_order)
262 Объявляет — const size_t num_channels = GetNumPeriphonicComponents(ambisonic_order);
264 Записывает в ambisonic_mixer_nodes_[ambisonic_order] значение std::make_shared<MixerNode>(system_settings_, num_channels)
265 Объявляет — auto ambisonic_binaural_decoder_node = std::make_shared<AmbisonicBinauralDecoderNode>(system_settings_, ambisonic_order, sh_hrir_filename, &fft_manager_, &resampler_);
266 Вызывает ambisonic_binaural_decoder_node->Connect(ambisonic_mixer_nodes_[ambisonic_order])
267 Вызывает stereo_mixer_node_->Connect(ambisonic_binaural_decoder_node)
```

<a id="sym-726518"></a>

## vraudio::GraphManager::LookupSourceNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.cc, строка 270 · function

```
std::shared_ptr<BufferedSourceNode> vraudio::GraphManager::LookupSourceNode(SourceId source_id)
```

AST · строки 270–278

```
272 Объявляет — auto source_node_itr = source_nodes_.find(source_id);
273 Если (source_node_itr == source_nodes_.end())
274   Операция — LOG(WARNING) << "Source node " << source_id << " not found"
275   Возвращает nullptr
277 Возвращает source_node_itr->second
```

<a id="sym-726519"></a>

## vraudio::GraphManager::GraphManager

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 51 · prototype

```
vraudio::GraphManager::GraphManager(const SystemSettings & system_settings)
```

[Разбор связанной реализации](symbols-0727.md#sym-726499)

Комментарий исходника

```
Initializes GraphManager class.

@param system_settings Global system configuration.
```

<a id="sym-726520"></a>

## vraudio::GraphManager::GetSinkNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 56 · prototype

```
std::shared_ptr<SinkNode> vraudio::GraphManager::GetSinkNode()
```

[Разбор связанной реализации](symbols-0727.md#sym-726514)

Комментарий исходника

```
Returns the sink node the audio graph is connected to.

@return Shared pointer of the sink node.
```

<a id="sym-726521"></a>

## vraudio::GraphManager::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 59 · prototype

```
void vraudio::GraphManager::Process()
```

[Разбор связанной реализации](symbols-0727.md#sym-726515)

Комментарий исходника

```
Triggers processing of the audio graph for all the connected nodes.
```

<a id="sym-726522"></a>

## vraudio::GraphManager::GetMutableAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 67 · prototype

```
AudioBuffer * vraudio::GraphManager::GetMutableAudioBuffer(SourceId source_id)
```

[Разбор связанной реализации](symbols-0727.md#sym-726516)

Комментарий исходника

```
Returns a mutable pointer to the |AudioBuffer| of an audio source with
given |source_id|. Calls to this method must be synchronized with the audio
graph processing.

@param source_id Source id.
@return Mutable audio buffer pointer. Nullptr if source_id not found.
```

<a id="sym-726523"></a>

## vraudio::GraphManager::CreateAmbisonicPannerSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 94 · prototype

```
void vraudio::GraphManager::CreateAmbisonicPannerSource(SourceId sound_object_source_id,bool enable_hrtf)
```

[Разбор связанной реализации](symbols-0727.md#sym-726511)

Комментарий исходника

```
Creates an ambisonic panner source with given |sound_object_source_id|.

Processing graph:

+-------------------+
|                   |
+------------+ SoundObjectSource +----------+
|            |                   |          |
|            +---------+---------+          |
|                                           |
+-----------v-----------+                     +---------v----------+
|                       |                     |                    |
| AmbisonicMixingPanner |                     | StereoMixingPanner |
|                       |                     |                    |
+-----------+-----------+                     +---------+----------+
|                                           |
+-----------v-----------+                     +---------v----------+
|                       |                     |                    |
|    AmbisonicMixer     |                     |    StereoMixer     |
|                       |                     |                    |
+-----------+-----------+                     +--------------------+


@param sound_object_source_id Id of sound object source.
@param enable_hrtf Flag to enable HRTF-based spatialization.
```

<a id="sym-726524"></a>

## vraudio::GraphManager::CreateStereoSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 120 · prototype

```
void vraudio::GraphManager::CreateStereoSource(SourceId stereo_source_id)
```

[Разбор связанной реализации](symbols-0727.md#sym-726512)

Комментарий исходника

```
Creates a new stereo non-spatialized source with given |stereo_source_id|.

Processing graph:

+--------------+
|              |
| StereoSource |
|              |
+-------+------+
|
+-------v------+
|              |
|     Gain     |
|              |
+-------+------+
|
+-------V------+
|              |
| StereoMixer  |
|              |
+--------------+

@param stereo_source_id Id of new stereo source.
```

<a id="sym-726525"></a>

## vraudio::GraphManager::DestroySource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 128 · prototype

```
void vraudio::GraphManager::DestroySource(SourceId source_id)
```

[Разбор связанной реализации](symbols-0727.md#sym-726513)

Комментарий исходника

```
Destroys source with given |source_id|. Note that this call only sets a
flag to indicate that this source can be removed. The actual disconnect
happens from the audio processing thread the next time the processing graph
is triggered.

@param source_id Id of source to be destroyed.
```

<a id="sym-726526"></a>

## vraudio::GraphManager::CreateAmbisonicSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 163 · prototype

```
void vraudio::GraphManager::CreateAmbisonicSource(SourceId ambisonic_source_id,size_t num_channels)
```

[Разбор связанной реализации](symbols-0727.md#sym-726500)

Комментарий исходника

```
Creates a new ambisonic source subgraph with given |ambisonic_source_id|.
Note: Ambisonic source subgraph is only created if the rendering mode is
HRTF.

Processing graph (all the graphs created using http://asciiflow.com/):

+-----------------+
|                 |
+-------+ AmbisonicSource +-------+
|       |                 |       |
|       +-----------------+       |
|                                 |
+----v---+                  +----------v---------+
|        |                  |                    |
|  Gain  |               +--+ MonoFromSoundfield +--+
|        |               |  |                    |  |
+----+---+               |  +--------------------+  |
|                   |                          |
|                   |                          |
+--------v-------+  +--------v---------+         +------v------+
|                |  |                  |         |             |
| Foa/HoaRotator |  | ReflectionsMixer |         | ReverbMixer |
|                |  |                  |         |             |
+--------+-------+  +--------+---------+         +------+------+
|
+--------v-------+
|                |
| AmbisonicMixer |
|                |
+--------+-------+

@param ambisonic_source_id Id of new ambisonic source.
@param num_channels Number of input channels of ambisonic source node.
```

<a id="sym-726527"></a>

## vraudio::GraphManager::CreateSoundObjectSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 204 · prototype

```
void vraudio::GraphManager::CreateSoundObjectSource(SourceId sound_object_source_id,int ambisonic_order,bool enable_hrtf,bool enable_direct_rendering)
```

[Разбор связанной реализации](symbols-0727.md#sym-726501)

Комментарий исходника

```
Creates a new sound object source with given |sound_object_source_id|.

Processing graph:

+-------------------+
|                   |
+-------------+ SoundObjectSource +----------+
|             |                   |          |
|             +---------+---------+          |
|                       |                    |
+----------v-----------+ +---------v---------+ +--------v--------+
|                      | |                   | |                 |
| ReflectionsGainMixer | | DirectAttenuation | | ReverbGainMixer |
|                      | |                   | |                 |
+----------+-----------+ +---------+---------+ +--------+--------+
|
+---------v---------+
HRTF    |                   |    Stereo Panning
+------------+     Occlusion     +----------+
|            |                   |          |
|            +---------+---------+          |
|                      |                    |
+-----------v-----------+ +--------v--------+ +---------v----------+
|                       | |                 | |                    |
| AmbisonicMixingPanner | | NearFieldEffect | | StereoMixingPanner |
|                       | |                 | |                    |
+-----------+-----------+ +--------+--------+ +---------+----------+
|                      |                    |
+-----------v-----------+ +--------v--------+           |
|                       | |                 |           |
|    AmbisonicMixer     | |   StereoMixer   <-----------+
|                       | |                 |
+-----------+-----------+ +-----------------+


@param sound_object_source_id Id of sound object source.
@param ambisonic_order Ambisonic order to encode the sound object source.
@param enable_hrtf Flag to enable HRTF-based rendering.
@param enable_direct_rendering Flag to enable direct source rendering.
```

<a id="sym-726528"></a>

## vraudio::GraphManager::EnableRoomEffects

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 211 · prototype

```
void vraudio::GraphManager::EnableRoomEffects(bool enable)
```

[Разбор связанной реализации](symbols-0727.md#sym-726502)

Комментарий исходника

```
Mutes on/off the room effects mixers.

@param Whether to enable room effects.
```

<a id="sym-726529"></a>

## vraudio::GraphManager::GetAmbisonicBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 220 · prototype

```
const AudioBuffer * vraudio::GraphManager::GetAmbisonicBuffer() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726503)

Комментарий исходника

```
Returns the last processed output audio buffer of the ambisonic mix with
the highest possible ambisonic channel configuration. Note that, this
method will *not* trigger the processing of the audio graph.
|GraphManager::Process| must be called prior to this method call to ensure
that the output buffer is up-to-date.

@return Output audio buffer of the ambisonic mix, or nullptr if no output.
```

<a id="sym-726530"></a>

## vraudio::GraphManager::GetStereoBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 228 · prototype

```
const AudioBuffer * vraudio::GraphManager::GetStereoBuffer() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726504)

Комментарий исходника

```
Returns the last processed output audio buffer of the stereo (binaural)
mix. Note that, this method will *not* trigger the processing of the audio
graph. |GraphManager::Process| must be called prior to this method call to
ensure that the output buffer is up-to-date.

@return Output audio buffer of the stereo mix, or nullptr if no output.
```

<a id="sym-726531"></a>

## vraudio::GraphManager::GetNumMaxAmbisonicChannels

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 233 · prototype

```
size_t vraudio::GraphManager::GetNumMaxAmbisonicChannels() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726505)

Комментарий исходника

```
Returns the maximum allowed number of ambisonic channels.

@return Number of channels based on Ambisonic order in the global config.
```

<a id="sym-726532"></a>

## vraudio::GraphManager::GetRoomEffectsEnabled

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 238 · prototype

```
bool vraudio::GraphManager::GetRoomEffectsEnabled() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726506)

Комментарий исходника

```
Returns whether the room effects graph is enabled.

@return True if room effects are enabled.
```

<a id="sym-726533"></a>

## vraudio::GraphManager::UpdateRoomReflections

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 242 · prototype

```
void vraudio::GraphManager::UpdateRoomReflections()
```

[Разбор связанной реализации](symbols-0727.md#sym-726507)

Комментарий исходника

```
Updates the room reflections with the current properties for room effects
processing.
```

<a id="sym-726534"></a>

## vraudio::GraphManager::UpdateRoomReverb

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 245 · prototype

```
void vraudio::GraphManager::UpdateRoomReverb()
```

[Разбор связанной реализации](symbols-0727.md#sym-726508)

Комментарий исходника

```
Updates the room reverb.
```

<a id="sym-726535"></a>

## vraudio::GraphManager::InitializeAmbisonicRendererGraph

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 275 · prototype

```
void vraudio::GraphManager::InitializeAmbisonicRendererGraph(int ambisonic_order,const std::string & sh_hrir_filename)
```

[Разбор связанной реализации](symbols-0727.md#sym-726517)

Комментарий исходника

```
Initializes the Ambisonic renderer subgraph for the speficied Ambisonic
order and connects it to the |StereoMixerNode|.

Processing graph:

+------------------+
|                  |
|  AmbisonicMixer  |
|                  |
+--------+---------+
|
|
+------------v-------------+
|                          |
| AmbisonicBinauralDecoder |
|                          |
+------------+-------------+
|
|
+-----------v------------+
|                        |
|      StereoMixer       |
|                        |
+------------------------+

@param ambisonic_order Ambisonic order.
@param sh_hrir_filename Filename to load the HRIR data from.
```

<a id="sym-726536"></a>

## vraudio::GraphManager::LookupSourceNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 282 · prototype

```
std::shared_ptr<BufferedSourceNode> vraudio::GraphManager::LookupSourceNode(SourceId source_id)
```

[Разбор связанной реализации](symbols-0727.md#sym-726518)

Комментарий исходника

```
Helper method to lookup a source node with given |source_id|.

@param source_id Source id.
@returns Shared pointer to source node instance, nullptr if not found.
```

<a id="sym-726537"></a>

## vraudio::GraphManager::InitializeReflectionsGraph

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 307 · prototype

```
void vraudio::GraphManager::InitializeReflectionsGraph()
```

[Разбор связанной реализации](symbols-0727.md#sym-726510)

Комментарий исходника

```
Creates an audio subgraph that renders early reflections based on a room
model on a single mix.

Processing graph:

+---------------------------+
|                           |
|    ReflectionsGainMixer   |
|                           |
+-------------+-------------+
|
+----------v----------+
|                     |
|     Reflections     |
|                     |
+----------+----------+
|
+----------v----------+
|                     |
|   AmbisonicMixer    |
|                     |
+----------+----------+
```

<a id="sym-726538"></a>

## vraudio::GraphManager::InitializeReverbGraph

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/graph_manager.h, строка 332 · prototype

```
void vraudio::GraphManager::InitializeReverbGraph()
```

[Разбор связанной реализации](symbols-0727.md#sym-726509)

Комментарий исходника

```
Creates an audio subgraph that renders a reverb from a mono mix of all the
sound objects based on a room model.

Processing graph:

+-----------------+
|                 |
| ReverbGainMixer |
|                 |
+--------+--------+
|
+--------v--------+
|                 |
|     Reverb      |
|                 |
+--------+--------+
|
+--------v--------+
|                 |
|   StereoMixer   |
|                 |
+-----------------+
```

<a id="sym-726539"></a>

## vraudio::HoaRotatorNode::HoaRotatorNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/hoa_rotator_node.cc, строка 25 · function

```
vraudio::HoaRotatorNode::HoaRotatorNode(SourceId source_id,const SystemSettings & system_settings,int ambisonic_order)
```

AST · строки 25–34

```
28 Инициализирует — : system_settings_(system_settings), hoa_rotator_(ambisonic_order), output_buffer_(GetNumPeriphonicComponents(ambisonic_order), system_settings.GetFramesPerBuffer())
32 Вызывает output_buffer_.Clear()
33 Вызывает output_buffer_.set_source_id(source_id)
```

<a id="sym-726540"></a>

## vraudio::HoaRotatorNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/hoa_rotator_node.cc, строка 36 · function

```
const AudioBuffer * vraudio::HoaRotatorNode::AudioProcess(const NodeInput & input)
```

AST · строки 36–67

```
39 Объявляет — const AudioBuffer* input_buffer = input.GetSingleInput();
40 Вызывает DCHECK(input_buffer)
41 Вызывает DCHECK_GT(input_buffer->num_frames(), 0U)
42 Вызывает DCHECK_GE(input_buffer->num_channels(), 4U)
43 Вызывает DCHECK_EQ(input_buffer->source_id(), output_buffer_.source_id())
46 Объявляет — const auto source_parameters = system_settings_.GetSourceParameters(input_buffer->source_id());
48 Если (source_parameters == nullptr)
49   Операция — LOG(WARNING) << "Could not find source parameters"
50   Возвращает nullptr
53 Объявляет — const WorldRotation& source_rotation = source_parameters->object_transform.rotation;
55 Объявляет — const WorldRotation inverse_head_rotation = system_settings_.GetHeadRotation().conjugate();
57 Объявляет — const WorldRotation rotation = inverse_head_rotation * source_rotation;
58 Объявляет — const bool rotation_applied = hoa_rotator_.Process(rotation, *input_buffer, &output_buffer_);
61 Если (!rotation_applied)
62   Возвращает input_buffer
66 Возвращает &output_buffer_
```

<a id="sym-726541"></a>

## vraudio::HoaRotatorNode::HoaRotatorNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/hoa_rotator_node.h, строка 35 · prototype

```
vraudio::HoaRotatorNode::HoaRotatorNode(SourceId source_id,const SystemSettings & system_settings,int ambisonic_order)
```

[Разбор связанной реализации](symbols-0727.md#sym-726539)

<a id="sym-726542"></a>

## vraudio::HoaRotatorNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/hoa_rotator_node.h, строка 41 · prototype

```
const AudioBuffer * vraudio::HoaRotatorNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726540)

Комментарий исходника

```
Implements ProcessingNode. Returns a null pointer if we are in stereo
loudspeaker or stereo pan mode.
```

<a id="sym-726543"></a>

## vraudio::MixerNode::MixerNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mixer_node.cc, строка 23 · function

```
vraudio::MixerNode::MixerNode(const SystemSettings & system_settings,size_t num_channels)
```

AST · строки 23–28

```
24 Инициализирует — : num_channels_(num_channels), mixer_(num_channels_, system_settings.GetFramesPerBuffer())
26 Вызывает DCHECK_NE(num_channels_, 0U)
27 Вызывает EnableProcessOnEmptyInput(true)
```

<a id="sym-726544"></a>

## vraudio::MixerNode::GetOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mixer_node.cc, строка 30 · function

```
const AudioBuffer * vraudio::MixerNode::GetOutputBuffer() const
```

Возвращает результат mixer_.GetOutput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–32

```
31 Возвращает mixer_.GetOutput()
```

<a id="sym-726545"></a>

## vraudio::MixerNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mixer_node.cc, строка 34 · function

```
bool vraudio::MixerNode::CleanUp()
```

AST · строки 34–38

```
35 Вызывает CallCleanUpOnInputNodes()
37 Возвращает false
```

<a id="sym-726546"></a>

## vraudio::MixerNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mixer_node.cc, строка 40 · function

```
const AudioBuffer * vraudio::MixerNode::AudioProcess(const NodeInput & input)
```

AST · строки 40–55

```
43 Вызывает mixer_.Reset()
45 Объявляет — const auto& input_buffers = input.GetInputBuffers();
46 Если (input_buffers.empty())
47   Возвращает nullptr
50 Перебор — for (auto input_buffer : input_buffers)
51   Вызывает DCHECK_EQ(input_buffer->num_channels(), num_channels_)
52   Вызывает mixer_.AddInput(*input_buffer)
54 Возвращает mixer_.GetOutput()
```

<a id="sym-726547"></a>

## vraudio::MixerNode::MixerNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mixer_node.h, строка 32 · prototype

```
vraudio::MixerNode::MixerNode(const SystemSettings & system_settings,size_t num_channels)
```

[Разбор связанной реализации](symbols-0727.md#sym-726543)

<a id="sym-726548"></a>

## vraudio::MixerNode::GetOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mixer_node.h, строка 37 · prototype

```
const AudioBuffer * vraudio::MixerNode::GetOutputBuffer() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726544)

Комментарий исходника

```
Returns the current output buffer of the mixer.

@return Output audio buffer.
```

<a id="sym-726549"></a>

## vraudio::MixerNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mixer_node.h, строка 40 · prototype

```
bool vraudio::MixerNode::CleanUp()
```

[Разбор связанной реализации](symbols-0727.md#sym-726545)

Комментарий исходника

```
Node implementation.
```

<a id="sym-726550"></a>

## vraudio::MixerNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mixer_node.h, строка 44 · prototype

```
const AudioBuffer * vraudio::MixerNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726546)

Комментарий исходника

```
Implements ProcessingNode.
```

<a id="sym-726551"></a>

## vraudio::MonoFromSoundfieldNode::MonoFromSoundfieldNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mono_from_soundfield_node.cc, строка 23 · function

```
vraudio::MonoFromSoundfieldNode::MonoFromSoundfieldNode(SourceId source_id,const SystemSettings & system_settings)
```

AST · строки 23–28

```
25 Инициализирует — : output_buffer_(kNumMonoChannels, system_settings.GetFramesPerBuffer())
26 Вызывает output_buffer_.set_source_id(source_id)
27 Вызывает output_buffer_.Clear()
```

<a id="sym-726552"></a>

## vraudio::MonoFromSoundfieldNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mono_from_soundfield_node.cc, строка 30 · function

```
const AudioBuffer * vraudio::MonoFromSoundfieldNode::AudioProcess(const NodeInput & input)
```

AST · строки 30–43

```
34 Объявляет — const AudioBuffer* input_buffer = input.GetSingleInput();
35 Вызывает DCHECK(input_buffer)
36 Вызывает DCHECK_EQ(input_buffer->source_id(), output_buffer_.source_id())
37 Вызывает DCHECK_NE(input_buffer->num_channels(), 0U)
38 Вызывает DCHECK_EQ(input_buffer->num_frames(), output_buffer_.num_frames())
40 Записывает в output_buffer_[0] значение (*input_buffer)[0]
42 Возвращает &output_buffer_
```

<a id="sym-726553"></a>

## vraudio::MonoFromSoundfieldNode::MonoFromSoundfieldNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mono_from_soundfield_node.h, строка 30 · prototype

```
vraudio::MonoFromSoundfieldNode::MonoFromSoundfieldNode(SourceId source_id,const SystemSettings & system_settings)
```

[Разбор связанной реализации](symbols-0727.md#sym-726551)

<a id="sym-726554"></a>

## vraudio::MonoFromSoundfieldNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/mono_from_soundfield_node.h, строка 35 · prototype

```
const AudioBuffer * vraudio::MonoFromSoundfieldNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726552)

Комментарий исходника

```
Implements |ProcessingNode|.
```

<a id="sym-726555"></a>

## vraudio::NearFieldEffectNode::NearFieldEffectNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/near_field_effect_node.cc, строка 31 · function

```
vraudio::NearFieldEffectNode::NearFieldEffectNode(SourceId source_id,const SystemSettings & system_settings)
```

AST · строки 31–39

```
33 Инициализирует — : pan_gains_({0.0f, 0.0f}), near_field_processor_(system_settings.GetSampleRateHz(), system_settings.GetFramesPerBuffer()), system_settings_(system_settings), output_buffer_(kNumStereoChannels, system_settings.GetFramesPerBuffer())
38 Вызывает output_buffer_.set_source_id(source_id)
```

<a id="sym-726556"></a>

## vraudio::NearFieldEffectNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/near_field_effect_node.cc, строка 41 · function

```
const AudioBuffer * vraudio::NearFieldEffectNode::AudioProcess(const NodeInput & input)
```

AST · строки 41–115

```
44 Объявляет — const AudioBuffer* input_buffer = input.GetSingleInput();
45 Вызывает DCHECK(input_buffer)
46 Вызывает DCHECK_EQ(input_buffer->num_channels(), 1U)
47 Вызывает DCHECK_EQ(input_buffer->source_id(), output_buffer_.source_id())
49 Объявляет — const auto source_parameters = system_settings_.GetSourceParameters(input_buffer->source_id());
51 Если (source_parameters == nullptr)
52   Операция — LOG(WARNING) << "Could not find source parameters"
53   Возвращает nullptr
57 Вызывает DCHECK_EQ(pan_gains_.size(), kNumStereoChannels)
58 Объявляет — const float near_field_gain = source_parameters->near_field_gain;
59 Если (near_field_gain > 0.0f)
60   Объявляет — const auto& listener_position = system_settings_.GetHeadPosition();
61   Объявляет — const auto& listener_rotation = system_settings_.GetHeadRotation();
62   Объявляет — const auto& source_transform = source_parameters->object_transform;
65   Объявляет — WorldPosition relative_direction;
66   Вызывает GetRelativeDirection(listener_position, listener_rotation, source_transform.position, &relative_direction)
68   Объявляет — const auto source_direction = SphericalAngle::FromWorldPosition(relative_direction);
70   Вызывает CalculateStereoPanGains(source_direction, &pan_gains_)
72   Объявляет — const float total_near_field_gain = ComputeNearFieldEffectGain(listener_position, source_transform.position) * near_field_gain / kMaxNearFieldEffectGain;
76   Цикл — for (size_t i = 0; i < pan_gains_.size(); ++i)
77     Обновляет pan_gains_[i] операцией *= с total_near_field_gain
79 Иначе
81   Вызывает std::fill(pan_gains_.begin(), pan_gains_.end(), 0.0f)
84 Объявляет — const float left_current_gain = left_panner_.GetGain();
85 Объявляет — const float right_current_gain = right_panner_.GetGain();
86 Объявляет — const float left_target_gain = pan_gains_[0];
87 Объявляет — const float right_target_gain = pan_gains_[1];
88 Объявляет — const bool is_left_zero_gain = IsGainNearZero(left_current_gain) && IsGainNearZero(left_target_gain);
90 Объявляет — const bool is_right_zero_gain = IsGainNearZero(right_current_gain) && IsGainNearZero(right_target_gain);
93 Если (is_left_zero_gain && is_right_zero_gain)
95   Вызывает left_panner_.Reset(0.0f)
96   Вызывает right_panner_.Reset(0.0f)
98   Возвращает nullptr
101 Объявляет — const auto& input_channel = (*input_buffer)[0];
102 Объявляет — auto* left_output_channel = &output_buffer_[0];
103 Объявляет — auto* right_output_channel = &output_buffer_[1];
107 Вызывает near_field_processor_.Process(input_channel, right_output_channel, source_parameters->enable_hrtf)
109 Вызывает left_panner_.ApplyGain(left_target_gain, *right_output_channel, left_output_channel, /*accumulate_output=*/false)
111 Вызывает right_panner_.ApplyGain(right_target_gain, *right_output_channel, right_output_channel, /*accumulate_output=*/false)
114 Возвращает &output_buffer_
```

<a id="sym-726557"></a>

## vraudio::NearFieldEffectNode::NearFieldEffectNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/near_field_effect_node.h, строка 41 · prototype

```
vraudio::NearFieldEffectNode::NearFieldEffectNode(SourceId source_id,const SystemSettings & system_settings)
```

[Разбор связанной реализации](symbols-0727.md#sym-726555)

Комментарий исходника

```
Constructor.

@param source_id Output buffer source id.
@param system_settings Global system settings.
```

<a id="sym-726558"></a>

## vraudio::NearFieldEffectNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/near_field_effect_node.h, строка 46 · prototype

```
const AudioBuffer * vraudio::NearFieldEffectNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726556)

Комментарий исходника

```
Implements ProcessingNode.
```

<a id="sym-726559"></a>

## vraudio::__anon7f3d238c0111::Interpolate

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/occlusion_node.cc, строка 37 · function

```
float vraudio::__anon7f3d238c0111::Interpolate(float coefficient,float previous_value,float target_value)
```

AST · строки 37–39

```
38 Возвращает target_value + coefficient * (previous_value - target_value)
```

<a id="sym-726560"></a>

## vraudio::OcclusionNode::OcclusionNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/occlusion_node.cc, строка 43 · function

```
vraudio::OcclusionNode::OcclusionNode(SourceId source_id,const SystemSettings & system_settings)
```

AST · строки 43–51

```
45 Инициализирует — : system_settings_(system_settings), low_pass_filter_(0.0f), current_occlusion_(0.0f), output_buffer_(kNumMonoChannels, system_settings.GetFramesPerBuffer())
49 Вызывает output_buffer_.Clear()
50 Вызывает output_buffer_.set_source_id(source_id)
```

<a id="sym-726561"></a>

## vraudio::OcclusionNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/occlusion_node.cc, строка 53 · function

```
const AudioBuffer * vraudio::OcclusionNode::AudioProcess(const NodeInput & input)
```

AST · строки 53–99

```
55 Объявляет — const AudioBuffer* input_buffer = input.GetSingleInput();
56 Вызывает DCHECK(input_buffer)
57 Вызывает DCHECK_EQ(input_buffer->source_id(), output_buffer_.source_id())
59 Объявляет — const auto source_parameters = system_settings_.GetSourceParameters(input_buffer->source_id());
61 Если (source_parameters == nullptr)
62   Операция — LOG(WARNING) << "Could not find source parameters"
63   Возвращает nullptr
66 Объявляет — const WorldPosition& listener_position = system_settings_.GetHeadPosition();
67 Объявляет — const WorldRotation& listener_rotation = system_settings_.GetHeadRotation();
68 Объявляет — const ObjectTransform& source_transform = source_parameters->object_transform;
70 Объявляет — WorldPosition relative_direction;
71 Вызывает GetRelativeDirection(listener_position, listener_rotation, source_transform.position, &relative_direction)
73 Объявляет — const SphericalAngle listener_direction = SphericalAngle::FromWorldPosition(relative_direction);
76 Вызывает GetRelativeDirection(source_transform.position, source_transform.rotation, listener_position, &relative_direction)
78 Объявляет — const SphericalAngle source_direction = SphericalAngle::FromWorldPosition(relative_direction);
82 Объявляет — const float listener_directivity = CalculateDirectivity( source_parameters->listener_directivity_alpha, source_parameters->listener_directivity_order, listener_direction);
85 Объявляет — const float source_directivity = CalculateDirectivity( source_parameters->directivity_alpha, source_parameters->directivity_order, source_direction);
88 Записывает в current_occlusion_ значение Interpolate(kOcclusionSmoothingCoefficient, current_occlusion_, source_parameters->occlusion_intensity)
91 Объявляет — const float filter_coefficient = CalculateOcclusionFilterCoefficient( listener_directivity * source_directivity, current_occlusion_);
93 Вызывает low_pass_filter_.SetCoefficient(filter_coefficient)
94 Если (!low_pass_filter_.Filter((*input_buffer)[0], &output_buffer_[0]))
95   Возвращает input_buffer
98 Возвращает &output_buffer_
```

<a id="sym-726562"></a>

## vraudio::OcclusionNode::OcclusionNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/occlusion_node.h, строка 36 · prototype

```
vraudio::OcclusionNode::OcclusionNode(SourceId source_id,const SystemSettings & system_settings)
```

[Разбор связанной реализации](symbols-0727.md#sym-726560)

Комментарий исходника

```
Constructor.

@param source_id Output buffer source id.
@param system_settings Global system settings.
```

<a id="sym-726563"></a>

## vraudio::OcclusionNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/occlusion_node.h, строка 40 · prototype

```
const AudioBuffer * vraudio::OcclusionNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726561)

Комментарий исходника

```
Implements ProcessingNode.
```

<a id="sym-726564"></a>

## vraudio::ReflectionsNode::ReflectionsNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reflections_node.cc, строка 26 · function

```
vraudio::ReflectionsNode::ReflectionsNode(const SystemSettings & system_settings)
```

AST · строки 26–38

```
27 Инициализирует — : system_settings_(system_settings), reflections_processor_(system_settings_.GetSampleRateHz(), system_settings_.GetFramesPerBuffer()), num_frames_processed_on_empty_input_( system_settings_.GetFramesPerBuffer()), output_buffer_(kNumFirstOrderAmbisonicChannels, system_settings_.GetFramesPerBuffer()), silence_mono_buffer_(kNumMonoChannels, system_settings_.GetFramesPerBuffer())
36 Вызывает silence_mono_buffer_.Clear()
37 Вызывает EnableProcessOnEmptyInput(true)
```

<a id="sym-726565"></a>

## vraudio::ReflectionsNode::Update

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reflections_node.cc, строка 40 · function

```
void vraudio::ReflectionsNode::Update()
```

AST · строки 40–80

```
42 Объявляет — const auto& current_reflection_properties = reflection_properties_;
43 Объявляет — const auto& new_reflection_properties = system_settings_.GetReflectionProperties();
45 Объявляет — const bool room_position_changed = !EqualSafe(std::begin(current_reflection_properties.room_position), std::end(current_reflection_properties.room_position), std::begin(new_reflection_properties.room_position), std::end(new_reflection_properties.room_position));
50 Объявляет — const bool room_rotation_changed = !EqualSafe(std::begin(current_reflection_properties.room_rotation), std::end(current_reflection_properties.room_rotation), std::begin(new_reflection_properties.room_rotation), std::end(new_reflection_properties.room_rotation));
55 Объявляет — const bool room_dimensions_changed = !EqualSafe(std::begin(current_reflection_properties.room_dimensions), std::end(current_reflection_properties.room_dimensions), std::begin(new_reflection_properties.room_dimensions), std::end(new_reflection_properties.room_dimensions));
60 Объявляет — const bool cutoff_frequency_changed = current_reflection_properties.cutoff_frequency != new_reflection_properties.cutoff_frequency;
63 Объявляет — const bool coefficients_changed = !EqualSafe(std::begin(current_reflection_properties.coefficients), std::end(current_reflection_properties.coefficients), std::begin(new_reflection_properties.coefficients), std::end(new_reflection_properties.coefficients));
68 Объявляет — const auto& current_listener_position = listener_position_;
69 Объявляет — const auto& new_listener_position = system_settings_.GetHeadPosition();
70 Объявляет — const bool listener_position_changed = current_listener_position != new_listener_position;
72 Если (room_position_changed || room_rotation_changed || room_dimensions_changed || cutoff_frequency_changed || coefficients_changed || listener_position_changed)
76   Записывает в reflection_properties_ значение new_reflection_properties
77   Записывает в listener_position_ значение new_listener_position
78   Вызывает reflections_processor_.Update(reflection_properties_, listener_position_)
```

<a id="sym-726566"></a>

## vraudio::ReflectionsNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reflections_node.cc, строка 82 · function

```
const AudioBuffer * vraudio::ReflectionsNode::AudioProcess(const NodeInput & input)
```

AST · строки 82–111

```
84 Объявляет — const AudioBuffer* input_buffer = input.GetSingleInput();
85 Объявляет — const size_t num_frames = system_settings_.GetFramesPerBuffer();
86 Если (input_buffer == nullptr)
89   Если (num_frames_processed_on_empty_input_ < reflections_processor_.num_frames_to_process_on_empty_input())
91     Обновляет num_frames_processed_on_empty_input_ операцией += с num_frames
92     Записывает в input_buffer значение &silence_mono_buffer_
93   Иначе
95     Возвращает nullptr
97 Иначе
98   Записывает в num_frames_processed_on_empty_input_ значение 0
99   Вызывает DCHECK_EQ(input_buffer->num_channels(), kNumMonoChannels)
101 Вызывает output_buffer_.Clear()
102 Вызывает reflections_processor_.Process(*input_buffer, &output_buffer_)
105 Объявляет — const WorldRotation inverse_head_rotation = system_settings_.GetHeadRotation().conjugate();
107 Вызывает foa_rotator_.Process(inverse_head_rotation, output_buffer_, &output_buffer_)
110 Возвращает &output_buffer_
```

<a id="sym-726567"></a>

## vraudio::ReflectionsNode::ReflectionsNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reflections_node.h, строка 39 · prototype

```
vraudio::ReflectionsNode::ReflectionsNode(const SystemSettings & system_settings)
```

[Разбор связанной реализации](symbols-0727.md#sym-726564)

Комментарий исходника

```
Initializes |ReflectionsNode| class.

@param system_settings Global system configuration.
```

<a id="sym-726568"></a>

## vraudio::ReflectionsNode::Update

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reflections_node.h, строка 44 · prototype

```
void vraudio::ReflectionsNode::Update()
```

[Разбор связанной реализации](symbols-0727.md#sym-726565)

Комментарий исходника

```
Updates the reflections. Depending on whether to use RT60s for reverb
according to the global system settings, the reflections are calculated
either by the current room properties or the proxy room properties.
```

<a id="sym-726569"></a>

## vraudio::ReflectionsNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reflections_node.h, строка 48 · prototype

```
const AudioBuffer * vraudio::ReflectionsNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726566)

Комментарий исходника

```
Implements ProcessingNode.
```

<a id="sym-726570"></a>

## vraudio::__anonff0077110111::GetSourceGraphConfigFromRenderingMode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 50 · function

```
SourceGraphConfig vraudio::__anonff0077110111::GetSourceGraphConfigFromRenderingMode(RenderingMode rendering_mode)
```

AST · строки 50–68

```
52 Выбор ветви — switch (rendering_mode)
53   Ветка RenderingMode::kStereoPanning
54     Возвращает StereoPanningConfig()
55   Ветка RenderingMode::kBinauralLowQuality
56     Возвращает BinauralLowQualityConfig()
57   Ветка RenderingMode::kBinauralMediumQuality
58     Возвращает BinauralMediumQualityConfig()
59   Ветка RenderingMode::kBinauralHighQuality
60     Возвращает BinauralHighQualityConfig()
61   Ветка RenderingMode::kRoomEffectsOnly
62     Возвращает RoomEffectsOnlyConfig()
63   Ветка default
64     Операция — LOG(FATAL) << "Unknown rendering mode"
65     Выходит из ближайшего цикла или switch — break;
67 Возвращает BinauralHighQualityConfig()
```

<a id="sym-726571"></a>

## vraudio::ResonanceAudioApiImpl::ResonanceAudioApiImpl

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 72 · function

```
vraudio::ResonanceAudioApiImpl::ResonanceAudioApiImpl(size_t num_channels,size_t frames_per_buffer,int sample_rate_hz)
```

AST · строки 72–96

```
75 Инициализирует — : system_settings_(num_channels, frames_per_buffer, sample_rate_hz), task_queue_(kMaxNumTasksOnTaskQueue), source_id_counter_(0)
78 Если (num_channels != kNumStereoChannels)
79   Операция — LOG(FATAL) << "Only stereo output is supported"
80   Завершает вызов без значения
83 Если (frames_per_buffer > kMaxSupportedNumFrames)
84   Операция — LOG(FATAL) << "Only frame lengths up to " << kMaxSupportedNumFrames << " are supported."
86   Завершает вызов без значения
90 Если (frames_per_buffer < FftManager::kMinFftSize)
91   Операция — LOG(FATAL) << "The minimum number of frames per buffer is " << FftManager::kMinFftSize << " samples"
93   Завершает вызов без значения
95 Вызывает graph_manager_.reset(new GraphManager(system_settings_))
```

<a id="sym-726572"></a>

## vraudio::ResonanceAudioApiImpl::~ResonanceAudioApiImpl

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 98 · function

```
vraudio::ResonanceAudioApiImpl::~ResonanceAudioApiImpl()
```

Передаёт управление task_queue_.Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает task_queue_.Execute()
```

<a id="sym-726573"></a>

## vraudio::ResonanceAudioApiImpl::FillInterleavedOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 103 · function

```
bool vraudio::ResonanceAudioApiImpl::FillInterleavedOutputBuffer(size_t num_channels,size_t num_frames,float * buffer_ptr)
```

AST · строки 103–108

```
106 Вызывает DCHECK(buffer_ptr)
107 Возвращает FillOutputBuffer<float*>(num_channels, num_frames, buffer_ptr)
```

<a id="sym-726574"></a>

## vraudio::ResonanceAudioApiImpl::FillInterleavedOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 110 · function

```
bool vraudio::ResonanceAudioApiImpl::FillInterleavedOutputBuffer(size_t num_channels,size_t num_frames,int16 * buffer_ptr)
```

AST · строки 110–115

```
113 Вызывает DCHECK(buffer_ptr)
114 Возвращает FillOutputBuffer<int16*>(num_channels, num_frames, buffer_ptr)
```

<a id="sym-726575"></a>

## vraudio::ResonanceAudioApiImpl::FillPlanarOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 117 · function

```
bool vraudio::ResonanceAudioApiImpl::FillPlanarOutputBuffer(size_t num_channels,size_t num_frames,float * const * buffer_ptr)
```

AST · строки 117–122

```
120 Вызывает DCHECK(buffer_ptr)
121 Возвращает FillOutputBuffer<float* const*>(num_channels, num_frames, buffer_ptr)
```

<a id="sym-726576"></a>

## vraudio::ResonanceAudioApiImpl::FillPlanarOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 124 · function

```
bool vraudio::ResonanceAudioApiImpl::FillPlanarOutputBuffer(size_t num_channels,size_t num_frames,int16 * const * buffer_ptr)
```

AST · строки 124–129

```
127 Вызывает DCHECK(buffer_ptr)
128 Возвращает FillOutputBuffer<int16* const*>(num_channels, num_frames, buffer_ptr)
```

<a id="sym-726577"></a>

## vraudio::ResonanceAudioApiImpl::SetHeadPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 131 · function

```
void vraudio::ResonanceAudioApiImpl::SetHeadPosition(float x,float y,float z)
```

AST · строки 131–137

```
132 Объявляет — auto task = [this, x, y, z]() { const WorldPosition head_position(x, y, z); system_settings_.SetHeadPosition(head_position); };
136 Вызывает task_queue_.Post(task)
```

<a id="sym-726578"></a>

## vraudio::ResonanceAudioApiImpl::SetHeadPosition::__anonff0077110202

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 132 · function

```
vraudio::ResonanceAudioApiImpl::SetHeadPosition::__anonff0077110202()
```

Лямбда AST · строки 132–135

```
132 Захват лямбды — [this, x, y, z]
133 Объявляет — const WorldPosition head_position(x, y, z);
134 Вызывает system_settings_.SetHeadPosition(head_position)
```

<a id="sym-726579"></a>

## vraudio::ResonanceAudioApiImpl::SetHeadRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 139 · function

```
void vraudio::ResonanceAudioApiImpl::SetHeadRotation(float x,float y,float z,float w)
```

AST · строки 139–146

```
141 Объявляет — auto task = [this, w, x, y, z]() { const WorldRotation head_rotation(w, x, y, z); system_settings_.SetHeadRotation(head_rotation); };
145 Вызывает task_queue_.Post(task)
```

<a id="sym-726580"></a>

## vraudio::ResonanceAudioApiImpl::SetHeadRotation::__anonff0077110302

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 141 · function

```
vraudio::ResonanceAudioApiImpl::SetHeadRotation::__anonff0077110302()
```

Лямбда AST · строки 141–144

```
141 Захват лямбды — [this, w, x, y, z]
142 Объявляет — const WorldRotation head_rotation(w, x, y, z);
143 Вызывает system_settings_.SetHeadRotation(head_rotation)
```

<a id="sym-726581"></a>

## vraudio::ResonanceAudioApiImpl::SetPrimaryVolume

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 148 · function

```
void vraudio::ResonanceAudioApiImpl::SetPrimaryVolume(float volume)
```

AST · строки 148–151

```
149 Объявляет — auto task = [this, volume]() { system_settings_.SetPrimaryGain(volume); };
150 Вызывает task_queue_.Post(task)
```

<a id="sym-726582"></a>

## vraudio::ResonanceAudioApiImpl::SetPrimaryVolume::__anonff0077110402

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 149 · function

```
vraudio::ResonanceAudioApiImpl::SetPrimaryVolume::__anonff0077110402()
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [this, volume]
149 Вызывает system_settings_.SetPrimaryGain(volume)
```

<a id="sym-726583"></a>

## vraudio::ResonanceAudioApiImpl::CreateAmbisonicSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 153 · function

```
int vraudio::ResonanceAudioApiImpl::CreateAmbisonicSource(size_t num_channels)
```

AST · строки 153–186

```
154 Если (num_channels < kNumFirstOrderAmbisonicChannels || !IsValidAmbisonicOrder(num_channels))
157   Операция — LOG(ERROR) << "Invalid number of channels for the ambisonic source: " << num_channels
159   Возвращает kInvalidSourceId
162 Объявляет — const int ambisonic_source_id = source_id_counter_.fetch_add(1);
164 Объявляет — const size_t num_valid_channels = std::min(num_channels, graph_manager_->GetNumMaxAmbisonicChannels());
166 Если (num_valid_channels < num_channels)
167   Операция — LOG(WARNING) << "Number of ambisonic channels will be diminished to " << num_valid_channels
171 Объявляет — auto task = [this, ambisonic_source_id, num_valid_channels]() { graph_manager_->CreateAmbisonicSource(ambisonic_source_id, num_valid_channels); system_settings_.GetSourceParametersManager()->Register( ambisonic_source_id); // Overwrite default source parameters for ambisonic source. auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( ambisonic_source_id); source_parameters->room_effects_gain = 0.0f; source_parameters->distance_rolloff_model = DistanceRolloffModel::kNone; source_parameters->distance_attenuation = 1.0f; };
184 Вызывает task_queue_.Post(task)
185 Возвращает ambisonic_source_id
```

<a id="sym-726584"></a>

## vraudio::ResonanceAudioApiImpl::CreateAmbisonicSource::__anonff0077110502

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 171 · function

```
vraudio::ResonanceAudioApiImpl::CreateAmbisonicSource::__anonff0077110502()
```

Лямбда AST · строки 171–183

```
171 Захват лямбды — [this, ambisonic_source_id, num_valid_channels]
172 Вызывает graph_manager_->CreateAmbisonicSource(ambisonic_source_id, num_valid_channels)
174 Вызывает system_settings_.GetSourceParametersManager()->Register( ambisonic_source_id)
177 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( ambisonic_source_id);
180 Записывает в source_parameters->room_effects_gain значение 0.0f
181 Записывает в source_parameters->distance_rolloff_model значение DistanceRolloffModel::kNone
182 Записывает в source_parameters->distance_attenuation значение 1.0f
```

<a id="sym-726585"></a>

## vraudio::ResonanceAudioApiImpl::CreateStereoSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 188 · function

```
int vraudio::ResonanceAudioApiImpl::CreateStereoSource(size_t num_channels)
```

AST · строки 188–205

```
189 Если (num_channels > kNumStereoChannels)
190   Операция — LOG(ERROR) << "Unsupported number of input channels"
191   Возвращает kInvalidSourceId
193 Объявляет — const int stereo_source_id = source_id_counter_.fetch_add(1);
195 Объявляет — auto task = [this, stereo_source_id]() { graph_manager_->CreateStereoSource(stereo_source_id); system_settings_.GetSourceParametersManager()->Register(stereo_source_id); auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( stereo_source_id); source_parameters->enable_hrtf = false; };
203 Вызывает task_queue_.Post(task)
204 Возвращает stereo_source_id
```

<a id="sym-726586"></a>

## vraudio::ResonanceAudioApiImpl::CreateStereoSource::__anonff0077110602

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 195 · function

```
vraudio::ResonanceAudioApiImpl::CreateStereoSource::__anonff0077110602()
```

Лямбда AST · строки 195–202

```
195 Захват лямбды — [this, stereo_source_id]
196 Вызывает graph_manager_->CreateStereoSource(stereo_source_id)
197 Вызывает system_settings_.GetSourceParametersManager()->Register(stereo_source_id)
198 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( stereo_source_id);
201 Записывает в source_parameters->enable_hrtf значение false
```

<a id="sym-726587"></a>

## vraudio::ResonanceAudioApiImpl::CreateSoundObjectSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 207 · function

```
int vraudio::ResonanceAudioApiImpl::CreateSoundObjectSource(RenderingMode rendering_mode)
```

AST · строки 207–225

```
209 Объявляет — const int sound_object_source_id = source_id_counter_.fetch_add(1);
211 Объявляет — const auto config = GetSourceGraphConfigFromRenderingMode(rendering_mode);
212 Объявляет — auto task = [this, sound_object_source_id, config]() { graph_manager_->CreateSoundObjectSource( sound_object_source_id, config.ambisonic_order, config.enable_hrtf, config.enable_direct_rendering); system_settings_.GetSourceParametersManager()->Register( sound_object_source_id); auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id); source_parameters->enable_hrtf = config.enable_hrtf; };
223 Вызывает task_queue_.Post(task)
224 Возвращает sound_object_source_id
```

<a id="sym-726588"></a>

## vraudio::ResonanceAudioApiImpl::CreateSoundObjectSource::__anonff0077110702

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 212 · function

```
vraudio::ResonanceAudioApiImpl::CreateSoundObjectSource::__anonff0077110702()
```

Лямбда AST · строки 212–222

```
212 Захват лямбды — [this, sound_object_source_id, config]
213 Вызывает graph_manager_->CreateSoundObjectSource( sound_object_source_id, config.ambisonic_order, config.enable_hrtf, config.enable_direct_rendering)
216 Вызывает system_settings_.GetSourceParametersManager()->Register( sound_object_source_id)
218 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id);
221 Записывает в source_parameters->enable_hrtf значение config.enable_hrtf
```

<a id="sym-726589"></a>

## vraudio::ResonanceAudioApiImpl::DestroySource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 227 · function

```
void vraudio::ResonanceAudioApiImpl::DestroySource(SourceId source_id)
```

AST · строки 227–233

```
228 Объявляет — auto task = [this, source_id]() { graph_manager_->DestroySource(source_id); system_settings_.GetSourceParametersManager()->Unregister(source_id); };
232 Вызывает task_queue_.Post(task)
```

<a id="sym-726590"></a>

## vraudio::ResonanceAudioApiImpl::DestroySource::__anonff0077110802

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 228 · function

```
vraudio::ResonanceAudioApiImpl::DestroySource::__anonff0077110802()
```

Лямбда AST · строки 228–231

```
228 Захват лямбды — [this, source_id]
229 Вызывает graph_manager_->DestroySource(source_id)
230 Вызывает system_settings_.GetSourceParametersManager()->Unregister(source_id)
```

<a id="sym-726591"></a>

## vraudio::ResonanceAudioApiImpl::SetInterleavedBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 235 · function

```
void vraudio::ResonanceAudioApiImpl::SetInterleavedBuffer(SourceId source_id,const float * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

AST · строки 235–241

```
239 Вызывает SetSourceBuffer<const float*>(source_id, audio_buffer_ptr, num_channels, num_frames)
```

<a id="sym-726592"></a>

## vraudio::ResonanceAudioApiImpl::SetInterleavedBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 243 · function

```
void vraudio::ResonanceAudioApiImpl::SetInterleavedBuffer(SourceId source_id,const int16 * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

AST · строки 243–249

```
247 Вызывает SetSourceBuffer<const int16*>(source_id, audio_buffer_ptr, num_channels, num_frames)
```

<a id="sym-726593"></a>

## vraudio::ResonanceAudioApiImpl::SetPlanarBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 251 · function

```
void vraudio::ResonanceAudioApiImpl::SetPlanarBuffer(SourceId source_id,const float * const * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

AST · строки 251–256

```
254 Вызывает SetSourceBuffer<const float* const*>(source_id, audio_buffer_ptr, num_channels, num_frames)
```

<a id="sym-726594"></a>

## vraudio::ResonanceAudioApiImpl::SetPlanarBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 258 · function

```
void vraudio::ResonanceAudioApiImpl::SetPlanarBuffer(SourceId source_id,const int16 * const * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

AST · строки 258–263

```
261 Вызывает SetSourceBuffer<const int16* const*>(source_id, audio_buffer_ptr, num_channels, num_frames)
```

<a id="sym-726595"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceDistanceAttenuation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 265 · function

```
void vraudio::ResonanceAudioApiImpl::SetSourceDistanceAttenuation(SourceId source_id,float distance_attenuation)
```

AST · строки 265–282

```
267 Объявляет — auto task = [this, source_id, distance_attenuation]() { auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id); if (source_parameters != nullptr) { const auto& rolloff_model = source_parameters->distance_rolloff_model; DCHECK_EQ(rolloff_model, DistanceRolloffModel::kNone); if (rolloff_model != DistanceRolloffModel::kNone) { LOG(WARNING) << "Implicit distance rolloff model is set. The value " "will be overwritten."; } source_parameters->distance_attenuation = distance_attenuation; } };
281 Вызывает task_queue_.Post(task)
```

<a id="sym-726596"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceDistanceAttenuation::__anonff0077110902

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 267 · function

```
vraudio::ResonanceAudioApiImpl::SetSourceDistanceAttenuation::__anonff0077110902()
```

Лямбда AST · строки 267–280

```
267 Захват лямбды — [this, source_id, distance_attenuation]
268 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id);
271 Если (source_parameters != nullptr)
272   Объявляет — const auto& rolloff_model = source_parameters->distance_rolloff_model;
273   Вызывает DCHECK_EQ(rolloff_model, DistanceRolloffModel::kNone)
274   Если (rolloff_model != DistanceRolloffModel::kNone)
275     Операция — LOG(WARNING) << "Implicit distance rolloff model is set. The value " "will be overwritten."
278   Записывает в source_parameters->distance_attenuation значение distance_attenuation
```

<a id="sym-726597"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceDistanceModel

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 284 · function

```
void vraudio::ResonanceAudioApiImpl::SetSourceDistanceModel(SourceId source_id,DistanceRolloffModel rolloff,float min_distance,float max_distance)
```

AST · строки 284–303

```
288 Если (max_distance < min_distance && rolloff != DistanceRolloffModel::kNone)
289   Операция — LOG(WARNING) << "max_distance must be larger than min_distance"
290   Завершает вызов без значения
292 Объявляет — auto task = [this, source_id, rolloff, min_distance, max_distance]() { auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id); if (source_parameters != nullptr) { source_parameters->distance_rolloff_model = rolloff; source_parameters->minimum_distance = min_distance; source_parameters->maximum_distance = max_distance; } };
302 Вызывает task_queue_.Post(task)
```

<a id="sym-726598"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceDistanceModel::__anonff0077110a02

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 292 · function

```
vraudio::ResonanceAudioApiImpl::SetSourceDistanceModel::__anonff0077110a02()
```

Лямбда AST · строки 292–301

```
292 Захват лямбды — [this, source_id, rolloff, min_distance, max_distance]
293 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id);
296 Если (source_parameters != nullptr)
297   Записывает в source_parameters->distance_rolloff_model значение rolloff
298   Записывает в source_parameters->minimum_distance значение min_distance
299   Записывает в source_parameters->maximum_distance значение max_distance
```

<a id="sym-726599"></a>

## vraudio::ResonanceAudioApiImpl::SetSourcePosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 305 · function

```
void vraudio::ResonanceAudioApiImpl::SetSourcePosition(SourceId source_id,float x,float y,float z)
```

AST · строки 305–317

```
307 Объявляет — const WorldPosition position(x, y, z);
308 Объявляет — auto task = [this, source_id, position]() { auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id); if (source_parameters != nullptr) { source_parameters->object_transform.position = position; } };
316 Вызывает task_queue_.Post(task)
```

<a id="sym-726600"></a>

## vraudio::ResonanceAudioApiImpl::SetSourcePosition::__anonff0077110b02

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 308 · function

```
vraudio::ResonanceAudioApiImpl::SetSourcePosition::__anonff0077110b02()
```

Лямбда AST · строки 308–315

```
308 Захват лямбды — [this, source_id, position]
309 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id);
312 Если (source_parameters != nullptr)
313   Записывает в source_parameters->object_transform.position значение position
```

<a id="sym-726601"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceRoomEffectsGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 319 · function

```
void vraudio::ResonanceAudioApiImpl::SetSourceRoomEffectsGain(SourceId source_id,float room_effects_gain)
```

AST · строки 319–330

```
321 Объявляет — auto task = [this, source_id, room_effects_gain]() { auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id); if (source_parameters != nullptr) { source_parameters->room_effects_gain = room_effects_gain; } };
329 Вызывает task_queue_.Post(task)
```

<a id="sym-726602"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceRoomEffectsGain::__anonff0077110c02

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 321 · function

```
vraudio::ResonanceAudioApiImpl::SetSourceRoomEffectsGain::__anonff0077110c02()
```

Лямбда AST · строки 321–328

```
321 Захват лямбды — [this, source_id, room_effects_gain]
322 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id);
325 Если (source_parameters != nullptr)
326   Записывает в source_parameters->room_effects_gain значение room_effects_gain
```

<a id="sym-726603"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 332 · function

```
void vraudio::ResonanceAudioApiImpl::SetSourceRotation(SourceId source_id,float x,float y,float z,float w)
```

AST · строки 332–344

```
334 Объявляет — const WorldRotation rotation(w, x, y, z);
335 Объявляет — auto task = [this, source_id, rotation]() { auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id); if (source_parameters != nullptr) { source_parameters->object_transform.rotation = rotation; } };
343 Вызывает task_queue_.Post(task)
```

<a id="sym-726604"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceRotation::__anonff0077110d02

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 335 · function

```
vraudio::ResonanceAudioApiImpl::SetSourceRotation::__anonff0077110d02()
```

Лямбда AST · строки 335–342

```
335 Захват лямбды — [this, source_id, rotation]
336 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id);
339 Если (source_parameters != nullptr)
340   Записывает в source_parameters->object_transform.rotation значение rotation
```

<a id="sym-726605"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceVolume

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 346 · function

```
void vraudio::ResonanceAudioApiImpl::SetSourceVolume(SourceId source_id,float volume)
```

AST · строки 346–356

```
347 Объявляет — auto task = [this, source_id, volume]() { auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id); if (source_parameters != nullptr) { source_parameters->gain = volume; } };
355 Вызывает task_queue_.Post(task)
```

<a id="sym-726606"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceVolume::__anonff0077110e02

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 347 · function

```
vraudio::ResonanceAudioApiImpl::SetSourceVolume::__anonff0077110e02()
```

Лямбда AST · строки 347–354

```
347 Захват лямбды — [this, source_id, volume]
348 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( source_id);
351 Если (source_parameters != nullptr)
352   Записывает в source_parameters->gain значение volume
```

<a id="sym-726607"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectDirectivity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 358 · function

```
void vraudio::ResonanceAudioApiImpl::SetSoundObjectDirectivity(SourceId sound_object_source_id,float alpha,float order)
```

AST · строки 358–370

```
360 Объявляет — auto task = [this, sound_object_source_id, alpha, order]() { auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id); if (source_parameters != nullptr) { source_parameters->directivity_alpha = alpha; source_parameters->directivity_order = order; } };
369 Вызывает task_queue_.Post(task)
```

<a id="sym-726608"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectDirectivity::__anonff0077110f02

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 360 · function

```
vraudio::ResonanceAudioApiImpl::SetSoundObjectDirectivity::__anonff0077110f02()
```

Лямбда AST · строки 360–368

```
360 Захват лямбды — [this, sound_object_source_id, alpha, order]
361 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id);
364 Если (source_parameters != nullptr)
365   Записывает в source_parameters->directivity_alpha значение alpha
366   Записывает в source_parameters->directivity_order значение order
```

<a id="sym-726609"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectListenerDirectivity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 372 · function

```
void vraudio::ResonanceAudioApiImpl::SetSoundObjectListenerDirectivity(SourceId sound_object_source_id,float alpha,float order)
```

AST · строки 372–384

```
374 Объявляет — auto task = [this, sound_object_source_id, alpha, order]() { auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id); if (source_parameters != nullptr) { source_parameters->listener_directivity_alpha = alpha; source_parameters->listener_directivity_order = order; } };
383 Вызывает task_queue_.Post(task)
```

<a id="sym-726610"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectListenerDirectivity::__anonff0077111002

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 374 · function

```
vraudio::ResonanceAudioApiImpl::SetSoundObjectListenerDirectivity::__anonff0077111002()
```

Лямбда AST · строки 374–382

```
374 Захват лямбды — [this, sound_object_source_id, alpha, order]
375 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id);
378 Если (source_parameters != nullptr)
379   Записывает в source_parameters->listener_directivity_alpha значение alpha
380   Записывает в source_parameters->listener_directivity_order значение order
```

<a id="sym-726611"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectNearFieldEffectGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 386 · function

```
void vraudio::ResonanceAudioApiImpl::SetSoundObjectNearFieldEffectGain(SourceId sound_object_source_id,float gain)
```

AST · строки 386–397

```
388 Объявляет — auto task = [this, sound_object_source_id, gain]() { auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id); if (source_parameters != nullptr) { source_parameters->near_field_gain = gain; } };
396 Вызывает task_queue_.Post(task)
```

<a id="sym-726612"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectNearFieldEffectGain::__anonff0077111102

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 388 · function

```
vraudio::ResonanceAudioApiImpl::SetSoundObjectNearFieldEffectGain::__anonff0077111102()
```

Лямбда AST · строки 388–395

```
388 Захват лямбды — [this, sound_object_source_id, gain]
389 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id);
392 Если (source_parameters != nullptr)
393   Записывает в source_parameters->near_field_gain значение gain
```

<a id="sym-726613"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectOcclusionIntensity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 399 · function

```
void vraudio::ResonanceAudioApiImpl::SetSoundObjectOcclusionIntensity(SourceId sound_object_source_id,float intensity)
```

AST · строки 399–410

```
401 Объявляет — auto task = [this, sound_object_source_id, intensity]() { auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id); if (source_parameters != nullptr) { source_parameters->occlusion_intensity = intensity; } };
409 Вызывает task_queue_.Post(task)
```

<a id="sym-726614"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectOcclusionIntensity::__anonff0077111202

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 401 · function

```
vraudio::ResonanceAudioApiImpl::SetSoundObjectOcclusionIntensity::__anonff0077111202()
```

Лямбда AST · строки 401–408

```
401 Захват лямбды — [this, sound_object_source_id, intensity]
402 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id);
405 Если (source_parameters != nullptr)
406   Записывает в source_parameters->occlusion_intensity значение intensity
```

<a id="sym-726615"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectSpread

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 412 · function

```
void vraudio::ResonanceAudioApiImpl::SetSoundObjectSpread(SourceId sound_object_source_id,float spread_deg)
```

AST · строки 412–423

```
414 Объявляет — auto task = [this, sound_object_source_id, spread_deg]() { auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id); if (source_parameters != nullptr) { source_parameters->spread_deg = spread_deg; } };
422 Вызывает task_queue_.Post(task)
```

<a id="sym-726616"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectSpread::__anonff0077111302

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 414 · function

```
vraudio::ResonanceAudioApiImpl::SetSoundObjectSpread::__anonff0077111302()
```

Лямбда AST · строки 414–421

```
414 Захват лямбды — [this, sound_object_source_id, spread_deg]
415 Объявляет — auto source_parameters = system_settings_.GetSourceParametersManager()->GetMutableParameters( sound_object_source_id);
418 Если (source_parameters != nullptr)
419   Записывает в source_parameters->spread_deg значение spread_deg
```

<a id="sym-726617"></a>

## vraudio::ResonanceAudioApiImpl::EnableRoomEffects

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 425 · function

```
void vraudio::ResonanceAudioApiImpl::EnableRoomEffects(bool enable)
```

AST · строки 425–428

```
426 Объявляет — auto task = [this, enable]() { graph_manager_->EnableRoomEffects(enable); };
427 Вызывает task_queue_.Post(task)
```

<a id="sym-726618"></a>

## vraudio::ResonanceAudioApiImpl::EnableRoomEffects::__anonff0077111402

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 426 · function

```
vraudio::ResonanceAudioApiImpl::EnableRoomEffects::__anonff0077111402()
```

Лямбда AST · строки 426–426

```
426 Захват лямбды — [this, enable]
426 Вызывает graph_manager_->EnableRoomEffects(enable)
```

<a id="sym-726619"></a>

## vraudio::ResonanceAudioApiImpl::SetReflectionProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 430 · function

```
void vraudio::ResonanceAudioApiImpl::SetReflectionProperties(const ReflectionProperties & reflection_properties)
```

AST · строки 430–436

```
432 Объявляет — auto task = [this, reflection_properties]() { system_settings_.SetReflectionProperties(reflection_properties); };
435 Вызывает task_queue_.Post(task)
```

<a id="sym-726620"></a>

## vraudio::ResonanceAudioApiImpl::SetReflectionProperties::__anonff0077111502

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 432 · function

```
vraudio::ResonanceAudioApiImpl::SetReflectionProperties::__anonff0077111502()
```

Лямбда AST · строки 432–434

```
432 Захват лямбды — [this, reflection_properties]
433 Вызывает system_settings_.SetReflectionProperties(reflection_properties)
```

<a id="sym-726621"></a>

## vraudio::ResonanceAudioApiImpl::SetReverbProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 438 · function

```
void vraudio::ResonanceAudioApiImpl::SetReverbProperties(const ReverbProperties & reverb_properties)
```

AST · строки 438–444

```
440 Объявляет — auto task = [this, reverb_properties]() { system_settings_.SetReverbProperties(reverb_properties); };
443 Вызывает task_queue_.Post(task)
```

<a id="sym-726622"></a>

## vraudio::ResonanceAudioApiImpl::SetReverbProperties::__anonff0077111602

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 440 · function

```
vraudio::ResonanceAudioApiImpl::SetReverbProperties::__anonff0077111602()
```

Лямбда AST · строки 440–442

```
440 Захват лямбды — [this, reverb_properties]
441 Вызывает system_settings_.SetReverbProperties(reverb_properties)
```

<a id="sym-726623"></a>

## vraudio::ResonanceAudioApiImpl::GetAmbisonicOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 446 · function

```
const AudioBuffer * vraudio::ResonanceAudioApiImpl::GetAmbisonicOutputBuffer() const
```

Возвращает результат graph_manager_->GetAmbisonicBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–448

```
447 Возвращает graph_manager_->GetAmbisonicBuffer()
```

<a id="sym-726624"></a>

## vraudio::ResonanceAudioApiImpl::GetStereoOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 450 · function

```
const AudioBuffer * vraudio::ResonanceAudioApiImpl::GetStereoOutputBuffer() const
```

Возвращает результат graph_manager_->GetStereoBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–452

```
451 Возвращает graph_manager_->GetStereoBuffer()
```

<a id="sym-726625"></a>

## vraudio::ResonanceAudioApiImpl::ProcessNextBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 454 · function

```
void vraudio::ResonanceAudioApiImpl::ProcessNextBuffer()
```

AST · строки 454–483

```
455 Ветка препроцессора — #if defined(ENABLE_TRACING) && !ION_PRODUCTION
457   Объявляет — auto task = []() { ENABLE_TRACING_ON_CURRENT_THREAD("AudioThread"); };
458   Вызывает task_queue_.Post(task)
462 Вызывает task_queue_.Execute()
465 Если (graph_manager_->GetRoomEffectsEnabled())
466   Вызывает graph_manager_->UpdateRoomReflections()
467   Вызывает graph_manager_->UpdateRoomReverb()
470 Объявляет — const auto process = [this](SourceParameters* parameters) { const float primary_gain = system_settings_.GetPrimaryGain(); const auto& listener_position = system_settings_.GetHeadPosition(); const auto& reflection_properties = system_settings_.GetReflectionProperties(); const auto& reverb_properties = system_settings_.GetReverbProperties(); UpdateAttenuationParameters(primary_gain, reflection_properties.gain, reverb_properties.gain, listener_position, parameters); };
480 Вызывает system_settings_.GetSourceParametersManager()->ProcessAllParameters(process)
482 Вызывает graph_manager_->Process()
```

<a id="sym-726626"></a>

## vraudio::ResonanceAudioApiImpl::ProcessNextBuffer::__anonff0077111702

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 457 · function

```
vraudio::ResonanceAudioApiImpl::ProcessNextBuffer::__anonff0077111702()
```

Лямбда AST · строки 457–457

```
457 Захват лямбды — []
457 Вызывает ENABLE_TRACING_ON_CURRENT_THREAD("AudioThread")
```

<a id="sym-726627"></a>

## vraudio::ResonanceAudioApiImpl::ProcessNextBuffer::__anonff0077111802

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 470 · function

```
vraudio::ResonanceAudioApiImpl::ProcessNextBuffer::__anonff0077111802(SourceParameters* parameters)
```

Лямбда AST · строки 470–479

```
470 Захват лямбды — [this]
471 Объявляет — const float primary_gain = system_settings_.GetPrimaryGain();
472 Объявляет — const auto& listener_position = system_settings_.GetHeadPosition();
473 Объявляет — const auto& reflection_properties = system_settings_.GetReflectionProperties();
475 Объявляет — const auto& reverb_properties = system_settings_.GetReverbProperties();
476 Вызывает UpdateAttenuationParameters(primary_gain, reflection_properties.gain, reverb_properties.gain, listener_position, parameters)
```

<a id="sym-726628"></a>

## vraudio::ResonanceAudioApiImpl::SetStereoSpeakerMode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 485 · function

```
void vraudio::ResonanceAudioApiImpl::SetStereoSpeakerMode(bool enabled)
```

AST · строки 485–490

```
486 Объявляет — auto task = [this, enabled]() { system_settings_.SetStereoSpeakerMode(enabled); };
489 Вызывает task_queue_.Post(task)
```

<a id="sym-726629"></a>

## vraudio::ResonanceAudioApiImpl::SetStereoSpeakerMode::__anonff0077111902

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 486 · function

```
vraudio::ResonanceAudioApiImpl::SetStereoSpeakerMode::__anonff0077111902()
```

Лямбда AST · строки 486–488

```
486 Захват лямбды — [this, enabled]
487 Вызывает system_settings_.SetStereoSpeakerMode(enabled)
```

<a id="sym-726630"></a>

## vraudio::ResonanceAudioApiImpl::FillOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 493 · function

```
bool vraudio::ResonanceAudioApiImpl::FillOutputBuffer(size_t num_channels,size_t num_frames,OutputType buffer_ptr)
```

AST · строки 493–526

```
498 Если (buffer_ptr == nullptr)
499   Операция — LOG(WARNING) << kBadInputPointerMessage
500   Возвращает false
502 Если (num_channels != kNumStereoChannels)
503   Операция — LOG(WARNING) << "Output buffer must be stereo"
504   Возвращает false
506 Объявляет — const size_t num_input_samples = num_frames * num_channels;
507 Объявляет — const size_t num_expected_output_samples = system_settings_.GetFramesPerBuffer() * system_settings_.GetNumChannels();
509 Если (num_input_samples != num_expected_output_samples)
510   Операция — LOG(WARNING) << "Output buffer size must be " << num_expected_output_samples << " samples"
512   Возвращает false
516 Вызывает ProcessNextBuffer()
517 Объявляет — const AudioBuffer* output_buffer = GetStereoOutputBuffer();
518 Если (output_buffer == nullptr)
521   Возвращает false
524 Вызывает FillExternalBuffer(*output_buffer, buffer_ptr, num_frames, num_channels)
525 Возвращает true
```

<a id="sym-726631"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.cc, строка 529 · function

```
void vraudio::ResonanceAudioApiImpl::SetSourceBuffer(SourceId source_id,SampleType audio_buffer_ptr,size_t num_input_channels,size_t num_frames)
```

AST · строки 529–580

```
534 Вызывает task_queue_.Execute()
536 Если (audio_buffer_ptr == nullptr)
537   Операция — LOG(WARNING) << kBadInputPointerMessage
538   Завершает вызов без значения
540 Если (num_frames != system_settings_.GetFramesPerBuffer())
541   Операция — LOG(WARNING) << kBufferSizeMustMatchNumFramesMessage
542   Завершает вызов без значения
545 Объявляет — AudioBuffer* const output_buffer = graph_manager_->GetMutableAudioBuffer(source_id);
547 Если (output_buffer == nullptr)
548   Операция — LOG(WARNING) << "Source audio buffer not found"
549   Завершает вызов без значения
551 Объявляет — const size_t num_output_channels = output_buffer->num_channels();
553 Если (num_input_channels == num_output_channels)
554   Вызывает FillAudioBuffer(audio_buffer_ptr, num_frames, num_input_channels, output_buffer)
557   Завершает вызов без значения
560 Если ((num_input_channels == kNumMonoChannels) && (num_output_channels == kNumStereoChannels))
562   Вызывает FillAudioBufferWithChannelRemapping( audio_buffer_ptr, num_frames, num_input_channels, {0, 0} /* channel_map */, output_buffer)
565   Завершает вызов без значения
568 Если (num_input_channels > num_output_channels)
569   Объявляет — std::vector<size_t> channel_map(num_output_channels);
571   Вызывает std::iota(std::begin(channel_map), std::end(channel_map), 0)
572   Вызывает FillAudioBufferWithChannelRemapping(audio_buffer_ptr, num_frames, num_input_channels, channel_map, output_buffer)
575   Завершает вызов без значения
578 Операция — LOG(WARNING) << "Number of input channels does not match the number of " "output channels"
```

<a id="sym-726632"></a>

## vraudio::ResonanceAudioApiImpl::ResonanceAudioApiImpl

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 41 · prototype

```
vraudio::ResonanceAudioApiImpl::ResonanceAudioApiImpl(size_t num_channels,size_t frames_per_buffer,int sample_rate_hz)
```

[Разбор связанной реализации](symbols-0727.md#sym-726571)

Комментарий исходника

```
Constructor that initializes |ResonanceAudioApi| with system configuration.

@param num_channels Number of channels of audio output.
@param frames_per_buffer Number of frames per buffer.
@param sample_rate_hz System sample rate.
```

<a id="sym-726633"></a>

## vraudio::ResonanceAudioApiImpl::FillInterleavedOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 51 · prototype

```
bool vraudio::ResonanceAudioApiImpl::FillInterleavedOutputBuffer(size_t num_channels,size_t num_frames,float * buffer_ptr)
```

[Разбор связанной реализации](symbols-0727.md#sym-726573)

Комментарий исходника

```
Obtain processed output buffers.
```

<a id="sym-726634"></a>

## vraudio::ResonanceAudioApiImpl::FillInterleavedOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 53 · prototype

```
bool vraudio::ResonanceAudioApiImpl::FillInterleavedOutputBuffer(size_t num_channels,size_t num_frames,int16 * buffer_ptr)
```

[Разбор связанной реализации](symbols-0727.md#sym-726574)

<a id="sym-726635"></a>

## vraudio::ResonanceAudioApiImpl::FillPlanarOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 55 · prototype

```
bool vraudio::ResonanceAudioApiImpl::FillPlanarOutputBuffer(size_t num_channels,size_t num_frames,float * const * buffer_ptr)
```

[Разбор связанной реализации](symbols-0727.md#sym-726575)

<a id="sym-726636"></a>

## vraudio::ResonanceAudioApiImpl::FillPlanarOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 57 · prototype

```
bool vraudio::ResonanceAudioApiImpl::FillPlanarOutputBuffer(size_t num_channels,size_t num_frames,int16 * const * buffer_ptr)
```

[Разбор связанной реализации](symbols-0727.md#sym-726576)

<a id="sym-726637"></a>

## vraudio::ResonanceAudioApiImpl::SetHeadPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 61 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetHeadPosition(float x,float y,float z)
```

[Разбор связанной реализации](symbols-0727.md#sym-726577)

Комментарий исходника

```
Listener configuration.
```

<a id="sym-726638"></a>

## vraudio::ResonanceAudioApiImpl::SetHeadRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 62 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetHeadRotation(float x,float y,float z,float w)
```

[Разбор связанной реализации](symbols-0727.md#sym-726579)

<a id="sym-726639"></a>

## vraudio::ResonanceAudioApiImpl::SetPrimaryVolume

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 63 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetPrimaryVolume(float volume)
```

[Разбор связанной реализации](symbols-0727.md#sym-726581)

<a id="sym-726640"></a>

## vraudio::ResonanceAudioApiImpl::SetStereoSpeakerMode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 64 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetStereoSpeakerMode(bool enabled)
```

[Разбор связанной реализации](symbols-0727.md#sym-726628)

<a id="sym-726641"></a>

## vraudio::ResonanceAudioApiImpl::CreateAmbisonicSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 67 · prototype

```
SourceId vraudio::ResonanceAudioApiImpl::CreateAmbisonicSource(size_t num_channels)
```

Комментарий исходника

```
Create and destroy sources.
```

<a id="sym-726642"></a>

## vraudio::ResonanceAudioApiImpl::CreateStereoSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 68 · prototype

```
SourceId vraudio::ResonanceAudioApiImpl::CreateStereoSource(size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-726643"></a>

## vraudio::ResonanceAudioApiImpl::CreateSoundObjectSource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 69 · prototype

```
SourceId vraudio::ResonanceAudioApiImpl::CreateSoundObjectSource(RenderingMode rendering_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-726644"></a>

## vraudio::ResonanceAudioApiImpl::DestroySource

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 70 · prototype

```
void vraudio::ResonanceAudioApiImpl::DestroySource(SourceId source_id)
```

[Разбор связанной реализации](symbols-0727.md#sym-726589)

<a id="sym-726645"></a>

## vraudio::ResonanceAudioApiImpl::SetInterleavedBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 73 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetInterleavedBuffer(SourceId source_id,const float * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726591)

Комментарий исходника

```
Set source data.
```

<a id="sym-726646"></a>

## vraudio::ResonanceAudioApiImpl::SetInterleavedBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 75 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetInterleavedBuffer(SourceId source_id,const int16 * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726592)

<a id="sym-726647"></a>

## vraudio::ResonanceAudioApiImpl::SetPlanarBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 77 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetPlanarBuffer(SourceId source_id,const float * const * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726593)

<a id="sym-726648"></a>

## vraudio::ResonanceAudioApiImpl::SetPlanarBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 79 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetPlanarBuffer(SourceId source_id,const int16 * const * audio_buffer_ptr,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726594)

<a id="sym-726649"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceDistanceAttenuation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 83 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSourceDistanceAttenuation(SourceId source_id,float distance_attenuation)
```

[Разбор связанной реализации](symbols-0727.md#sym-726595)

Комментарий исходника

```
Source configuration.
```

<a id="sym-726650"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceDistanceModel

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 85 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSourceDistanceModel(SourceId source_id,DistanceRolloffModel rolloff,float min_distance,float max_distance)
```

[Разбор связанной реализации](symbols-0727.md#sym-726597)

<a id="sym-726651"></a>

## vraudio::ResonanceAudioApiImpl::SetSourcePosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 87 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSourcePosition(SourceId source_id,float x,float y,float z)
```

[Разбор связанной реализации](symbols-0727.md#sym-726599)

<a id="sym-726652"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceRoomEffectsGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 89 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSourceRoomEffectsGain(SourceId source_id,float room_effects_gain)
```

[Разбор связанной реализации](symbols-0727.md#sym-726601)

<a id="sym-726653"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 91 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSourceRotation(SourceId source_id,float x,float y,float z,float w)
```

[Разбор связанной реализации](symbols-0727.md#sym-726603)

<a id="sym-726654"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceVolume

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 93 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSourceVolume(SourceId source_id,float volume)
```

[Разбор связанной реализации](symbols-0727.md#sym-726605)

<a id="sym-726655"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectDirectivity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 96 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSoundObjectDirectivity(SourceId sound_object_source_id,float alpha,float order)
```

[Разбор связанной реализации](symbols-0727.md#sym-726607)

Комментарий исходника

```
Sound object configuration.
```

<a id="sym-726656"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectListenerDirectivity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 98 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSoundObjectListenerDirectivity(SourceId sound_object_source_id,float alpha,float order)
```

[Разбор связанной реализации](symbols-0727.md#sym-726609)

<a id="sym-726657"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectNearFieldEffectGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 100 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSoundObjectNearFieldEffectGain(SourceId sound_object_source_id,float gain)
```

[Разбор связанной реализации](symbols-0727.md#sym-726611)

<a id="sym-726658"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectOcclusionIntensity

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 102 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSoundObjectOcclusionIntensity(SourceId sound_object_source_id,float intensity)
```

[Разбор связанной реализации](symbols-0727.md#sym-726613)

<a id="sym-726659"></a>

## vraudio::ResonanceAudioApiImpl::SetSoundObjectSpread

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 104 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSoundObjectSpread(SourceId sound_object_source_id,float spread_deg)
```

[Разбор связанной реализации](symbols-0727.md#sym-726615)

<a id="sym-726660"></a>

## vraudio::ResonanceAudioApiImpl::EnableRoomEffects

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 108 · prototype

```
void vraudio::ResonanceAudioApiImpl::EnableRoomEffects(bool enable)
```

[Разбор связанной реализации](symbols-0727.md#sym-726617)

Комментарий исходника

```
Room effects configuration.
```

<a id="sym-726661"></a>

## vraudio::ResonanceAudioApiImpl::SetReflectionProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 109 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetReflectionProperties(const ReflectionProperties & reflection_properties)
```

[Разбор связанной реализации](symbols-0727.md#sym-726619)

<a id="sym-726662"></a>

## vraudio::ResonanceAudioApiImpl::SetReverbProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 111 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetReverbProperties(const ReverbProperties & reverb_properties)
```

[Разбор связанной реализации](symbols-0727.md#sym-726621)

<a id="sym-726663"></a>

## vraudio::ResonanceAudioApiImpl::GetAmbisonicOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 120 · prototype

```
const AudioBuffer * vraudio::ResonanceAudioApiImpl::GetAmbisonicOutputBuffer() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726623)

Комментарий исходника

```
Returns the last processed output buffer of the ambisonic mix.

@return Pointer to ambisonic output buffer.
```

<a id="sym-726664"></a>

## vraudio::ResonanceAudioApiImpl::GetStereoOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 125 · prototype

```
const AudioBuffer * vraudio::ResonanceAudioApiImpl::GetStereoOutputBuffer() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726624)

Комментарий исходника

```
Returns the last processed output buffer of the stereo (binaural) mix.

@return Pointer to stereo output buffer.
```

<a id="sym-726665"></a>

## vraudio::ResonanceAudioApiImpl::ProcessNextBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 128 · prototype

```
void vraudio::ResonanceAudioApiImpl::ProcessNextBuffer()
```

[Разбор связанной реализации](symbols-0727.md#sym-726625)

Комментарий исходника

```
Triggers processing of the audio graph with the updated system properties.
```

<a id="sym-726666"></a>

## vraudio::ResonanceAudioApiImpl::FillOutputBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 141 · prototype

```
bool vraudio::ResonanceAudioApiImpl::FillOutputBuffer(size_t num_channels,size_t num_frames,OutputType buffer_ptr)
```

[Разбор связанной реализации](symbols-0727.md#sym-726630)

Комментарий исходника

```
This method triggers the processing of the audio graph and outputs a
binaural stereo output buffer.

@tparam OutputType Output sample format, only float and int16 are
supported.
@param num_channels Number of channels in output buffer.
@param num_frames Size of buffer in frames.
@param buffer_ptr Raw pointer to audio buffer.
@return True if a valid output was successfully rendered, false otherwise.
```

<a id="sym-726667"></a>

## vraudio::ResonanceAudioApiImpl::SetSourceBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/resonance_audio_api_impl.h, строка 151 · prototype

```
void vraudio::ResonanceAudioApiImpl::SetSourceBuffer(SourceId source_id,SampleType audio_buffer_ptr,size_t num_input_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726631)

Комментарий исходника

```
Sets the next audio buffer to a sound source.

@param source_id Id of sound source.
@param audio_buffer_ptr Pointer to planar or interleaved audio buffer.
@param num_input_channels Number of input channels.
@param num_frames Number of frames per channel / audio buffer.
```

<a id="sym-726668"></a>

## vraudio::__anon2f0624230111::InterpolateFloatParam

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reverb_node.cc, строка 36 · function

```
void vraudio::__anon2f0624230111::InterpolateFloatParam(float update_step,float target,float * current)
```

AST · строки 36–43

```
38 Если (std::abs(target - *current) <= std::abs(update_step))
39   Записывает в *current значение target
40 Иначе
41   Обновляет *current операцией += с update_step
```

<a id="sym-726669"></a>

## vraudio::ReverbNode::ReverbNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reverb_node.cc, строка 47 · function

```
vraudio::ReverbNode::ReverbNode(const SystemSettings & system_settings,FftManager * fft_manager)
```

AST · строки 47–73

```
49 Инициализирует — : system_settings_(system_settings), rt60_band_update_steps_(kNumReverbOctaveBands, 0.0f), gain_update_step_(0.0f), rt60_updating_(false), gain_updating_(false), buffers_to_update_( static_cast<float>(system_settings_.GetSampleRateHz()) * kUpdateTimeSeconds / static_cast<float>(system_settings_.GetFramesPerBuffer())), spectral_reverb_(system_settings_.GetSampleRateHz(), system_settings_.GetFramesPerBuffer()), onset_compensator_(system_settings_.GetSampleRateHz(), system_settings_.GetFramesPerBuffer(), fft_manager), num_frames_processed_on_empty_input_(0), reverb_length_frames_(0), output_buffer_(kNumStereoChannels, system_settings_.GetFramesPerBuffer()), compensator_output_buffer_(kNumStereoChannels, system_settings_.GetFramesPerBuffer()), silence_mono_buffer_(kNumMonoChannels, system_settings_.GetFramesPerBuffer())
69 Вызывает EnableProcessOnEmptyInput(true)
70 Вызывает output_buffer_.Clear()
71 Вызывает silence_mono_buffer_.Clear()
72 Вызывает Update()
```

<a id="sym-726670"></a>

## vraudio::ReverbNode::Update

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reverb_node.cc, строка 75 · function

```
void vraudio::ReverbNode::Update()
```

AST · строки 75–96

```
76 Записывает в new_reverb_properties_ значение system_settings_.GetReverbProperties()
78 Записывает в rt60_updating_ значение !EqualSafe(std::begin(reverb_properties_.rt60_values), std::end(reverb_properties_.rt60_values), std::begin(new_reverb_properties_.rt60_values), std::end(new_reverb_properties_.rt60_values))
82 Если (rt60_updating_)
83   Цикл — for (size_t i = 0; i < kNumReverbOctaveBands; ++i)
84     Записывает в rt60_band_update_steps_[i] значение (new_reverb_properties_.rt60_values[i] - reverb_properties_.rt60_values[i]) / buffers_to_update_
90 Записывает в gain_updating_ значение reverb_properties_.gain != new_reverb_properties_.gain
91 Если (gain_updating_)
92   Записывает в gain_update_step_ значение (new_reverb_properties_.gain - reverb_properties_.gain) / buffers_to_update_
```

<a id="sym-726671"></a>

## vraudio::ReverbNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reverb_node.cc, строка 98 · function

```
const AudioBuffer * vraudio::ReverbNode::AudioProcess(const NodeInput & input)
```

AST · строки 98–155

```
99 Если (rt60_updating_)
100   Цикл — for (size_t i = 0; i < kNumReverbOctaveBands; ++i)
101     Вызывает InterpolateFloatParam(rt60_band_update_steps_[i], new_reverb_properties_.rt60_values[i], &reverb_properties_.rt60_values[i])
105   Вызывает spectral_reverb_.SetRt60PerOctaveBand(reverb_properties_.rt60_values)
106   Объявляет — const auto max_rt_it = std::max_element(std::begin(reverb_properties_.rt60_values), std::end(reverb_properties_.rt60_values));
109   Записывает в reverb_length_frames_ значение static_cast<size_t>( *max_rt_it * static_cast<float>(system_settings_.GetSampleRateHz()))
111   Вызывает onset_compensator_.Update(reverb_properties_.rt60_values, reverb_properties_.gain)
115   Записывает в rt60_updating_ значение !EqualSafe(std::begin(reverb_properties_.rt60_values), std::end(reverb_properties_.rt60_values), std::begin(new_reverb_properties_.rt60_values), std::end(new_reverb_properties_.rt60_values))
121 Если (gain_updating_)
122   Вызывает InterpolateFloatParam(gain_update_step_, new_reverb_properties_.gain, &reverb_properties_.gain)
124   Вызывает spectral_reverb_.SetGain(reverb_properties_.gain)
125   Вызывает onset_compensator_.Update(reverb_properties_.rt60_values, reverb_properties_.gain)
129   Записывает в gain_updating_ значение reverb_properties_.gain != new_reverb_properties_.gain
132 Объявляет — const AudioBuffer* input_buffer = input.GetSingleInput();
133 Если (input_buffer == nullptr)
136   Если (num_frames_processed_on_empty_input_ < reverb_length_frames_)
137     Объявляет — const size_t num_frames = system_settings_.GetFramesPerBuffer();
138     Обновляет num_frames_processed_on_empty_input_ операцией += с num_frames
139     Вызывает spectral_reverb_.Process(silence_mono_buffer_[0], &output_buffer_[0], &output_buffer_[1])
141     Возвращает &output_buffer_
142   Иначе
144     Возвращает nullptr
147 Вызывает DCHECK_EQ(input_buffer->num_channels(), kNumMonoChannels)
148 Записывает в num_frames_processed_on_empty_input_ значение 0
149 Вызывает spectral_reverb_.Process((*input_buffer)[0], &output_buffer_[0], &output_buffer_[1])
151 Вызывает onset_compensator_.Process(*input_buffer, &compensator_output_buffer_)
152 Обновляет output_buffer_[0] операцией += с compensator_output_buffer_[0]
153 Обновляет output_buffer_[1] операцией += с compensator_output_buffer_[1]
154 Возвращает &output_buffer_
```

<a id="sym-726672"></a>

## vraudio::ReverbNode::ReverbNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reverb_node.h, строка 38 · prototype

```
vraudio::ReverbNode::ReverbNode(const SystemSettings & system_settings,FftManager * fft_manager)
```

[Разбор связанной реализации](symbols-0727.md#sym-726669)

Комментарий исходника

```
Constructs a |ReverbNode|.

@param system_settings Global system configuration.
@param fft_manager Pointer to a manager to perform FFT transformations.
```

<a id="sym-726673"></a>

## vraudio::ReverbNode::Update

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reverb_node.h, строка 42 · prototype

```
void vraudio::ReverbNode::Update()
```

[Разбор связанной реализации](symbols-0727.md#sym-726670)

Комментарий исходника

```
Updates the |SpectralReverb| using the current room properties or RT60
values depending on the system settings.
```

<a id="sym-726674"></a>

## vraudio::ReverbNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/reverb_node.h, строка 46 · prototype

```
const AudioBuffer * vraudio::ReverbNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726671)

Комментарий исходника

```
Implements ProcessingNode.
```

<a id="sym-726675"></a>

## vraudio::SourceParametersManager::Register

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/source_parameters_manager.cc, строка 23 · function

```
void vraudio::SourceParametersManager::Register(SourceId source_id)
```

AST · строки 23–26

```
24 Вызывает DCHECK(parameters_.find(source_id) == parameters_.end())
25 Записывает в parameters_[source_id] значение SourceParameters()
```

<a id="sym-726676"></a>

## vraudio::SourceParametersManager::Unregister

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/source_parameters_manager.cc, строка 28 · function

```
void vraudio::SourceParametersManager::Unregister(SourceId source_id)
```

Передаёт управление parameters_.erase с аргументами source_id. Сам вызов записан как отдельная инструкция.

AST · строки 28–30

```
29 Вызывает parameters_.erase(source_id)
```

<a id="sym-726677"></a>

## vraudio::SourceParametersManager::GetParameters

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/source_parameters_manager.cc, строка 32 · function

```
const SourceParameters * vraudio::SourceParametersManager::GetParameters(SourceId source_id) const
```

AST · строки 32–40

```
34 Объявляет — const auto source_parameters_itr = parameters_.find(source_id);
35 Если (source_parameters_itr == parameters_.end())
36   Операция — LOG(ERROR) << "Source " << source_id << " not found"
37   Возвращает nullptr
39 Возвращает &source_parameters_itr->second
```

<a id="sym-726678"></a>

## vraudio::SourceParametersManager::GetMutableParameters

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/source_parameters_manager.cc, строка 42 · function

```
SourceParameters * vraudio::SourceParametersManager::GetMutableParameters(SourceId source_id)
```

AST · строки 42–50

```
44 Объявляет — auto source_parameters_itr = parameters_.find(source_id);
45 Если (source_parameters_itr == parameters_.end())
46   Операция — LOG(ERROR) << "Source " << source_id << " not found"
47   Возвращает nullptr
49 Возвращает &source_parameters_itr->second
```

<a id="sym-726679"></a>

## vraudio::SourceParametersManager::ProcessAllParameters

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/source_parameters_manager.cc, строка 52 · function

```
void vraudio::SourceParametersManager::ProcessAllParameters(const Process & process)
```

AST · строки 52–56

```
53 Перебор — for (auto& source_parameters_itr : parameters_)
54   Вызывает process(&source_parameters_itr.second)
```

<a id="sym-726680"></a>

## vraudio::SourceParametersManager::Register

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/source_parameters_manager.h, строка 37 · prototype

```
void vraudio::SourceParametersManager::Register(SourceId source_id)
```

[Разбор связанной реализации](symbols-0727.md#sym-726675)

Комментарий исходника

```
Registers new source parameters for given |source_id|.

@param source_id Source id.
```

<a id="sym-726681"></a>

## vraudio::SourceParametersManager::Unregister

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/source_parameters_manager.h, строка 42 · prototype

```
void vraudio::SourceParametersManager::Unregister(SourceId source_id)
```

[Разбор связанной реализации](symbols-0727.md#sym-726676)

Комментарий исходника

```
Unregisters the source parameters for given |source_id|.

@param source_id Source id.
```

<a id="sym-726682"></a>

## vraudio::SourceParametersManager::GetParameters

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/source_parameters_manager.h, строка 48 · prototype

```
const SourceParameters * vraudio::SourceParametersManager::GetParameters(SourceId source_id) const
```

[Разбор связанной реализации](symbols-0727.md#sym-726677)

Комментарий исходника

```
Returns read-only source parameters for given |source_id|.

@param source_id Source id.
@return Read-only source parameters, nullptr if |source_id| not found.
```

<a id="sym-726683"></a>

## vraudio::SourceParametersManager::GetMutableParameters

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/source_parameters_manager.h, строка 54 · prototype

```
SourceParameters * vraudio::SourceParametersManager::GetMutableParameters(SourceId source_id)
```

[Разбор связанной реализации](symbols-0727.md#sym-726678)

Комментарий исходника

```
Returns mutable source parameters for given |source_id|.

@param source_id Source id.
@return Mutable source parameters, nullptr if |source_id| not found.
```

<a id="sym-726684"></a>

## vraudio::SourceParametersManager::ProcessAllParameters

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/source_parameters_manager.h, строка 59 · prototype

```
void vraudio::SourceParametersManager::ProcessAllParameters(const Process & process)
```

[Разбор связанной реализации](symbols-0727.md#sym-726679)

Комментарий исходника

```
Executes given |process| for the parameters of each registered source.

@param process Parameters processing method.
```

<a id="sym-726685"></a>

## vraudio::StereoMixingPannerNode::StereoMixingPannerNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/stereo_mixing_panner_node.cc, строка 27 · function

```
vraudio::StereoMixingPannerNode::StereoMixingPannerNode(const SystemSettings & system_settings)
```

AST · строки 27–31

```
29 Инициализирует — : system_settings_(system_settings), gain_mixer_(kNumStereoChannels, system_settings_.GetFramesPerBuffer()), coefficients_(kNumStereoChannels)
31 Пустое тело функции.
```

<a id="sym-726686"></a>

## vraudio::StereoMixingPannerNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/stereo_mixing_panner_node.cc, строка 33 · function

```
const AudioBuffer * vraudio::StereoMixingPannerNode::AudioProcess(const NodeInput & input)
```

AST · строки 33–63

```
37 Объявляет — const WorldPosition& listener_position = system_settings_.GetHeadPosition();
38 Объявляет — const WorldRotation& listener_rotation = system_settings_.GetHeadRotation();
40 Вызывает gain_mixer_.Reset()
41 Перебор — for (auto& input_buffer : input.GetInputBuffers())
42   Объявляет — const int source_id = input_buffer->source_id();
43   Объявляет — const auto source_parameters = system_settings_.GetSourceParameters(source_id);
45   Вызывает DCHECK_NE(source_id, kInvalidSourceId)
46   Вызывает DCHECK_EQ(input_buffer->num_channels(), 1U)
49   Объявляет — const ObjectTransform& source_transform = source_parameters->object_transform;
51   Объявляет — WorldPosition relative_direction;
52   Вызывает GetRelativeDirection(listener_position, listener_rotation, source_transform.position, &relative_direction)
54   Объявляет — const SphericalAngle source_direction = SphericalAngle::FromWorldPosition(relative_direction);
58   Вызывает CalculateStereoPanGains(source_direction, &coefficients_)
60   Вызывает gain_mixer_.AddInputChannel((*input_buffer)[0], source_id, coefficients_)
62 Возвращает gain_mixer_.GetOutput()
```

<a id="sym-726687"></a>

## vraudio::StereoMixingPannerNode::StereoMixingPannerNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/stereo_mixing_panner_node.h, строка 36 · prototype

```
vraudio::StereoMixingPannerNode::StereoMixingPannerNode(const SystemSettings & system_settings)
```

[Разбор связанной реализации](symbols-0727.md#sym-726685)

Комментарий исходника

```
Initializes StereoMixingPannerNode class.

@param system_settings Global system configuration.
```

<a id="sym-726688"></a>

## vraudio::StereoMixingPannerNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/stereo_mixing_panner_node.h, строка 39 · function

```
bool vraudio::StereoMixingPannerNode::CleanUp()
```

AST · строки 39–43

```
40 Вызывает CallCleanUpOnInputNodes()
42 Возвращает false
```

<a id="sym-726689"></a>

## vraudio::StereoMixingPannerNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/stereo_mixing_panner_node.h, строка 47 · prototype

```
const AudioBuffer * vraudio::StereoMixingPannerNode::AudioProcess(const NodeInput & input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726686)

Комментарий исходника

```
Implements ProcessingNode.
```

<a id="sym-726690"></a>

## vraudio::SystemSettings::SystemSettings

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 37 · function

```
vraudio::SystemSettings::SystemSettings(size_t num_output_channels,size_t frames_per_buffer,int sample_rate_hz)
```

AST · строки 37–45

```
39 Инициализирует — : sample_rate_hz_(sample_rate_hz), frames_per_buffer_(frames_per_buffer), num_channels_(num_output_channels), head_rotation_(WorldRotation::Identity()), head_position_(WorldPosition::Zero()), primary_gain_(1.0f), stereo_speaker_mode_(false)
45 Пустое тело функции.
```

<a id="sym-726691"></a>

## vraudio::SystemSettings::SetHeadRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 50 · function

```
void vraudio::SystemSettings::SetHeadRotation(const WorldRotation & head_rotation)
```

Выполняет присваивание head_rotation_ из head_rotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–52

```
51 Записывает в head_rotation_ значение head_rotation
```

<a id="sym-726692"></a>

## vraudio::SystemSettings::SetHeadPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 57 · function

```
void vraudio::SystemSettings::SetHeadPosition(const WorldPosition & head_position)
```

Выполняет присваивание head_position_ из head_position. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–59

```
58 Записывает в head_position_ значение head_position
```

<a id="sym-726693"></a>

## vraudio::SystemSettings::SetStereoSpeakerMode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 66 · function

```
void vraudio::SystemSettings::SetStereoSpeakerMode(bool enabled)
```

Выполняет присваивание stereo_speaker_mode_ из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в stereo_speaker_mode_ значение enabled
```

<a id="sym-726694"></a>

## vraudio::SystemSettings::GetSourceParametersManager

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 71 · function

```
SourceParametersManager * vraudio::SystemSettings::GetSourceParametersManager()
```

Применяет унарный оператор & к source_parameters_manager_ и возвращает результат.

AST · строки 71–73

```
72 Возвращает &source_parameters_manager_
```

<a id="sym-726695"></a>

## vraudio::SystemSettings::GetSourceParameters

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 79 · function

```
const SourceParameters * vraudio::SystemSettings::GetSourceParameters(SourceId source_id) const
```

Возвращает результат source_parameters_manager_.GetParameters с аргументами source_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает source_parameters_manager_.GetParameters(source_id)
```

<a id="sym-726696"></a>

## vraudio::SystemSettings::GetSampleRateHz

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 86 · function

```
int vraudio::SystemSettings::GetSampleRateHz() const
```

AST · строки 86–86

```
86 Возвращает sample_rate_hz_
```

<a id="sym-726697"></a>

## vraudio::SystemSettings::GetFramesPerBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 91 · function

```
size_t vraudio::SystemSettings::GetFramesPerBuffer() const
```

AST · строки 91–91

```
91 Возвращает frames_per_buffer_
```

<a id="sym-726698"></a>

## vraudio::SystemSettings::GetNumChannels

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 96 · function

```
size_t vraudio::SystemSettings::GetNumChannels() const
```

AST · строки 96–96

```
96 Возвращает num_channels_
```

<a id="sym-726699"></a>

## vraudio::SystemSettings::GetHeadRotation

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 101 · function

```
const WorldRotation & vraudio::SystemSettings::GetHeadRotation() const
```

Границы Ctags · строки 101–101

```
101 Возвращает head_rotation_
```

<a id="sym-726700"></a>

## vraudio::SystemSettings::GetHeadPosition

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 106 · function

```
const WorldPosition & vraudio::SystemSettings::GetHeadPosition() const
```

Границы Ctags · строки 106–106

```
106 Возвращает head_position_
```

<a id="sym-726701"></a>

## vraudio::SystemSettings::IsStereoSpeakerModeEnabled

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 111 · function

```
bool vraudio::SystemSettings::IsStereoSpeakerModeEnabled() const
```

AST · строки 111–111

```
111 Возвращает stereo_speaker_mode_
```

<a id="sym-726702"></a>

## vraudio::SystemSettings::SetPrimaryGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 116 · function

```
void vraudio::SystemSettings::SetPrimaryGain(float primary_gain)
```

Выполняет присваивание primary_gain_ из primary_gain. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в primary_gain_ значение primary_gain
```

<a id="sym-726703"></a>

## vraudio::SystemSettings::SetReflectionProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 121 · function

```
void vraudio::SystemSettings::SetReflectionProperties(const ReflectionProperties & reflection_properties)
```

Выполняет присваивание reflection_properties_ из reflection_properties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в reflection_properties_ значение reflection_properties
```

<a id="sym-726704"></a>

## vraudio::SystemSettings::SetReverbProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 129 · function

```
void vraudio::SystemSettings::SetReverbProperties(const ReverbProperties & reverb_properties)
```

Выполняет присваивание reverb_properties_ из reverb_properties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–131

```
130 Записывает в reverb_properties_ значение reverb_properties
```

<a id="sym-726705"></a>

## vraudio::SystemSettings::GetPrimaryGain

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 136 · function

```
float vraudio::SystemSettings::GetPrimaryGain() const
```

AST · строки 136–136

```
136 Возвращает primary_gain_
```

<a id="sym-726706"></a>

## vraudio::SystemSettings::GetReflectionProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 141 · function

```
const ReflectionProperties & vraudio::SystemSettings::GetReflectionProperties() const
```

Границы Ctags · строки 141–143

```
142 Возвращает reflection_properties_
```

<a id="sym-726707"></a>

## vraudio::SystemSettings::GetReverbProperties

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 148 · function

```
const ReverbProperties & vraudio::SystemSettings::GetReverbProperties() const
```

Границы Ctags · строки 148–150

```
149 Возвращает reverb_properties_
```

<a id="sym-726708"></a>

## vraudio::SystemSettings::operator =

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 154 · prototype

```
SystemSettings & vraudio::SystemSettings::operator =(const SystemSettings &)
```

Явное объявление · строки 154–154

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-726709"></a>

## vraudio::SystemSettings::SystemSettings

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/graph/system_settings.h, строка 155 · prototype

```
vraudio::SystemSettings::SystemSettings(const SystemSettings &)
```

Явное объявление · строки 155–155

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-726710"></a>

## vraudio::Node::~Node

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 49 · prototype

```
vraudio::Node::~Node()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-726711"></a>

## vraudio::Node::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 50 · prototype

```
void vraudio::Node::Process()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-726712"></a>

## vraudio::Node::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 57 · prototype

```
bool vraudio::Node::CleanUp()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-726713"></a>

## vraudio::Node::Input::Input

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 72 · function

```
vraudio::Node::Input::Input()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-726714"></a>

## vraudio::Node::Input::~Input

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 73 · prototype

```
vraudio::Node::Input::~Input()
```

[Разбор связанной реализации](symbols-0727.md#sym-726729)

<a id="sym-726715"></a>

## vraudio::Node::Input::Read

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 76 · prototype

```
const std::vector<T> & vraudio::Node::Input::Read()
```

[Разбор связанной реализации](symbols-0727.md#sym-726730)

Комментарий исходника

```
Returns a vector of computed data, one for each connected output.
```

<a id="sym-726716"></a>

## vraudio::Node::Input::Connect

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 82 · prototype

```
void vraudio::Node::Input::Connect(const std::shared_ptr<Node> & node,Output<T> * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726731)

Комментарий исходника

```
Connects this input to the specified output.

@param node The parent of the output.
@param output The output to connect to.
```

<a id="sym-726717"></a>

## vraudio::Node::Input::Disconnect

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 87 · prototype

```
void vraudio::Node::Input::Disconnect(Output<T> * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726732)

Комментарий исходника

```
Disconnects this input from the specified output.

@param output The output to be disconnected.
```

<a id="sym-726718"></a>

## vraudio::Node::Input::GetNumConnections

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 92 · prototype

```
size_t vraudio::Node::Input::GetNumConnections() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726733)

Комментарий исходника

```
Returns the number of connected outputs.

@return Number of connected outputs.
```

<a id="sym-726719"></a>

## vraudio::Node::Input::GetConnectedNodeOutputPairs

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 96 · prototype

```
const OutputNodeMap & vraudio::Node::Input::GetConnectedNodeOutputPairs()
```

Комментарий исходника

```
Returns reference to OutputNodeMap map to obtain all connected nodes and
their outputs.
```

<a id="sym-726720"></a>

## vraudio::Node::Input::Input

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 99 · prototype

```
vraudio::Node::Input::Input(const Input & that)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-726721"></a>

## vraudio::Node::Input::AddOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 104 · prototype

```
void vraudio::Node::Input::AddOutput(const std::shared_ptr<Node> & node,Output<T> * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726735)

<a id="sym-726722"></a>

## vraudio::Node::Input::RemoveOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 105 · prototype

```
void vraudio::Node::Input::RemoveOutput(Output<T> * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726736)

<a id="sym-726723"></a>

## vraudio::Node::Output::Output

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 122 · function

```
vraudio::Node::Output::Output(Node * node)
```

AST · строки 122–122

```
122 Инициализирует — : parent_(node)
122 Пустое тело функции.
```

<a id="sym-726724"></a>

## vraudio::Node::Output::Write

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 128 · prototype

```
void vraudio::Node::Output::Write(T data)
```

[Разбор связанной реализации](symbols-0727.md#sym-726738)

Комментарий исходника

```
Parent nodes should call this function to push new data to any connected
inputs. This data will be copied once for each connected input.

@param data New data to pass to all connected inputs.
```

<a id="sym-726725"></a>

## vraudio::Node::Output::Output

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 131 · prototype

```
vraudio::Node::Output::Output(const Output & that)
```

Явное объявление · строки 131–131

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-726726"></a>

## vraudio::Node::Output::PullData

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 141 · prototype

```
T vraudio::Node::Output::PullData()
```

[Разбор связанной реализации](symbols-0727.md#sym-726737)

Комментарий исходника

```
Returns a single piece of stored processed data. If no data exists,
the parent node is processed to produce more data.
```

<a id="sym-726727"></a>

## vraudio::Node::Output::AddInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 143 · prototype

```
void vraudio::Node::Output::AddInput(Input<T> * input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726739)

<a id="sym-726728"></a>

## vraudio::Node::Output::RemoveInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 144 · prototype

```
bool vraudio::Node::Output::RemoveInput(Input<T> * input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726740)

<a id="sym-726729"></a>

## vraudio::Node::Input::~Input

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 153 · function

```
vraudio::Node::Input::~Input()
```

Границы Ctags · строки 153–157

```
154 Перебор — for (auto& o : outputs_)
155   Вызывает CHECK(o.first->RemoveInput(this))
```

<a id="sym-726730"></a>

## vraudio::Node::Input::Read

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 160 · function

```
const std::vector<T> & vraudio::Node::Input::Read()
```

Границы Ctags · строки 160–172

```
161 Вызывает read_data_.clear()
163 Перебор — for (auto& o : outputs_)
165   Объявляет — T processed_data = o.first->PullData();
166   Если (processed_data != nullptr)
167     Вызывает read_data_.emplace_back(std::move(processed_data))
171 Возвращает read_data_
```

<a id="sym-726731"></a>

## vraudio::Node::Input::Connect

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 175 · function

```
void vraudio::Node::Input::Connect(const std::shared_ptr<Node> & node,Output<T> * output)
```

Границы Ctags · строки 175–179

```
177 Вызывает output->AddInput(this)
178 Вызывает AddOutput(node, output)
```

<a id="sym-726732"></a>

## vraudio::Node::Input::Disconnect

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 184 · function

```
void vraudio::Node::Input::Disconnect(Output<T> * output)
```

Границы Ctags · строки 184–187

```
185 Вызывает output->RemoveInput(this)
186 Вызывает RemoveOutput(output)
```

<a id="sym-726733"></a>

## vraudio::Node::Input::GetNumConnections

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 190 · function

```
size_t vraudio::Node::Input::GetNumConnections() const
```

Возвращает результат outputs_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–192

```
191 Возвращает outputs_.size()
```

<a id="sym-726734"></a>

## vraudio::Node::Input::GetConnectedNodeOutputPairs

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 196 · function

```
const typename Node::Input<T>::OutputNodeMap & vraudio::Node::Input::GetConnectedNodeOutputPairs()
```

Границы Ctags · строки 196–198

```
197 Возвращает outputs_
```

<a id="sym-726735"></a>

## vraudio::Node::Input::AddOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 201 · function

```
void vraudio::Node::Input::AddOutput(const std::shared_ptr<Node> & node,Output<T> * output)
```

Границы Ctags · строки 201–206

```
203 Записывает в outputs_[output] значение node
205 Вызывает DCHECK(outputs_.find(output) != outputs_.end())
```

<a id="sym-726736"></a>

## vraudio::Node::Input::RemoveOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 209 · function

```
void vraudio::Node::Input::RemoveOutput(Output<T> * output)
```

Передаёт управление outputs_.erase с аргументами output. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 209–211

```
210 Вызывает outputs_.erase(output)
```

<a id="sym-726737"></a>

## vraudio::Node::Output::PullData

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 214 · function

```
T vraudio::Node::Output::PullData()
```

Границы Ctags · строки 214–224

```
215 Если (written_data_.empty())
216   Вызывает parent_->Process()
219 Вызывает DCHECK(!written_data_.empty())
221 Объявляет — T return_value = std::move(written_data_.back());
222 Вызывает written_data_.pop_back()
223 Возвращает return_value
```

<a id="sym-726738"></a>

## vraudio::Node::Output::Write

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 227 · function

```
void vraudio::Node::Output::Write(T data)
```

Границы Ctags · строки 227–238

```
228 Вызывает DCHECK(written_data_.empty())
229 Вызывает written_data_.clear()
230 Вызывает written_data_.emplace_back(std::move(data))
233 Цикл — for (size_t i = 1; i < inputs_.size(); i++)
234   Вызывает written_data_.push_back(written_data_[0])
237 Вызывает DCHECK(written_data_.size() == inputs_.size())
```

<a id="sym-726739"></a>

## vraudio::Node::Output::AddInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 241 · function

```
void vraudio::Node::Output::AddInput(Input<T> * input)
```

Передаёт управление inputs_.insert с аргументами input. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 241–243

```
242 Вызывает inputs_.insert(input)
```

<a id="sym-726740"></a>

## vraudio::Node::Output::RemoveInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/node.h, строка 246 · function

```
bool vraudio::Node::Output::RemoveInput(Input<T> * input)
```

Границы Ctags · строки 246–254

```
247 Объявляет — auto it = inputs_.find(input);
248 Если (it == inputs_.end())
249   Возвращает false
252 Вызывает inputs_.erase(it)
253 Возвращает true
```

<a id="sym-726741"></a>

## vraudio::ProcessingNode::NodeInput::NodeInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.cc, строка 21 · function

```
vraudio::ProcessingNode::NodeInput::NodeInput(const std::vector<const AudioBuffer * > & input_vector)
```

Границы Ctags · строки 21–23

```
23 Пустое тело функции.
```

<a id="sym-726742"></a>

## vraudio::ProcessingNode::NodeInput::GetSingleInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.cc, строка 25 · function

```
const AudioBuffer * vraudio::ProcessingNode::NodeInput::GetSingleInput() const
```

Границы Ctags · строки 25–33

```
26 Если (input_vector_.size() == 1)
27   Возвращает input_vector_[0]
29 Если (input_vector_.size() > 1)
30   Операция — LOG(WARNING) << "GetSingleInput() called on multi buffer input"
32 Возвращает nullptr
```

<a id="sym-726743"></a>

## vraudio::ProcessingNode::NodeInput::GetInputBuffers

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.cc, строка 36 · function

```
const std::vector<const AudioBuffer * > & vraudio::ProcessingNode::NodeInput::GetInputBuffers() const
```

Границы Ctags · строки 36–38

```
37 Возвращает input_vector_
```

<a id="sym-726744"></a>

## vraudio::ProcessingNode::ProcessingNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.cc, строка 40 · function

```
vraudio::ProcessingNode::ProcessingNode()
```

AST · строки 40–41

```
41 Инициализирует — : Node(), output_stream_(this), process_on_no_input_(false)
41 Пустое тело функции.
```

<a id="sym-726745"></a>

## vraudio::ProcessingNode::Connect

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.cc, строка 43 · function

```
void vraudio::ProcessingNode::Connect(const std::shared_ptr<PublisherNodeType> & publisher_node)
```

AST · строки 43–47

```
45 Вызывает input_stream_.Connect(publisher_node->GetSharedNodePtr(), publisher_node->GetOutput())
```

<a id="sym-726746"></a>

## vraudio::ProcessingNode::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.cc, строка 49 · function

```
void vraudio::ProcessingNode::Process()
```

AST · строки 49–57

```
50 Объявляет — NodeInput input(input_stream_.Read());
51 Объявляет — const AudioBuffer* output = nullptr;
53 Если (process_on_no_input_ || !input.GetInputBuffers().empty())
54   Записывает в output значение AudioProcess(input)
56 Вызывает output_stream_.Write(output)
```

<a id="sym-726747"></a>

## vraudio::ProcessingNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.cc, строка 59 · function

```
bool vraudio::ProcessingNode::CleanUp()
```

AST · строки 59–62

```
60 Вызывает CallCleanUpOnInputNodes()
61 Возвращает (input_stream_.GetNumConnections() == 0)
```

<a id="sym-726748"></a>

## vraudio::ProcessingNode::EnableProcessOnEmptyInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.cc, строка 64 · function

```
void vraudio::ProcessingNode::EnableProcessOnEmptyInput(bool enable)
```

Выполняет присваивание process_on_no_input_ из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–66

```
65 Записывает в process_on_no_input_ значение enable
```

<a id="sym-726749"></a>

## vraudio::ProcessingNode::CallCleanUpOnInputNodes

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.cc, строка 68 · function

```
void vraudio::ProcessingNode::CallCleanUpOnInputNodes()
```

AST · строки 68–80

```
71 Объявляет — const auto connected_nodes = input_stream_.GetConnectedNodeOutputPairs();
72 Перебор — for (const auto& input_node : connected_nodes)
73   Объявляет — Output<const AudioBuffer*>* output = input_node.first;
74   Объявляет — std::shared_ptr<Node> node = input_node.second;
75   Объявляет — const bool is_ready_to_be_disconnected = node->CleanUp();
76   Если (is_ready_to_be_disconnected)
77     Вызывает input_stream_.Disconnect(output)
```

<a id="sym-726750"></a>

## vraudio::ProcessingNode::GetSharedNodePtr

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.cc, строка 82 · function

```
std::shared_ptr<Node> vraudio::ProcessingNode::GetSharedNodePtr()
```

Возвращает результат shared_from_this без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает shared_from_this()
```

<a id="sym-726751"></a>

## vraudio::ProcessingNode::GetOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.cc, строка 85 · function

```
Node::Output<const AudioBuffer * > * vraudio::ProcessingNode::GetOutput()
```

Применяет унарный оператор & к output_stream_ и возвращает результат.

AST · строки 85–87

```
86 Возвращает &output_stream_
```

<a id="sym-726752"></a>

## vraudio::ProcessingNode::NodeInput::NodeInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 45 · prototype

```
vraudio::ProcessingNode::NodeInput::NodeInput(const std::vector<const AudioBuffer * > & input_vector)
```

[Разбор связанной реализации](symbols-0727.md#sym-726741)

Комментарий исходника

```
Constructor.

@param input_vector Vector containing pointers to incoming
|AudioBuffer|s.
```

<a id="sym-726753"></a>

## vraudio::ProcessingNode::NodeInput::GetSingleInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 52 · prototype

```
const AudioBuffer * vraudio::ProcessingNode::NodeInput::GetSingleInput() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726742)

Комментарий исходника

```
Returns a nullptr if zero or more than one input buffers are available.
Otherwise a pointer to the single input |AudioBuffer| is returned. This
method should be used if only a single input |AudioBuffer| is expected.

@return Pointer to single input |AudioBuffer|.
```

<a id="sym-726754"></a>

## vraudio::ProcessingNode::NodeInput::GetInputBuffers

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 57 · prototype

```
const std::vector<const AudioBuffer * > & vraudio::ProcessingNode::NodeInput::GetInputBuffers() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726743)

Комментарий исходника

```
Returns vector with input |AudioBuffer|s.

@return Pointer to single input |AudioBuffer|.
```

<a id="sym-726755"></a>

## vraudio::ProcessingNode::NodeInput::NodeInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 60 · prototype

```
vraudio::ProcessingNode::NodeInput::NodeInput(const NodeInput & that)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-726756"></a>

## vraudio::ProcessingNode::ProcessingNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 67 · prototype

```
vraudio::ProcessingNode::ProcessingNode()
```

[Разбор связанной реализации](symbols-0727.md#sym-726744)

<a id="sym-726757"></a>

## vraudio::ProcessingNode::Connect

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 70 · prototype

```
void vraudio::ProcessingNode::Connect(const std::shared_ptr<PublisherNodeType> & publisher_node)
```

[Разбор связанной реализации](symbols-0727.md#sym-726745)

Комментарий исходника

```
SubscriberNode<InputType> implementation.
```

<a id="sym-726758"></a>

## vraudio::ProcessingNode::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 74 · prototype

```
void vraudio::ProcessingNode::Process()
```

[Разбор связанной реализации](symbols-0727.md#sym-726746)

Комментарий исходника

```
Node implementation.
```

<a id="sym-726759"></a>

## vraudio::ProcessingNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 75 · prototype

```
bool vraudio::ProcessingNode::CleanUp()
```

[Разбор связанной реализации](symbols-0727.md#sym-726747)

<a id="sym-726760"></a>

## vraudio::ProcessingNode::EnableProcessOnEmptyInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 80 · prototype

```
void vraudio::ProcessingNode::EnableProcessOnEmptyInput(bool enable)
```

[Разбор связанной реализации](symbols-0727.md#sym-726748)

Комментарий исходника

```
By default, calls to AudioProcess() are skipped in case of empty input
buffers. This enables this node to process audio buffers in the absence of
input data (which is needed for instance for a reverberation effect).
```

<a id="sym-726761"></a>

## vraudio::ProcessingNode::ProcessingNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 83 · prototype

```
vraudio::ProcessingNode::ProcessingNode(const ProcessingNode & that)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-726762"></a>

## vraudio::ProcessingNode::CallCleanUpOnInputNodes

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 87 · prototype

```
void vraudio::ProcessingNode::CallCleanUpOnInputNodes()
```

[Разбор связанной реализации](symbols-0727.md#sym-726749)

Комментарий исходника

```
Calls |CleanUp| on all connected input nodes.
```

<a id="sym-726763"></a>

## vraudio::ProcessingNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 95 · prototype

```
const AudioBuffer * vraudio::ProcessingNode::AudioProcess(const NodeInput & input)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-726764"></a>

## vraudio::ProcessingNode::GetSharedNodePtr

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 99 · prototype

```
std::shared_ptr<Node> vraudio::ProcessingNode::GetSharedNodePtr()
```

[Разбор связанной реализации](symbols-0727.md#sym-726750)

Комментарий исходника

```
PublisherNode<OutputType> implementation.
```

<a id="sym-726765"></a>

## vraudio::ProcessingNode::GetOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/processing_node.h, строка 100 · prototype

```
Node::Output<const AudioBuffer * > * vraudio::ProcessingNode::GetOutput()
```

[Разбор связанной реализации](symbols-0727.md#sym-726751)

<a id="sym-726766"></a>

## vraudio::PublisherNode::~PublisherNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/publisher_node.h, строка 36 · prototype

```
vraudio::PublisherNode::~PublisherNode()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-726767"></a>

## vraudio::PublisherNode::GetSharedNodePtr

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/publisher_node.h, строка 41 · prototype

```
std::shared_ptr<Node> vraudio::PublisherNode::GetSharedNodePtr()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-726768"></a>

## vraudio::PublisherNode::GetOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/publisher_node.h, строка 46 · prototype

```
Node::Output<OutputType> * vraudio::PublisherNode::GetOutput()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-726769"></a>

## vraudio::SinkNode::SinkNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/sink_node.cc, строка 23 · function

```
vraudio::SinkNode::SinkNode()
```

AST · строки 23–23

```
23 Инициализирует — : Node()
23 Пустое тело функции.
```

<a id="sym-726770"></a>

## vraudio::SinkNode::ReadInputs

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/sink_node.cc, строка 25 · function

```
const std::vector<const AudioBuffer * > & vraudio::SinkNode::ReadInputs()
```

Возвращает результат input_stream_.Read без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–27

```
26 Возвращает input_stream_.Read()
```

<a id="sym-726771"></a>

## vraudio::SinkNode::Connect

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/sink_node.cc, строка 29 · function

```
void vraudio::SinkNode::Connect(const std::shared_ptr<PublisherNodeType> & publisher_node)
```

AST · строки 29–33

```
31 Вызывает input_stream_.Connect(publisher_node->GetSharedNodePtr(), publisher_node->GetOutput())
```

<a id="sym-726772"></a>

## vraudio::SinkNode::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/sink_node.cc, строка 35 · function

```
void vraudio::SinkNode::Process()
```

AST · строки 35–37

```
36 Операция — LOG(FATAL) << "Process should not be called on audio sink node."
```

<a id="sym-726773"></a>

## vraudio::SinkNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/sink_node.cc, строка 39 · function

```
bool vraudio::SinkNode::CleanUp()
```

AST · строки 39–52

```
42 Объявляет — const auto connected_nodes = input_stream_.GetConnectedNodeOutputPairs();
43 Перебор — for (const auto& input_node : connected_nodes)
44   Объявляет — Output<const AudioBuffer*>* output = input_node.first;
45   Объявляет — std::shared_ptr<Node> node = input_node.second;
46   Объявляет — const bool is_orphaned = node->CleanUp();
47   Если (is_orphaned)
48     Вызывает input_stream_.Disconnect(output)
51 Возвращает false
```

<a id="sym-726774"></a>

## vraudio::SinkNode::SinkNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/sink_node.h, строка 34 · prototype

```
vraudio::SinkNode::SinkNode()
```

[Разбор связанной реализации](symbols-0727.md#sym-726769)

<a id="sym-726775"></a>

## vraudio::SinkNode::ReadInputs

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/sink_node.h, строка 39 · prototype

```
const std::vector<const AudioBuffer * > & vraudio::SinkNode::ReadInputs()
```

[Разбор связанной реализации](symbols-0727.md#sym-726770)

Комментарий исходника

```
Polls for data on all inputs of the sink node.

@return A vector of input data.
```

<a id="sym-726776"></a>

## vraudio::SinkNode::Connect

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/sink_node.h, строка 42 · prototype

```
void vraudio::SinkNode::Connect(const std::shared_ptr<PublisherNodeType> & publisher_node)
```

[Разбор связанной реализации](symbols-0727.md#sym-726771)

Комментарий исходника

```
SubscriberNode<AudioBuffer> implementation.
```

<a id="sym-726777"></a>

## vraudio::SinkNode::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/sink_node.h, строка 46 · prototype

```
void vraudio::SinkNode::Process()
```

[Разбор связанной реализации](symbols-0727.md#sym-726772)

Комментарий исходника

```
Node implementation.
```

<a id="sym-726778"></a>

## vraudio::SinkNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/sink_node.h, строка 47 · prototype

```
bool vraudio::SinkNode::CleanUp()
```

[Разбор связанной реализации](symbols-0727.md#sym-726773)

<a id="sym-726779"></a>

## vraudio::SinkNode::SinkNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/sink_node.h, строка 50 · prototype

```
vraudio::SinkNode::SinkNode(const SinkNode & that)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-726780"></a>

## vraudio::SourceNode::SourceNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.cc, строка 21 · function

```
vraudio::SourceNode::SourceNode()
```

AST · строки 21–22

```
22 Инициализирует — : Node(), output_stream_(this), end_of_stream_(false)
22 Пустое тело функции.
```

<a id="sym-726781"></a>

## vraudio::SourceNode::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.cc, строка 24 · function

```
void vraudio::SourceNode::Process()
```

AST · строки 24–27

```
25 Объявляет — const AudioBuffer* output = AudioProcess();
26 Вызывает output_stream_.Write(output)
```

<a id="sym-726782"></a>

## vraudio::SourceNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.cc, строка 29 · function

```
bool vraudio::SourceNode::CleanUp()
```

AST · строки 29–29

```
29 Возвращает end_of_stream_
```

<a id="sym-726783"></a>

## vraudio::SourceNode::GetSharedNodePtr

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.cc, строка 31 · function

```
std::shared_ptr<Node> vraudio::SourceNode::GetSharedNodePtr()
```

Возвращает результат shared_from_this без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–33

```
32 Возвращает shared_from_this()
```

<a id="sym-726784"></a>

## vraudio::SourceNode::GetOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.cc, строка 35 · function

```
Node::Output<const AudioBuffer * > * vraudio::SourceNode::GetOutput()
```

Применяет унарный оператор & к output_stream_ и возвращает результат.

AST · строки 35–37

```
36 Возвращает &output_stream_
```

<a id="sym-726785"></a>

## vraudio::SourceNode::MarkEndOfStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.cc, строка 39 · function

```
void vraudio::SourceNode::MarkEndOfStream()
```

Выполняет присваивание end_of_stream_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в end_of_stream_ значение true
```

<a id="sym-726786"></a>

## vraudio::SourceNode::SourceNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.h, строка 33 · prototype

```
vraudio::SourceNode::SourceNode()
```

[Разбор связанной реализации](symbols-0727.md#sym-726780)

<a id="sym-726787"></a>

## vraudio::SourceNode::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.h, строка 36 · prototype

```
void vraudio::SourceNode::Process()
```

[Разбор связанной реализации](symbols-0727.md#sym-726781)

Комментарий исходника

```
Node implementation.
```

<a id="sym-726788"></a>

## vraudio::SourceNode::CleanUp

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.h, строка 37 · prototype

```
bool vraudio::SourceNode::CleanUp()
```

[Разбор связанной реализации](symbols-0727.md#sym-726782)

<a id="sym-726789"></a>

## vraudio::SourceNode::GetSharedNodePtr

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.h, строка 40 · prototype

```
std::shared_ptr<Node> vraudio::SourceNode::GetSharedNodePtr()
```

[Разбор связанной реализации](symbols-0727.md#sym-726783)

Комментарий исходника

```
PublisherNode<OutputType> implementation.
```

<a id="sym-726790"></a>

## vraudio::SourceNode::GetOutput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.h, строка 41 · prototype

```
Node::Output<const AudioBuffer * > * vraudio::SourceNode::GetOutput()
```

[Разбор связанной реализации](symbols-0727.md#sym-726784)

<a id="sym-726791"></a>

## vraudio::SourceNode::MarkEndOfStream

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.h, строка 45 · prototype

```
void vraudio::SourceNode::MarkEndOfStream()
```

[Разбор связанной реализации](symbols-0727.md#sym-726785)

Комментарий исходника

```
Marks this node as being out of data and to be removed during the next
clean-up cycle.
```

<a id="sym-726792"></a>

## vraudio::SourceNode::SourceNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.h, строка 48 · prototype

```
vraudio::SourceNode::SourceNode(const SourceNode & that)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-726793"></a>

## vraudio::SourceNode::AudioProcess

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/source_node.h, строка 56 · prototype

```
const AudioBuffer * vraudio::SourceNode::AudioProcess()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-726794"></a>

## vraudio::SubscriberNode::~SubscriberNode

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/subscriber_node.h, строка 37 · prototype

```
vraudio::SubscriberNode::~SubscriberNode()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-726795"></a>

## vraudio::SubscriberNode::Connect

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/node/subscriber_node.h, строка 42 · prototype

```
void vraudio::SubscriberNode::Connect(const std::shared_ptr<PublisherNode<InputType>> & publisher_node)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-726796"></a>

## vraudio::BufferCrossfader::BufferCrossfader

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_crossfader.cc, строка 24 · function

```
vraudio::BufferCrossfader::BufferCrossfader(size_t num_frames)
```

AST · строки 24–36

```
25 Инициализирует — : crossfade_buffer_(kNumStereoChannels, num_frames)
26 Вызывает DCHECK_NE(num_frames, 0)
28 Объявляет — auto* fade_in_channel = &crossfade_buffer_[0];
29 Объявляет — auto* fade_out_channel = &crossfade_buffer_[1];
30 Цикл — for (size_t frame = 0; frame < num_frames; ++frame)
31   Объявляет — const float crossfade_factor = static_cast<float>(frame) / static_cast<float>(num_frames);
33   Записывает в (*fade_in_channel)[frame] значение crossfade_factor
34   Записывает в (*fade_out_channel)[frame] значение 1.0f - crossfade_factor
```

<a id="sym-726797"></a>

## vraudio::BufferCrossfader::ApplyLinearCrossfade

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_crossfader.cc, строка 38 · function

```
void vraudio::BufferCrossfader::ApplyLinearCrossfade(const AudioBuffer & input_fade_in,const AudioBuffer & input_fade_out,AudioBuffer * output) const
```

AST · строки 38–64

```
41 Вызывает DCHECK(output)
42 Вызывает DCHECK_NE(output, &input_fade_in)
43 Вызывает DCHECK_NE(output, &input_fade_out)
45 Объявляет — const size_t num_channels = input_fade_in.num_channels();
46 Объявляет — const size_t num_frames = input_fade_in.num_frames();
47 Вызывает DCHECK_EQ(num_channels, input_fade_out.num_channels())
48 Вызывает DCHECK_EQ(num_channels, output->num_channels())
49 Вызывает DCHECK_EQ(num_frames, input_fade_out.num_frames())
50 Вызывает DCHECK_EQ(num_frames, output->num_frames())
51 Вызывает DCHECK_EQ(num_frames, crossfade_buffer_.num_frames())
53 Объявляет — const auto* gain_fade_in_channel = crossfade_buffer_[0].begin();
54 Объявляет — const auto* gain_fade_out_channel = crossfade_buffer_[1].begin();
55 Цикл — for (size_t channel = 0; channel < num_channels; ++channel)
56   Объявляет — const auto* input_fade_in_channel = input_fade_in[channel].begin();
57   Объявляет — const auto* input_fade_out_channel = input_fade_out[channel].begin();
58   Объявляет — auto* output_channel = ((*output)[channel]).begin();
59   Вызывает MultiplyPointwise(num_frames, gain_fade_in_channel, input_fade_in_channel, output_channel)
61   Вызывает MultiplyAndAccumulatePointwise(num_frames, gain_fade_out_channel, input_fade_out_channel, output_channel)
```

<a id="sym-726798"></a>

## vraudio::BufferCrossfader::BufferCrossfader

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_crossfader.h, строка 28 · prototype

```
vraudio::BufferCrossfader::BufferCrossfader(size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726796)

<a id="sym-726799"></a>

## vraudio::BufferCrossfader::ApplyLinearCrossfade

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_crossfader.h, строка 37 · prototype

```
void vraudio::BufferCrossfader::ApplyLinearCrossfade(const AudioBuffer & input_fade_in,const AudioBuffer & input_fade_out,AudioBuffer * output) const
```

[Разбор связанной реализации](symbols-0727.md#sym-726797)

Комментарий исходника

```
Applies linear crossfade for given input buffers and stores the result in
|output| buffer. Note that, in-place processing is *not* supported by this
method, the output buffer must be different than the input buffers.

@param input_fade_in Input buffer to fade-in to.
@param input_fade_out Input buffer to fade-out from.
@param output Output buffer to store the crossfaded result.
```

<a id="sym-726800"></a>

## vraudio::BufferPartitioner::BufferPartitioner

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 28 · function

```
vraudio::BufferPartitioner::BufferPartitioner(size_t num_channels,size_t frames_per_buffer,NewBufferCallback buffer_callback)
```

AST · строки 28–36

```
31 Инициализирует — : num_channels_(num_channels), frames_per_buffer_(frames_per_buffer), buffer_callback_(std::move(buffer_callback)), current_buffer_ptr_(nullptr), current_buffer_write_position_frames_(0), planar_channel_ptrs_(num_channels)
36 Пустое тело функции.
```

<a id="sym-726801"></a>

## vraudio::BufferPartitioner::GetNumGeneratedBuffersForNumInputFrames

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 38 · function

```
size_t vraudio::BufferPartitioner::GetNumGeneratedBuffersForNumInputFrames(size_t num_input_frames) const
```

AST · строки 38–42

```
40 Возвращает (current_buffer_write_position_frames_ + num_input_frames) / frames_per_buffer_
```

<a id="sym-726802"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 44 · function

```
void vraudio::BufferPartitioner::AddBuffer(const int16 * interleaved_buffer,size_t num_channels,size_t num_frames)
```

AST · строки 44–48

```
46 Вызывает AddBufferTemplated<const int16*>(interleaved_buffer, num_channels, num_frames)
```

<a id="sym-726803"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 50 · function

```
void vraudio::BufferPartitioner::AddBuffer(const float * interleaved_buffer,size_t num_channels,size_t num_frames)
```

AST · строки 50–54

```
52 Вызывает AddBufferTemplated<const float*>(interleaved_buffer, num_channels, num_frames)
```

<a id="sym-726804"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 56 · function

```
void vraudio::BufferPartitioner::AddBuffer(const float * const * planar_buffer,size_t num_channels,size_t num_frames)
```

AST · строки 56–60

```
58 Вызывает AddBufferTemplated<const float* const*>(planar_buffer, num_channels, num_frames)
```

<a id="sym-726805"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 62 · function

```
void vraudio::BufferPartitioner::AddBuffer(const int16 * const * planar_buffer,size_t num_channels,size_t num_frames)
```

AST · строки 62–66

```
64 Вызывает AddBufferTemplated<const int16* const*>(planar_buffer, num_channels, num_frames)
```

<a id="sym-726806"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 68 · function

```
void vraudio::BufferPartitioner::AddBuffer(const AudioBuffer & audio_buffer)
```

AST · строки 68–70

```
69 Вызывает AddBuffer(audio_buffer.num_frames(), audio_buffer)
```

<a id="sym-726807"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 72 · function

```
void vraudio::BufferPartitioner::AddBuffer(size_t num_valid_frames,const AudioBuffer & audio_buffer)
```

AST · строки 72–81

```
74 Вызывает DCHECK_EQ(audio_buffer.num_channels(), num_channels_)
75 Вызывает DCHECK_LE(num_valid_frames, audio_buffer.num_frames())
76 Цикл — for (size_t channel = 0; channel < num_channels_; ++channel)
77   Записывает в planar_channel_ptrs_[channel] значение &audio_buffer[channel][0]
79 Вызывает AddBuffer(planar_channel_ptrs_.data(), audio_buffer.num_channels(), num_valid_frames)
```

<a id="sym-726808"></a>

## vraudio::BufferPartitioner::GetNumBufferedFrames

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 83 · function

```
size_t vraudio::BufferPartitioner::GetNumBufferedFrames() const
```

AST · строки 83–85

```
84 Возвращает current_buffer_write_position_frames_
```

<a id="sym-726809"></a>

## vraudio::BufferPartitioner::Flush

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 87 · function

```
size_t vraudio::BufferPartitioner::Flush()
```

AST · строки 87–104

```
88 Если (current_buffer_write_position_frames_ == 0 || current_buffer_ptr_ == nullptr)
90   Возвращает 0
92 Вызывает DCHECK_LE(current_buffer_write_position_frames_, current_buffer_ptr_->num_frames())
94 Объявляет — const size_t num_zeropadded_frames = current_buffer_ptr_->num_frames() - current_buffer_write_position_frames_;
96 Перебор — for (AudioBuffer::Channel& channel : *current_buffer_ptr_)
97   Вызывает DCHECK_LE(current_buffer_write_position_frames_, channel.size())
98   Вызывает std::fill(channel.begin() + current_buffer_write_position_frames_, channel.end(), 0.0f)
101 Записывает в current_buffer_ptr_ значение buffer_callback_(current_buffer_ptr_)
102 Записывает в current_buffer_write_position_frames_ значение 0
103 Возвращает num_zeropadded_frames
```

<a id="sym-726810"></a>

## vraudio::BufferPartitioner::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 106 · function

```
void vraudio::BufferPartitioner::Clear()
```

AST · строки 106–109

```
107 Записывает в current_buffer_ptr_ значение nullptr
108 Записывает в current_buffer_write_position_frames_ значение 0
```

<a id="sym-726811"></a>

## vraudio::BufferPartitioner::AddBufferTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.cc, строка 112 · function

```
void vraudio::BufferPartitioner::AddBufferTemplated(BufferType buffer,size_t num_channels,size_t num_frames)
```

AST · строки 112–158

```
115 Вызывает DCHECK_EQ(num_channels, num_channels_)
117 Объявляет — size_t input_read_frame = 0;
118 Цикл с условием — while (input_read_frame < num_frames)
119   Если (current_buffer_ptr_ == nullptr)
120     Записывает в current_buffer_ptr_ значение buffer_callback_(nullptr)
121     Если (current_buffer_ptr_ == nullptr)
122       Операция — LOG(WARNING) << "No input buffer received"
123       Завершает вызов без значения
125     Вызывает DCHECK_EQ(current_buffer_ptr_->num_frames(), frames_per_buffer_)
126     Вызывает DCHECK_EQ(current_buffer_ptr_->num_channels(), num_channels_)
127     Записывает в current_buffer_write_position_frames_ значение 0
129   Вызывает DCHECK_GT(frames_per_buffer_, current_buffer_write_position_frames_)
130   Объявляет — const size_t remaining_frames_in_temp_buffer = frames_per_buffer_ - current_buffer_write_position_frames_;
132   Объявляет — const size_t remaining_frames_in_input_buffer = num_frames - input_read_frame;
134   Объявляет — const size_t num_frames_to_process = std::min( remaining_frames_in_temp_buffer, remaining_frames_in_input_buffer);
137   Вызывает FillAudioBufferWithOffset(buffer, num_frames, num_channels_, input_read_frame, current_buffer_write_position_frames_, num_frames_to_process, current_buffer_ptr_)
142   Обновляет input_read_frame операцией += с num_frames_to_process
145   Обновляет current_buffer_write_position_frames_ операцией += с num_frames_to_process
146   Если (current_buffer_write_position_frames_ == frames_per_buffer_)
148     Записывает в current_buffer_ptr_ значение buffer_callback_(current_buffer_ptr_)
149     Записывает в current_buffer_write_position_frames_ значение 0
150     Если (current_buffer_ptr_ == nullptr)
151       Операция — LOG(WARNING) << "No input buffer received"
152       Завершает вызов без значения
154     Вызывает DCHECK_EQ(current_buffer_ptr_->num_frames(), frames_per_buffer_)
155     Вызывает DCHECK_EQ(current_buffer_ptr_->num_channels(), num_channels_)
```

<a id="sym-726812"></a>

## vraudio::BufferPartitioner::BufferPartitioner

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 43 · prototype

```
vraudio::BufferPartitioner::BufferPartitioner(size_t num_channels,size_t frames_per_buffer,NewBufferCallback buffer_callback)
```

[Разбор связанной реализации](symbols-0727.md#sym-726800)

Комментарий исходника

```
Constructor.

@param num_channels Number of audio channels in input and output buffers.
@param frames_per_buffer Number of frames in output |AudioBuffer|s.
@param buffer_callback Callback to receive output |AudioBuffer|s.
```

<a id="sym-726813"></a>

## vraudio::BufferPartitioner::GetNumGeneratedBuffersForNumInputFrames

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 51 · prototype

```
size_t vraudio::BufferPartitioner::GetNumGeneratedBuffersForNumInputFrames(size_t num_input_frames) const
```

[Разбор связанной реализации](symbols-0727.md#sym-726801)

Комментарий исходника

```
Predicts the number of generated buffers for a given number of input frames
and based on the current fill state of the internal |temp_buffer_|.

@param num_input_frames Number of input frames.
@return Number of generated output buffers.
```

<a id="sym-726814"></a>

## vraudio::BufferPartitioner::GetNumBufferedFrames

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 54 · prototype

```
size_t vraudio::BufferPartitioner::GetNumBufferedFrames() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726808)

Комментарий исходника

```
Returns the number of buffered frames in internal |temp_buffer_|.
```

<a id="sym-726815"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 62 · prototype

```
void vraudio::BufferPartitioner::AddBuffer(const int16 * interleaved_buffer,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726802)

Комментарий исходника

```
Adds an interleaved int16 input buffer. This method triggers
|NewBufferCallback| whenever a new |AudioBuffer| has been generated.

@param interleaved_buffer Interleaved input buffer.
@param num_channels Number of channels in input buffer.
@param num_frames Number of frames in input buffer.
```

<a id="sym-726816"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 71 · prototype

```
void vraudio::BufferPartitioner::AddBuffer(const float * interleaved_buffer,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726803)

Комментарий исходника

```
Adds an interleaved float input buffer. This method triggers
|NewBufferCallback| whenever a new |AudioBuffer| has been generated.

@param interleaved_buffer Interleaved input buffer.
@param num_channels Number of channels in input buffer.
@param num_frames Number of frames in input buffer.
```

<a id="sym-726817"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 80 · prototype

```
void vraudio::BufferPartitioner::AddBuffer(const float * const * planar_buffer,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726804)

Комментарий исходника

```
Adds a planar float input buffer. This method triggers
|NewBufferCallback| whenever a new |AudioBuffer| has been generated.

@param planar_buffer Pointer to array of pointers for each audio channel.
@param num_channels Number of channels in input buffer.
@param num_frames Number of frames in input buffer.
```

<a id="sym-726818"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 89 · prototype

```
void vraudio::BufferPartitioner::AddBuffer(const int16 * const * planar_buffer,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726805)

Комментарий исходника

```
Adds a planar int16 input buffer. This method triggers
|NewBufferCallback| whenever a new |AudioBuffer| has been generated.

@param planar_buffer Pointer to array of pointers for each audio channel.
@param num_channels Number of channels in input buffer.
@param num_frames Number of frames in input buffer.
```

<a id="sym-726819"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 96 · prototype

```
void vraudio::BufferPartitioner::AddBuffer(const AudioBuffer & audio_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726806)

Комментарий исходника

```
Adds an |AudioBuffer|. This method triggers |NewBufferCallback| whenever a
new |AudioBuffer| has been generated.

@param audio_buffer Planar |AudioBuffer| input.
```

<a id="sym-726820"></a>

## vraudio::BufferPartitioner::AddBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 105 · prototype

```
void vraudio::BufferPartitioner::AddBuffer(size_t num_valid_frames,const AudioBuffer & audio_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726807)

Комментарий исходника

```
Adds an |AudioBuffer| and specifies how many of that audio buffers frames
are valid. This method triggers |NewBufferCallback| whenever a new
|AudioBuffer| has been generated.

@param num_valid_frames Indicates the number of frames which are actually
valid in the audio buffer passed. Frames after this will be ignored.
@param audio_buffer Planar |AudioBuffer| input.
```

<a id="sym-726821"></a>

## vraudio::BufferPartitioner::Flush

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 112 · prototype

```
size_t vraudio::BufferPartitioner::Flush()
```

[Разбор связанной реализации](symbols-0727.md#sym-726809)

Комментарий исходника

```
Flushes the internal temporary |AudioBuffer| by filling the remaining
audio frames with silence.

@return Number of zero padded audio frames. Zero if the internal buffer
is empty.
```

<a id="sym-726822"></a>

## vraudio::BufferPartitioner::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 115 · prototype

```
void vraudio::BufferPartitioner::Clear()
```

[Разбор связанной реализации](symbols-0727.md#sym-726810)

Комментарий исходника

```
Clears internal temporary buffer that holds remaining audio frames.
```

<a id="sym-726823"></a>

## vraudio::BufferPartitioner::AddBufferTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_partitioner.h, строка 127 · prototype

```
void vraudio::BufferPartitioner::AddBufferTemplated(BufferType buffer,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726811)

Комментарий исходника

```
Adds an interleaved and planar float and int16 input buffer as well as
planar |AudioBuffer| input. This method triggers |NewBufferCallback|
whenever a new |AudioBuffer| has been generated.

@tparam BufferType Input buffer type.
@param buffer Input buffer.
@param num_channels Number of channels in input buffer.
@param num_frames Number of frames in input buffer.
```

<a id="sym-726824"></a>

## vraudio::BufferUnpartitioner::BufferUnpartitioner

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.cc, строка 29 · function

```
vraudio::BufferUnpartitioner::BufferUnpartitioner(size_t num_channels,size_t frames_per_buffer,GetBufferCallback buffer_callback)
```

Границы Ctags · строки 29–42

```
40 Вызывает DCHECK_GT(frames_per_buffer_, 0)
41 Вызывает DCHECK_GT(num_channels, 0)
```

<a id="sym-726825"></a>

## vraudio::BufferUnpartitioner::GetNumBuffersRequestedForNumInputFrames

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.cc, строка 44 · function

```
size_t vraudio::BufferUnpartitioner::GetNumBuffersRequestedForNumInputFrames(size_t num_output_frames) const
```

AST · строки 44–52

```
46 Если (num_output_frames == 0)
47   Возвращает 0
49 Возвращает (num_output_frames - GetNumFramesAvailableInBuffer() + frames_per_buffer_ - 1) / frames_per_buffer_
```

<a id="sym-726826"></a>

## vraudio::BufferUnpartitioner::GetBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.cc, строка 54 · function

```
size_t vraudio::BufferUnpartitioner::GetBuffer(int16 * output_buffer,size_t num_channels,size_t num_frames)
```

AST · строки 54–57

```
56 Возвращает GetBufferTemplated<int16*>(output_buffer, num_channels, num_frames)
```

<a id="sym-726827"></a>

## vraudio::BufferUnpartitioner::GetBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.cc, строка 59 · function

```
size_t vraudio::BufferUnpartitioner::GetBuffer(float * output_buffer,size_t num_channels,size_t num_frames)
```

AST · строки 59–62

```
61 Возвращает GetBufferTemplated<float*>(output_buffer, num_channels, num_frames)
```

<a id="sym-726828"></a>

## vraudio::BufferUnpartitioner::GetBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.cc, строка 64 · function

```
size_t vraudio::BufferUnpartitioner::GetBuffer(int16 ** output_buffer,size_t num_channels,size_t num_frames)
```

AST · строки 64–67

```
66 Возвращает GetBufferTemplated<int16**>(output_buffer, num_channels, num_frames)
```

<a id="sym-726829"></a>

## vraudio::BufferUnpartitioner::GetBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.cc, строка 69 · function

```
size_t vraudio::BufferUnpartitioner::GetBuffer(float ** output_buffer,size_t num_channels,size_t num_frames)
```

AST · строки 69–72

```
71 Возвращает GetBufferTemplated<float**>(output_buffer, num_channels, num_frames)
```

<a id="sym-726830"></a>

## vraudio::BufferUnpartitioner::GetNumBufferedFrames

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.cc, строка 74 · function

```
size_t vraudio::BufferUnpartitioner::GetNumBufferedFrames() const
```

AST · строки 74–76

```
75 Возвращает current_buffer_read_offset_frames_
```

<a id="sym-726831"></a>

## vraudio::BufferUnpartitioner::GetNumFramesAvailableInBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.cc, строка 78 · function

```
size_t vraudio::BufferUnpartitioner::GetNumFramesAvailableInBuffer() const
```

AST · строки 78–86

```
79 Если (current_input_buffer_ == nullptr)
80   Возвращает 0
82 Вызывает DCHECK_GE(current_input_buffer_->num_frames(), current_buffer_read_offset_frames_)
84 Возвращает current_input_buffer_->num_frames() - current_buffer_read_offset_frames_
```

<a id="sym-726832"></a>

## vraudio::BufferUnpartitioner::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.cc, строка 88 · function

```
void vraudio::BufferUnpartitioner::Clear()
```

AST · строки 88–91

```
89 Записывает в current_input_buffer_ значение nullptr
90 Записывает в current_buffer_read_offset_frames_ значение 0
```

<a id="sym-726833"></a>

## vraudio::BufferUnpartitioner::GetBufferTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.cc, строка 94 · function

```
size_t vraudio::BufferUnpartitioner::GetBufferTemplated(BufferType buffer,size_t num_channels,size_t num_frames)
```

AST · строки 94–133

```
97 Вызывает DCHECK_EQ(num_channels, num_channels_)
99 Объявляет — size_t num_copied_frames = 0;
100 Цикл с условием — while (num_copied_frames < num_frames)
101   Если (current_input_buffer_ == nullptr)
102     Записывает в current_input_buffer_ значение buffer_callback_()
103     Если (current_input_buffer_ == nullptr)
105       Возвращает num_copied_frames
107     Вызывает DCHECK_EQ(frames_per_buffer_, current_input_buffer_->num_frames())
108     Записывает в current_buffer_read_offset_frames_ значение 0
110   Вызывает DCHECK_GE(frames_per_buffer_, current_buffer_read_offset_frames_)
111   Объявляет — const size_t remaining_frames_in_input_buffer = num_frames - num_copied_frames;
113   Вызывает DCHECK_GE(current_input_buffer_->num_frames(), current_buffer_read_offset_frames_)
115   Объявляет — const size_t num_frames_to_process = std::min(current_input_buffer_->num_frames() - current_buffer_read_offset_frames_, remaining_frames_in_input_buffer);
120   Вызывает FillExternalBufferWithOffset( *current_input_buffer_, current_buffer_read_offset_frames_, buffer, num_frames, num_channels, num_copied_frames, num_frames_to_process)
124   Обновляет num_copied_frames операцией += с num_frames_to_process
126   Обновляет current_buffer_read_offset_frames_ операцией += с num_frames_to_process
127   Если (current_buffer_read_offset_frames_ == current_input_buffer_->num_frames())
129     Записывает в current_input_buffer_ значение nullptr
132 Возвращает num_copied_frames
```

<a id="sym-726834"></a>

## vraudio::BufferUnpartitioner::BufferUnpartitioner

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.h, строка 40 · prototype

```
vraudio::BufferUnpartitioner::BufferUnpartitioner(size_t num_channels,size_t frames_per_buffer,GetBufferCallback buffer_callback)
```

[Разбор связанной реализации](symbols-0727.md#sym-726824)

Комментарий исходника

```
Constructor.

@param num_channels Number of audio channels in input and output buffers.
@param frames_per_buffer Number of frames per input buffer.
@param buffer_callback Callback to receive output |AudioBuffer|s.
```

<a id="sym-726835"></a>

## vraudio::BufferUnpartitioner::GetNumBuffersRequestedForNumInputFrames

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.h, строка 48 · prototype

```
size_t vraudio::BufferUnpartitioner::GetNumBuffersRequestedForNumInputFrames(size_t num_output_frames) const
```

[Разбор связанной реализации](symbols-0727.md#sym-726825)

Комментарий исходника

```
Returns the number of input buffers required for a given number of output
frames and based on the current fill state of the internal |temp_buffer_|.

@param num_output_frames Number of output frames.
@return Number of required input |AudioBuffer|s.
```

<a id="sym-726836"></a>

## vraudio::BufferUnpartitioner::GetNumBufferedFrames

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.h, строка 52 · prototype

```
size_t vraudio::BufferUnpartitioner::GetNumBufferedFrames() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726830)

Комментарий исходника

```
Returns the number of buffered frames in internal |temp_buffer_|.
```

<a id="sym-726837"></a>

## vraudio::BufferUnpartitioner::GetBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.h, строка 61 · prototype

```
size_t vraudio::BufferUnpartitioner::GetBuffer(int16 * output_buffer,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726826)

Комментарий исходника

```
Requests an interleaved int16 output buffer. This method triggers
|GetBufferCallback|.

@param output_buffer Interleaved output buffer to write to.
@param num_channels Number of channels in output buffer.
@param num_frames Number of frames in output buffer.
@return Number of frames actually written.
```

<a id="sym-726838"></a>

## vraudio::BufferUnpartitioner::GetBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.h, строка 71 · prototype

```
size_t vraudio::BufferUnpartitioner::GetBuffer(float * output_buffer,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726827)

Комментарий исходника

```
Requests an interleaved float output buffer. This method triggers
|GetBufferCallback|.

@param output_buffer Interleaved output buffer to write to.
@param num_channels Number of channels in output buffer.
@param num_frames Number of frames in output buffer.
@return Number of frames actually written.
```

<a id="sym-726839"></a>

## vraudio::BufferUnpartitioner::GetBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.h, строка 81 · prototype

```
size_t vraudio::BufferUnpartitioner::GetBuffer(int16 ** output_buffer,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726828)

Комментарий исходника

```
Requests a planar int16 output buffer. This method triggers
|GetBufferCallback|.

@param output_buffer Planar output buffer to write to.
@param num_channels Number of channels in output buffer.
@param num_frames Number of frames in output buffer.
@return Number of frames actually written.
```

<a id="sym-726840"></a>

## vraudio::BufferUnpartitioner::GetBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.h, строка 91 · prototype

```
size_t vraudio::BufferUnpartitioner::GetBuffer(float ** output_buffer,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726829)

Комментарий исходника

```
Requests a planar float output buffer. This method triggers
|GetBufferCallback|.

@param output_buffer Planar output buffer to write to.
@param num_channels Number of channels in output buffer.
@param num_frames Number of frames in output buffer.
@return Number of frames actually written.
```

<a id="sym-726841"></a>

## vraudio::BufferUnpartitioner::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.h, строка 95 · prototype

```
void vraudio::BufferUnpartitioner::Clear()
```

[Разбор связанной реализации](symbols-0727.md#sym-726832)

Комментарий исходника

```
Clears internal temporary buffer that holds remaining audio frames.
```

<a id="sym-726842"></a>

## vraudio::BufferUnpartitioner::GetNumFramesAvailableInBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.h, строка 102 · prototype

```
size_t vraudio::BufferUnpartitioner::GetNumFramesAvailableInBuffer() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726831)

Комментарий исходника

```
Returns the number of frames that are buffered in |current_input_buffer_|.

@return Number of frames in |current_input_buffer_|. If
|current_input_buffer_| is undefined, it returns 0.
```

<a id="sym-726843"></a>

## vraudio::BufferUnpartitioner::GetBufferTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/buffer_unpartitioner.h, строка 114 · prototype

```
size_t vraudio::BufferUnpartitioner::GetBufferTemplated(BufferType buffer,size_t num_channels,size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726833)

Комментарий исходника

```
Writes output buffer into target buffer. Supported buffer types are planar
and interleaved floating point abd interleaved int16 output. This method
triggers |GetBufferCallback|.

@tparam BufferType Output buffer type.
@param buffer Output buffer to write to.
@param num_channels Number of channels in output buffer.
@param num_frames Number of frames in output buffer.
@return Number of frames actually written.
```

<a id="sym-726844"></a>

## vraudio::LocklessTaskQueue::LocklessTaskQueue

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.cc, строка 42 · function

```
vraudio::LocklessTaskQueue::LocklessTaskQueue(size_t max_tasks)
```

AST · строки 42–45

```
42 Инициализирует — : max_tasks_(max_tasks)
43 Вызывает CHECK_GT(max_tasks, 0U)
44 Вызывает Init(max_tasks)
```

<a id="sym-726845"></a>

## vraudio::LocklessTaskQueue::~LocklessTaskQueue

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.cc, строка 47 · function

```
vraudio::LocklessTaskQueue::~LocklessTaskQueue()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает Clear()
```

<a id="sym-726846"></a>

## vraudio::LocklessTaskQueue::Post

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.cc, строка 49 · function

```
void vraudio::LocklessTaskQueue::Post(Task && task)
```

AST · строки 49–58

```
50 Объявляет — std::lock_guard<std::mutex> scope_lock(tasks_mutex_);
51 Объявляет — Node* const free_node = PopNodeFromList(&free_list_head_);
52 Если (free_node == nullptr)
53   Операция — LOG(WARNING) << "Queue capacity reached - dropping task"
54   Завершает вызов без значения
56 Записывает в free_node->task значение std::move(task)
57 Вызывает PushNodeToList(&task_list_head_, free_node)
```

<a id="sym-726847"></a>

## vraudio::LocklessTaskQueue::Execute

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.cc, строка 60 · function

```
void vraudio::LocklessTaskQueue::Execute()
```

AST · строки 60–63

```
61 Объявляет — Node* const old_task_list_head_ptr = task_list_head_.exchange(nullptr);
62 Вызывает ProcessTaskList(old_task_list_head_ptr, true /*execute_tasks*/)
```

<a id="sym-726848"></a>

## vraudio::LocklessTaskQueue::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.cc, строка 65 · function

```
void vraudio::LocklessTaskQueue::Clear()
```

AST · строки 65–68

```
66 Объявляет — Node* const old_task_list_head_ptr = task_list_head_.exchange(nullptr);
67 Вызывает ProcessTaskList(old_task_list_head_ptr, false /*execute_tasks*/)
```

<a id="sym-726849"></a>

## vraudio::LocklessTaskQueue::PushNodeToList

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.cc, строка 70 · function

```
void vraudio::LocklessTaskQueue::PushNodeToList(std::atomic<Node * > * list_head,Node * node)
```

AST · строки 70–81

```
72 Вызывает DCHECK(list_head)
73 Вызывает DCHECK(node)
74 Объявляет — Node* list_head_ptr;
75 Тело цикла — do
76   Записывает в list_head_ptr значение list_head->load()
77   Записывает в node->next значение list_head_ptr
75 Условие продолжения — (!std::atomic_compare_exchange_strong_explicit( list_head, &list_head_ptr, node, std::memory_order_release, std::memory_order_relaxed))
```

<a id="sym-726850"></a>

## vraudio::LocklessTaskQueue::PopNodeFromList

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.cc, строка 83 · function

```
LocklessTaskQueue::Node * vraudio::LocklessTaskQueue::PopNodeFromList(std::atomic<Node * > * list_head)
```

AST · строки 83–99

```
85 Вызывает DCHECK(list_head)
86 Объявляет — Node* list_head_ptr;
87 Объявляет — Node* list_head_next_ptr;
88 Тело цикла — do
89   Записывает в list_head_ptr значение list_head->load()
90   Если (list_head_ptr == nullptr)
92     Возвращает nullptr
94   Записывает в list_head_next_ptr значение list_head_ptr->next.load()
88 Условие продолжения — (!std::atomic_compare_exchange_strong_explicit( list_head, &list_head_ptr, list_head_next_ptr, std::memory_order_relaxed, std::memory_order_relaxed))
98 Возвращает list_head_ptr
```

<a id="sym-726851"></a>

## vraudio::LocklessTaskQueue::ProcessTaskList

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.cc, строка 101 · function

```
void vraudio::LocklessTaskQueue::ProcessTaskList(Node * list_head,bool execute)
```

AST · строки 101–133

```
102 Объявляет — std::lock_guard<std::mutex> scope_lock(tasks_mutex_);
104 Объявляет — Node* node_itr = list_head;
105 Цикл с условием — while (node_itr != nullptr)
106   Объявляет — Node* next_node_ptr = node_itr->next;
107   Если (temp_tasks_.size() < max_tasks_)
108     Вызывает temp_tasks_.emplace_back(std::move(node_itr->task))
109   Иначе
110     Операция — LOG(WARNING) << "temp_tasks_ vector size is larger than max_tasks_, dropping all remaining tasks"
113   Записывает в node_itr->task значение Task()
114   Вызывает PushNodeToList(&free_list_head_, node_itr)
115   Записывает в node_itr значение next_node_ptr
118 Если (execute)
120   Цикл — for (std::vector<Task>::reverse_iterator task_itr = temp_tasks_.rbegin(); task_itr != temp_tasks_.rend(); ++task_itr)
122     Если (*task_itr != nullptr)
123       Вызывает (*task_itr)()
127 Вызывает temp_tasks_.clear()
128 Объявляет — static bool bHasWarned = false;
129 Если (bHasWarned && max_tasks_ && !temp_tasks_.capacity())
130   Операция — LOG(WARNING) << "std::vector::clear() on this platform has zero'd out the temp_tasks_ capacity, (this will cause re-allocation in every ProcessTaskList call)"
131   Записывает в bHasWarned значение false
```

<a id="sym-726852"></a>

## vraudio::LocklessTaskQueue::Init

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.cc, строка 135 · function

```
void vraudio::LocklessTaskQueue::Init(size_t num_nodes)
```

AST · строки 135–149

```
136 Объявляет — std::lock_guard<std::mutex> scope_lock(tasks_mutex_);
137 Вызывает nodes_.resize(num_nodes)
138 Вызывает temp_tasks_.reserve(num_nodes)
141 Записывает в free_list_head_ значение &nodes_[0]
142 Цикл — for (size_t i = 0; i < num_nodes - 1; ++i)
143   Записывает в nodes_[i].next значение &nodes_[i + 1]
145 Записывает в nodes_[num_nodes - 1].next значение nullptr
148 Записывает в task_list_head_ значение nullptr
```

<a id="sym-726853"></a>

## vraudio::LocklessTaskQueue::LocklessTaskQueue

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.h, строка 56 · prototype

```
vraudio::LocklessTaskQueue::LocklessTaskQueue(size_t max_tasks)
```

[Разбор связанной реализации](symbols-0727.md#sym-726844)

Комментарий исходника

```
Constructor. Preallocates nodes on the task queue list.

@param max_tasks Maximum number of tasks on the task queue.
```

<a id="sym-726854"></a>

## vraudio::LocklessTaskQueue::~LocklessTaskQueue

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.h, строка 58 · prototype

```
vraudio::LocklessTaskQueue::~LocklessTaskQueue()
```

[Разбор связанной реализации](symbols-0727.md#sym-726845)

<a id="sym-726855"></a>

## vraudio::LocklessTaskQueue::Post

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.h, строка 63 · prototype

```
void vraudio::LocklessTaskQueue::Post(Task && task)
```

[Разбор связанной реализации](symbols-0727.md#sym-726846)

Комментарий исходника

```
Posts a new task to task queue.

@param task Task to process.
```

<a id="sym-726856"></a>

## vraudio::LocklessTaskQueue::Execute

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.h, строка 66 · prototype

```
void vraudio::LocklessTaskQueue::Execute()
```

[Разбор связанной реализации](symbols-0727.md#sym-726847)

Комментарий исходника

```
Executes all tasks on the task queue.
```

<a id="sym-726857"></a>

## vraudio::LocklessTaskQueue::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.h, строка 69 · prototype

```
void vraudio::LocklessTaskQueue::Clear()
```

[Разбор связанной реализации](symbols-0727.md#sym-726848)

Комментарий исходника

```
Removes all tasks on the task queue.
```

<a id="sym-726858"></a>

## vraudio::LocklessTaskQueue::Node::Node

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.h, строка 74 · prototype

```
vraudio::LocklessTaskQueue::Node::Node()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-726859"></a>

## vraudio::LocklessTaskQueue::Node::Node

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.h, строка 77 · function

```
vraudio::LocklessTaskQueue::Node::Node(const Node &)
```

AST · строки 77–77

```
77 Инициализирует — : next()
77 Пустое тело функции.
```

<a id="sym-726860"></a>

## vraudio::LocklessTaskQueue::PushNodeToList

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.h, строка 90 · prototype

```
void vraudio::LocklessTaskQueue::PushNodeToList(std::atomic<Node * > * list_head,Node * node)
```

[Разбор связанной реализации](symbols-0727.md#sym-726849)

Комментарий исходника

```
Pushes a node to the front of a list.

@param list_head Pointer to list head.
@param node Node to be pushed to the front of the list.
```

<a id="sym-726861"></a>

## vraudio::LocklessTaskQueue::PopNodeFromList

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.h, строка 96 · prototype

```
Node * vraudio::LocklessTaskQueue::PopNodeFromList(std::atomic<Node * > * list_head)
```

[Разбор связанной реализации](symbols-0727.md#sym-726850)

Комментарий исходника

```
Pops a node from the front of a list.

@param list_head Pointer to list head.
@return Front node, nullptr if list is empty.
```

<a id="sym-726862"></a>

## vraudio::LocklessTaskQueue::ProcessTaskList

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.h, строка 103 · prototype

```
void vraudio::LocklessTaskQueue::ProcessTaskList(Node * list_head,bool execute)
```

[Разбор связанной реализации](symbols-0727.md#sym-726851)

Комментарий исходника

```
Iterates over list and moves all tasks to |temp_tasks_| to be executed in
FIFO order. All processed nodes are pushed back to the free list.

@param list_head Head node of list to be processed.
@param execute If true, tasks on task list are executed.
```

<a id="sym-726863"></a>

## vraudio::LocklessTaskQueue::Init

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/lockless_task_queue.h, строка 108 · prototype

```
void vraudio::LocklessTaskQueue::Init(size_t num_nodes)
```

[Разбор связанной реализации](symbols-0727.md#sym-726852)

Комментарий исходника

```
Initializes task queue structures and preallocates task queue nodes.

@param num_nodes Number of nodes to be initialized on free list.
```

<a id="sym-726864"></a>

## vraudio::OggVorbisRecorder::OggVorbisRecorder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/ogg_vorbis_recorder.cc, строка 24 · function

```
vraudio::OggVorbisRecorder::OggVorbisRecorder(int sample_rate_hz,size_t num_channels,size_t num_frames,size_t max_num_buffers)
```

AST · строки 24–37

```
26 Инициализирует — : sample_rate_hz_(sample_rate_hz), num_channels_(num_channels), num_frames_(num_frames), max_num_buffers_(max_num_buffers), temp_data_channel_ptrs_(num_channels), crossfader_(num_frames_), crossfade_buffer_(num_channels_, num_frames_)
33 Вызывает DCHECK_GT(sample_rate_hz_, 0)
34 Вызывает DCHECK_NE(num_channels_, 0U)
35 Вызывает DCHECK_NE(num_frames_, 0U)
36 Вызывает CHECK_NE(max_num_buffers_, 0U)
```

<a id="sym-726865"></a>

## vraudio::OggVorbisRecorder::AddInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/ogg_vorbis_recorder.cc, строка 39 · function

```
void vraudio::OggVorbisRecorder::AddInput(std::unique_ptr<AudioBuffer> input_buffer)
```

AST · строки 39–49

```
40 Вызывает DCHECK(input_buffer)
41 Вызывает DCHECK_EQ(input_buffer->num_channels(), num_channels_)
42 Вызывает DCHECK_EQ(input_buffer->num_frames(), num_frames_)
44 Если (data_.size() == max_num_buffers_)
45   Операция — LOG(WARNING) << "Maximum input buffer limit reached, overwriting data"
46   Вызывает data_.erase(data_.begin())
48 Вызывает data_.push_back(std::move(input_buffer))
```

<a id="sym-726866"></a>

## vraudio::OggVorbisRecorder::Reset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/ogg_vorbis_recorder.cc, строка 51 · function

```
void vraudio::OggVorbisRecorder::Reset()
```

Передаёт управление data_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает data_.clear()
```

<a id="sym-726867"></a>

## vraudio::OggVorbisRecorder::WriteToFile

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/ogg_vorbis_recorder.cc, строка 53 · function

```
bool vraudio::OggVorbisRecorder::WriteToFile(const std::string & file_path,float quality,bool seamless)
```

AST · строки 53–90

```
55 Если (data_.empty())
56   Операция — LOG(WARNING) << "No recorded data"
57   Возвращает false
60 Если (seamless)
61   Вызывает MakeSeamless()
64 Если (!encoder_.InitializeForFile( file_path, num_channels_, sample_rate_hz_, VorbisStreamEncoder::EncodingMode::kVariableBitRate, 0 /* bitrate */, quality))
68   Операция — LOG(WARNING) << "Cannot initialize file to record: " << file_path
69   Вызывает Reset()
70   Возвращает false
72 Перебор — for (const auto& audio_buffer : data_)
73   Вызывает GetRawChannelDataPointersFromAudioBuffer(*audio_buffer, &temp_data_channel_ptrs_)
75   Если (!encoder_.AddPlanarBuffer(temp_data_channel_ptrs_.data(), num_channels_, num_frames_))
77     Операция — LOG(WARNING) << "Failed to write buffer into file: " << file_path
78     Вызывает Reset()
79     Возвращает false
82 Если (!encoder_.FlushAndClose())
83   Операция — LOG(WARNING) << "Failed to safely close file: " << file_path
84   Вызывает Reset()
85   Возвращает false
88 Вызывает Reset()
89 Возвращает true
```

<a id="sym-726868"></a>

## vraudio::OggVorbisRecorder::MakeSeamless

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/ogg_vorbis_recorder.cc, строка 92 · function

```
void vraudio::OggVorbisRecorder::MakeSeamless()
```

AST · строки 92–105

```
93 Если (data_.size() == 1)
94   Операция — LOG(WARNING) << "Not enough data to make seamless file"
95   Завершает вызов без значения
98 Объявляет — auto* front_buffer = data_.front().get();
99 Объявляет — const auto& back_buffer = *data_.back();
100 Вызывает crossfader_.ApplyLinearCrossfade(*front_buffer, back_buffer, &crossfade_buffer_)
103 Записывает в *front_buffer значение crossfade_buffer_
104 Вызывает data_.pop_back()
```

<a id="sym-726869"></a>

## vraudio::OggVorbisRecorder::OggVorbisRecorder

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/ogg_vorbis_recorder.h, строка 36 · prototype

```
vraudio::OggVorbisRecorder::OggVorbisRecorder(int sample_rate_hz,size_t num_channels,size_t num_frames,size_t max_num_buffers)
```

[Разбор связанной реализации](symbols-0727.md#sym-726864)

<a id="sym-726870"></a>

## vraudio::OggVorbisRecorder::AddInput

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/ogg_vorbis_recorder.h, строка 42 · prototype

```
void vraudio::OggVorbisRecorder::AddInput(std::unique_ptr<AudioBuffer> input_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726865)

Комментарий исходника

```
Adds next input buffer at the end of the record data.

@param input_buffer Next audio buffer to be recorded.
```

<a id="sym-726871"></a>

## vraudio::OggVorbisRecorder::Reset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/ogg_vorbis_recorder.h, строка 45 · prototype

```
void vraudio::OggVorbisRecorder::Reset()
```

[Разбор связанной реализации](symbols-0727.md#sym-726866)

Комментарий исходника

```
Flushes the record data.
```

<a id="sym-726872"></a>

## vraudio::OggVorbisRecorder::WriteToFile

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/ogg_vorbis_recorder.h, строка 56 · prototype

```
bool vraudio::OggVorbisRecorder::WriteToFile(const std::string & file_path,float quality,bool seamless)
```

[Разбор связанной реализации](symbols-0727.md#sym-726867)

Комментарий исходника

```
Writes the current record data into a file and resets the recorder.

@param file_path Full path of the file to be recorded into.
@param quality Compression quality of the record. The usable range is from
-0.1 (lowest quality, smallest file) to 1.0 (highest quality, largest
file).
@param seamless True to record seamlessly for looping. Note that this
option will truncate the record length by |num_frames_| samples.
@return False if fails to successfully write data into |file_path|.
```

<a id="sym-726873"></a>

## vraudio::OggVorbisRecorder::MakeSeamless

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/ogg_vorbis_recorder.h, строка 60 · prototype

```
void vraudio::OggVorbisRecorder::MakeSeamless()
```

[Разбор связанной реализации](symbols-0727.md#sym-726868)

Комментарий исходника

```
Helper method to make record data seamless.
```

<a id="sym-726874"></a>

## vraudio::__anon06169fac0111::ConvertInterleavedToPlanarTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 35 · function

```
void vraudio::__anon06169fac0111::ConvertInterleavedToPlanarTemplated(InputType interleaved_buffer,size_t num_input_frames,size_t num_input_channels,size_t input_offset_frames,const std::vector<size_t> * channel_map,OutputType output_buffer,size_t num_output_frames,size_t num_output_channels,size_t output_offset_frames,size_t num_frames_to_copy)
```

AST · строки 35–89

```
42 Ветка препроцессора — #if !DISABLE_CHECKS
43   Вызывает DCHECK_GE(num_input_frames, input_offset_frames)
44   Объявляет — const size_t max_num_input_frames = num_input_frames - input_offset_frames;
45   Вызывает DCHECK_GE(num_output_frames, output_offset_frames)
46   Объявляет — const size_t max_num_output_frames = num_output_frames - output_offset_frames;
47   Вызывает DCHECK_GE(max_num_input_frames, num_frames_to_copy)
48   Вызывает DCHECK_GE(max_num_output_frames, num_frames_to_copy)
50   Если (channel_map == nullptr)
51     Вызывает DCHECK_EQ(num_input_channels, num_output_channels)
52   Иначе
53     Вызывает DCHECK_GE(channel_map->size(), num_output_channels)
57 Объявляет — InputType interleaved_buffer_with_offset = interleaved_buffer + input_offset_frames * num_input_channels;
60 Если (num_input_channels == kNumStereoChannels && num_output_channels == kNumStereoChannels)
62   Если (channel_map == nullptr)
63     Вызывает DeinterleaveStereo(num_frames_to_copy, interleaved_buffer_with_offset, &output_buffer[0][output_offset_frames], &output_buffer[1][output_offset_frames])
66   Иначе
67     Вызывает DCHECK_LT((*channel_map)[0], kNumStereoChannels)
68     Вызывает DCHECK_LT((*channel_map)[1], kNumStereoChannels)
69     Вызывает DeinterleaveStereo( num_input_frames, interleaved_buffer_with_offset, &output_buffer[(*channel_map)[0]][output_offset_frames], &output_buffer[(*channel_map)[1]][output_offset_frames])
74 Иначе
75   Цикл — for (size_t channel_idx = 0; channel_idx < num_output_channels; ++channel_idx)
77     Объявляет — const size_t input_channel = channel_map != nullptr ? (*channel_map)[channel_idx] : channel_idx;
79     Вызывает DCHECK_LT(input_channel, num_input_channels)
80     Объявляет — InputType input_ptr = &interleaved_buffer_with_offset[input_channel];
81     Объявляет — float* output_ptr = &output_buffer[channel_idx][output_offset_frames];
82     Цикл — for (size_t frame = 0; frame < num_frames_to_copy; ++frame)
83       Вызывает ConvertSampleToFloatFormat(*input_ptr, output_ptr)
84       Обновляет input_ptr операцией += с num_input_channels
85       Операция — ++output_ptr
```

<a id="sym-726875"></a>

## vraudio::__anon06169fac0111::ConvertPlanarToPlanarTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 92 · function

```
void vraudio::__anon06169fac0111::ConvertPlanarToPlanarTemplated(PlanarInputType input,size_t num_input_frames,size_t num_input_channels,size_t input_offset_frames,const std::vector<size_t> * channel_map,PlanarOutputType planar_output_ptrs,size_t num_output_frames,size_t num_output_channels,size_t output_offset_frames,size_t num_frames_convert_and_copy)
```

AST · строки 92–122

```
99 Ветка препроцессора — #if !DISABLE_CHECKS
100   Вызывает DCHECK_GE(num_input_frames, input_offset_frames)
101   Объявляет — const size_t max_num_input_frames = num_input_frames - input_offset_frames;
102   Вызывает DCHECK_GE(num_output_frames, output_offset_frames)
103   Объявляет — const size_t max_num_output_frames = num_output_frames - output_offset_frames;
104   Вызывает DCHECK_GE(max_num_input_frames, num_frames_convert_and_copy)
105   Вызывает DCHECK_GE(max_num_output_frames, num_frames_convert_and_copy)
107   Если (channel_map == nullptr)
108     Вызывает DCHECK_EQ(num_input_channels, num_output_channels)
109   Иначе
110     Вызывает DCHECK_GE(channel_map->size(), num_output_channels)
114 Цикл — for (size_t channel = 0; channel < num_output_channels; ++channel)
115   Объявляет — const size_t input_channel = channel_map != nullptr ? (*channel_map)[channel] : channel;
117   Вызывает DCHECK_LT(input_channel, num_input_channels)
118   Вызывает ConvertPlanarSamples(num_frames_convert_and_copy, &input[input_channel][input_offset_frames], &planar_output_ptrs[channel][output_offset_frames])
```

<a id="sym-726876"></a>

## vraudio::__anon06169fac0111::ConvertPlanarToInterleavedTemplated

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 125 · function

```
void vraudio::__anon06169fac0111::ConvertPlanarToInterleavedTemplated(PlanarInputType input,size_t num_input_frames,size_t num_input_channels,size_t input_offset_frames,InterleavedOutputType interleaved_output_ptr,size_t num_output_frames,size_t num_output_channels,size_t output_offset_frames,size_t num_frames_convert_and_copy)
```

AST · строки 125–163

```
131 Ветка препроцессора — #if !DISABLE_CHECKS
132   Вызывает DCHECK(interleaved_output_ptr)
133   Вызывает DCHECK_GE(num_input_frames, input_offset_frames)
134   Объявляет — const size_t max_num_input_frames = num_input_frames - input_offset_frames;
135   Вызывает DCHECK_GE(num_output_frames, output_offset_frames)
136   Объявляет — const size_t max_num_output_frames = num_output_frames - output_offset_frames;
137   Вызывает DCHECK_GE(max_num_input_frames, num_frames_convert_and_copy)
138   Вызывает DCHECK_GE(max_num_output_frames, num_frames_convert_and_copy)
139   Вызывает DCHECK_EQ(num_input_channels, num_output_channels)
142 Объявляет — InterleavedOutputType interleaved_output_ptr_with_offset = interleaved_output_ptr + output_offset_frames * num_output_channels;
145 Если (num_input_channels == kNumStereoChannels && num_output_channels == kNumStereoChannels)
147   Объявляет — const float* left_ptr = &input[0][input_offset_frames];
148   Объявляет — const float* right_ptr = &input[1][input_offset_frames];
149   Вызывает InterleaveStereo(num_frames_convert_and_copy, left_ptr, right_ptr, interleaved_output_ptr_with_offset)
151 Иначе
152   Цикл — for (size_t channel = 0; channel < num_output_channels; ++channel)
153     Объявляет — const float* input_channel_ptr = &input[channel][input_offset_frames];
154     Объявляет — size_t interleaved_index = channel;
155     Цикл — for (size_t frame = 0; frame < num_frames_convert_and_copy; ++frame)
156       Вызывает ConvertSampleFromFloatFormat( input_channel_ptr[frame], &interleaved_output_ptr_with_offset[interleaved_index])
159       Обновляет interleaved_index операцией += с num_output_channels
```

<a id="sym-726877"></a>

## vraudio::PlanarFromInterleaved

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 167 · function

```
void vraudio::PlanarFromInterleaved(const float * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,const std::vector<float * > & planar_buffer_ptr,size_t num_output_frames)
```

AST · строки 167–181

```
171 Вызывает DCHECK(interleaved_buffer)
172 Вызывает DCHECK_GT(planar_buffer_ptr.size(), 0)
174 Объявляет — const size_t num_frames_to_copy = std::min(num_input_frames, num_output_frames);
176 Вызывает ConvertInterleavedToPlanarTemplated<const float*, float* const*>( interleaved_buffer, num_input_frames, num_input_channels, 0 /* input_offset_frames */, nullptr /* channel_map*/, planar_buffer_ptr.data(), num_output_frames, planar_buffer_ptr.size(), 0 /* output_offset_frames */, num_frames_to_copy)
```

<a id="sym-726878"></a>

## vraudio::PlanarFromInterleaved

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 183 · function

```
void vraudio::PlanarFromInterleaved(const int16 * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,const std::vector<float * > & planar_buffer_ptr,size_t num_output_frames)
```

AST · строки 183–197

```
187 Вызывает DCHECK(interleaved_buffer)
188 Вызывает DCHECK_GT(planar_buffer_ptr.size(), 0)
190 Объявляет — const size_t num_frames_to_copy = std::min(num_input_frames, num_output_frames);
192 Вызывает ConvertInterleavedToPlanarTemplated<const int16*, float* const*>( interleaved_buffer, num_input_frames, num_input_channels, 0 /* input_offset_frames */, nullptr /* channel_map*/, planar_buffer_ptr.data(), num_output_frames, planar_buffer_ptr.size(), 0 /* output_offset_frames */, num_frames_to_copy)
```

<a id="sym-726879"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 199 · function

```
void vraudio::FillAudioBuffer(const float * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,AudioBuffer * output)
```

AST · строки 199–210

```
201 Вызывает DCHECK(interleaved_buffer)
202 Вызывает DCHECK(output)
203 Объявляет — const size_t num_frames_to_copy = std::min(num_input_frames, output->num_frames());
205 Вызывает ConvertInterleavedToPlanarTemplated<const float*, AudioBuffer&>( interleaved_buffer, num_input_frames, num_input_channels, 0 /* input_offset_frames */, nullptr /* channel_map*/, *output, output->num_frames(), output->num_channels(), 0 /* output_offset_frames */, num_frames_to_copy)
```

<a id="sym-726880"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 212 · function

```
void vraudio::FillAudioBuffer(const int16 * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,AudioBuffer * output)
```

AST · строки 212–224

```
214 Вызывает DCHECK(interleaved_buffer)
215 Вызывает DCHECK(output)
216 Объявляет — const size_t num_frames_to_copy = std::min(num_input_frames, output->num_frames());
219 Вызывает ConvertInterleavedToPlanarTemplated<const int16*, AudioBuffer&>( interleaved_buffer, num_input_frames, num_input_channels, 0 /* input_offset_frames */, nullptr /* channel_map*/, *output, output->num_frames(), output->num_channels(), 0 /* output_offset_frames */, num_frames_to_copy)
```

<a id="sym-726881"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 226 · function

```
void vraudio::FillAudioBuffer(const std::vector<float> & interleaved_buffer,size_t num_input_channels,AudioBuffer * output)
```

AST · строки 226–234

```
228 Вызывает DCHECK(output)
229 Вызывает DCHECK_EQ(interleaved_buffer.size() % num_input_channels, 0)
230 Объявляет — const size_t num_frames_to_copy = std::min( interleaved_buffer.size() / num_input_channels, output->num_frames());
232 Вызывает FillAudioBuffer(&interleaved_buffer[0], num_frames_to_copy, num_input_channels, output)
```

<a id="sym-726882"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 236 · function

```
void vraudio::FillAudioBuffer(const std::vector<int16> & interleaved_buffer,size_t num_input_channels,AudioBuffer * output)
```

AST · строки 236–244

```
238 Вызывает DCHECK(output)
239 Вызывает DCHECK_EQ(interleaved_buffer.size() % num_input_channels, 0)
240 Объявляет — const size_t num_frames_to_copy = std::min( interleaved_buffer.size() / num_input_channels, output->num_frames());
242 Вызывает FillAudioBuffer(&interleaved_buffer[0], num_frames_to_copy, num_input_channels, output)
```

<a id="sym-726883"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 246 · function

```
void vraudio::FillAudioBuffer(const float * const * planar_ptrs,size_t num_input_frames,size_t num_input_channels,AudioBuffer * output)
```

AST · строки 246–257

```
248 Вызывает DCHECK(planar_ptrs)
249 Вызывает DCHECK(output)
250 Объявляет — const size_t num_frames_to_copy = std::min(num_input_frames, output->num_frames());
252 Вызывает ConvertPlanarToPlanarTemplated<const float* const*, AudioBuffer&>( planar_ptrs, num_input_frames, num_input_channels, 0 /* input_offset_frames */, nullptr /* channel_map*/, *output, output->num_frames(), output->num_channels(), 0 /* output_offset_frames */, num_frames_to_copy)
```

<a id="sym-726884"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 259 · function

```
void vraudio::FillAudioBuffer(const int16 * const * planar_ptrs,size_t num_input_frames,size_t num_input_channels,AudioBuffer * output)
```

AST · строки 259–270

```
261 Вызывает DCHECK(planar_ptrs)
262 Вызывает DCHECK(output)
263 Объявляет — const size_t num_frames_to_copy = std::min(num_input_frames, output->num_frames());
265 Вызывает ConvertPlanarToPlanarTemplated<const int16* const*, AudioBuffer&>( planar_ptrs, num_input_frames, num_input_channels, 0 /* input_offset_frames */, nullptr /* channel_map*/, *output, output->num_frames(), output->num_channels(), 0 /* output_offset_frames */, num_frames_to_copy)
```

<a id="sym-726885"></a>

## vraudio::FillAudioBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 272 · function

```
void vraudio::FillAudioBufferWithOffset(const float * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,size_t input_frame_offset,size_t output_frame_offset,size_t num_frames_to_copy,AudioBuffer * output)
```

AST · строки 272–285

```
278 Вызывает DCHECK(interleaved_buffer)
279 Вызывает DCHECK(output)
280 Вызывает ConvertInterleavedToPlanarTemplated<const float*, AudioBuffer&>( interleaved_buffer, num_input_frames, num_input_channels, input_frame_offset, nullptr /* channel_map*/, *output, output->num_frames(), output->num_channels(), output_frame_offset, num_frames_to_copy)
```

<a id="sym-726886"></a>

## vraudio::FillAudioBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 287 · function

```
void vraudio::FillAudioBufferWithOffset(const int16 * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,size_t input_frame_offset,size_t output_frame_offset,size_t num_frames_to_copy,AudioBuffer * output)
```

AST · строки 287–300

```
293 Вызывает DCHECK(interleaved_buffer)
294 Вызывает DCHECK(output)
295 Вызывает ConvertInterleavedToPlanarTemplated<const int16*, AudioBuffer&>( interleaved_buffer, num_input_frames, num_input_channels, input_frame_offset, nullptr /* channel_map*/, *output, output->num_frames(), output->num_channels(), output_frame_offset, num_frames_to_copy)
```

<a id="sym-726887"></a>

## vraudio::FillAudioBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 302 · function

```
void vraudio::FillAudioBufferWithOffset(const float * const * planar_ptrs,size_t num_input_frames,size_t num_input_channels,size_t input_frame_offset,size_t output_frame_offset,size_t num_frames_to_copy,AudioBuffer * output)
```

AST · строки 302–314

```
308 Вызывает DCHECK(planar_ptrs)
309 Вызывает DCHECK(output)
310 Вызывает ConvertPlanarToPlanarTemplated<const float* const*, AudioBuffer&>( planar_ptrs, num_input_frames, num_input_channels, input_frame_offset, nullptr /* channel_map*/, *output, output->num_frames(), output->num_channels(), output_frame_offset, num_frames_to_copy)
```

<a id="sym-726888"></a>

## vraudio::FillAudioBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 316 · function

```
void vraudio::FillAudioBufferWithOffset(const int16 * const * planar_ptrs,size_t num_input_frames,size_t num_input_channels,size_t input_frame_offset,size_t output_frame_offset,size_t num_frames_to_copy,AudioBuffer * output)
```

AST · строки 316–328

```
322 Вызывает DCHECK(planar_ptrs)
323 Вызывает DCHECK(output)
324 Вызывает ConvertPlanarToPlanarTemplated<const int16* const*, AudioBuffer&>( planar_ptrs, num_input_frames, num_input_channels, input_frame_offset, nullptr /* channel_map*/, *output, output->num_frames(), output->num_channels(), output_frame_offset, num_frames_to_copy)
```

<a id="sym-726889"></a>

## vraudio::FillAudioBufferWithChannelRemapping

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 330 · function

```
void vraudio::FillAudioBufferWithChannelRemapping(const int16 * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,const std::vector<size_t> & channel_map,AudioBuffer * output)
```

AST · строки 330–343

```
335 Вызывает DCHECK(interleaved_buffer)
336 Вызывает DCHECK(output)
337 Объявляет — const size_t num_frames_to_copy = std::min(num_input_frames, output->num_frames());
339 Вызывает ConvertInterleavedToPlanarTemplated<const int16*, AudioBuffer&>( interleaved_buffer, num_input_frames, num_input_channels, 0 /*input_frame_offset*/, &channel_map, *output, output->num_frames(), output->num_channels(), 0 /*output_frame_offset*/, num_frames_to_copy)
```

<a id="sym-726890"></a>

## vraudio::FillAudioBufferWithChannelRemapping

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 345 · function

```
void vraudio::FillAudioBufferWithChannelRemapping(const float * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,const std::vector<size_t> & channel_map,AudioBuffer * output)
```

AST · строки 345–358

```
350 Вызывает DCHECK(interleaved_buffer)
351 Вызывает DCHECK(output)
352 Объявляет — const size_t num_frames_to_copy = std::min(num_input_frames, output->num_frames());
354 Вызывает ConvertInterleavedToPlanarTemplated<const float*, AudioBuffer&>( interleaved_buffer, num_input_frames, num_input_channels, 0 /*input_frame_offset*/, &channel_map, *output, output->num_frames(), output->num_channels(), 0 /*output_frame_offset*/, num_frames_to_copy)
```

<a id="sym-726891"></a>

## vraudio::FillAudioBufferWithChannelRemapping

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 360 · function

```
void vraudio::FillAudioBufferWithChannelRemapping(const float * const * planar_ptrs,size_t num_input_frames,size_t num_input_channels,const std::vector<size_t> & channel_map,AudioBuffer * output)
```

AST · строки 360–373

```
365 Вызывает DCHECK(planar_ptrs)
366 Вызывает DCHECK(output)
367 Объявляет — const size_t num_frames_to_copy = std::min(num_input_frames, output->num_frames());
369 Вызывает ConvertPlanarToPlanarTemplated<const float* const*, AudioBuffer&>( planar_ptrs, num_input_frames, num_input_channels, 0 /*input_offset_frames*/, &channel_map, *output, output->num_frames(), output->num_channels(), 0 /* output_offset_frames*/, num_frames_to_copy)
```

<a id="sym-726892"></a>

## vraudio::FillAudioBufferWithChannelRemapping

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 375 · function

```
void vraudio::FillAudioBufferWithChannelRemapping(const int16 * const * planar_ptr,size_t num_input_frames,size_t num_input_channels,const std::vector<size_t> & channel_map,AudioBuffer * output)
```

AST · строки 375–388

```
380 Вызывает DCHECK(planar_ptr)
381 Вызывает DCHECK(output)
382 Объявляет — const size_t num_frames_to_copy = std::min(num_input_frames, output->num_frames());
384 Вызывает ConvertPlanarToPlanarTemplated<const int16* const*, AudioBuffer&>( planar_ptr, num_input_frames, num_input_channels, 0 /*input_offset_frames*/, &channel_map, *output, output->num_frames(), output->num_channels(), 0 /* output_offset_frames*/, num_frames_to_copy)
```

<a id="sym-726893"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 390 · function

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,std::vector<float> * output)
```

AST · строки 390–395

```
391 Вызывает DCHECK(output)
392 Вызывает output->resize(input.num_frames() * input.num_channels())
393 Вызывает FillExternalBuffer(input, output->data(), input.num_frames(), input.num_channels())
```

<a id="sym-726894"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 397 · function

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,std::vector<int16> * output)
```

AST · строки 397–402

```
398 Вызывает DCHECK(output)
399 Вызывает output->resize(input.num_frames() * input.num_channels())
400 Вызывает FillExternalBuffer(input, output->data(), input.num_frames(), input.num_channels())
```

<a id="sym-726895"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 404 · function

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,int16 * const * planar_output_ptrs,size_t num_output_frames,size_t num_output_channels)
```

AST · строки 404–412

```
407 Вызывает ConvertPlanarToPlanarTemplated<const AudioBuffer&, int16* const*>( input, input.num_frames(), input.num_channels(), 0 /*input_offset_frames*/, nullptr /* channel_map*/, planar_output_ptrs, num_output_frames, num_output_channels, 0 /* output_offset_frames*/, num_output_frames)
```

<a id="sym-726896"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 414 · function

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,float * const * planar_output_ptrs,size_t num_output_frames,size_t num_output_channels)
```

AST · строки 414–422

```
417 Вызывает ConvertPlanarToPlanarTemplated<const AudioBuffer&, float* const*>( input, input.num_frames(), input.num_channels(), 0 /*input_offset_frames*/, nullptr /* channel_map*/, planar_output_ptrs, num_output_frames, num_output_channels, 0 /* output_offset_frames*/, num_output_frames)
```

<a id="sym-726897"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 424 · function

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,int16 * interleaved_output_buffer,size_t num_output_frames,size_t num_output_channels)
```

AST · строки 424–431

```
427 Вызывает ConvertPlanarToInterleavedTemplated<const AudioBuffer&, int16*>( input, input.num_frames(), input.num_channels(), 0 /*input_offset_frames*/, interleaved_output_buffer, num_output_frames, num_output_channels, 0 /* output_offset_frames*/, num_output_frames)
```

<a id="sym-726898"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 433 · function

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,float * interleaved_output_buffer,size_t num_output_frames,size_t num_output_channels)
```

AST · строки 433–440

```
436 Вызывает ConvertPlanarToInterleavedTemplated<const AudioBuffer&, float*>( input, input.num_frames(), input.num_channels(), 0 /*input_offset_frames*/, interleaved_output_buffer, num_output_frames, num_output_channels, 0 /* output_offset_frames*/, num_output_frames)
```

<a id="sym-726899"></a>

## vraudio::FillExternalBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 442 · function

```
void vraudio::FillExternalBufferWithOffset(const AudioBuffer & input,size_t input_offset_frames,int16 * const * planar_output_ptrs,size_t num_output_frames,size_t num_output_channels,size_t output_offset_frames,size_t num_frames_convert_and_copy)
```

AST · строки 442–453

```
449 Вызывает ConvertPlanarToPlanarTemplated<const AudioBuffer&, int16* const*>( input, input.num_frames(), input.num_channels(), input_offset_frames, nullptr /* channel_map */, planar_output_ptrs, num_output_frames, num_output_channels, output_offset_frames, num_frames_convert_and_copy)
```

<a id="sym-726900"></a>

## vraudio::FillExternalBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 455 · function

```
void vraudio::FillExternalBufferWithOffset(const AudioBuffer & input,size_t input_offset_frames,float * const * planar_output_ptrs,size_t num_output_frames,size_t num_output_channels,size_t output_offset_frames,size_t num_frames_convert_and_copy)
```

AST · строки 455–466

```
462 Вызывает ConvertPlanarToPlanarTemplated<const AudioBuffer&, float* const*>( input, input.num_frames(), input.num_channels(), input_offset_frames, nullptr /* channel_map */, planar_output_ptrs, num_output_frames, num_output_channels, output_offset_frames, num_frames_convert_and_copy)
```

<a id="sym-726901"></a>

## vraudio::FillExternalBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 468 · function

```
void vraudio::FillExternalBufferWithOffset(const AudioBuffer & input,size_t input_offset_frames,int16 * interleaved_output_buffer,size_t num_output_frames,size_t num_output_channels,size_t output_offset_frames,size_t num_frames_convert_and_copy)
```

AST · строки 468–479

```
475 Вызывает ConvertPlanarToInterleavedTemplated<const AudioBuffer&, int16*>( input, input.num_frames(), input.num_channels(), input_offset_frames, interleaved_output_buffer, num_output_frames, num_output_channels, output_offset_frames, num_frames_convert_and_copy)
```

<a id="sym-726902"></a>

## vraudio::FillExternalBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 481 · function

```
void vraudio::FillExternalBufferWithOffset(const AudioBuffer & input,size_t input_offset_frames,float * interleaved_output_buffer,size_t num_output_frames,size_t num_output_channels,size_t output_offset_frames,size_t num_frames_convert_and_copy)
```

AST · строки 481–492

```
488 Вызывает ConvertPlanarToInterleavedTemplated<const AudioBuffer&, float*>( input, input.num_frames(), input.num_channels(), input_offset_frames, interleaved_output_buffer, num_output_frames, num_output_channels, output_offset_frames, num_frames_convert_and_copy)
```

<a id="sym-726903"></a>

## vraudio::GetRawChannelDataPointersFromAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 494 · function

```
void vraudio::GetRawChannelDataPointersFromAudioBuffer(AudioBuffer * audio_buffer,std::vector<float * > * channel_ptr_vector)
```

AST · строки 494–502

```
496 Вызывает DCHECK(audio_buffer)
497 Вызывает DCHECK(channel_ptr_vector)
498 Вызывает DCHECK_EQ(audio_buffer->num_channels(), channel_ptr_vector->size())
499 Цикл — for (size_t i = 0; i < audio_buffer->num_channels(); ++i)
500   Записывает в (*channel_ptr_vector)[i] значение &(*audio_buffer)[i][0]
```

<a id="sym-726904"></a>

## vraudio::GetRawChannelDataPointersFromAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.cc, строка 504 · function

```
void vraudio::GetRawChannelDataPointersFromAudioBuffer(const AudioBuffer & audio_buffer,std::vector<const float * > * channel_ptr_vector)
```

AST · строки 504–512

```
507 Вызывает DCHECK(channel_ptr_vector)
508 Вызывает DCHECK_EQ(audio_buffer.num_channels(), channel_ptr_vector->size())
509 Цикл — for (size_t i = 0; i < audio_buffer.num_channels(); ++i)
510   Записывает в (*channel_ptr_vector)[i] значение &audio_buffer[i][0]
```

<a id="sym-726905"></a>

## vraudio::PlanarFromInterleaved

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 36 · prototype

```
void vraudio::PlanarFromInterleaved(const float * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,const std::vector<float * > & planar_buffer_ptr,size_t num_output_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726877)

Комментарий исходника

```
Copies interleaved audio data from a raw float pointer into separate channel
buffers specified by a vector of raw float pointers.

@param interleaved_buffer Raw float pointer to interleaved audio data.
@param num_input_frames Size of |interleaved_buffer| in frames.
@param num_input_channels Number of channels in interleaved audio data.
@param planar_buffer_ptr Raw float pointers to each planar channel buffer.
@param num_output_frames Number of frames per channel in output buffer.
```

<a id="sym-726906"></a>

## vraudio::PlanarFromInterleaved

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 49 · prototype

```
void vraudio::PlanarFromInterleaved(const int16 * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,const std::vector<float * > & planar_buffer_ptr,size_t num_output_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726878)

Комментарий исходника

```
Copies interleaved audio data from a raw int16 pointer into separate channel
buffers specified by a vector of raw float pointers.

@param interleaved_buffer Raw int16 pointer to interleaved audio data.
@param num_input_frames Size of |interleaved_buffer| in frames.
@param num_input_channels Number of channels in interleaved audio data.
@param planar_buffer_ptr Raw float pointers to each planar channel buffer.
@param num_output_frames Number of frames per channel in output buffer.
```

<a id="sym-726907"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 62 · prototype

```
void vraudio::FillAudioBuffer(const float * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726879)

Комментарий исходника

```
Copies interleaved audio data from a raw float pointer into a planar
|AudioBuffer|. Note that the number of output channels and frames is defined
by the target |AudioBuffer| instance.

@param interleaved_buffer Raw float pointer to interleaved audio data.
@param num_input_frames Size of interleaved_buffer in frames.
@param num_input_channels Number of channels in interleaved audio data.
@param output Target output buffer.
```

<a id="sym-726908"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 73 · prototype

```
void vraudio::FillAudioBuffer(const int16 * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726880)

Комментарий исходника

```
Copies interleaved audio data from a raw int16 pointer into a planar
|AudioBuffer|. Note that the number of output channels and frames is defined
by the target |AudioBuffer| instance.

@param interleaved_buffer Raw int16 pointer to interleaved audio data.
@param num_input_frames Size of interleaved_buffer in frames.
@param num_input_channels Number of channels in interleaved audio data.
@param output Target output buffer.
```

<a id="sym-726909"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 83 · prototype

```
void vraudio::FillAudioBuffer(const std::vector<float> & interleaved_buffer,size_t num_input_channels,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726881)

Комментарий исходника

```
Copies interleaved audio data from a float vector into a planar
|AudioBuffer|. Note that the number of output channels and frames is defined
by the target |AudioBuffer| instance.

@param interleaved_buffer Interleaved audio data.
@param num_input_channels Number of channels in interleaved audio data.
@param output Target output buffer.
```

<a id="sym-726910"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 93 · prototype

```
void vraudio::FillAudioBuffer(const std::vector<int16> & interleaved_buffer,size_t num_input_channels,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726882)

Комментарий исходника

```
Copies interleaved audio data from a int16 vector into a planar
|AudioBuffer|. Note that the number of output channels and frames is defined
by the target |AudioBuffer| instance.

@param interleaved_buffer Interleaved audio data.
@param num_input_channels Number of channels in interleaved audio data.
@param output Target output buffer.
```

<a id="sym-726911"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 104 · prototype

```
void vraudio::FillAudioBuffer(const float * const * planar_ptrs,size_t num_input_frames,size_t num_input_channels,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726883)

Комментарий исходника

```
Copies raw planar float audio data into a planar |AudioBuffer|. Note that the
number of output channels and frames is defined by the target |AudioBuffer|
instance.

@param planar_ptrs Pointer to an array of pointers to raw float channel data.
@param num_input_frames Size of planar input in frames.
@param num_input_channels Number of channels in planar input buffer.
@param output Target output buffer.
```

<a id="sym-726912"></a>

## vraudio::FillAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 115 · prototype

```
void vraudio::FillAudioBuffer(const int16 * const * planar_ptrs,size_t num_input_frames,size_t num_input_channels,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726884)

Комментарий исходника

```
Copies raw planar int16 audio data into a planar |AudioBuffer|. Note that the
number of output channels and frames is defined by the target |AudioBuffer|
instance.

@param planar_ptrs Pointer to an array of pointers to raw int16 channel data.
@param num_input_frames Size of planar input in frames.
@param num_input_channels Number of channels in planar input buffer.
@param output Target output buffer.
```

<a id="sym-726913"></a>

## vraudio::FillAudioBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 129 · prototype

```
void vraudio::FillAudioBufferWithOffset(const float * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,size_t input_frame_offset,size_t output_frame_offset,size_t num_frames_to_copy,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726885)

Комментарий исходника

```
Copies interleaved audio data from a raw float pointer into a planar
|AudioBuffer| with a specified output frame offset. Note that the
number of output channels is defined by the target |AudioBuffer| instance.

@param interleaved_buffer Raw float pointer to interleaved audio data.
@param num_input_frames Size of |interleaved_buffer| in frames.
@param num_input_channels Number of channels in interleaved audio data.
@param input_frame_offset First source frame position in input.
@param output_frame_offset First frame destination in output.
@param num_frames_to_copy Number of frames per copy.
@param output Target output buffer.
```

<a id="sym-726914"></a>

## vraudio::FillAudioBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 147 · prototype

```
void vraudio::FillAudioBufferWithOffset(const int16 * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,size_t input_frame_offset,size_t output_frame_offset,size_t num_frames_to_copy,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726886)

Комментарий исходника

```
Copies interleaved audio data from a raw int16 pointer into a planar
|AudioBuffer| with a specified output frame offset. Note that the
number of output channels is defined by the target |AudioBuffer| instance.

@param interleaved_buffer Raw int16 pointer to interleaved audio data.
@param num_input_frames Size of |interleaved_buffer| in frames.
@param num_input_channels Number of channels in interleaved audio data.
@param input_frame_offset First source frame position in input.
@param output_frame_offset First frame destination in output.
@param num_frames_to_copy Number of frames per copy.
@param output Target output buffer.
```

<a id="sym-726915"></a>

## vraudio::FillAudioBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 165 · prototype

```
void vraudio::FillAudioBufferWithOffset(const float * const * planar_ptrs,size_t num_input_frames,size_t num_input_channels,size_t input_frame_offset,size_t output_frame_offset,size_t num_frames_to_copy,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726887)

Комментарий исходника

```
Copies raw planar float audio data into a planar |AudioBuffer| with a
specified output frame offset. Note that the number of output channels is
defined by the target |AudioBuffer| instance.

@param planar_ptrs Pointer to an array of pointers to raw float channel data.
@param num_input_frames Size of |interleaved_buffer| in frames.
@param num_input_channels Number of channels in interleaved audio data.
@param input_frame_offset First source frame position in input.
@param output_frame_offset First frame destination in output.
@param num_frames_to_copy Number of frames per copy.
@param output Target output buffer.
```

<a id="sym-726916"></a>

## vraudio::FillAudioBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 183 · prototype

```
void vraudio::FillAudioBufferWithOffset(const int16 * const * planar_ptrs,size_t num_input_frames,size_t num_input_channels,size_t input_frame_offset,size_t output_frame_offset,size_t num_frames_to_copy,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726888)

Комментарий исходника

```
Copies raw planar int16 audio data into a planar |AudioBuffer| with a
specified output frame offset. Note that the number of output channels is
defined by the target |AudioBuffer| instance.

@param planar_ptrs Pointer to an array of pointers to raw int16 channel data.
@param num_input_frames Size of |interleaved_buffer| in frames.
@param num_input_channels Number of channels in interleaved audio data.
@param input_frame_offset First source frame position in input.
@param output_frame_offset First frame destination in output.
@param num_frames_to_copy Number of frames per copy.
@param output Target output buffer.
```

<a id="sym-726917"></a>

## vraudio::FillAudioBufferWithChannelRemapping

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 202 · prototype

```
void vraudio::FillAudioBufferWithChannelRemapping(const int16 * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,const std::vector<size_t> & channel_map,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726889)

Комментарий исходника

```
Copies interleaved audio data from a raw int16 pointer into a planar
|AudioBuffer|. The |channel_map| argument allows to reorder the channel
mapping between the interleaved input and output buffer. The i'th channel in
the output buffer corresponds to the |channel_map[i]|'th input channel. Note
that the number of output channels and frames is derived from the target
|AudioBuffer| instance.

@param interleaved_buffer Raw int16 pointer to interleaved audio data.
@param num_input_frames Size of interleaved_buffer in frames.
@param num_input_channels Number of input channels.
@param channel_map Mapping that maps output channels to input channels
@param output Target output buffer.
```

<a id="sym-726918"></a>

## vraudio::FillAudioBufferWithChannelRemapping

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 220 · prototype

```
void vraudio::FillAudioBufferWithChannelRemapping(const float * interleaved_buffer,size_t num_input_frames,size_t num_input_channels,const std::vector<size_t> & channel_map,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726890)

Комментарий исходника

```
Copies interleaved audio data from a raw float pointer into a planar
|AudioBuffer|. The |channel_map| argument allows to reorder the channel
mapping between the interleaved input and output buffer. The i'th channel in
the output buffer corresponds to the |channel_map[i]| input channel. Note
that the number of output channels and frames is derived from the target
|AudioBuffer| instance.

@param interleaved_buffer Raw float pointer to interleaved audio data.
@param num_input_frames Size of interleaved_buffer in frames.
@param num_input_channels Number of input channels.
@param channel_map Mapping that maps output channels to input channels
@param output Target output buffer.
```

<a id="sym-726919"></a>

## vraudio::FillAudioBufferWithChannelRemapping

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 237 · prototype

```
void vraudio::FillAudioBufferWithChannelRemapping(const float * const * planar_ptr,size_t num_input_frames,size_t num_input_channels,const std::vector<size_t> & channel_map,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726891)

Комментарий исходника

```
Copies raw planar float audio data into a planar |AudioBuffer|. The
|channel_map| argument allows to reorder the channel mapping between the
planar input and output buffer. The i'th channel in the output buffer
corresponds to the |channel_map[i]| input channel. Note that the number of
output channels and frames is derived from the target |AudioBuffer| instance.

@param planar_ptrs Pointer to an array of pointers to raw float channel data.
@param num_input_frames Size of interleaved_buffer in frames.
@param num_input_channels Number of input channels.
@param channel_map Mapping that maps output channels to input channels
@param output Target output buffer.
```

<a id="sym-726920"></a>

## vraudio::FillAudioBufferWithChannelRemapping

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 254 · prototype

```
void vraudio::FillAudioBufferWithChannelRemapping(const int16 * const * planar_ptr,size_t num_input_frames,size_t num_input_channels,const std::vector<size_t> & channel_map,AudioBuffer * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726892)

Комментарий исходника

```
Copies raw planar int16 audio data into a planar |AudioBuffer|. The
|channel_map| argument allows to reorder the channel mapping between the
planar input and output buffer. The i'th channel in the output buffer
corresponds to the |channel_map[i]| input channel. Note that the number of
output channels and frames is derived from the target |AudioBuffer| instance.

@param planar_ptrs Pointer to an array of pointers to raw int16 channel data.
@param num_input_frames Size of interleaved_buffer in frames.
@param num_input_channels Number of input channels.
@param channel_map Mapping that maps output channels to input channels
@param output Target output buffer.
```

<a id="sym-726921"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 266 · prototype

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,std::vector<float> * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726893)

Комментарий исходника

```
Copies planar audio data from an |AudioBuffer| to an external interleaved
float vector. Note this method resizes the target vector to match number of
input samples.

@param input Input audio buffer.
@param output interleaved output vector.
```

<a id="sym-726922"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 274 · prototype

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,std::vector<int16> * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726894)

Комментарий исходника

```
Copies and converts planar audio data from an |AudioBuffer| to an external
interleaved int16 vector. Note this method resizes the target vector to match
number of input samples.

@param input Input audio buffer.
@param output interleaved output vector.
```

<a id="sym-726923"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 284 · prototype

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,float * const * planar_output_ptrs,size_t num_output_frames,size_t num_output_channels)
```

[Разбор связанной реализации](symbols-0727.md#sym-726896)

Комментарий исходника

```
Copies planar audio data from an |AudioBuffer| to an external planar raw
float buffer. Note that the input and output buffer must match in terms of
number of channels and frames.

@param input Input audio buffer.
@param planar_output_ptrs Planar output vector.
@param num_output_frames Number of frames in output buffer.
@param num_output_channels Number of channels in output buffer.
```

<a id="sym-726924"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 296 · prototype

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,int16 * const * planar_output_ptrs,size_t num_output_frames,size_t num_output_channels)
```

[Разбор связанной реализации](symbols-0727.md#sym-726895)

Комментарий исходника

```
Copies and converts audio data from an |AudioBuffer| to an external planar
int16 buffer. Note that the input and output buffer must match in terms of
number of channels and frames.

@param input Input audio buffer.
@param planar_output_ptrs Planar output vector.
@param num_output_frames Number of frames in output buffer.
@param num_output_channels Number of channels in output buffer.
```

<a id="sym-726925"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 308 · prototype

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,int16 * interleaved_output_buffer,size_t num_output_frames,size_t num_output_channels)
```

[Разбор связанной реализации](symbols-0727.md#sym-726897)

Комментарий исходника

```
Copies and converts planar audio data from an |AudioBuffer| to an external
interleaved raw int16 buffer. Note that the input and output buffer must
match in terms of number of channels and frames.

@param input Input audio buffer.
@param interleaved_output_buffer Interleaved output vector.
@param num_output_frames Number of frames in output buffer.
@param num_output_channels Number of channels in output buffer.
```

<a id="sym-726926"></a>

## vraudio::FillExternalBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 320 · prototype

```
void vraudio::FillExternalBuffer(const AudioBuffer & input,float * interleaved_output_buffer,size_t num_output_frames,size_t num_output_channels)
```

[Разбор связанной реализации](symbols-0727.md#sym-726898)

Комментарий исходника

```
Copies planar audio data from an |AudioBuffer| to an external interleaved
raw float buffer. Note that the input and output buffer must match in terms
of number of channels and frames.

@param input Input audio buffer.
@param interleaved_output_buffer Interleaved output vector.
@param num_output_frames Number of frames in output buffer.
@param num_output_channels Number of channels in output buffer.
```

<a id="sym-726927"></a>

## vraudio::FillExternalBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 335 · prototype

```
void vraudio::FillExternalBufferWithOffset(const AudioBuffer & input,size_t input_offset_frames,int16 * const * planar_output_ptrs,size_t num_output_frames,size_t num_output_channels,size_t output_offset_frames,size_t num_frames_convert_and_copy)
```

[Разбор связанной реализации](symbols-0727.md#sym-726899)

Комментарий исходника

```
Copies and converts audio data from an |AudioBuffer| to an external
planar raw int16 buffer with the ability to specify an offset into the
input and output buffer.

@param input Input audio buffer.
@param input_offset_frames Offset into input buffer in frames.
@param planar_output_ptrs Planar output vector.
@param num_output_frames Number of frames in output buffer.
@param num_output_channels Number of channels in output buffer.
@param output_offset_frames Offset into the output buffer in frames.
@param num_frames_convert_and_copy Number of frames to be processed.
```

<a id="sym-726928"></a>

## vraudio::FillExternalBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 354 · prototype

```
void vraudio::FillExternalBufferWithOffset(const AudioBuffer & input,size_t input_offset_frames,float * const * planar_output_ptrs,size_t num_output_frames,size_t num_output_channels,size_t output_offset_frames,size_t num_frames_convert_and_copy)
```

[Разбор связанной реализации](symbols-0727.md#sym-726900)

Комментарий исходника

```
Copies audio data from an |AudioBuffer| to an external planar raw float
buffer with the ability to specify an offset into the input and output
buffer.

@param input Input audio buffer.
@param input_offset_frames Offset into input buffer in frames.
@param planar_output_ptrs Planar output vector.
@param num_output_frames Number of frames in output buffer.
@param num_output_channels Number of channels in output buffer.
@param output_offset_frames Offset into the output buffer in frames.
@param num_frames_convert_and_copy Number of frames to be processed.
```

<a id="sym-726929"></a>

## vraudio::FillExternalBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 373 · prototype

```
void vraudio::FillExternalBufferWithOffset(const AudioBuffer & input,size_t input_offset_frames,int16 * interleaved_output_buffer,size_t num_output_frames,size_t num_output_channels,size_t output_offset_frames,size_t num_frames_convert_and_copy)
```

[Разбор связанной реализации](symbols-0727.md#sym-726901)

Комментарий исходника

```
Copies and converts audio data from an |AudioBuffer| to an external
interleaved raw int16 buffer with the ability to specify an offset into the
input and output buffer.

@param input Input audio buffer.
@param input_offset_frames Offset into input buffer in frames.
@param interleaved_output_buffer Interleaved output vector.
@param num_output_frames Number of frames in output buffer.
@param num_output_channels Number of channels in output buffer.
@param output_offset_frames Offset into the output buffer in frames.
@param num_frames_convert_and_copy Number of frames to be processed.
```

<a id="sym-726930"></a>

## vraudio::FillExternalBufferWithOffset

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 392 · prototype

```
void vraudio::FillExternalBufferWithOffset(const AudioBuffer & input,size_t input_offset_frames,float * interleaved_output_buffer,size_t num_output_frames,size_t num_output_channels,size_t output_offset_frames,size_t num_frames_convert_and_copy)
```

[Разбор связанной реализации](symbols-0727.md#sym-726902)

Комментарий исходника

```
Copies and audio data from an |AudioBuffer| to an external interleaved raw
float buffer with the ability to specify an offset into the input and output
buffer.

@param input Input audio buffer.
@param input_offset_frames Offset into input buffer in frames.
@param interleaved_output_buffer Interleaved output vector.
@param num_output_frames Number of frames in output buffer.
@param num_output_channels Number of channels in output buffer.
@param output_offset_frames Offset into the output buffer in frames.
@param num_frames_convert_and_copy Number of frames to be processed.
```

<a id="sym-726931"></a>

## vraudio::GetRawChannelDataPointersFromAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 406 · prototype

```
void vraudio::GetRawChannelDataPointersFromAudioBuffer(AudioBuffer * audio_buffer,std::vector<float * > * channel_ptr_vector)
```

[Разбор связанной реализации](symbols-0727.md#sym-726903)

Комментарий исходника

```
Generates a vector of mutable float pointers to the beginning of each channel
buffer in an |AudioBuffer|. The size of the |channel_ptr_vector| output
vector must match the number of channels in |audio_buffer|.

@param audio_buffer Audio buffer.
@param channel_ptr_vector Output std::vector<float*> vector.
```

<a id="sym-726932"></a>

## vraudio::GetRawChannelDataPointersFromAudioBuffer

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/planar_interleaved_conversion.h, строка 415 · prototype

```
void vraudio::GetRawChannelDataPointersFromAudioBuffer(const AudioBuffer & audio_buffer,std::vector<const float * > * channel_ptr_vector)
```

[Разбор связанной реализации](symbols-0727.md#sym-726904)

Комментарий исходника

```
Generates a vector of immutable float pointers to the beginning of each
channel buffer in an |AudioBuffer|. The size of the |channel_ptr_vector|
output vector must match the number of channels in |audio_buffer|.

@param audio_buffer Audio buffer.
@param channel_ptr_vector Output std::vector<const float*> vector.
```

<a id="sym-726933"></a>

## vraudio::Pseudoinverse

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/pseudoinverse.h, строка 32 · function

```
Eigen::Matrix<typename MatrixType::Scalar,MatrixType::ColsAtCompileTime,MatrixType::RowsAtCompileTime> vraudio::Pseudoinverse(const MatrixType & matrix)
```

AST · строки 32–41

```
33 Объявляет — Eigen::JacobiSVD<Eigen::Matrix<typename MatrixType::Scalar, Eigen::Dynamic, Eigen::Dynamic>> svd(matrix, Eigen::ComputeThinU | Eigen::ComputeThinV);
37 Возвращает svd.solve( Eigen::Matrix<typename MatrixType::Scalar, MatrixType::RowsAtCompileTime, MatrixType::RowsAtCompileTime>::Identity(matrix.rows(), matrix.rows()))
```

<a id="sym-726934"></a>

## vraudio::ConvertPlanarSamples

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sample_type_conversion.cc, строка 28 · function

```
void vraudio::ConvertPlanarSamples(size_t length,const int16 * input,float * output)
```

Передаёт управление FloatFromInt16 с аргументами length, input, output. Сам вызов записан как отдельная инструкция.

AST · строки 28–30

```
29 Вызывает FloatFromInt16(length, input, output)
```

<a id="sym-726935"></a>

## vraudio::ConvertPlanarSamples

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sample_type_conversion.cc, строка 32 · function

```
void vraudio::ConvertPlanarSamples(size_t length,const float * input,float * output)
```

Передаёт управление std::copy_n с аргументами input, length, output. Сам вызов записан как отдельная инструкция.

AST · строки 32–34

```
33 Вызывает std::copy_n(input, length, output)
```

<a id="sym-726936"></a>

## vraudio::ConvertPlanarSamples

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sample_type_conversion.cc, строка 36 · function

```
void vraudio::ConvertPlanarSamples(size_t length,const float * input,int16 * output)
```

Передаёт управление Int16FromFloat с аргументами length, input, output. Сам вызов записан как отдельная инструкция.

AST · строки 36–38

```
37 Вызывает Int16FromFloat(length, input, output)
```

<a id="sym-726937"></a>

## vraudio::ConvertSampleToFloatFormat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sample_type_conversion.h, строка 28 · function

```
void vraudio::ConvertSampleToFloatFormat(int16 input,float * output)
```

AST · строки 28–33

```
29 Вызывает DCHECK(output)
30 Объявляет — static const float kInt16Max = static_cast<float>(0x7FFF);
31 Объявляет — static const float kInt16ToFloat = 1.0f / kInt16Max;
32 Записывает в *output значение input * kInt16ToFloat
```

<a id="sym-726938"></a>

## vraudio::ConvertSampleToFloatFormat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sample_type_conversion.h, строка 36 · function

```
void vraudio::ConvertSampleToFloatFormat(float input,float * output)
```

AST · строки 36–39

```
37 Вызывает DCHECK(output)
38 Записывает в *output значение input
```

<a id="sym-726939"></a>

## vraudio::ConvertSampleFromFloatFormat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sample_type_conversion.h, строка 42 · function

```
void vraudio::ConvertSampleFromFloatFormat(float input,int16 * output)
```

AST · строки 42–53

```
43 Вызывает DCHECK(output)
46 Объявляет — static const float kInt16Min = static_cast<float>(-0x7FFF);
47 Объявляет — static const float kInt16Max = static_cast<float>(0x7FFF);
48 Объявляет — static const float kFloatToInt16 = kInt16Max;
49 Объявляет — const float scaled_value = input * kFloatToInt16;
50 Объявляет — const float clamped_value = std::min(kInt16Max, std::max(kInt16Min, scaled_value));
52 Записывает в *output значение static_cast<int16>(clamped_value)
```

<a id="sym-726940"></a>

## vraudio::ConvertSampleFromFloatFormat

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sample_type_conversion.h, строка 56 · function

```
void vraudio::ConvertSampleFromFloatFormat(float input,float * output)
```

AST · строки 56–59

```
57 Вызывает DCHECK(output)
58 Записывает в *output значение input
```

<a id="sym-726941"></a>

## vraudio::ConvertPlanarSamples

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sample_type_conversion.h, строка 62 · prototype

```
void vraudio::ConvertPlanarSamples(size_t length,const int16 * input,float * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726934)

Комментарий исходника

```
Convert a vector of int16 samples to float format in the range [-1.0f, 1.0f].
```

<a id="sym-726942"></a>

## vraudio::ConvertPlanarSamples

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sample_type_conversion.h, строка 66 · prototype

```
void vraudio::ConvertPlanarSamples(size_t length,const float * input,float * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726935)

Комментарий исходника

```
Overloaded input argument to support sample type templated methods.
```

<a id="sym-726943"></a>

## vraudio::ConvertPlanarSamples

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sample_type_conversion.h, строка 70 · prototype

```
void vraudio::ConvertPlanarSamples(size_t length,const float * input,int16 * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726936)

Комментарий исходника

```
Overloaded method to support methods templated against the input sample type.
```

<a id="sym-726944"></a>

## vraudio::ConvertPlanarSamples

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sample_type_conversion.h, строка 74 · prototype

```
void vraudio::ConvertPlanarSamples(size_t length,const float * input,float * output)
```

[Разбор связанной реализации](symbols-0727.md#sym-726935)

Комментарий исходника

```
Overloaded output argument to support sample type templated methods.
```

<a id="sym-726945"></a>

## vraudio::SemiLocklessFifo::SemiLocklessFifo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 41 · prototype

```
vraudio::SemiLocklessFifo::SemiLocklessFifo()
```

[Разбор связанной реализации](symbols-0727.md#sym-726955)

<a id="sym-726946"></a>

## vraudio::SemiLocklessFifo::~SemiLocklessFifo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 43 · prototype

```
vraudio::SemiLocklessFifo::~SemiLocklessFifo()
```

[Разбор связанной реализации](symbols-0727.md#sym-726956)

<a id="sym-726947"></a>

## vraudio::SemiLocklessFifo::PushBack

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 48 · prototype

```
void vraudio::SemiLocklessFifo::PushBack(DataType && input)
```

[Разбор связанной реализации](symbols-0727.md#sym-726957)

Комментарий исходника

```
Takes over ownership of |input| and pushes it to the FIFO queue back.

@param input Input element to be added to the FIFO queue.
```

<a id="sym-726948"></a>

## vraudio::SemiLocklessFifo::PopFront

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 54 · prototype

```
DataType vraudio::SemiLocklessFifo::PopFront()
```

[Разбор связанной реализации](symbols-0727.md#sym-726958)

Комментарий исходника

```
Pops element from FIFO queue front.

@return Element from FIFO queue front. Must not be called if the queue is
empty.
```

<a id="sym-726949"></a>

## vraudio::SemiLocklessFifo::Empty

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 58 · prototype

```
bool vraudio::SemiLocklessFifo::Empty() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726959)

Комментарий исходника

```
Returns true if FIFO queue is empty, false otherwise. This method is *not*
thread-safe and should only be called from the consumer thread.
```

<a id="sym-726950"></a>

## vraudio::SemiLocklessFifo::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 62 · prototype

```
void vraudio::SemiLocklessFifo::Clear()
```

[Разбор связанной реализации](symbols-0727.md#sym-726960)

Комментарий исходника

```
Clears the FIFO queue and deletes all its elements. This method is *not*
thread-safe and should only be called from the consumer thread.
```

<a id="sym-726951"></a>

## vraudio::SemiLocklessFifo::SleepUntilBelowSizeTarget

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 72 · prototype

```
bool vraudio::SemiLocklessFifo::SleepUntilBelowSizeTarget(size_t target_size,const ClockDuration & max_wait)
```

[Разбор связанной реализации](symbols-0727.md#sym-726961)

Комментарий исходника

```
Sleeps until the number of elements in the FIFO queue drop below a target
threshold. This method can be used to synchronize the producer and the
consumer. Sleeping is enabled by default and can be disabled via
|EnableBlockingSleepUntilMethods|.

@param target_size Target size of FIFO queue.
@param max_wait Maximum waiting period.
@return True if number of FIFO elements is below target size.
```

<a id="sym-726952"></a>

## vraudio::SemiLocklessFifo::SleepUntilNumElementsInQueue

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 84 · prototype

```
bool vraudio::SemiLocklessFifo::SleepUntilNumElementsInQueue(size_t target_size,const ClockDuration & max_wait)
```

[Разбор связанной реализации](symbols-0727.md#sym-726963)

Комментарий исходника

```
Sleeps until the number of elements in the FIFO queue is greater or equal a
target threshold. This method can be used to synchronize the producer and
the consumer. Sleeping is enabled by default and can be disabled via
|EnableBlockingSleepUntilMethods|.

@param target_size Target size of FIFO queue.
@param max_wait Maximum waiting period.
@return True if number of FIFO elements is greater or equal the target
size.
```

<a id="sym-726953"></a>

## vraudio::SemiLocklessFifo::EnableBlockingSleepUntilMethods

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 89 · prototype

```
void vraudio::SemiLocklessFifo::EnableBlockingSleepUntilMethods(bool enable)
```

[Разбор связанной реализации](symbols-0727.md#sym-726965)

Комментарий исходника

```
Allows for unblocking |SleepUntil[BelowSizeTarget|NumElementsInQueue]|
method.
```

<a id="sym-726954"></a>

## vraudio::SemiLocklessFifo::Node::Node

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 94 · function

```
vraudio::SemiLocklessFifo::Node::Node()
```

AST · строки 94–94

```
94 Инициализирует — : next(nullptr)
94 Пустое тело функции.
```

<a id="sym-726955"></a>

## vraudio::SemiLocklessFifo::SemiLocklessFifo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 128 · function

```
vraudio::SemiLocklessFifo::SemiLocklessFifo()
```

AST · строки 128–131

```
129 Инициализирует — : fifo_size_(0), enable_sleeping_(true)
130 Записывает в head_ значение tail_ = new Node()
```

<a id="sym-726956"></a>

## vraudio::SemiLocklessFifo::~SemiLocklessFifo

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 134 · function

```
vraudio::SemiLocklessFifo::~SemiLocklessFifo()
```

AST · строки 134–139

```
135 Вызывает Clear()
136 Вызывает DCHECK_EQ(head_, tail_)
137 Вызывает DCHECK(head_->next.load() == nullptr)
138 Операция — delete head_
```

<a id="sym-726957"></a>

## vraudio::SemiLocklessFifo::PushBack

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 142 · function

```
void vraudio::SemiLocklessFifo::PushBack(DataType && input)
```

AST · строки 142–158

```
143 Объявляет — std::lock_guard<std::mutex> lock(push_mutex_);
144 Записывает в tail_->data значение std::move(input)
145 Объявляет — Node* const new_node = new Node();
146 Вызывает DCHECK(tail_->next.load() == nullptr)
147 Записывает в tail_->next значение new_node
148 Записывает в tail_ значение new_node
149 Операция — ++fifo_size_
155 Объявляет — std::lock_guard<std::mutex> lock(push_conditional_mutex_);
157 Вызывает push_conditional_.notify_all()
```

<a id="sym-726958"></a>

## vraudio::SemiLocklessFifo::PopFront

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 161 · function

```
DataType vraudio::SemiLocklessFifo::PopFront()
```

AST · строки 161–181

```
162 Вызывает DCHECK(!Empty())
164 Объявляет — Node* const front_node = head_;
165 Записывает в head_ значение front_node->next
167 Объявляет — DataType output = std::move(front_node->data);
168 Операция — delete front_node
170 Вызывает DCHECK_GT(fifo_size_.load(), 0u)
171 Операция — --fifo_size_
177 Объявляет — std::lock_guard<std::mutex> lock(pop_conditional_mutex_);
179 Вызывает pop_conditional_.notify_one()
180 Возвращает output
```

<a id="sym-726959"></a>

## vraudio::SemiLocklessFifo::Empty

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 184 · function

```
bool vraudio::SemiLocklessFifo::Empty() const
```

AST · строки 184–186

```
185 Возвращает fifo_size_.load() == 0
```

<a id="sym-726960"></a>

## vraudio::SemiLocklessFifo::Clear

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 189 · function

```
void vraudio::SemiLocklessFifo::Clear()
```

AST · строки 189–194

```
190 Цикл с условием — while (!Empty())
191   Вызывает PopFront()
193 Вызывает DCHECK_EQ(fifo_size_, 0u)
```

<a id="sym-726961"></a>

## vraudio::SemiLocklessFifo::SleepUntilBelowSizeTarget

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 197 · function

```
bool vraudio::SemiLocklessFifo::SleepUntilBelowSizeTarget(size_t target_size,const ClockDuration & max_wait)
```

AST · строки 197–205

```
199 Вызывает DCHECK_GT(target_size, 0)
200 Объявляет — std::unique_lock<std::mutex> lock(pop_conditional_mutex_);
201 Вызывает pop_conditional_.wait_for(lock, max_wait, [this, target_size]() { return fifo_size_ < target_size || !enable_sleeping_.load(); })
204 Возвращает fifo_size_ < target_size
```

<a id="sym-726962"></a>

## vraudio::SemiLocklessFifo::SleepUntilBelowSizeTarget::__anon913392c90102

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 201 · function

```
vraudio::SemiLocklessFifo::SleepUntilBelowSizeTarget::__anon913392c90102()
```

Лямбда AST · строки 201–203

```
201 Захват лямбды — [this, target_size]
202 Возвращает fifo_size_ < target_size || !enable_sleeping_.load()
```

<a id="sym-726963"></a>

## vraudio::SemiLocklessFifo::SleepUntilNumElementsInQueue

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 208 · function

```
bool vraudio::SemiLocklessFifo::SleepUntilNumElementsInQueue(size_t target_size,const ClockDuration & max_wait)
```

AST · строки 208–216

```
210 Вызывает DCHECK_GT(target_size, 0u)
211 Объявляет — std::unique_lock<std::mutex> lock(push_conditional_mutex_);
212 Вызывает push_conditional_.wait_for(lock, max_wait, [this, target_size]() { return fifo_size_ >= target_size || !enable_sleeping_.load(); })
215 Возвращает fifo_size_ >= target_size
```

<a id="sym-726964"></a>

## vraudio::SemiLocklessFifo::SleepUntilNumElementsInQueue::__anon913392c90202

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 212 · function

```
vraudio::SemiLocklessFifo::SleepUntilNumElementsInQueue::__anon913392c90202()
```

Лямбда AST · строки 212–214

```
212 Захват лямбды — [this, target_size]
213 Возвращает fifo_size_ >= target_size || !enable_sleeping_.load()
```

<a id="sym-726965"></a>

## vraudio::SemiLocklessFifo::EnableBlockingSleepUntilMethods

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/semi_lockless_fifo.h, строка 219 · function

```
void vraudio::SemiLocklessFifo::EnableBlockingSleepUntilMethods(bool enable)
```

AST · строки 219–228

```
220 Записывает в enable_sleeping_ значение enable
224 Объявляет — std::lock_guard<std::mutex> lock(pop_conditional_mutex_);
225 Объявляет — std::lock_guard<std::mutex> lock(push_conditional_mutex_);
226 Вызывает pop_conditional_.notify_one()
227 Вызывает push_conditional_.notify_one()
```

<a id="sym-726966"></a>

## vraudio::SumAndDifferenceProcessor::SumAndDifferenceProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sum_and_difference_processor.cc, строка 25 · function

```
vraudio::SumAndDifferenceProcessor::SumAndDifferenceProcessor(size_t num_frames)
```

AST · строки 25–26

```
26 Инициализирует — : temp_buffer_(kNumMonoChannels, num_frames)
26 Пустое тело функции.
```

<a id="sym-726967"></a>

## vraudio::SumAndDifferenceProcessor::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sum_and_difference_processor.cc, строка 28 · function

```
void vraudio::SumAndDifferenceProcessor::Process(AudioBuffer * stereo_buffer)
```

AST · строки 28–38

```
30 Вызывает DCHECK_EQ(stereo_buffer->num_channels(), kNumStereoChannels)
31 Объявляет — AudioBuffer::Channel* temp_channel = &temp_buffer_[0];
34 Записывает в *temp_channel значение (*stereo_buffer)[0]
35 Обновляет *temp_channel операцией -= с (*stereo_buffer)[1]
36 Обновляет (*stereo_buffer)[0] операцией += с (*stereo_buffer)[1]
37 Записывает в (*stereo_buffer)[1] значение *temp_channel
```

<a id="sym-726968"></a>

## vraudio::SumAndDifferenceProcessor::SumAndDifferenceProcessor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sum_and_difference_processor.h, строка 32 · prototype

```
vraudio::SumAndDifferenceProcessor::SumAndDifferenceProcessor(size_t num_frames)
```

[Разбор связанной реализации](symbols-0727.md#sym-726966)

Комментарий исходника

```
Constructs a stereo sum and difference processor.

@param num_frames Number of frames in the stereo input audio buffer.
```

<a id="sym-726969"></a>

## vraudio::SumAndDifferenceProcessor::Process

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/sum_and_difference_processor.h, строка 35 · prototype

```
void vraudio::SumAndDifferenceProcessor::Process(AudioBuffer * stereo_buffer)
```

[Разбор связанной реализации](symbols-0727.md#sym-726967)

Комментарий исходника

```
Converts a 2-channel buffer signals into their sum and difference.
```

<a id="sym-726970"></a>

## vraudio::TaskThreadPool::WorkerThread::WorkerThread

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 55 · function

```
vraudio::TaskThreadPool::WorkerThread::WorkerThread()
```

AST · строки 55–56

```
56 Инициализирует — : parent_pool_(), task_closure_(), task_loop_triggered_(false)
56 Пустое тело функции.
```

<a id="sym-726971"></a>

## vraudio::TaskThreadPool::WorkerThread::WorkerThread

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 62 · function

```
vraudio::TaskThreadPool::WorkerThread::WorkerThread(const TaskThreadPool::WorkerThread &)
```

AST · строки 62–63

```
63 Инициализирует — : parent_pool_(), task_closure_(), task_loop_triggered_(false)
63 Пустое тело функции.
```

<a id="sym-726972"></a>

## vraudio::TaskThreadPool::WorkerThread::~WorkerThread

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 66 · prototype

```
vraudio::TaskThreadPool::WorkerThread::~WorkerThread()
```

[Разбор связанной реализации](symbols-0727.md#sym-726989)

Комментарий исходника

```
Destructor.
```

<a id="sym-726973"></a>

## vraudio::TaskThreadPool::WorkerThread::SetParentAndStart

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 72 · prototype

```
bool vraudio::TaskThreadPool::WorkerThread::SetParentAndStart(TaskThreadPool * parent_pool)
```

[Разбор связанной реализации](symbols-0727.md#sym-726990)

Комментарий исходника

```
Sets the parent pool for this |WorkerThread|.

@param parent_pool The |TaskThreadPool| which owns this |WorkerThread|.
@return True indicates that the thread could be started.
```

<a id="sym-726974"></a>

## vraudio::TaskThreadPool::WorkerThread::Run

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 78 · prototype

```
void vraudio::TaskThreadPool::WorkerThread::Run(TaskClosure task_closure)
```

Комментарий исходника

```
Indicates that the worker thread should run the |TaskClosure| task.

@param task_closure The task function which |TaskThreadPool| assigns to
this |WorkerThread|.
```

<a id="sym-726975"></a>

## vraudio::TaskThreadPool::WorkerThread::Join

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 81 · prototype

```
void vraudio::TaskThreadPool::WorkerThread::Join()
```

[Разбор связанной реализации](symbols-0727.md#sym-726992)

Комментарий исходника

```
Waits for the |WorkerThread| task loop to exit, for shutdown.
```

<a id="sym-726976"></a>

## vraudio::TaskThreadPool::WorkerThread::IsAvailable

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 84 · prototype

```
bool vraudio::TaskThreadPool::WorkerThread::IsAvailable() const
```

[Разбор связанной реализации](symbols-0727.md#sym-726993)

Комментарий исходника

```
Checks whether this |WorkerThread| is available for a task assignment.
```

<a id="sym-726977"></a>

## vraudio::TaskThreadPool::WorkerThread::TaskLoop

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 90 · prototype

```
void vraudio::TaskThreadPool::WorkerThread::TaskLoop()
```

[Разбор связанной реализации](symbols-0727.md#sym-726994)

Комментарий исходника

```
The task loop for this |WorkerThread|. This function will wait for an
assigned task, execute the task, and then reset itself to wait for the next
task.
```

<a id="sym-726978"></a>

## vraudio::TaskThreadPool::TaskThreadPool

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 114 · function

```
vraudio::TaskThreadPool::TaskThreadPool()
```

AST · строки 114–116

```
115 Инициализирует — : num_worker_threads_available_(0), is_pool_running_(false)
116 Пустое тело функции.
```

<a id="sym-726979"></a>

## vraudio::TaskThreadPool::~TaskThreadPool

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 118 · function

```
vraudio::TaskThreadPool::~TaskThreadPool()
```

Передаёт управление StopThreadPool без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–118

```
118 Вызывает StopThreadPool()
```

<a id="sym-726980"></a>

## vraudio::TaskThreadPool::StartThreadPool

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 120 · function

```
bool vraudio::TaskThreadPool::StartThreadPool(size_t num_worker_threads)
```

AST · строки 120–144

```
121 Если (is_pool_running_)
122   Возвращает true
124 Записывает в is_pool_running_ значение true
125 Вызывает worker_threads_.resize(num_worker_threads)
128 Перебор — for (auto& worker_thread : worker_threads_)
129   Объявляет — bool thread_started = worker_thread.SetParentAndStart(this);
130   Если (!thread_started)
131     Вызывает StopThreadPool()
132     Возвращает false
137 Объявляет — std::unique_lock<std::mutex> worker_lock(worker_available_mutex_);
138 Вызывает worker_available_condition_.wait(worker_lock, [this, num_worker_threads]() { return !is_pool_running_.load() || num_worker_threads_available_.load() == static_cast<int>(num_worker_threads); })
143 Возвращает true
```

<a id="sym-726981"></a>

## vraudio::TaskThreadPool::StartThreadPool::__anon2b629a5a0102

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 138 · function

```
vraudio::TaskThreadPool::StartThreadPool::__anon2b629a5a0102()
```

Лямбда AST · строки 138–141

```
138 Захват лямбды — [this, num_worker_threads]
139 Возвращает !is_pool_running_.load() || num_worker_threads_available_.load() == static_cast<int>(num_worker_threads)
```

<a id="sym-726982"></a>

## vraudio::TaskThreadPool::StopThreadPool

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 146 · function

```
void vraudio::TaskThreadPool::StopThreadPool()
```

AST · строки 146–159

```
147 Если (!is_pool_running_)
148   Завершает вызов без значения
152 Объявляет — std::lock_guard<std::mutex> worker_lock(worker_available_mutex_);
153 Записывает в is_pool_running_ значение false
155 Вызывает worker_available_condition_.notify_one()
158 Вызывает worker_threads_.resize(0)
```

<a id="sym-726983"></a>

## vraudio::TaskThreadPool::WaitUntilWorkerBecomesAvailable

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 161 · function

```
bool vraudio::TaskThreadPool::WaitUntilWorkerBecomesAvailable()
```

AST · строки 161–174

```
162 Если (!is_pool_running_.load())
163   Возвращает false
165 Если (num_worker_threads_available_.load() > 0)
166   Возвращает true
168 Объявляет — std::unique_lock<std::mutex> worker_lock(worker_available_mutex_);
169 Вызывает worker_available_condition_.wait(worker_lock, [this]() { return (num_worker_threads_available_.load() > 0) || !is_pool_running_.load(); })
173 Возвращает num_worker_threads_available_.load() > 0 && is_pool_running_.load()
```

<a id="sym-726984"></a>

## vraudio::TaskThreadPool::WaitUntilWorkerBecomesAvailable::__anon2b629a5a0202

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 169 · function

```
vraudio::TaskThreadPool::WaitUntilWorkerBecomesAvailable::__anon2b629a5a0202()
```

Лямбда AST · строки 169–172

```
169 Захват лямбды — [this]
170 Возвращает (num_worker_threads_available_.load() > 0) || !is_pool_running_.load()
```

<a id="sym-726985"></a>

## vraudio::TaskThreadPool::RunOnWorkerThread

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 176 · function

```
bool vraudio::TaskThreadPool::RunOnWorkerThread(TaskThreadPool::TaskClosure closure)
```

AST · строки 176–198

```
177 Если (!is_pool_running_.load() || num_worker_threads_available_.load() == 0)
178   Возвращает false
181 Объявляет — WorkerThread* available_worker_thread = nullptr;
182 Перебор — for (auto& worker_thread : worker_threads_)
183   Если (worker_thread.IsAvailable())
184     Записывает в available_worker_thread значение &worker_thread
185     Выходит из ближайшего цикла или switch — break;
188 Вызывает DCHECK(available_worker_thread)
190 Объявляет — std::lock_guard<std::mutex> lock(worker_available_mutex_);
191 Операция — --num_worker_threads_available_
194 Если (available_worker_thread)
195   Вызывает available_worker_thread->Run(std::move(closure))
197 Возвращает true
```

<a id="sym-726986"></a>

## vraudio::TaskThreadPool::GetAvailableTaskThreadCount

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 200 · function

```
size_t vraudio::TaskThreadPool::GetAvailableTaskThreadCount() const
```

Возвращает результат num_worker_threads_available_.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–202

```
201 Возвращает num_worker_threads_available_.load()
```

<a id="sym-726987"></a>

## vraudio::TaskThreadPool::IsPoolRunning

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 204 · function

```
bool vraudio::TaskThreadPool::IsPoolRunning()
```

Возвращает результат is_pool_running_.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает is_pool_running_.load()
```

<a id="sym-726988"></a>

## vraudio::TaskThreadPool::SignalWorkerAvailable

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 206 · function

```
void vraudio::TaskThreadPool::SignalWorkerAvailable()
```

AST · строки 206–212

```
208 Объявляет — std::lock_guard<std::mutex> lock(worker_available_mutex_);
209 Операция — ++num_worker_threads_available_
211 Вызывает worker_available_condition_.notify_one()
```

<a id="sym-726989"></a>

## vraudio::TaskThreadPool::WorkerThread::~WorkerThread

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 214 · function

```
vraudio::TaskThreadPool::WorkerThread::~WorkerThread()
```

Передаёт управление Join без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 214–214

```
214 Вызывает Join()
```

<a id="sym-726990"></a>

## vraudio::TaskThreadPool::WorkerThread::SetParentAndStart

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 216 · function

```
bool vraudio::TaskThreadPool::WorkerThread::SetParentAndStart(TaskThreadPool * parent_pool)
```

Границы Ctags · строки 216–223

```
218 Записывает в parent_pool_ значение parent_pool
221 Записывает в task_thread_ значение std::thread(std::bind(&WorkerThread::TaskLoop, this))
222 Возвращает true
```

<a id="sym-726991"></a>

## vraudio::TaskThreadPool::WorkerThread::Run

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 225 · function

```
void vraudio::TaskThreadPool::WorkerThread::Run(TaskThreadPool::TaskClosure closure)
```

Границы Ctags · строки 225–234

```
226 Если (closure)
227   Записывает в task_closure_ значение std::move(closure)
229   Объявляет — std::lock_guard<std::mutex> lock(execute_task_mutex_);
230   Записывает в task_loop_triggered_ значение true
232   Вызывает execute_task_condition_.notify_one()
```

<a id="sym-726992"></a>

## vraudio::TaskThreadPool::WorkerThread::Join

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 236 · function

```
void vraudio::TaskThreadPool::WorkerThread::Join()
```

Границы Ctags · строки 236–245

```
237 Вызывает DCHECK(!parent_pool_->IsPoolRunning())
240 Объявляет — std::lock_guard<std::mutex> lock(execute_task_mutex_);
241 Вызывает execute_task_condition_.notify_one()
242 Если (task_thread_.joinable())
243   Вызывает task_thread_.join()
```

<a id="sym-726993"></a>

## vraudio::TaskThreadPool::WorkerThread::IsAvailable

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 247 · function

```
bool vraudio::TaskThreadPool::WorkerThread::IsAvailable() const
```

Границы Ctags · строки 247–249

```
248 Возвращает !task_loop_triggered_.load()
```

<a id="sym-726994"></a>

## vraudio::TaskThreadPool::WorkerThread::TaskLoop

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 251 · function

```
void vraudio::TaskThreadPool::WorkerThread::TaskLoop()
```

Границы Ctags · строки 251–272

```
254 Записывает в task_loop_triggered_ значение false
256 Цикл с условием — while (parent_pool_->IsPoolRunning() || task_closure_ != nullptr)
257   Вызывает parent_pool_->SignalWorkerAvailable()
258   Объявляет — std::unique_lock<std::mutex> task_lock(execute_task_mutex_);
259   Вызывает execute_task_condition_.wait(task_lock, [this]() { return task_loop_triggered_.load() || !parent_pool_->IsPoolRunning(); })
264   Если (task_closure_ != nullptr)
265     Вызывает task_closure_()
268     Записывает в task_closure_ значение nullptr
270   Записывает в task_loop_triggered_ значение false
```

<a id="sym-726995"></a>

## vraudio::TaskThreadPool::WorkerThread::TaskLoop::__anon2b629a5a0302

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.cc, строка 259 · function

```
vraudio::TaskThreadPool::WorkerThread::TaskLoop::__anon2b629a5a0302()
```

Лямбда AST · строки 259–261

```
259 Захват лямбды — [this]
260 Возвращает task_loop_triggered_.load() || !parent_pool_->IsPoolRunning()
```

<a id="sym-726996"></a>

## vraudio::TaskThreadPool::TaskThreadPool

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.h, строка 68 · prototype

```
vraudio::TaskThreadPool::TaskThreadPool()
```

[Разбор связанной реализации](symbols-0727.md#sym-726978)

Комментарий исходника

```
Constructor.
```

<a id="sym-726997"></a>

## vraudio::TaskThreadPool::~TaskThreadPool

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.h, строка 70 · prototype

```
vraudio::TaskThreadPool::~TaskThreadPool()
```

[Разбор связанной реализации](symbols-0727.md#sym-726979)

<a id="sym-726998"></a>

## vraudio::TaskThreadPool::StartThreadPool

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.h, строка 78 · prototype

```
bool vraudio::TaskThreadPool::StartThreadPool(size_t num_worker_threads)
```

[Разбор связанной реализации](symbols-0727.md#sym-726980)

Комментарий исходника

```
Creates and initializes thread pool. This method blocks until all threads
are loaded and initialized.

@param num_worker_threads The number of worker threads to make available in
the pool.
@return true on success or if thread pool has been already started.
```

<a id="sym-726999"></a>

## vraudio::TaskThreadPool::StopThreadPool

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.h, строка 81 · prototype

```
void vraudio::TaskThreadPool::StopThreadPool()
```

[Разбор связанной реализации](symbols-0727.md#sym-726982)

Комментарий исходника

```
Signals all |WorkerThread|s to stop and waits for completion.
```

<a id="sym-727000"></a>

## vraudio::TaskThreadPool::WaitUntilWorkerBecomesAvailable

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/Private/ResonanceAudioLibrary/resonance_audio/utils/task_thread_pool.h, строка 88 · prototype

```
bool vraudio::TaskThreadPool::WaitUntilWorkerBecomesAvailable()
```

[Разбор связанной реализации](symbols-0727.md#sym-726983)

Комментарий исходника

```
Waits until a |WorkerThread| becomes available. It is assumed that only a
single thread will dispatch threads using this function, and therefore this
function should not itself be considered thread safe.

@return True if a |WorkerThread| is available.
```

