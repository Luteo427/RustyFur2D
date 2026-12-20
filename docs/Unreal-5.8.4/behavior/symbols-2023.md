# Записи 2022001–2023000

[По модулям](README.md) · [Предыдущий том](symbols-2022.md) · [Следующий том](symbols-2024.md)

<a id="sym-2022001"></a>

## rtc::CopyOnWriteBuffer::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 156 · prototype

```
bool rtc::CopyOnWriteBuffer::operator ==(const CopyOnWriteBuffer & buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022002"></a>

## rtc::CopyOnWriteBuffer::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 158 · function

```
bool rtc::CopyOnWriteBuffer::operator !=(const CopyOnWriteBuffer & buf) const
```

AST · строки 158–160

```
159 Возвращает !(*this == buf)
```

<a id="sym-2022003"></a>

## rtc::CopyOnWriteBuffer::operator []

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 162 · function

```
uint8_t rtc::CopyOnWriteBuffer::operator [](size_t index) const
```

AST · строки 162–165

```
163 Вызывает RTC_DCHECK_LT(index, size())
164 Возвращает cdata()[index]
```

<a id="sym-2022004"></a>

## rtc::CopyOnWriteBuffer::SetData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 172 · function

```
void rtc::CopyOnWriteBuffer::SetData(const T * data,size_t size)
```

AST · строки 172–185

```
173 Вызывает RTC_DCHECK(IsConsistent())
174 Если (!buffer_)
175   Записывает в buffer_ значение size > 0 ? new RefCountedBuffer(data, size) : nullptr
176 Иначе
176   Если (!buffer_->HasOneRef())
177     Записывает в buffer_ значение new RefCountedBuffer(data, size, capacity())
178   Иначе
179     Вызывает buffer_->SetData(data, size)
181 Записывает в offset_ значение 0
182 Записывает в size_ значение size
184 Вызывает RTC_DCHECK(IsConsistent())
```

<a id="sym-2022005"></a>

## rtc::CopyOnWriteBuffer::SetData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 191 · function

```
void rtc::CopyOnWriteBuffer::SetData(const T (& array)[N])
```

Передаёт управление SetData с аргументами array, N. Сам вызов записан как отдельная инструкция.

AST · строки 191–193

```
192 Вызывает SetData(array, N)
```

<a id="sym-2022006"></a>

## rtc::CopyOnWriteBuffer::SetData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 195 · function

```
void rtc::CopyOnWriteBuffer::SetData(const CopyOnWriteBuffer & buf)
```

AST · строки 195–203

```
196 Вызывает RTC_DCHECK(IsConsistent())
197 Вызывает RTC_DCHECK(buf.IsConsistent())
198 Если (&buf != this)
199   Записывает в buffer_ значение buf.buffer_
200   Записывает в offset_ значение buf.offset_
201   Записывает в size_ значение buf.size_
```

<a id="sym-2022007"></a>

## rtc::CopyOnWriteBuffer::AppendData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 209 · function

```
void rtc::CopyOnWriteBuffer::AppendData(const T * data,size_t size)
```

AST · строки 209–227

```
210 Вызывает RTC_DCHECK(IsConsistent())
211 Если (!buffer_)
212   Записывает в buffer_ значение new RefCountedBuffer(data, size)
213   Записывает в offset_ значение 0
214   Записывает в size_ значение size
215   Вызывает RTC_DCHECK(IsConsistent())
216   Завершает вызов без значения
219 Вызывает UnshareAndEnsureCapacity(std::max(capacity(), size_ + size))
221 Вызывает buffer_->SetSize(offset_ + size_)
223 Вызывает buffer_->AppendData(data, size)
224 Обновляет size_ операцией += с size
226 Вызывает RTC_DCHECK(IsConsistent())
```

<a id="sym-2022008"></a>

## rtc::CopyOnWriteBuffer::AppendData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 233 · function

```
void rtc::CopyOnWriteBuffer::AppendData(const T (& array)[N])
```

Передаёт управление AppendData с аргументами array, N. Сам вызов записан как отдельная инструкция.

AST · строки 233–235

```
234 Вызывает AppendData(array, N)
```

<a id="sym-2022009"></a>

## rtc::CopyOnWriteBuffer::AppendData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 243 · function

```
void rtc::CopyOnWriteBuffer::AppendData(const VecT & v)
```

AST · строки 243–245

```
244 Вызывает AppendData(v.data(), v.size())
```

<a id="sym-2022010"></a>

## rtc::CopyOnWriteBuffer::SetSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 251 · prototype

```
void rtc::CopyOnWriteBuffer::SetSize(size_t size)
```

Комментарий исходника

```
Sets the size of the buffer. If the new size is smaller than the old, the
buffer contents will be kept but truncated; if the new size is greater,
the existing contents will be kept and the new space will be
uninitialized.
```

<a id="sym-2022011"></a>

## rtc::CopyOnWriteBuffer::EnsureCapacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 256 · prototype

```
void rtc::CopyOnWriteBuffer::EnsureCapacity(size_t capacity)
```

Комментарий исходника

```
Ensure that the buffer size can be increased to at least capacity without
further reallocation. (Of course, this operation might need to reallocate
the buffer.)
```

<a id="sym-2022012"></a>

## rtc::CopyOnWriteBuffer::Clear

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 260 · prototype

```
void rtc::CopyOnWriteBuffer::Clear()
```

Комментарий исходника

```
Resets the buffer to zero size without altering capacity. Works even if the
buffer has been moved from.
```

<a id="sym-2022013"></a>

## rtc::swap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 263 · function

```
void rtc::swap(CopyOnWriteBuffer & a,CopyOnWriteBuffer & b)
```

AST · строки 263–267

```
264 Вызывает a.buffer_.swap(b.buffer_)
265 Вызывает std::swap(a.offset_, b.offset_)
266 Вызывает std::swap(a.size_, b.size_)
```

<a id="sym-2022014"></a>

## rtc::CopyOnWriteBuffer::Slice

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 269 · function

```
CopyOnWriteBuffer rtc::CopyOnWriteBuffer::Slice(size_t offset,size_t length) const
```

AST · строки 269–276

```
270 Объявляет — CopyOnWriteBuffer slice(*this);
271 Вызывает RTC_DCHECK_LE(offset, size_)
272 Вызывает RTC_DCHECK_LE(length + offset, size_)
273 Обновляет slice.offset_ операцией += с offset
274 Записывает в slice.size_ значение length
275 Возвращает slice
```

<a id="sym-2022015"></a>

## rtc::CopyOnWriteBuffer::UnshareAndEnsureCapacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 282 · prototype

```
void rtc::CopyOnWriteBuffer::UnshareAndEnsureCapacity(size_t new_capacity)
```

Комментарий исходника

```
Create a copy of the underlying data if it is referenced from other Buffer
objects or there is not enough capacity.
```

<a id="sym-2022016"></a>

## rtc::CopyOnWriteBuffer::IsConsistent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/copy_on_write_buffer.h, строка 285 · function

```
bool rtc::CopyOnWriteBuffer::IsConsistent() const
```

AST · строки 285–292

```
286 Если (buffer_)
287   Возвращает buffer_->capacity() > 0 && offset_ <= buffer_->size() && offset_ + size_ <= buffer_->size()
289 Иначе
290   Возвращает size_ == 0 && offset_ == 0
```

<a id="sym-2022017"></a>

## rtc::GetProcessCpuTimeNanos

Source/ThirdParty/WebRTC/5414/Include/rtc_base/cpu_time.h, строка 20 · prototype

```
int64_t rtc::GetProcessCpuTimeNanos()
```

Комментарий исходника

```
Returns total CPU time of a current process in nanoseconds.
Time base is unknown, therefore use only to calculate deltas.
```

<a id="sym-2022018"></a>

## rtc::GetThreadCpuTimeNanos

Source/ThirdParty/WebRTC/5414/Include/rtc_base/cpu_time.h, строка 24 · prototype

```
int64_t rtc::GetThreadCpuTimeNanos()
```

Комментарий исходника

```
Returns total CPU time of a current thread in nanoseconds.
Time base is unknown, therefore use only to calculate deltas.
```

<a id="sym-2022019"></a>

## rtc::UpdateCrc32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crc32.h, строка 25 · prototype

```
uint32_t rtc::UpdateCrc32(uint32_t initial,const void * buf,size_t len)
```

Комментарий исходника

```
Updates a CRC32 checksum with `len` bytes from `buf`. `initial` holds the
checksum result from the previous update; for the first call, it should be 0.
```

<a id="sym-2022020"></a>

## rtc::ComputeCrc32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crc32.h, строка 28 · function

```
uint32_t rtc::ComputeCrc32(const void * buf,size_t len)
```

Возвращает результат UpdateCrc32 с аргументами 0, buf, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–30

```
29 Возвращает UpdateCrc32(0, buf, len)
```

<a id="sym-2022021"></a>

## rtc::ComputeCrc32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crc32.h, строка 31 · function

```
uint32_t rtc::ComputeCrc32(absl::string_view str)
```

AST · строки 31–33

```
32 Возвращает ComputeCrc32(str.data(), str.size())
```

<a id="sym-2022022"></a>

## rtc::CryptStringImpl::~CryptStringImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 24 · function

```
rtc::CryptStringImpl::~CryptStringImpl()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-2022023"></a>

## rtc::CryptStringImpl::GetLength

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 25 · prototype

```
size_t rtc::CryptStringImpl::GetLength() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022024"></a>

## rtc::CryptStringImpl::CopyTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 26 · prototype

```
void rtc::CryptStringImpl::CopyTo(char * dest,bool nullterminate) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022025"></a>

## rtc::CryptStringImpl::UrlEncode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 27 · prototype

```
std::string rtc::CryptStringImpl::UrlEncode() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022026"></a>

## rtc::CryptStringImpl::Copy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 28 · prototype

```
CryptStringImpl * rtc::CryptStringImpl::Copy() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022027"></a>

## rtc::CryptStringImpl::CopyRawTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 29 · prototype

```
void rtc::CryptStringImpl::CopyRawTo(std::vector<unsigned char> * dest) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022028"></a>

## rtc::EmptyCryptStringImpl::~EmptyCryptStringImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 34 · function

```
rtc::EmptyCryptStringImpl::~EmptyCryptStringImpl()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-2022029"></a>

## rtc::EmptyCryptStringImpl::GetLength

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 35 · prototype

```
size_t rtc::EmptyCryptStringImpl::GetLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022030"></a>

## rtc::EmptyCryptStringImpl::CopyTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 36 · prototype

```
void rtc::EmptyCryptStringImpl::CopyTo(char * dest,bool nullterminate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022031"></a>

## rtc::EmptyCryptStringImpl::UrlEncode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 37 · prototype

```
std::string rtc::EmptyCryptStringImpl::UrlEncode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022032"></a>

## rtc::EmptyCryptStringImpl::Copy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 38 · prototype

```
CryptStringImpl * rtc::EmptyCryptStringImpl::Copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022033"></a>

## rtc::EmptyCryptStringImpl::CopyRawTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 39 · prototype

```
void rtc::EmptyCryptStringImpl::CopyRawTo(std::vector<unsigned char> * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022034"></a>

## rtc::CryptString::CryptString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 44 · prototype

```
rtc::CryptString::CryptString()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022035"></a>

## rtc::CryptString::GetLength

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 45 · function

```
size_t rtc::CryptString::GetLength() const
```

Возвращает результат impl_->GetLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает impl_->GetLength()
```

<a id="sym-2022036"></a>

## rtc::CryptString::CopyTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 46 · function

```
void rtc::CryptString::CopyTo(char * dest,bool nullterminate) const
```

Передаёт управление impl_->CopyTo с аргументами dest, nullterminate. Сам вызов записан как отдельная инструкция.

AST · строки 46–48

```
47 Вызывает impl_->CopyTo(dest, nullterminate)
```

<a id="sym-2022037"></a>

## rtc::CryptString::CryptString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 49 · prototype

```
rtc::CryptString::CryptString(const CryptString & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022038"></a>

## rtc::CryptString::CryptString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 50 · prototype

```
rtc::CryptString::CryptString(const CryptStringImpl & impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022039"></a>

## rtc::CryptString::~CryptString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 51 · prototype

```
rtc::CryptString::~CryptString()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022040"></a>

## rtc::CryptString::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 52 · function

```
CryptString & rtc::CryptString::operator =(const CryptString & other)
```

Границы Ctags · строки 52–57

```
53 Если (this != &other)
54   Вызывает impl_.reset(other.impl_->Copy())
56 Возвращает *this
```

<a id="sym-2022041"></a>

## rtc::CryptString::Clear

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 58 · function

```
void rtc::CryptString::Clear()
```

AST · строки 58–58

```
58 Вызывает impl_.reset(new EmptyCryptStringImpl())
```

<a id="sym-2022042"></a>

## rtc::CryptString::UrlEncode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 59 · function

```
std::string rtc::CryptString::UrlEncode() const
```

Возвращает результат impl_->UrlEncode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает impl_->UrlEncode()
```

<a id="sym-2022043"></a>

## rtc::CryptString::CopyRawTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/crypt_string.h, строка 60 · function

```
void rtc::CryptString::CopyRawTo(std::vector<unsigned char> * dest) const
```

Возвращает результат impl_->CopyRawTo с аргументами dest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает impl_->CopyRawTo(dest)
```

<a id="sym-2022044"></a>

## rtc::DataRateLimiter::DataRateLimiter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/data_rate_limiter.h, строка 29 · function

```
rtc::DataRateLimiter::DataRateLimiter(size_t max,double period)
```

AST · строки 29–34

```
30 Инициализирует — : max_per_period_(max), period_length_(period), used_in_period_(0), period_start_(0.0), period_end_(period)
34 Пустое тело функции.
```

<a id="sym-2022045"></a>

## rtc::DataRateLimiter::~DataRateLimiter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/data_rate_limiter.h, строка 35 · function

```
rtc::DataRateLimiter::~DataRateLimiter()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-2022046"></a>

## rtc::DataRateLimiter::CanUse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/data_rate_limiter.h, строка 40 · prototype

```
bool rtc::DataRateLimiter::CanUse(size_t desired,double time)
```

Комментарий исходника

```
Returns true if if the desired quantity is available in the
current period (< (max - used)).  Once the given time passes the
end of the period, used is set to zero and more use is available.
```

<a id="sym-2022047"></a>

## rtc::DataRateLimiter::Use

Source/ThirdParty/WebRTC/5414/Include/rtc_base/data_rate_limiter.h, строка 43 · prototype

```
void rtc::DataRateLimiter::Use(size_t used,double time)
```

Комментарий исходника

```
Increment the quantity used this period.  If past the end of a
period, a new period is started.
```

<a id="sym-2022048"></a>

## rtc::DataRateLimiter::used_in_period

Source/ThirdParty/WebRTC/5414/Include/rtc_base/data_rate_limiter.h, строка 45 · function

```
size_t rtc::DataRateLimiter::used_in_period() const
```

AST · строки 45–45

```
45 Возвращает used_in_period_
```

<a id="sym-2022049"></a>

## rtc::DataRateLimiter::max_per_period

Source/ThirdParty/WebRTC/5414/Include/rtc_base/data_rate_limiter.h, строка 47 · function

```
size_t rtc::DataRateLimiter::max_per_period() const
```

AST · строки 47–47

```
47 Возвращает max_per_period_
```

<a id="sym-2022050"></a>

## rtc::RecursiveCriticalSection::RecursiveCriticalSection

Source/ThirdParty/WebRTC/5414/Include/rtc_base/deprecated/recursive_critical_section.h, строка 55 · prototype

```
rtc::RecursiveCriticalSection::RecursiveCriticalSection()
```

Вхождение вызова · строки 55–55

```
55 В теле другой функции вызывается RecursiveCriticalSection(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2022051"></a>

## rtc::RecursiveCriticalSection::~RecursiveCriticalSection

Source/ThirdParty/WebRTC/5414/Include/rtc_base/deprecated/recursive_critical_section.h, строка 56 · prototype

```
rtc::RecursiveCriticalSection::~RecursiveCriticalSection()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022052"></a>

## rtc::RecursiveCriticalSection::Enter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/deprecated/recursive_critical_section.h, строка 58 · prototype

```
void rtc::RecursiveCriticalSection::Enter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022053"></a>

## rtc::RecursiveCriticalSection::TryEnter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/deprecated/recursive_critical_section.h, строка 59 · prototype

```
bool rtc::RecursiveCriticalSection::TryEnter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022054"></a>

## rtc::RecursiveCriticalSection::Leave

Source/ThirdParty/WebRTC/5414/Include/rtc_base/deprecated/recursive_critical_section.h, строка 60 · prototype

```
void rtc::RecursiveCriticalSection::Leave() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022055"></a>

## rtc::RecursiveCriticalSection::CurrentThreadIsOwner

Source/ThirdParty/WebRTC/5414/Include/rtc_base/deprecated/recursive_critical_section.h, строка 64 · prototype

```
bool rtc::RecursiveCriticalSection::CurrentThreadIsOwner() const
```

Комментарий исходника

```
Use only for RTC_DCHECKing.
```

<a id="sym-2022056"></a>

## rtc::CritScope::RTC_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/rtc_base/deprecated/recursive_critical_section.h, строка 95 · prototype

```
const RecursiveCriticalSection * cs rtc::CritScope::RTC_EXCLUSIVE_LOCK_FUNCTION(cs)
```

[Одноимённые определения макроса](macros.md#macro-1749)

<a id="sym-2022057"></a>

## rtc::CritScope::RTC_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/rtc_base/deprecated/recursive_critical_section.h, строка 96 · prototype

```
~CritScope () rtc::CritScope::RTC_UNLOCK_FUNCTION()
```

[Одноимённые определения макроса](macros.md#macro-1755)

<a id="sym-2022058"></a>

## rtc::CritScope::CritScope

Source/ThirdParty/WebRTC/5414/Include/rtc_base/deprecated/recursive_critical_section.h, строка 98 · prototype

```
rtc::CritScope::CritScope(const CritScope &)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022059"></a>

## rtc::CritScope::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/deprecated/recursive_critical_section.h, строка 99 · prototype

```
CritScope & rtc::CritScope::operator =(const CritScope &)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022060"></a>

## UE_epoch_time_offset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/epoch_time_offset.h, строка 8 · prototype

```
time_t UE_epoch_time_offset()
```

Комментарий исходника

```
UE function to return the offset of time between actual unix epoch and the value returned by POSIX time()
```

<a id="sym-2022061"></a>

## rtc::Event::Event

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 68 · prototype

```
rtc::Event::Event()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022062"></a>

## rtc::Event::Event

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 69 · prototype

```
rtc::Event::Event(bool manual_reset,bool initially_signaled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022063"></a>

## rtc::Event::Event

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 70 · prototype

```
rtc::Event::Event(const Event &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022064"></a>

## rtc::Event::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 71 · prototype

```
Event & rtc::Event::operator =(const Event &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022065"></a>

## rtc::Event::~Event

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 72 · prototype

```
rtc::Event::~Event()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022066"></a>

## rtc::Event::Set

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 74 · prototype

```
void rtc::Event::Set()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022067"></a>

## rtc::Event::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 75 · prototype

```
void rtc::Event::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022068"></a>

## rtc::Event::Wait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 87 · prototype

```
bool rtc::Event::Wait(webrtc::TimeDelta give_up_after,webrtc::TimeDelta warn_after)
```

Комментарий исходника

```
Waits for the event to become signaled, but logs a warning if it takes more
than `warn_after`, and gives up completely if it takes more than
`give_up_after`. (If `warn_after >= give_up_after`, no warning will be
logged.) Either or both may be `kForever`, which means wait indefinitely.

Care is taken so that the underlying OS wait call isn't requested to sleep
shorter than `give_up_after`.

Returns true if the event was signaled, false if there was a timeout or
some other error.
```

<a id="sym-2022069"></a>

## rtc::Event::Wait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 90 · function

```
bool rtc::Event::Wait(webrtc::TimeDelta give_up_after)
```

AST · строки 90–94

```
91 Возвращает Wait(give_up_after, give_up_after.IsPlusInfinity() ? webrtc::TimeDelta::Seconds(3) : kForever)
```

<a id="sym-2022070"></a>

## rtc::Event::WinSystemEvent::WinSystemEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 101 · prototype

```
rtc::Event::WinSystemEvent::WinSystemEvent(HANDLE event_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022071"></a>

## rtc::Event::WinSystemEvent::~WinSystemEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 102 · prototype

```
rtc::Event::WinSystemEvent::~WinSystemEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022072"></a>

## rtc::Event::WinSystemEvent::Set

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 104 · prototype

```
void rtc::Event::WinSystemEvent::Set()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022073"></a>

## rtc::Event::WinSystemEvent::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 105 · prototype

```
void rtc::Event::WinSystemEvent::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022074"></a>

## rtc::Event::WinSystemEvent::Wait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 106 · prototype

```
bool rtc::Event::WinSystemEvent::Wait(webrtc::TimeDelta give_up_after,webrtc::TimeDelta warn_after)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022075"></a>

## rtc::Event::ConditionVariableEvent::ConditionVariableEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 114 · prototype

```
rtc::Event::ConditionVariableEvent::ConditionVariableEvent(bool manual_reset,bool initially_signaled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022076"></a>

## rtc::Event::ConditionVariableEvent::~ConditionVariableEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 115 · prototype

```
rtc::Event::ConditionVariableEvent::~ConditionVariableEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022077"></a>

## rtc::Event::ConditionVariableEvent::Set

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 116 · prototype

```
void rtc::Event::ConditionVariableEvent::Set()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022078"></a>

## rtc::Event::ConditionVariableEvent::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 117 · prototype

```
void rtc::Event::ConditionVariableEvent::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022079"></a>

## rtc::Event::ConditionVariableEvent::Wait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 118 · prototype

```
bool rtc::Event::ConditionVariableEvent::Wait(webrtc::TimeDelta give_up_after,webrtc::TimeDelta warn_after)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022080"></a>

## rtc::Event::GetDefaultValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 130 · function

```
T rtc::Event::GetDefaultValue() const
```

AST · строки 130–133

```
132 Возвращает T{}
```

<a id="sym-2022081"></a>

## rtc::Event::GetDefaultValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 135 · function

```
void rtc::Event::GetDefaultValue() const
```

AST · строки 135–137

```
136 Пустое тело функции.
```

<a id="sym-2022082"></a>

## rtc::Event::Visit

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 140 · function

```
decltype(auto) rtc::Event::Visit(Callable && callable)
```

AST · строки 140–155

```
142 Если (WinSystemEvent* event = std::get_if<WinSystemEvent>(&event_impl_))
144   Возвращает callable(*event)
146 Иначе
146   Если (ConditionVariableEvent* event = std::get_if<ConditionVariableEvent>(&event_impl_))
148     Возвращает callable(*event)
150   Иначе
152     Вызывает RTC_CHECK(false)
153     Возвращает GetDefaultValue<decltype(callable(*(reinterpret_cast<WinSystemEvent*>(0))))>()
```

<a id="sym-2022083"></a>

## rtc::Event::CreateEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 157 · prototype

```
EventImplType rtc::Event::CreateEvent(bool manual_reset,bool initially_signaled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022084"></a>

## rtc::ScopedAllowBaseSyncPrimitives::ScopedAllowBaseSyncPrimitives

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 178 · function

```
rtc::ScopedAllowBaseSyncPrimitives::ScopedAllowBaseSyncPrimitives()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-2022085"></a>

## rtc::ScopedAllowBaseSyncPrimitives::~ScopedAllowBaseSyncPrimitives

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 179 · function

```
rtc::ScopedAllowBaseSyncPrimitives::~ScopedAllowBaseSyncPrimitives()
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-2022086"></a>

## rtc::ScopedAllowBaseSyncPrimitivesForTesting::ScopedAllowBaseSyncPrimitivesForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 184 · function

```
rtc::ScopedAllowBaseSyncPrimitivesForTesting::ScopedAllowBaseSyncPrimitivesForTesting()
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-2022087"></a>

## rtc::ScopedAllowBaseSyncPrimitivesForTesting::~ScopedAllowBaseSyncPrimitivesForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 185 · function

```
rtc::ScopedAllowBaseSyncPrimitivesForTesting::~ScopedAllowBaseSyncPrimitivesForTesting()
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-2022088"></a>

## rtc::ScopedDisallowWait::ScopedDisallowWait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 191 · prototype

```
rtc::ScopedDisallowWait::ScopedDisallowWait()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022089"></a>

## rtc::ScopedDisallowWait::DisallowYieldHandler::YieldExecution

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event.h, строка 196 · function

```
void rtc::ScopedDisallowWait::DisallowYieldHandler::YieldExecution()
```

Передаёт управление RTC_DCHECK_NOTREACHED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает RTC_DCHECK_NOTREACHED()
```

<a id="sym-2022090"></a>

## webrtc::SetupEventTracer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event_tracer.h, строка 51 · prototype

```
void webrtc::SetupEventTracer(GetCategoryEnabledPtr get_category_enabled_ptr,AddTraceEventPtr add_trace_event_ptr)
```

Комментарий исходника

```
User of WebRTC can call this method to setup event tracing.

This method must be called before any WebRTC methods. Functions
provided should be thread-safe.
```

<a id="sym-2022091"></a>

## webrtc::EventTracer::GetCategoryEnabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event_tracer.h, строка 58 · prototype

```
const unsigned char * webrtc::EventTracer::GetCategoryEnabled(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022092"></a>

## webrtc::EventTracer::AddTraceEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event_tracer.h, строка 60 · prototype

```
void webrtc::EventTracer::AddTraceEvent(char phase,const unsigned char * category_enabled,const char * name,unsigned long long id,int num_args,const char ** arg_names,const unsigned char * arg_types,const unsigned long long * arg_values,unsigned char flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022093"></a>

## rtc::tracing::SetupInternalTracer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event_tracer.h, строка 76 · prototype

```
RTC_EXPORT void rtc::tracing::SetupInternalTracer(bool enable_all_categories=true)
```

Комментарий исходника

```
Set up internal event tracer.
```

<a id="sym-2022094"></a>

## rtc::tracing::StartInternalCapture

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event_tracer.h, строка 77 · prototype

```
RTC_EXPORT bool rtc::tracing::StartInternalCapture(absl::string_view filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022095"></a>

## rtc::tracing::StartInternalCaptureToFile

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event_tracer.h, строка 78 · prototype

```
RTC_EXPORT void rtc::tracing::StartInternalCaptureToFile(FILE * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022096"></a>

## rtc::tracing::StopInternalCapture

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event_tracer.h, строка 79 · prototype

```
RTC_EXPORT void rtc::tracing::StopInternalCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022097"></a>

## rtc::tracing::ShutdownInternalTracer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/event_tracer.h, строка 81 · prototype

```
RTC_EXPORT void rtc::tracing::ShutdownInternalTracer()
```

Комментарий исходника

```
Make sure we run this, this will tear down the internal tracing.
```

<a id="sym-2022098"></a>

## webrtc::AlrExperimentSettings::CreateFromFieldTrial

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/alr_experiment.h, строка 35 · prototype

```
absl::optional<AlrExperimentSettings> webrtc::AlrExperimentSettings::CreateFromFieldTrial(absl::string_view experiment_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022099"></a>

## webrtc::AlrExperimentSettings::CreateFromFieldTrial

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/alr_experiment.h, строка 37 · prototype

```
absl::optional<AlrExperimentSettings> webrtc::AlrExperimentSettings::CreateFromFieldTrial(const FieldTrialsView & key_value_config,absl::string_view experiment_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022100"></a>

## webrtc::AlrExperimentSettings::MaxOneFieldTrialEnabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/alr_experiment.h, строка 40 · prototype

```
bool webrtc::AlrExperimentSettings::MaxOneFieldTrialEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022101"></a>

## webrtc::AlrExperimentSettings::MaxOneFieldTrialEnabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/alr_experiment.h, строка 41 · prototype

```
bool webrtc::AlrExperimentSettings::MaxOneFieldTrialEnabled(const FieldTrialsView & key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022102"></a>

## webrtc::AlrExperimentSettings::AlrExperimentSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/alr_experiment.h, строка 44 · prototype

```
webrtc::AlrExperimentSettings::AlrExperimentSettings()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022103"></a>

## webrtc::BalancedDegradationSettings::BalancedDegradationSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 26 · prototype

```
webrtc::BalancedDegradationSettings::BalancedDegradationSettings(const FieldTrialsView & field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022104"></a>

## webrtc::BalancedDegradationSettings::~BalancedDegradationSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 27 · prototype

```
webrtc::BalancedDegradationSettings::~BalancedDegradationSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022105"></a>

## webrtc::BalancedDegradationSettings::CodecTypeSpecific::CodecTypeSpecific

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 30 · function

```
webrtc::BalancedDegradationSettings::CodecTypeSpecific::CodecTypeSpecific()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-2022106"></a>

## webrtc::BalancedDegradationSettings::CodecTypeSpecific::CodecTypeSpecific

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 31 · function

```
webrtc::BalancedDegradationSettings::CodecTypeSpecific::CodecTypeSpecific(int qp_low,int qp_high,int fps,int kbps,int kbps_res)
```

AST · строки 31–36

```
32 Инициализирует — : qp_low(qp_low), qp_high(qp_high), fps(fps), kbps(kbps), kbps_res(kbps_res)
36 Пустое тело функции.
```

<a id="sym-2022107"></a>

## webrtc::BalancedDegradationSettings::CodecTypeSpecific::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 38 · function

```
bool webrtc::BalancedDegradationSettings::CodecTypeSpecific::operator ==(const CodecTypeSpecific & o) const
```

AST · строки 38–41

```
39 Возвращает qp_low == o.qp_low && qp_high == o.qp_high && fps == o.fps && kbps == o.kbps && kbps_res == o.kbps_res
```

<a id="sym-2022108"></a>

## webrtc::BalancedDegradationSettings::CodecTypeSpecific::GetQpLow

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 43 · prototype

```
absl::optional<int> webrtc::BalancedDegradationSettings::CodecTypeSpecific::GetQpLow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022109"></a>

## webrtc::BalancedDegradationSettings::CodecTypeSpecific::GetQpHigh

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 44 · prototype

```
absl::optional<int> webrtc::BalancedDegradationSettings::CodecTypeSpecific::GetQpHigh() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022110"></a>

## webrtc::BalancedDegradationSettings::CodecTypeSpecific::GetFps

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 45 · prototype

```
absl::optional<int> webrtc::BalancedDegradationSettings::CodecTypeSpecific::GetFps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022111"></a>

## webrtc::BalancedDegradationSettings::CodecTypeSpecific::GetKbps

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 46 · prototype

```
absl::optional<int> webrtc::BalancedDegradationSettings::CodecTypeSpecific::GetKbps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022112"></a>

## webrtc::BalancedDegradationSettings::CodecTypeSpecific::GetKbpsRes

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 47 · prototype

```
absl::optional<int> webrtc::BalancedDegradationSettings::CodecTypeSpecific::GetKbpsRes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022113"></a>

## webrtc::BalancedDegradationSettings::Config::Config

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 58 · prototype

```
webrtc::BalancedDegradationSettings::Config::Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022114"></a>

## webrtc::BalancedDegradationSettings::Config::Config

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 59 · prototype

```
webrtc::BalancedDegradationSettings::Config::Config(int pixels,int fps,int kbps,int kbps_res,int fps_diff,CodecTypeSpecific vp8,CodecTypeSpecific vp9,CodecTypeSpecific h264,CodecTypeSpecific av1,CodecTypeSpecific generic)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022115"></a>

## webrtc::BalancedDegradationSettings::Config::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 70 · function

```
bool webrtc::BalancedDegradationSettings::Config::operator ==(const Config & o) const
```

AST · строки 70–75

```
71 Возвращает pixels == o.pixels && fps == o.fps && kbps == o.kbps && kbps_res == o.kbps_res && fps_diff == o.fps_diff && vp8 == o.vp8 && vp9 == o.vp9 && h264 == o.h264 && av1 == o.av1 && generic == o.generic
```

<a id="sym-2022116"></a>

## webrtc::BalancedDegradationSettings::GetConfigs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 113 · prototype

```
std::vector<Config> webrtc::BalancedDegradationSettings::GetConfigs() const
```

Комментарий исходника

```
Returns configurations from field trial on success (default on failure).
```

<a id="sym-2022117"></a>

## webrtc::BalancedDegradationSettings::MinFps

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 116 · prototype

```
int webrtc::BalancedDegradationSettings::MinFps(VideoCodecType type,int pixels) const
```

Комментарий исходника

```
Gets the min/max framerate from `configs_` based on `pixels`.
```

<a id="sym-2022118"></a>

## webrtc::BalancedDegradationSettings::MaxFps

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 117 · prototype

```
int webrtc::BalancedDegradationSettings::MaxFps(VideoCodecType type,int pixels) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022119"></a>

## webrtc::BalancedDegradationSettings::CanAdaptUp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 120 · prototype

```
bool webrtc::BalancedDegradationSettings::CanAdaptUp(VideoCodecType type,int pixels,uint32_t bitrate_bps) const
```

Комментарий исходника

```
Checks if quality can be increased based on `pixels` and `bitrate_bps`.
```

<a id="sym-2022120"></a>

## webrtc::BalancedDegradationSettings::CanAdaptUpResolution

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 121 · prototype

```
bool webrtc::BalancedDegradationSettings::CanAdaptUpResolution(VideoCodecType type,int pixels,uint32_t bitrate_bps) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022121"></a>

## webrtc::BalancedDegradationSettings::MinFpsDiff

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 126 · prototype

```
absl::optional<int> webrtc::BalancedDegradationSettings::MinFpsDiff(int pixels) const
```

Комментарий исходника

```
Gets the min framerate diff from `configs_` based on `pixels`.
```

<a id="sym-2022122"></a>

## webrtc::BalancedDegradationSettings::GetQpThresholds

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 129 · prototype

```
absl::optional<VideoEncoder::QpThresholds> webrtc::BalancedDegradationSettings::GetQpThresholds(VideoCodecType type,int pixels) const
```

Комментарий исходника

```
Gets QpThresholds for the codec `type` based on `pixels`.
```

<a id="sym-2022123"></a>

## webrtc::BalancedDegradationSettings::GetMinFpsConfig

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 134 · prototype

```
absl::optional<Config> webrtc::BalancedDegradationSettings::GetMinFpsConfig(int pixels) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022124"></a>

## webrtc::BalancedDegradationSettings::GetMaxFpsConfig

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 135 · prototype

```
absl::optional<Config> webrtc::BalancedDegradationSettings::GetMaxFpsConfig(int pixels) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022125"></a>

## webrtc::BalancedDegradationSettings::GetConfig

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/balanced_degradation_settings.h, строка 136 · prototype

```
Config webrtc::BalancedDegradationSettings::GetConfig(int pixels) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022126"></a>

## webrtc::BandwidthQualityScalerSettings::ParseFromFieldTrials

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/bandwidth_quality_scaler_settings.h, строка 22 · prototype

```
BandwidthQualityScalerSettings webrtc::BandwidthQualityScalerSettings::ParseFromFieldTrials()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022127"></a>

## webrtc::BandwidthQualityScalerSettings::BitrateStateUpdateInterval

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/bandwidth_quality_scaler_settings.h, строка 24 · prototype

```
absl::optional<uint32_t> webrtc::BandwidthQualityScalerSettings::BitrateStateUpdateInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022128"></a>

## webrtc::BandwidthQualityScalerSettings::BandwidthQualityScalerSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/bandwidth_quality_scaler_settings.h, строка 27 · prototype

```
webrtc::BandwidthQualityScalerSettings::BandwidthQualityScalerSettings(const FieldTrialsView * const key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022129"></a>

## webrtc::CpuSpeedExperiment::CpuSpeedExperiment

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/cpu_speed_experiment.h, строка 24 · prototype

```
webrtc::CpuSpeedExperiment::CpuSpeedExperiment()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022130"></a>

## webrtc::CpuSpeedExperiment::~CpuSpeedExperiment

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/cpu_speed_experiment.h, строка 25 · prototype

```
webrtc::CpuSpeedExperiment::~CpuSpeedExperiment()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022131"></a>

## webrtc::CpuSpeedExperiment::GetValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/cpu_speed_experiment.h, строка 54 · prototype

```
absl::optional<int> webrtc::CpuSpeedExperiment::GetValue(int pixels,int num_cores) const
```

Комментарий исходника

```
Gets the cpu speed based on `pixels` and `num_cores`.
```

<a id="sym-2022132"></a>

## webrtc::EncoderInfoSettings::~EncoderInfoSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 26 · prototype

```
webrtc::EncoderInfoSettings::~EncoderInfoSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022133"></a>

## webrtc::EncoderInfoSettings::requested_resolution_alignment

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 36 · prototype

```
absl::optional<int> webrtc::EncoderInfoSettings::requested_resolution_alignment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022134"></a>

## webrtc::EncoderInfoSettings::apply_alignment_to_all_simulcast_layers

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 37 · function

```
bool webrtc::EncoderInfoSettings::apply_alignment_to_all_simulcast_layers() const
```

Возвращает результат apply_alignment_to_all_simulcast_layers_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–39

```
38 Возвращает apply_alignment_to_all_simulcast_layers_.Get()
```

<a id="sym-2022135"></a>

## webrtc::EncoderInfoSettings::resolution_bitrate_limits

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 40 · function

```
std::vector<VideoEncoder::ResolutionBitrateLimits> webrtc::EncoderInfoSettings::resolution_bitrate_limits() const
```

AST · строки 40–43

```
42 Возвращает resolution_bitrate_limits_
```

<a id="sym-2022136"></a>

## webrtc::EncoderInfoSettings::GetDefaultSinglecastBitrateLimits

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 46 · prototype

```
std::vector<VideoEncoder::ResolutionBitrateLimits> webrtc::EncoderInfoSettings::GetDefaultSinglecastBitrateLimits(VideoCodecType codec_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022137"></a>

## webrtc::EncoderInfoSettings::GetDefaultSinglecastBitrateLimitsForResolution

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 49 · prototype

```
absl::optional<VideoEncoder::ResolutionBitrateLimits> webrtc::EncoderInfoSettings::GetDefaultSinglecastBitrateLimitsForResolution(VideoCodecType codec_type,int frame_size_pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022138"></a>

## webrtc::EncoderInfoSettings::GetDefaultSinglecastBitrateLimitsWhenQpIsUntrusted

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 53 · prototype

```
std::vector<VideoEncoder::ResolutionBitrateLimits> webrtc::EncoderInfoSettings::GetDefaultSinglecastBitrateLimitsWhenQpIsUntrusted()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022139"></a>

## webrtc::EncoderInfoSettings::GetSinglecastBitrateLimitForResolutionWhenQpIsUntrusted

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 56 · prototype

```
absl::optional<VideoEncoder::ResolutionBitrateLimits> webrtc::EncoderInfoSettings::GetSinglecastBitrateLimitForResolutionWhenQpIsUntrusted(absl::optional<int> frame_size_pixels,const std::vector<VideoEncoder::ResolutionBitrateLimits> & resolution_bitrate_limits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022140"></a>

## webrtc::EncoderInfoSettings::EncoderInfoSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 62 · prototype

```
webrtc::EncoderInfoSettings::EncoderInfoSettings(absl::string_view name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022141"></a>

## webrtc::SimulcastEncoderAdapterEncoderInfoSettings::SimulcastEncoderAdapterEncoderInfoSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 73 · prototype

```
webrtc::SimulcastEncoderAdapterEncoderInfoSettings::SimulcastEncoderAdapterEncoderInfoSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022142"></a>

## webrtc::SimulcastEncoderAdapterEncoderInfoSettings::~SimulcastEncoderAdapterEncoderInfoSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 74 · function

```
webrtc::SimulcastEncoderAdapterEncoderInfoSettings::~SimulcastEncoderAdapterEncoderInfoSettings()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-2022143"></a>

## webrtc::LibvpxVp8EncoderInfoSettings::LibvpxVp8EncoderInfoSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 80 · prototype

```
webrtc::LibvpxVp8EncoderInfoSettings::LibvpxVp8EncoderInfoSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022144"></a>

## webrtc::LibvpxVp8EncoderInfoSettings::~LibvpxVp8EncoderInfoSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 81 · function

```
webrtc::LibvpxVp8EncoderInfoSettings::~LibvpxVp8EncoderInfoSettings()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-2022145"></a>

## webrtc::LibvpxVp9EncoderInfoSettings::LibvpxVp9EncoderInfoSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 87 · prototype

```
webrtc::LibvpxVp9EncoderInfoSettings::LibvpxVp9EncoderInfoSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022146"></a>

## webrtc::LibvpxVp9EncoderInfoSettings::~LibvpxVp9EncoderInfoSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/encoder_info_settings.h, строка 88 · function

```
webrtc::LibvpxVp9EncoderInfoSettings::~LibvpxVp9EncoderInfoSettings()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-2022147"></a>

## webrtc::FieldTrialListBase::FieldTrialListBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 40 · prototype

```
webrtc::FieldTrialListBase::FieldTrialListBase(absl::string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022148"></a>

## webrtc::FieldTrialListBase::Failed

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 42 · prototype

```
bool webrtc::FieldTrialListBase::Failed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022149"></a>

## webrtc::FieldTrialListBase::Used

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 43 · prototype

```
bool webrtc::FieldTrialListBase::Used() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022150"></a>

## webrtc::FieldTrialListBase::Size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 45 · prototype

```
int webrtc::FieldTrialListBase::Size()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022151"></a>

## webrtc::FieldTrialList::FieldTrialList

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 56 · function

```
webrtc::FieldTrialList::FieldTrialList(absl::string_view key)
```

AST · строки 56–56

```
56 Инициализирует — : FieldTrialList(key, {})
56 Пустое тело функции.
```

<a id="sym-2022152"></a>

## webrtc::FieldTrialList::FieldTrialList

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 57 · function

```
webrtc::FieldTrialList::FieldTrialList(absl::string_view key,std::initializer_list<T> default_values)
```

AST · строки 57–58

```
58 Инициализирует — : FieldTrialListBase(key), values_(default_values)
58 Пустое тело функции.
```

<a id="sym-2022153"></a>

## webrtc::FieldTrialList::Get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 60 · function

```
std::vector<T> webrtc::FieldTrialList::Get() const
```

AST · строки 60–60

```
60 Возвращает values_
```

<a id="sym-2022154"></a>

## webrtc::FieldTrialList::operator std::vector<T>

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 61 · function

```
webrtc::FieldTrialList::operator std::vector<T>() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–61

```
61 Возвращает Get()
```

<a id="sym-2022155"></a>

## webrtc::FieldTrialList::operator []

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 62 · function

```
std::vector<T>::const_reference webrtc::FieldTrialList::operator [](size_t index) const
```

Возвращает результат индексирования values_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа values_.

AST · строки 62–64

```
63 Возвращает values_[index]
```

<a id="sym-2022156"></a>

## webrtc::FieldTrialList::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 65 · function

```
const std::vector<T> * webrtc::FieldTrialList::operator ->() const
```

Применяет унарный оператор & к values_ и возвращает результат.

AST · строки 65–65

```
65 Возвращает &values_
```

<a id="sym-2022157"></a>

## webrtc::FieldTrialList::Parse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 68 · function

```
bool webrtc::FieldTrialList::Parse(absl::optional<std::string> str_value)
```

AST · строки 68–90

```
69 Записывает в parse_got_called_ значение true
71 Если (!str_value)
72   Вызывает values_.clear()
73   Возвращает true
76 Объявляет — std::vector<T> new_values_;
78 Перебор — for (const absl::string_view token : rtc::split(str_value.value(), '|'))
79   Объявляет — absl::optional<T> value = ParseTypedParameter<T>(token);
80   Если (value)
81     Вызывает new_values_.push_back(*value)
82   Иначе
83     Записывает в failed_ значение true
84     Возвращает false
88 Вызывает values_.swap(new_values_)
89 Возвращает true
```

<a id="sym-2022158"></a>

## webrtc::FieldTrialList::Size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 92 · function

```
int webrtc::FieldTrialList::Size()
```

Возвращает результат values_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает values_.size()
```

<a id="sym-2022159"></a>

## webrtc::FieldTrialListWrapper::~FieldTrialListWrapper

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 100 · prototype

```
webrtc::FieldTrialListWrapper::~FieldTrialListWrapper()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022160"></a>

## webrtc::FieldTrialListWrapper::WriteElement

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 104 · prototype

```
void webrtc::FieldTrialListWrapper::WriteElement(void * struct_to_write,int index)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022161"></a>

## webrtc::FieldTrialListWrapper::GetList

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 106 · prototype

```
FieldTrialListBase * webrtc::FieldTrialListWrapper::GetList()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022162"></a>

## webrtc::FieldTrialListWrapper::Length

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 108 · prototype

```
int webrtc::FieldTrialListWrapper::Length()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022163"></a>

## webrtc::FieldTrialListWrapper::Failed

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 111 · prototype

```
bool webrtc::FieldTrialListWrapper::Failed()
```

Комментарий исходника

```
Returns true iff the wrapped list has failed to parse at least one token.
```

<a id="sym-2022164"></a>

## webrtc::FieldTrialListWrapper::Used

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 113 · prototype

```
bool webrtc::FieldTrialListWrapper::Used()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022165"></a>

## webrtc::FieldTrialListWrapper::FieldTrialListWrapper

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 116 · prototype

```
webrtc::FieldTrialListWrapper::FieldTrialListWrapper()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022166"></a>

## webrtc::field_trial_list_impl::TypedFieldTrialListWrapper::TypedFieldTrialListWrapper

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 134 · function

```
webrtc::field_trial_list_impl::TypedFieldTrialListWrapper::TypedFieldTrialListWrapper(absl::string_view key,std::function<void (void *,T)> sink)
```

AST · строки 134–136

```
136 Инициализирует — : list_(key), sink_(sink)
136 Пустое тело функции.
```

<a id="sym-2022167"></a>

## webrtc::field_trial_list_impl::TypedFieldTrialListWrapper::WriteElement

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 138 · function

```
void webrtc::field_trial_list_impl::TypedFieldTrialListWrapper::WriteElement(void * struct_to_write,int index)
```

Передаёт управление sink_ с аргументами struct_to_write, list_[index]. Сам вызов записан как отдельная инструкция.

AST · строки 138–140

```
139 Вызывает sink_(struct_to_write, list_[index])
```

<a id="sym-2022168"></a>

## webrtc::field_trial_list_impl::TypedFieldTrialListWrapper::GetList

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 142 · function

```
FieldTrialListBase * webrtc::field_trial_list_impl::TypedFieldTrialListWrapper::GetList()
```

Применяет унарный оператор & к list_ и возвращает результат.

AST · строки 142–142

```
142 Возвращает &list_
```

<a id="sym-2022169"></a>

## webrtc::FieldTrialStructMember

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 153 · function

```
FieldTrialListWrapper * webrtc::FieldTrialStructMember(absl::string_view key,F accessor)
```

AST · строки 153–159

```
155 Возвращает new field_trial_list_impl::TypedFieldTrialListWrapper< typename Traits::ret>(key, [accessor](void* s, typename Traits::ret t) { *accessor(static_cast<typename Traits::src*>(s)) = t; })
```

<a id="sym-2022170"></a>

## webrtc::FieldTrialStructMember::__anon0357956a0102

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 156 · function

```
webrtc::FieldTrialStructMember::__anon0357956a0102(void* s, typename Traits::ret t)
```

Лямбда AST · строки 156–158

```
156 Захват лямбды — [accessor]
157 Записывает в *accessor(static_cast<typename Traits::src*>(s)) значение t
```

<a id="sym-2022171"></a>

## webrtc::FieldTrialStructListBase::FieldTrialStructListBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 165 · function

```
webrtc::FieldTrialStructListBase::FieldTrialStructListBase(std::initializer_list<FieldTrialListWrapper * > sub_lists)
```

AST · строки 165–175

```
167 Инициализирует — : FieldTrialParameterInterface(""), sub_lists_()
170 Цикл — for (FieldTrialListWrapper* const* it = sub_lists.begin(); it != sub_lists.end(); it++)
172   Вызывает sub_parameters_.push_back((*it)->GetList())
173   Вызывает sub_lists_.push_back(std::unique_ptr<FieldTrialListWrapper>(*it))
```

<a id="sym-2022172"></a>

## webrtc::FieldTrialStructListBase::ValidateAndGetLength

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 181 · prototype

```
int webrtc::FieldTrialStructListBase::ValidateAndGetLength()
```

Комментарий исходника

```
Check that all of our sublists that were in the field trial string had the
same number of elements. If they do, we return that length. If they had
different lengths, any sublist had parse failures or no sublists had
user-supplied values, we return -1.
```

<a id="sym-2022173"></a>

## webrtc::FieldTrialStructListBase::Parse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 183 · prototype

```
bool webrtc::FieldTrialStructListBase::Parse(absl::optional<std::string> str_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022174"></a>

## webrtc::FieldTrialStructList::FieldTrialStructList

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 191 · function

```
webrtc::FieldTrialStructList::FieldTrialStructList(std::initializer_list<FieldTrialListWrapper * > l,std::initializer_list<S> default_list)
```

AST · строки 191–193

```
193 Инициализирует — : FieldTrialStructListBase(l), values_(default_list)
193 Пустое тело функции.
```

<a id="sym-2022175"></a>

## webrtc::FieldTrialStructList::Get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 195 · function

```
std::vector<S> webrtc::FieldTrialStructList::Get() const
```

AST · строки 195–195

```
195 Возвращает values_
```

<a id="sym-2022176"></a>

## webrtc::FieldTrialStructList::operator std::vector<S>

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 196 · function

```
webrtc::FieldTrialStructList::operator std::vector<S>() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 196–196

```
196 Возвращает Get()
```

<a id="sym-2022177"></a>

## webrtc::FieldTrialStructList::operator []

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 197 · function

```
const S & webrtc::FieldTrialStructList::operator [](size_t index) const
```

Возвращает результат индексирования values_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа values_.

Границы Ctags · строки 197–197

```
197 Возвращает values_[index]
```

<a id="sym-2022178"></a>

## webrtc::FieldTrialStructList::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 198 · function

```
const std::vector<S> * webrtc::FieldTrialStructList::operator ->() const
```

Применяет унарный оператор & к values_ и возвращает результат.

AST · строки 198–198

```
198 Возвращает &values_
```

<a id="sym-2022179"></a>

## webrtc::FieldTrialStructList::ParseDone

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_list.h, строка 201 · function

```
void webrtc::FieldTrialStructList::ParseDone()
```

AST · строки 201–218

```
202 Объявляет — int length = ValidateAndGetLength();
204 Если (length == -1)
205   Завершает вызов без значения
207 Объявляет — std::vector<S> new_values(length, S());
209 Перебор — for (std::unique_ptr<FieldTrialListWrapper>& li : sub_lists_)
210   Если (li->Used())
211     Цикл — for (int i = 0; i < length; i++)
212       Вызывает li->WriteElement(&new_values[i], i)
217 Вызывает values_.swap(new_values)
```

<a id="sym-2022180"></a>

## webrtc::FieldTrialParameterInterface::~FieldTrialParameterInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 41 · prototype

```
webrtc::FieldTrialParameterInterface::~FieldTrialParameterInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022181"></a>

## webrtc::FieldTrialParameterInterface::key

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 42 · function

```
std::string webrtc::FieldTrialParameterInterface::key() const
```

AST · строки 42–42

```
42 Возвращает key_
```

<a id="sym-2022182"></a>

## webrtc::FieldTrialParameterInterface::FieldTrialParameterInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 46 · prototype

```
webrtc::FieldTrialParameterInterface::FieldTrialParameterInterface(const FieldTrialParameterInterface &)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022183"></a>

## webrtc::FieldTrialParameterInterface::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 47 · prototype

```
FieldTrialParameterInterface & webrtc::FieldTrialParameterInterface::operator =(const FieldTrialParameterInterface &)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2022184"></a>

## webrtc::FieldTrialParameterInterface::FieldTrialParameterInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 49 · prototype

```
webrtc::FieldTrialParameterInterface::FieldTrialParameterInterface(absl::string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022185"></a>

## webrtc::FieldTrialParameterInterface::MarkAsUsed

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 53 · function

```
void webrtc::FieldTrialParameterInterface::MarkAsUsed()
```

Выполняет присваивание used_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в used_ значение true
```

<a id="sym-2022186"></a>

## webrtc::FieldTrialParameterInterface::Parse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 54 · prototype

```
bool webrtc::FieldTrialParameterInterface::Parse(absl::optional<std::string> str_value)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022187"></a>

## webrtc::FieldTrialParameterInterface::ParseDone

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 56 · function

```
void webrtc::FieldTrialParameterInterface::ParseDone()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-2022188"></a>

## webrtc::ParseFieldTrial

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 67 · prototype

```
void webrtc::ParseFieldTrial(std::initializer_list<FieldTrialParameterInterface * > fields,absl::string_view trial_string)
```

Комментарий исходника

```
ParseFieldTrial function parses the given string and fills the given fields
with extracted values if available.
```

<a id="sym-2022189"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 74 · prototype

```
absl::optional<T> webrtc::ParseTypedParameter(absl::string_view)
```

Комментарий исходника

```
Specialize this in code file for custom types. Should return absl::nullopt if
the given string cannot be properly parsed.
```

<a id="sym-2022190"></a>

## webrtc::FieldTrialParameter::FieldTrialParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 81 · function

```
webrtc::FieldTrialParameter::FieldTrialParameter(absl::string_view key,T default_value)
```

AST · строки 81–82

```
82 Инициализирует — : FieldTrialParameterInterface(key), value_(default_value)
82 Пустое тело функции.
```

<a id="sym-2022191"></a>

## webrtc::FieldTrialParameter::Get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 83 · function

```
T webrtc::FieldTrialParameter::Get() const
```

AST · строки 83–83

```
83 Возвращает value_
```

<a id="sym-2022192"></a>

## webrtc::FieldTrialParameter::operator T

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 84 · function

```
webrtc::FieldTrialParameter::operator T() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84–84

```
84 Возвращает Get()
```

<a id="sym-2022193"></a>

## webrtc::FieldTrialParameter::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 85 · function

```
const T * webrtc::FieldTrialParameter::operator ->() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 85–85

```
85 Возвращает &value_
```

<a id="sym-2022194"></a>

## webrtc::FieldTrialParameter::SetForTest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 87 · function

```
void webrtc::FieldTrialParameter::SetForTest(T value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–87

```
87 Записывает в value_ значение value
```

<a id="sym-2022195"></a>

## webrtc::FieldTrialParameter::Parse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 90 · function

```
bool webrtc::FieldTrialParameter::Parse(absl::optional<std::string> str_value)
```

AST · строки 90–99

```
91 Если (str_value)
92   Объявляет — absl::optional<T> value = ParseTypedParameter<T>(*str_value);
93   Если (value.has_value())
94     Записывает в value_ значение value.value()
95     Возвращает true
98 Возвращает false
```

<a id="sym-2022196"></a>

## webrtc::FieldTrialConstrained::FieldTrialConstrained

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 111 · function

```
webrtc::FieldTrialConstrained::FieldTrialConstrained(absl::string_view key,T default_value,absl::optional<T> lower_limit,absl::optional<T> upper_limit)
```

AST · строки 111–118

```
115 Инициализирует — : FieldTrialParameterInterface(key), value_(default_value), lower_limit_(lower_limit), upper_limit_(upper_limit)
118 Пустое тело функции.
```

<a id="sym-2022197"></a>

## webrtc::FieldTrialConstrained::Get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 119 · function

```
T webrtc::FieldTrialConstrained::Get() const
```

AST · строки 119–119

```
119 Возвращает value_
```

<a id="sym-2022198"></a>

## webrtc::FieldTrialConstrained::operator T

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 120 · function

```
webrtc::FieldTrialConstrained::operator T() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 120–120

```
120 Возвращает Get()
```

<a id="sym-2022199"></a>

## webrtc::FieldTrialConstrained::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 121 · function

```
const T * webrtc::FieldTrialConstrained::operator ->() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 121–121

```
121 Возвращает &value_
```

<a id="sym-2022200"></a>

## webrtc::FieldTrialConstrained::Parse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 124 · function

```
bool webrtc::FieldTrialConstrained::Parse(absl::optional<std::string> str_value)
```

AST · строки 124–134

```
125 Если (str_value)
126   Объявляет — absl::optional<T> value = ParseTypedParameter<T>(*str_value);
127   Если (value && (!lower_limit_ || *value >= *lower_limit_) && (!upper_limit_ || *value <= *upper_limit_))
129     Записывает в value_ значение *value
130     Возвращает true
133 Возвращает false
```

<a id="sym-2022201"></a>

## webrtc::AbstractFieldTrialEnum::AbstractFieldTrialEnum

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 144 · prototype

```
webrtc::AbstractFieldTrialEnum::AbstractFieldTrialEnum(absl::string_view key,int default_value,std::map<std::string,int> mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022202"></a>

## webrtc::AbstractFieldTrialEnum::AbstractFieldTrialEnum

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 148 · prototype

```
webrtc::AbstractFieldTrialEnum::AbstractFieldTrialEnum(const AbstractFieldTrialEnum &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022203"></a>

## webrtc::AbstractFieldTrialEnum::Parse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 151 · prototype

```
bool webrtc::AbstractFieldTrialEnum::Parse(absl::optional<std::string> str_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022204"></a>

## webrtc::FieldTrialEnum::FieldTrialEnum

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 165 · function

```
webrtc::FieldTrialEnum::FieldTrialEnum(absl::string_view key,T default_value,std::map<std::string,T> mapping)
```

AST · строки 165–170

```
168 Инициализирует — : AbstractFieldTrialEnum(key, static_cast<int>(default_value), ToIntMap(mapping))
170 Пустое тело функции.
```

<a id="sym-2022205"></a>

## webrtc::FieldTrialEnum::Get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 171 · function

```
T webrtc::FieldTrialEnum::Get() const
```

AST · строки 171–171

```
171 Возвращает static_cast<T>(value_)
```

<a id="sym-2022206"></a>

## webrtc::FieldTrialEnum::operator T

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 172 · function

```
webrtc::FieldTrialEnum::operator T() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 172–172

```
172 Возвращает Get()
```

<a id="sym-2022207"></a>

## webrtc::FieldTrialEnum::ToIntMap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 175 · function

```
std::map<std::string,int> webrtc::FieldTrialEnum::ToIntMap(std::map<std::string,T> mapping)
```

AST · строки 175–180

```
176 Объявляет — std::map<std::string, int> res;
177 Перебор — for (const auto& it : mapping)
178   Записывает в res[it.first] значение static_cast<int>(it.second)
179 Возвращает res
```

<a id="sym-2022208"></a>

## webrtc::FieldTrialOptional::FieldTrialOptional

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 188 · function

```
webrtc::FieldTrialOptional::FieldTrialOptional(absl::string_view key)
```

AST · строки 188–189

```
189 Инициализирует — : FieldTrialParameterInterface(key)
189 Пустое тело функции.
```

<a id="sym-2022209"></a>

## webrtc::FieldTrialOptional::FieldTrialOptional

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 190 · function

```
webrtc::FieldTrialOptional::FieldTrialOptional(absl::string_view key,absl::optional<T> default_value)
```

AST · строки 190–191

```
191 Инициализирует — : FieldTrialParameterInterface(key), value_(default_value)
191 Пустое тело функции.
```

<a id="sym-2022210"></a>

## webrtc::FieldTrialOptional::GetOptional

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 192 · function

```
absl::optional<T> webrtc::FieldTrialOptional::GetOptional() const
```

AST · строки 192–192

```
192 Возвращает value_
```

<a id="sym-2022211"></a>

## webrtc::FieldTrialOptional::Value

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 193 · function

```
const T & webrtc::FieldTrialOptional::Value() const
```

Возвращает результат value_.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 193–193

```
193 Возвращает value_.value()
```

<a id="sym-2022212"></a>

## webrtc::FieldTrialOptional::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 194 · function

```
const T & webrtc::FieldTrialOptional::operator *() const
```

Возвращает результат value_.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 194–194

```
194 Возвращает value_.value()
```

<a id="sym-2022213"></a>

## webrtc::FieldTrialOptional::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 195 · function

```
const T * webrtc::FieldTrialOptional::operator ->() const
```

AST · строки 195–195

```
195 Возвращает &value_.value()
```

<a id="sym-2022214"></a>

## webrtc::FieldTrialOptional::operator bool

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 196 · function

```
webrtc::FieldTrialOptional::operator bool() const
```

Возвращает результат value_.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 196–196

```
196 Возвращает value_.has_value()
```

<a id="sym-2022215"></a>

## webrtc::FieldTrialOptional::Parse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 199 · function

```
bool webrtc::FieldTrialOptional::Parse(absl::optional<std::string> str_value)
```

AST · строки 199–209

```
200 Если (str_value)
201   Объявляет — absl::optional<T> value = ParseTypedParameter<T>(*str_value);
202   Если (!value.has_value())
203     Возвращает false
204   Записывает в value_ значение value.value()
205 Иначе
206   Записывает в value_ значение absl::nullopt
208 Возвращает true
```

<a id="sym-2022216"></a>

## webrtc::FieldTrialFlag::FieldTrialFlag

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 220 · prototype

```
webrtc::FieldTrialFlag::FieldTrialFlag(absl::string_view key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022217"></a>

## webrtc::FieldTrialFlag::FieldTrialFlag

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 221 · prototype

```
webrtc::FieldTrialFlag::FieldTrialFlag(absl::string_view key,bool default_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022218"></a>

## webrtc::FieldTrialFlag::Get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 222 · prototype

```
bool webrtc::FieldTrialFlag::Get() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022219"></a>

## webrtc::FieldTrialFlag::operator bool

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 223 · prototype

```
webrtc::FieldTrialFlag::operator bool() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022220"></a>

## webrtc::FieldTrialFlag::Parse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 226 · prototype

```
bool webrtc::FieldTrialFlag::Parse(absl::optional<std::string> str_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022221"></a>

## webrtc::ParseOptionalParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 233 · function

```
absl::optional<absl::optional<T>> webrtc::ParseOptionalParameter(absl::string_view str)
```

AST · строки 233–241

```
235 Если (str.empty())
236   Возвращает absl::optional<T>()
237 Объявляет — auto parsed = ParseTypedParameter<T>(str);
238 Если (parsed.has_value())
239   Возвращает parsed
240 Возвращает absl::nullopt
```

<a id="sym-2022222"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 244 · prototype

```
absl::optional<bool> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022223"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 246 · prototype

```
absl::optional<double> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022224"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 248 · prototype

```
absl::optional<int> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022225"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 250 · prototype

```
absl::optional<unsigned> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022226"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 252 · prototype

```
absl::optional<std::string> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022227"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 256 · prototype

```
absl::optional<absl::optional<bool>> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022228"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 259 · prototype

```
absl::optional<absl::optional<int>> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022229"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 263 · prototype

```
absl::optional<absl::optional<unsigned>> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022230"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_parser.h, строка 266 · prototype

```
absl::optional<absl::optional<double>> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022231"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_units.h, строка 22 · prototype

```
absl::optional<DataRate> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022232"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_units.h, строка 24 · prototype

```
absl::optional<DataSize> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022233"></a>

## webrtc::ParseTypedParameter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/field_trial_units.h, строка 26 · prototype

```
absl::optional<TimeDelta> webrtc::ParseTypedParameter(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022234"></a>

## webrtc::KeyframeIntervalSettings::ParseFromFieldTrials

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/keyframe_interval_settings.h, строка 25 · prototype

```
KeyframeIntervalSettings webrtc::KeyframeIntervalSettings::ParseFromFieldTrials()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022235"></a>

## webrtc::KeyframeIntervalSettings::MinKeyframeSendIntervalMs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/keyframe_interval_settings.h, строка 29 · prototype

```
absl::optional<int> webrtc::KeyframeIntervalSettings::MinKeyframeSendIntervalMs() const
```

Комментарий исходника

```
Sender side.
The encoded keyframe send rate is <= 1/MinKeyframeSendIntervalMs().
```

<a id="sym-2022236"></a>

## webrtc::KeyframeIntervalSettings::KeyframeIntervalSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/keyframe_interval_settings.h, строка 32 · prototype

```
webrtc::KeyframeIntervalSettings::KeyframeIntervalSettings(const FieldTrialsView * key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022237"></a>

## webrtc::GetExperimentalMinVideoBitrate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/min_video_bitrate_experiment.h, строка 24 · prototype

```
absl::optional<DataRate> webrtc::GetExperimentalMinVideoBitrate(VideoCodecType type)
```

Комментарий исходника

```
Return the experiment-driven minimum video bitrate.
If no experiment is effective, returns nullopt.
```

<a id="sym-2022238"></a>

## webrtc::NormalizeSimulcastSizeExperiment::GetBase2Exponent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/normalize_simulcast_size_experiment.h, строка 20 · prototype

```
absl::optional<int> webrtc::NormalizeSimulcastSizeExperiment::GetBase2Exponent()
```

Комментарий исходника

```
Returns the base two exponent from field trial.
```

<a id="sym-2022239"></a>

## webrtc::QualityRampupExperiment::ParseSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_rampup_experiment.h, строка 22 · prototype

```
QualityRampupExperiment webrtc::QualityRampupExperiment::ParseSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022240"></a>

## webrtc::QualityRampupExperiment::MinPixels

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_rampup_experiment.h, строка 24 · prototype

```
absl::optional<int> webrtc::QualityRampupExperiment::MinPixels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022241"></a>

## webrtc::QualityRampupExperiment::MinDurationMs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_rampup_experiment.h, строка 25 · prototype

```
absl::optional<int> webrtc::QualityRampupExperiment::MinDurationMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022242"></a>

## webrtc::QualityRampupExperiment::MaxBitrateFactor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_rampup_experiment.h, строка 26 · prototype

```
absl::optional<double> webrtc::QualityRampupExperiment::MaxBitrateFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022243"></a>

## webrtc::QualityRampupExperiment::SetMaxBitrate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_rampup_experiment.h, строка 30 · prototype

```
void webrtc::QualityRampupExperiment::SetMaxBitrate(int pixels,uint32_t max_bitrate_kbps)
```

Комментарий исходника

```
Sets the max bitrate and the frame size.
The call has no effect if the frame size is less than `min_pixels_`.
```

<a id="sym-2022244"></a>

## webrtc::QualityRampupExperiment::BwHigh

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_rampup_experiment.h, строка 34 · prototype

```
bool webrtc::QualityRampupExperiment::BwHigh(int64_t now_ms,uint32_t available_bw_kbps)
```

Комментарий исходника

```
Returns true if the available bandwidth is a certain percentage
(max_bitrate_factor_) above `max_bitrate_kbps_` for `min_duration_ms_`.
```

<a id="sym-2022245"></a>

## webrtc::QualityRampupExperiment::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_rampup_experiment.h, строка 36 · prototype

```
void webrtc::QualityRampupExperiment::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022246"></a>

## webrtc::QualityRampupExperiment::Enabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_rampup_experiment.h, строка 37 · prototype

```
bool webrtc::QualityRampupExperiment::Enabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022247"></a>

## webrtc::QualityRampupExperiment::QualityRampupExperiment

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_rampup_experiment.h, строка 40 · prototype

```
webrtc::QualityRampupExperiment::QualityRampupExperiment(const FieldTrialsView * const key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022248"></a>

## webrtc::QualityScalerSettings::ParseFromFieldTrials

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaler_settings.h, строка 22 · prototype

```
QualityScalerSettings webrtc::QualityScalerSettings::ParseFromFieldTrials()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022249"></a>

## webrtc::QualityScalerSettings::SamplingPeriodMs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaler_settings.h, строка 24 · prototype

```
absl::optional<int> webrtc::QualityScalerSettings::SamplingPeriodMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022250"></a>

## webrtc::QualityScalerSettings::AverageQpWindow

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaler_settings.h, строка 25 · prototype

```
absl::optional<int> webrtc::QualityScalerSettings::AverageQpWindow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022251"></a>

## webrtc::QualityScalerSettings::MinFrames

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaler_settings.h, строка 26 · prototype

```
absl::optional<int> webrtc::QualityScalerSettings::MinFrames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022252"></a>

## webrtc::QualityScalerSettings::InitialScaleFactor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaler_settings.h, строка 27 · prototype

```
absl::optional<double> webrtc::QualityScalerSettings::InitialScaleFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022253"></a>

## webrtc::QualityScalerSettings::ScaleFactor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaler_settings.h, строка 28 · prototype

```
absl::optional<double> webrtc::QualityScalerSettings::ScaleFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022254"></a>

## webrtc::QualityScalerSettings::InitialBitrateIntervalMs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaler_settings.h, строка 29 · prototype

```
absl::optional<int> webrtc::QualityScalerSettings::InitialBitrateIntervalMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022255"></a>

## webrtc::QualityScalerSettings::InitialBitrateFactor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaler_settings.h, строка 30 · prototype

```
absl::optional<double> webrtc::QualityScalerSettings::InitialBitrateFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022256"></a>

## webrtc::QualityScalerSettings::QualityScalerSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaler_settings.h, строка 33 · prototype

```
webrtc::QualityScalerSettings::QualityScalerSettings(const FieldTrialsView * const key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022257"></a>

## webrtc::QualityScalingExperiment::Enabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaling_experiment.h, строка 43 · prototype

```
bool webrtc::QualityScalingExperiment::Enabled()
```

Комментарий исходника

```
Returns true if the experiment is enabled.
```

<a id="sym-2022258"></a>

## webrtc::QualityScalingExperiment::ParseSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaling_experiment.h, строка 46 · prototype

```
absl::optional<Settings> webrtc::QualityScalingExperiment::ParseSettings()
```

Комментарий исходника

```
Returns settings from field trial.
```

<a id="sym-2022259"></a>

## webrtc::QualityScalingExperiment::GetQpThresholds

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaling_experiment.h, строка 49 · prototype

```
absl::optional<VideoEncoder::QpThresholds> webrtc::QualityScalingExperiment::GetQpThresholds(VideoCodecType codec_type)
```

Комментарий исходника

```
Returns QpThresholds for the `codec_type`.
```

<a id="sym-2022260"></a>

## webrtc::QualityScalingExperiment::GetConfig

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/quality_scaling_experiment.h, строка 53 · prototype

```
Config webrtc::QualityScalingExperiment::GetConfig()
```

Комментарий исходника

```
Returns parsed values. If the parsing fails, default values are returned.
```

<a id="sym-2022261"></a>

## webrtc::CongestionWindowConfig::Parser

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 29 · prototype

```
std::unique_ptr<StructParametersParser> webrtc::CongestionWindowConfig::Parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022262"></a>

## webrtc::CongestionWindowConfig::Parse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 30 · prototype

```
CongestionWindowConfig webrtc::CongestionWindowConfig::Parse(absl::string_view config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022263"></a>

## webrtc::VideoRateControlConfig::Parser

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 46 · prototype

```
std::unique_ptr<StructParametersParser> webrtc::VideoRateControlConfig::Parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022264"></a>

## webrtc::RateControlSettings::~RateControlSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 51 · prototype

```
webrtc::RateControlSettings::~RateControlSettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022265"></a>

## webrtc::RateControlSettings::RateControlSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 52 · prototype

```
webrtc::RateControlSettings::RateControlSettings(RateControlSettings &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022266"></a>

## webrtc::RateControlSettings::ParseFromFieldTrials

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 54 · prototype

```
RateControlSettings webrtc::RateControlSettings::ParseFromFieldTrials()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022267"></a>

## webrtc::RateControlSettings::ParseFromKeyValueConfig

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 55 · prototype

```
RateControlSettings webrtc::RateControlSettings::ParseFromKeyValueConfig(const FieldTrialsView * const key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022268"></a>

## webrtc::RateControlSettings::UseCongestionWindow

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 61 · prototype

```
bool webrtc::RateControlSettings::UseCongestionWindow() const
```

Комментарий исходника

```
When CongestionWindowPushback is enabled, the pacer is oblivious to
the congestion window. The relation between outstanding data and
the congestion window affects encoder allocations directly.
```

<a id="sym-2022269"></a>

## webrtc::RateControlSettings::GetCongestionWindowAdditionalTimeMs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 62 · prototype

```
int64_t webrtc::RateControlSettings::GetCongestionWindowAdditionalTimeMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022270"></a>

## webrtc::RateControlSettings::UseCongestionWindowPushback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 63 · prototype

```
bool webrtc::RateControlSettings::UseCongestionWindowPushback() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022271"></a>

## webrtc::RateControlSettings::UseCongestionWindowDropFrameOnly

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 64 · prototype

```
bool webrtc::RateControlSettings::UseCongestionWindowDropFrameOnly() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022272"></a>

## webrtc::RateControlSettings::CongestionWindowMinPushbackTargetBitrateBps

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 65 · prototype

```
uint32_t webrtc::RateControlSettings::CongestionWindowMinPushbackTargetBitrateBps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022273"></a>

## webrtc::RateControlSettings::CongestionWindowInitialDataWindow

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 66 · prototype

```
absl::optional<DataSize> webrtc::RateControlSettings::CongestionWindowInitialDataWindow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022274"></a>

## webrtc::RateControlSettings::GetPacingFactor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 68 · prototype

```
absl::optional<double> webrtc::RateControlSettings::GetPacingFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022275"></a>

## webrtc::RateControlSettings::UseAlrProbing

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 69 · prototype

```
bool webrtc::RateControlSettings::UseAlrProbing() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022276"></a>

## webrtc::RateControlSettings::LibvpxVp8QpMax

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 71 · prototype

```
absl::optional<int> webrtc::RateControlSettings::LibvpxVp8QpMax() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022277"></a>

## webrtc::RateControlSettings::LibvpxVp8MinPixels

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 72 · prototype

```
absl::optional<int> webrtc::RateControlSettings::LibvpxVp8MinPixels() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022278"></a>

## webrtc::RateControlSettings::LibvpxVp8TrustedRateController

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 73 · prototype

```
bool webrtc::RateControlSettings::LibvpxVp8TrustedRateController() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022279"></a>

## webrtc::RateControlSettings::Vp8BoostBaseLayerQuality

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 74 · prototype

```
bool webrtc::RateControlSettings::Vp8BoostBaseLayerQuality() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022280"></a>

## webrtc::RateControlSettings::Vp8DynamicRateSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 75 · prototype

```
bool webrtc::RateControlSettings::Vp8DynamicRateSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022281"></a>

## webrtc::RateControlSettings::LibvpxVp9TrustedRateController

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 76 · prototype

```
bool webrtc::RateControlSettings::LibvpxVp9TrustedRateController() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022282"></a>

## webrtc::RateControlSettings::Vp9DynamicRateSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 77 · prototype

```
bool webrtc::RateControlSettings::Vp9DynamicRateSettings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022283"></a>

## webrtc::RateControlSettings::Vp8BaseHeavyTl3RateAllocation

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 79 · prototype

```
bool webrtc::RateControlSettings::Vp8BaseHeavyTl3RateAllocation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022284"></a>

## webrtc::RateControlSettings::UseEncoderBitrateAdjuster

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 81 · prototype

```
bool webrtc::RateControlSettings::UseEncoderBitrateAdjuster() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022285"></a>

## webrtc::RateControlSettings::BitrateAdjusterCanUseNetworkHeadroom

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 82 · prototype

```
bool webrtc::RateControlSettings::BitrateAdjusterCanUseNetworkHeadroom() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022286"></a>

## webrtc::RateControlSettings::RateControlSettings

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rate_control_settings.h, строка 85 · prototype

```
webrtc::RateControlSettings::RateControlSettings(const FieldTrialsView * const key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022287"></a>

## webrtc::RttMultExperiment::RttMultEnabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rtt_mult_experiment.h, строка 27 · prototype

```
bool webrtc::RttMultExperiment::RttMultEnabled()
```

Комментарий исходника

```
Returns true if the experiment is enabled.
```

<a id="sym-2022288"></a>

## webrtc::RttMultExperiment::GetRttMultValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/rtt_mult_experiment.h, строка 30 · prototype

```
absl::optional<RttMultExperiment::Settings> webrtc::RttMultExperiment::GetRttMultValue()
```

Комментарий исходника

```
Returns rtt_mult value and rtt_mult addition cap value from field trial.
```

<a id="sym-2022289"></a>

## webrtc::StableTargetRateExperiment::StableTargetRateExperiment

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/stable_target_rate_experiment.h, строка 21 · prototype

```
webrtc::StableTargetRateExperiment::StableTargetRateExperiment(const StableTargetRateExperiment &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022290"></a>

## webrtc::StableTargetRateExperiment::StableTargetRateExperiment

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/stable_target_rate_experiment.h, строка 22 · prototype

```
webrtc::StableTargetRateExperiment::StableTargetRateExperiment(StableTargetRateExperiment &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022291"></a>

## webrtc::StableTargetRateExperiment::ParseFromFieldTrials

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/stable_target_rate_experiment.h, строка 23 · prototype

```
StableTargetRateExperiment webrtc::StableTargetRateExperiment::ParseFromFieldTrials()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022292"></a>

## webrtc::StableTargetRateExperiment::ParseFromKeyValueConfig

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/stable_target_rate_experiment.h, строка 24 · prototype

```
StableTargetRateExperiment webrtc::StableTargetRateExperiment::ParseFromKeyValueConfig(const FieldTrialsView * const key_value_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022293"></a>

## webrtc::StableTargetRateExperiment::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/stable_target_rate_experiment.h, строка 27 · prototype

```
bool webrtc::StableTargetRateExperiment::IsEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022294"></a>

## webrtc::StableTargetRateExperiment::GetVideoHysteresisFactor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/stable_target_rate_experiment.h, строка 28 · prototype

```
double webrtc::StableTargetRateExperiment::GetVideoHysteresisFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022295"></a>

## webrtc::StableTargetRateExperiment::GetScreenshareHysteresisFactor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/stable_target_rate_experiment.h, строка 29 · prototype

```
double webrtc::StableTargetRateExperiment::GetScreenshareHysteresisFactor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022296"></a>

## webrtc::StableTargetRateExperiment::StableTargetRateExperiment

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/stable_target_rate_experiment.h, строка 32 · prototype

```
webrtc::StableTargetRateExperiment::StableTargetRateExperiment(const FieldTrialsView * const key_value_config,double default_video_hysteresis,double default_screenshare_hysteresis)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022297"></a>

## webrtc::struct_parser_impl::TypedParser::Parse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/struct_parameters_parser.h, строка 44 · prototype

```
bool webrtc::struct_parser_impl::TypedParser::Parse(absl::string_view src,void * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022298"></a>

## webrtc::struct_parser_impl::TypedParser::Encode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/struct_parameters_parser.h, строка 45 · prototype

```
void webrtc::struct_parser_impl::TypedParser::Encode(const void * src,std::string * target)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022299"></a>

## webrtc::struct_parser_impl::AddMembers

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/struct_parameters_parser.h, строка 69 · function

```
void webrtc::struct_parser_impl::AddMembers(MemberParameter * out,const char * key,T * member)
```

AST · строки 69–73

```
70 Записывает в *out значение MemberParameter{ key, member, TypedMemberParser{&TypedParser<T>::Parse, &TypedParser<T>::Encode}}
```

<a id="sym-2022300"></a>

## webrtc::struct_parser_impl::AddMembers

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/struct_parameters_parser.h, строка 76 · function

```
void webrtc::struct_parser_impl::AddMembers(MemberParameter * out,const char * key,T * member,Args...args)
```

AST · строки 76–82

```
80 Вызывает AddMembers(out, key, member)
81 Вызывает AddMembers(++out, args...)
```

<a id="sym-2022301"></a>

## webrtc::StructParametersParser::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/struct_parameters_parser.h, строка 88 · function

```
std::unique_ptr<StructParametersParser> webrtc::StructParametersParser::Create(const char * first_key,T * first_member,Args...args)
```

AST · строки 88–96

```
91 Объявляет — std::vector<struct_parser_impl::MemberParameter> members( sizeof...(args) / 2 + 1);
93 Вызывает struct_parser_impl::AddMembers(&members.front(), std::move(first_key), first_member, args...)
95 Возвращает absl::WrapUnique(new StructParametersParser(std::move(members)))
```

<a id="sym-2022302"></a>

## webrtc::StructParametersParser::Parse

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/struct_parameters_parser.h, строка 98 · prototype

```
void webrtc::StructParametersParser::Parse(absl::string_view src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022303"></a>

## webrtc::StructParametersParser::Encode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/struct_parameters_parser.h, строка 99 · prototype

```
std::string webrtc::StructParametersParser::Encode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022304"></a>

## webrtc::StructParametersParser::StructParametersParser

Source/ThirdParty/WebRTC/5414/Include/rtc_base/experiments/struct_parameters_parser.h, строка 102 · prototype

```
webrtc::StructParametersParser::StructParametersParser(std::vector<struct_parser_impl::MemberParameter> members)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022305"></a>

## rtc::FakeClock::FakeClock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 30 · prototype

```
rtc::FakeClock::FakeClock()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022306"></a>

## rtc::FakeClock::FakeClock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 31 · prototype

```
rtc::FakeClock::FakeClock(const FakeClock &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022307"></a>

## rtc::FakeClock::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 32 · prototype

```
FakeClock & rtc::FakeClock::operator =(const FakeClock &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022308"></a>

## rtc::FakeClock::~FakeClock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 33 · prototype

```
rtc::FakeClock::~FakeClock()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022309"></a>

## rtc::FakeClock::TimeNanos

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 36 · prototype

```
int64_t rtc::FakeClock::TimeNanos() const
```

Комментарий исходника

```
ClockInterface implementation.
```

<a id="sym-2022310"></a>

## rtc::FakeClock::SetTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 41 · prototype

```
void rtc::FakeClock::SetTime(webrtc::Timestamp new_time)
```

Комментарий исходника

```
Should only be used to set a time in the future.
```

<a id="sym-2022311"></a>

## rtc::FakeClock::AdvanceTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 43 · prototype

```
void rtc::FakeClock::AdvanceTime(webrtc::TimeDelta delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022312"></a>

## rtc::FakeClock::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 47 · prototype

```
int64_t time_ns_ rtc::FakeClock::RTC_GUARDED_BY(lock_)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022313"></a>

## rtc::ThreadProcessingFakeClock::TimeNanos

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 52 · function

```
int64_t rtc::ThreadProcessingFakeClock::TimeNanos() const
```

Возвращает результат clock_.TimeNanos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает clock_.TimeNanos()
```

<a id="sym-2022314"></a>

## rtc::ThreadProcessingFakeClock::SetTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 53 · prototype

```
void rtc::ThreadProcessingFakeClock::SetTime(webrtc::Timestamp time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022315"></a>

## rtc::ThreadProcessingFakeClock::AdvanceTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 54 · prototype

```
void rtc::ThreadProcessingFakeClock::AdvanceTime(webrtc::TimeDelta delta)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022316"></a>

## rtc::ScopedBaseFakeClock::ScopedBaseFakeClock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 64 · prototype

```
rtc::ScopedBaseFakeClock::ScopedBaseFakeClock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022317"></a>

## rtc::ScopedFakeClock::ScopedFakeClock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_clock.h, строка 74 · prototype

```
rtc::ScopedFakeClock::ScopedFakeClock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022318"></a>

## webrtc::FakeMdnsResponder::FakeMdnsResponder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_mdns_responder.h, строка 30 · function

```
webrtc::FakeMdnsResponder::FakeMdnsResponder(rtc::Thread * thread)
```

AST · строки 30–30

```
30 Инициализирует — : thread_(thread)
30 Пустое тело функции.
```

<a id="sym-2022319"></a>

## webrtc::FakeMdnsResponder::~FakeMdnsResponder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_mdns_responder.h, строка 31 · prototype

```
webrtc::FakeMdnsResponder::~FakeMdnsResponder()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022320"></a>

## webrtc::FakeMdnsResponder::CreateNameForAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_mdns_responder.h, строка 33 · function

```
void webrtc::FakeMdnsResponder::CreateNameForAddress(const rtc::IPAddress & addr,NameCreatedCallback callback)
```

AST · строки 33–43

```
35 Объявляет — std::string name;
36 Если (addr_name_map_.find(addr) != addr_name_map_.end())
37   Записывает в name значение addr_name_map_[addr]
38 Иначе
39   Записывает в name значение std::to_string(next_available_id_++) + ".local"
40   Записывает в addr_name_map_[addr] значение name
42 Вызывает thread_->PostTask([callback, addr, name]() { callback(addr, name); })
```

<a id="sym-2022321"></a>

## webrtc::FakeMdnsResponder::CreateNameForAddress::__anon58f463e60102

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_mdns_responder.h, строка 42 · function

```
webrtc::FakeMdnsResponder::CreateNameForAddress::__anon58f463e60102()
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — [callback, addr, name]
42 Вызывает callback(addr, name)
```

<a id="sym-2022322"></a>

## webrtc::FakeMdnsResponder::RemoveNameForAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_mdns_responder.h, строка 44 · function

```
void webrtc::FakeMdnsResponder::RemoveNameForAddress(const rtc::IPAddress & addr,NameRemovedCallback callback)
```

AST · строки 44–52

```
46 Объявляет — auto it = addr_name_map_.find(addr);
47 Если (it != addr_name_map_.end())
48   Вызывает addr_name_map_.erase(it)
50 Объявляет — bool result = it != addr_name_map_.end();
51 Вызывает thread_->PostTask([callback, result]() { callback(result); })
```

<a id="sym-2022323"></a>

## webrtc::FakeMdnsResponder::RemoveNameForAddress::__anon58f463e60202

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_mdns_responder.h, строка 51 · function

```
webrtc::FakeMdnsResponder::RemoveNameForAddress::__anon58f463e60202()
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [callback, result]
51 Вызывает callback(result)
```

<a id="sym-2022324"></a>

## webrtc::FakeMdnsResponder::GetMappedAddressForName

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_mdns_responder.h, строка 54 · function

```
rtc::IPAddress webrtc::FakeMdnsResponder::GetMappedAddressForName(absl::string_view name) const
```

AST · строки 54–61

```
55 Перебор — for (const auto& addr_name_pair : addr_name_map_)
56   Если (addr_name_pair.second == name)
57     Возвращает addr_name_pair.first
60 Возвращает rtc::IPAddress()
```

<a id="sym-2022325"></a>

## rtc::FakeNetworkManager::FakeNetworkManager

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 34 · function

```
rtc::FakeNetworkManager::FakeNetworkManager()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-2022326"></a>

## rtc::FakeNetworkManager::AddInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 43 · function

```
void rtc::FakeNetworkManager::AddInterface(const SocketAddress & iface)
```

AST · строки 43–46

```
45 Вызывает AddInterface(iface, "test" + rtc::ToString(next_index_++))
```

<a id="sym-2022327"></a>

## rtc::FakeNetworkManager::AddInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 48 · function

```
void rtc::FakeNetworkManager::AddInterface(const SocketAddress & iface,absl::string_view if_name)
```

Передаёт управление AddInterface с аргументами iface, if_name, ADAPTER_TYPE_UNKNOWN. Сам вызов записан как отдельная инструкция.

AST · строки 48–50

```
49 Вызывает AddInterface(iface, if_name, ADAPTER_TYPE_UNKNOWN)
```

<a id="sym-2022328"></a>

## rtc::FakeNetworkManager::AddInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 52 · function

```
void rtc::FakeNetworkManager::AddInterface(const SocketAddress & iface,absl::string_view if_name,AdapterType type,absl::optional<AdapterType> underlying_vpn_adapter_type=absl::nullopt)
```

AST · строки 52–61

```
57 Объявляет — SocketAddress address(if_name, 0);
58 Вызывает address.SetResolvedIP(iface.ipaddr())
59 Вызывает ifaces_.push_back({address, type, underlying_vpn_adapter_type})
60 Вызывает DoUpdateNetworks()
```

<a id="sym-2022329"></a>

## rtc::FakeNetworkManager::RemoveInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 63 · function

```
void rtc::FakeNetworkManager::RemoveInterface(const SocketAddress & iface)
```

AST · строки 63–71

```
64 Цикл — for (IfaceList::iterator it = ifaces_.begin(); it != ifaces_.end(); ++it)
65   Если (it->socket_address.EqualIPs(iface))
66     Вызывает ifaces_.erase(it)
67     Выходит из ближайшего цикла или switch — break;
70 Вызывает DoUpdateNetworks()
```

<a id="sym-2022330"></a>

## rtc::FakeNetworkManager::StartUpdating

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 73 · function

```
void rtc::FakeNetworkManager::StartUpdating()
```

AST · строки 73–81

```
74 Операция — ++start_count_
75 Если (start_count_ == 1)
76   Записывает в sent_first_update_ значение false
77   Вызывает Thread::Current()->PostTask([this] { DoUpdateNetworks(); })
78 Иначе
78   Если (sent_first_update_)
79     Вызывает Thread::Current()->PostTask([this] { SignalNetworksChanged(); })
```

<a id="sym-2022331"></a>

## rtc::FakeNetworkManager::StartUpdating::__anondb4defad0102

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 77 · function

```
rtc::FakeNetworkManager::StartUpdating::__anondb4defad0102
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [this]
77 Вызывает DoUpdateNetworks()
```

<a id="sym-2022332"></a>

## rtc::FakeNetworkManager::StartUpdating::__anondb4defad0202

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 79 · function

```
rtc::FakeNetworkManager::StartUpdating::__anondb4defad0202
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [this]
79 Вызывает SignalNetworksChanged()
```

<a id="sym-2022333"></a>

## rtc::FakeNetworkManager::StopUpdating

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 83 · function

```
void rtc::FakeNetworkManager::StopUpdating()
```

AST · строки 83–83

```
83 Операция — --start_count_
```

<a id="sym-2022334"></a>

## rtc::FakeNetworkManager::GetMdnsResponder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 89 · function

```
webrtc::MdnsResponderInterface * rtc::FakeNetworkManager::GetMdnsResponder() const
```

Возвращает результат mdns_responder_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–91

```
90 Возвращает mdns_responder_.get()
```

<a id="sym-2022335"></a>

## rtc::FakeNetworkManager::set_mdns_responder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 93 · function

```
void rtc::FakeNetworkManager::set_mdns_responder(std::unique_ptr<webrtc::MdnsResponderInterface> mdns_responder)
```

AST · строки 93–96

```
95 Записывает в mdns_responder_ значение std::move(mdns_responder)
```

<a id="sym-2022336"></a>

## rtc::FakeNetworkManager::DoUpdateNetworks

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_network.h, строка 99 · function

```
void rtc::FakeNetworkManager::DoUpdateNetworks()
```

AST · строки 99–127

```
100 Если (start_count_ == 0)
101   Завершает вызов без значения
102 Объявляет — std::vector<std::unique_ptr<Network>> networks;
103 Цикл — for (IfaceList::iterator it = ifaces_.begin(); it != ifaces_.end(); ++it)
104   Объявляет — int prefix_length = 0;
105   Если (it->socket_address.ipaddr().family() == AF_INET)
106     Записывает в prefix_length значение kFakeIPv4NetworkPrefixLength
107   Иначе
107     Если (it->socket_address.ipaddr().family() == AF_INET6)
108       Записывает в prefix_length значение kFakeIPv6NetworkPrefixLength
110   Объявляет — IPAddress prefix = TruncateIP(it->socket_address.ipaddr(), prefix_length);
111   Объявляет — auto net = std::make_unique<Network>( it->socket_address.hostname(), it->socket_address.hostname(), prefix, prefix_length, it->adapter_type, /*field_trials=*/nullptr);
114   Если (it->underlying_vpn_adapter_type.has_value())
115     Вызывает net->set_underlying_type_for_vpn(*it->underlying_vpn_adapter_type)
117   Вызывает net->set_default_local_address_provider(this)
118   Вызывает net->AddIP(it->socket_address.ipaddr())
119   Вызывает networks.push_back(std::move(net))
121 Объявляет — bool changed;
122 Вызывает MergeNetworkList(std::move(networks), &changed)
123 Если (changed || !sent_first_update_)
124   Вызывает SignalNetworksChanged()
125   Записывает в sent_first_update_ значение true
```

<a id="sym-2022337"></a>

## rtc::FakeSSLCertificate::FakeSSLCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 27 · prototype

```
rtc::FakeSSLCertificate::FakeSSLCertificate(absl::string_view pem_string)
```

Комментарий исходника

```
SHA-1 is the default digest algorithm because it is available in all build
configurations used for unit testing.
```

<a id="sym-2022338"></a>

## rtc::FakeSSLCertificate::FakeSSLCertificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 29 · prototype

```
rtc::FakeSSLCertificate::FakeSSLCertificate(const FakeSSLCertificate &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022339"></a>

## rtc::FakeSSLCertificate::Clone

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 33 · prototype

```
std::unique_ptr<SSLCertificate> rtc::FakeSSLCertificate::Clone() const
```

Комментарий исходника

```
SSLCertificate implementation.
```

<a id="sym-2022340"></a>

## rtc::FakeSSLCertificate::ToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 34 · prototype

```
std::string rtc::FakeSSLCertificate::ToPEMString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022341"></a>

## rtc::FakeSSLCertificate::ToDER

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 35 · prototype

```
void rtc::FakeSSLCertificate::ToDER(Buffer * der_buffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022342"></a>

## rtc::FakeSSLCertificate::CertificateExpirationTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 36 · prototype

```
int64_t rtc::FakeSSLCertificate::CertificateExpirationTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022343"></a>

## rtc::FakeSSLCertificate::GetSignatureDigestAlgorithm

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 37 · prototype

```
bool rtc::FakeSSLCertificate::GetSignatureDigestAlgorithm(std::string * algorithm) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022344"></a>

## rtc::FakeSSLCertificate::ComputeDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 38 · prototype

```
bool rtc::FakeSSLCertificate::ComputeDigest(absl::string_view algorithm,unsigned char * digest,size_t size,size_t * length) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022345"></a>

## rtc::FakeSSLCertificate::SetCertificateExpirationTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 43 · prototype

```
void rtc::FakeSSLCertificate::SetCertificateExpirationTime(int64_t expiration_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022346"></a>

## rtc::FakeSSLCertificate::set_digest_algorithm

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 45 · prototype

```
void rtc::FakeSSLCertificate::set_digest_algorithm(absl::string_view algorithm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022347"></a>

## rtc::FakeSSLIdentity::FakeSSLIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 56 · prototype

```
rtc::FakeSSLIdentity::FakeSSLIdentity(absl::string_view pem_string)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022348"></a>

## rtc::FakeSSLIdentity::FakeSSLIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 58 · prototype

```
rtc::FakeSSLIdentity::FakeSSLIdentity(const std::vector<std::string> & pem_strings)
```

Комментарий исходника

```
For a certificate chain.
```

<a id="sym-2022349"></a>

## rtc::FakeSSLIdentity::FakeSSLIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 59 · prototype

```
rtc::FakeSSLIdentity::FakeSSLIdentity(const FakeSSLCertificate & cert)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022350"></a>

## rtc::FakeSSLIdentity::FakeSSLIdentity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 61 · prototype

```
rtc::FakeSSLIdentity::FakeSSLIdentity(const FakeSSLIdentity & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022351"></a>

## rtc::FakeSSLIdentity::certificate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 66 · prototype

```
const SSLCertificate & rtc::FakeSSLIdentity::certificate() const
```

Комментарий исходника

```
SSLIdentity implementation.
```

<a id="sym-2022352"></a>

## rtc::FakeSSLIdentity::cert_chain

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 67 · prototype

```
const SSLCertChain & rtc::FakeSSLIdentity::cert_chain() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022353"></a>

## rtc::FakeSSLIdentity::PrivateKeyToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 69 · prototype

```
std::string rtc::FakeSSLIdentity::PrivateKeyToPEMString() const
```

Комментарий исходника

```
Not implemented.
```

<a id="sym-2022354"></a>

## rtc::FakeSSLIdentity::PublicKeyToPEMString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 71 · prototype

```
std::string rtc::FakeSSLIdentity::PublicKeyToPEMString() const
```

Комментарий исходника

```
Not implemented.
```

<a id="sym-2022355"></a>

## rtc::FakeSSLIdentity::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 73 · prototype

```
bool rtc::FakeSSLIdentity::operator ==(const SSLIdentity & other) const
```

Комментарий исходника

```
Not implemented.
```

<a id="sym-2022356"></a>

## rtc::FakeSSLIdentity::CloneInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/fake_ssl_identity.h, строка 76 · prototype

```
std::unique_ptr<SSLIdentity> rtc::FakeSSLIdentity::CloneInternal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022357"></a>

## rtc::FileRotatingStream::FileRotatingStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 33 · prototype

```
rtc::FileRotatingStream::FileRotatingStream(absl::string_view dir_path,absl::string_view file_prefix,size_t max_file_size,size_t num_files)
```

Комментарий исходника

```
Use this constructor for writing to a directory. Files in the directory
matching the prefix will be deleted on open.
```

<a id="sym-2022358"></a>

## rtc::FileRotatingStream::~FileRotatingStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 38 · prototype

```
rtc::FileRotatingStream::~FileRotatingStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022359"></a>

## rtc::FileRotatingStream::FileRotatingStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 40 · prototype

```
rtc::FileRotatingStream::FileRotatingStream(const FileRotatingStream &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022360"></a>

## rtc::FileRotatingStream::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 41 · prototype

```
FileRotatingStream & rtc::FileRotatingStream::operator =(const FileRotatingStream &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022361"></a>

## rtc::FileRotatingStream::IsOpen

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 43 · prototype

```
bool rtc::FileRotatingStream::IsOpen() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022362"></a>

## rtc::FileRotatingStream::Write

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 45 · prototype

```
bool rtc::FileRotatingStream::Write(const void * data,size_t data_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022363"></a>

## rtc::FileRotatingStream::Flush

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 46 · prototype

```
bool rtc::FileRotatingStream::Flush()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022364"></a>

## rtc::FileRotatingStream::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 47 · prototype

```
void rtc::FileRotatingStream::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022365"></a>

## rtc::FileRotatingStream::Open

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 50 · prototype

```
bool rtc::FileRotatingStream::Open()
```

Комментарий исходника

```
Opens the appropriate file(s). Call this before using the stream.
```

<a id="sym-2022366"></a>

## rtc::FileRotatingStream::DisableBuffering

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 54 · prototype

```
bool rtc::FileRotatingStream::DisableBuffering()
```

Комментарий исходника

```
Disabling buffering causes writes to block until disk is updated. This is
enabled by default for performance.
```

<a id="sym-2022367"></a>

## rtc::FileRotatingStream::GetFilePath

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 61 · prototype

```
std::string rtc::FileRotatingStream::GetFilePath(size_t index) const
```

Комментарий исходника

```
Returns the path used for the i-th newest file, where the 0th file is the
newest file. The file may or may not exist, this is just used for
formatting. Index must be less than GetNumFiles().
```

<a id="sym-2022368"></a>

## rtc::FileRotatingStream::GetNumFiles

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 64 · function

```
size_t rtc::FileRotatingStream::GetNumFiles() const
```

Возвращает результат file_names_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает file_names_.size()
```

<a id="sym-2022369"></a>

## rtc::FileRotatingStream::SetMaxFileSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 67 · function

```
void rtc::FileRotatingStream::SetMaxFileSize(size_t size)
```

Выполняет присваивание max_file_size_ из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в max_file_size_ значение size
```

<a id="sym-2022370"></a>

## rtc::FileRotatingStream::GetRotationIndex

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 69 · function

```
size_t rtc::FileRotatingStream::GetRotationIndex() const
```

AST · строки 69–69

```
69 Возвращает rotation_index_
```

<a id="sym-2022371"></a>

## rtc::FileRotatingStream::SetRotationIndex

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 71 · function

```
void rtc::FileRotatingStream::SetRotationIndex(size_t index)
```

Выполняет присваивание rotation_index_ из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–71

```
71 Записывает в rotation_index_ значение index
```

<a id="sym-2022372"></a>

## rtc::FileRotatingStream::OnRotation

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 73 · function

```
void rtc::FileRotatingStream::OnRotation()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-2022373"></a>

## rtc::FileRotatingStream::OpenCurrentFile

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 76 · prototype

```
bool rtc::FileRotatingStream::OpenCurrentFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022374"></a>

## rtc::FileRotatingStream::CloseCurrentFile

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 77 · prototype

```
void rtc::FileRotatingStream::CloseCurrentFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022375"></a>

## rtc::FileRotatingStream::RotateFiles

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 85 · prototype

```
void rtc::FileRotatingStream::RotateFiles()
```

Комментарий исходника

```
Rotates the files by creating a new current file, renaming the
existing files, and deleting the oldest one. e.g.
file_0 -> file_1
file_1 -> file_2
file_2 -> delete
create new file_0
```

<a id="sym-2022376"></a>

## rtc::FileRotatingStream::GetFilePath

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 88 · prototype

```
std::string rtc::FileRotatingStream::GetFilePath(size_t index,size_t num_files) const
```

Комментарий исходника

```
Private version of GetFilePath.
```

<a id="sym-2022377"></a>

## rtc::CallSessionFileRotatingStream::CallSessionFileRotatingStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 130 · prototype

```
rtc::CallSessionFileRotatingStream::CallSessionFileRotatingStream(absl::string_view dir_path,size_t max_total_log_size)
```

Комментарий исходника

```
Use this constructor for writing to a directory. Files in the directory
matching what's used by the stream will be deleted. `max_total_log_size`
must be at least 4.
```

<a id="sym-2022378"></a>

## rtc::CallSessionFileRotatingStream::~CallSessionFileRotatingStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 132 · function

```
rtc::CallSessionFileRotatingStream::~CallSessionFileRotatingStream()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-2022379"></a>

## rtc::CallSessionFileRotatingStream::CallSessionFileRotatingStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 134 · prototype

```
rtc::CallSessionFileRotatingStream::CallSessionFileRotatingStream(const CallSessionFileRotatingStream &)
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022380"></a>

## rtc::CallSessionFileRotatingStream::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 135 · prototype

```
CallSessionFileRotatingStream & rtc::CallSessionFileRotatingStream::operator =(const CallSessionFileRotatingStream &)
```

Явное объявление · строки 135–135

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022381"></a>

## rtc::CallSessionFileRotatingStream::OnRotation

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 139 · prototype

```
void rtc::CallSessionFileRotatingStream::OnRotation()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022382"></a>

## rtc::CallSessionFileRotatingStream::GetRotatingLogSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 142 · prototype

```
size_t rtc::CallSessionFileRotatingStream::GetRotatingLogSize(size_t max_total_log_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022383"></a>

## rtc::CallSessionFileRotatingStream::GetNumRotatingLogFiles

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 143 · prototype

```
size_t rtc::CallSessionFileRotatingStream::GetNumRotatingLogFiles(size_t max_total_log_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022384"></a>

## rtc::FileRotatingStreamReader::FileRotatingStreamReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 156 · prototype

```
rtc::FileRotatingStreamReader::FileRotatingStreamReader(absl::string_view dir_path,absl::string_view file_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022385"></a>

## rtc::FileRotatingStreamReader::~FileRotatingStreamReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 158 · prototype

```
rtc::FileRotatingStreamReader::~FileRotatingStreamReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022386"></a>

## rtc::FileRotatingStreamReader::GetSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 159 · prototype

```
size_t rtc::FileRotatingStreamReader::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022387"></a>

## rtc::FileRotatingStreamReader::ReadAll

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 160 · prototype

```
size_t rtc::FileRotatingStreamReader::ReadAll(void * buffer,size_t size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022388"></a>

## rtc::CallSessionFileRotatingStreamReader::CallSessionFileRotatingStreamReader

Source/ThirdParty/WebRTC/5414/Include/rtc_base/file_rotating_stream.h, строка 168 · prototype

```
rtc::CallSessionFileRotatingStreamReader::CallSessionFileRotatingStreamReader(absl::string_view dir_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022389"></a>

## rtc::FirewallSocketServer::FirewallSocketServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 33 · prototype

```
rtc::FirewallSocketServer::FirewallSocketServer(SocketServer * server,FirewallManager * manager=nullptr,bool should_delete_server=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022390"></a>

## rtc::FirewallSocketServer::socketserver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 38 · function

```
SocketServer * rtc::FirewallSocketServer::socketserver() const
```

AST · строки 38–38

```
38 Возвращает server_
```

<a id="sym-2022391"></a>

## rtc::FirewallSocketServer::set_socketserver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 39 · function

```
void rtc::FirewallSocketServer::set_socketserver(SocketServer * server)
```

AST · строки 39–46

```
40 Если (server_ && should_delete_server_)
41   Операция — delete server_
42   Записывает в server_ значение nullptr
43   Записывает в should_delete_server_ значение false
45 Записывает в server_ значение server
```

<a id="sym-2022392"></a>

## rtc::FirewallSocketServer::set_udp_sockets_enabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 49 · function

```
void rtc::FirewallSocketServer::set_udp_sockets_enabled(bool enabled)
```

Выполняет присваивание udp_sockets_enabled_ из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в udp_sockets_enabled_ значение enabled
```

<a id="sym-2022393"></a>

## rtc::FirewallSocketServer::set_tcp_sockets_enabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 50 · function

```
void rtc::FirewallSocketServer::set_tcp_sockets_enabled(bool enabled)
```

Выполняет присваивание tcp_sockets_enabled_ из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в tcp_sockets_enabled_ значение enabled
```

<a id="sym-2022394"></a>

## rtc::FirewallSocketServer::tcp_listen_enabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 51 · function

```
bool rtc::FirewallSocketServer::tcp_listen_enabled() const
```

AST · строки 51–51

```
51 Возвращает tcp_listen_enabled_
```

<a id="sym-2022395"></a>

## rtc::FirewallSocketServer::set_tcp_listen_enabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 52 · function

```
void rtc::FirewallSocketServer::set_tcp_listen_enabled(bool enabled)
```

Выполняет присваивание tcp_listen_enabled_ из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в tcp_listen_enabled_ значение enabled
```

<a id="sym-2022396"></a>

## rtc::FirewallSocketServer::AddRule

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 55 · prototype

```
void rtc::FirewallSocketServer::AddRule(bool allow,FirewallProtocol p=FP_ANY,FirewallDirection d=FD_ANY,const SocketAddress & addr=SocketAddress ())
```

Комментарий исходника

```
Rules govern the behavior of Connect/Accept/Send/Recv attempts.
```

<a id="sym-2022397"></a>

## rtc::FirewallSocketServer::AddRule

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 59 · prototype

```
void rtc::FirewallSocketServer::AddRule(bool allow,FirewallProtocol p,const SocketAddress & src,const SocketAddress & dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022398"></a>

## rtc::FirewallSocketServer::ClearRules

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 63 · prototype

```
void rtc::FirewallSocketServer::ClearRules()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022399"></a>

## rtc::FirewallSocketServer::Check

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 65 · prototype

```
bool rtc::FirewallSocketServer::Check(FirewallProtocol p,const SocketAddress & src,const SocketAddress & dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022400"></a>

## rtc::FirewallSocketServer::SetUnbindableIps

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 76 · prototype

```
void rtc::FirewallSocketServer::SetUnbindableIps(const std::vector<rtc::IPAddress> & unbindable_ips)
```

Комментарий исходника

```
Set the IP addresses for which Bind will fail. By default this list is
empty. This can be used to simulate a real OS that refuses to bind to
addresses under various circumstances.

No matter how many addresses are added (including INADDR_ANY), the server
will still allow creating outgoing TCP connections, since they don't
require explicitly binding a socket.
```

<a id="sym-2022401"></a>

## rtc::FirewallSocketServer::IsBindableIp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 77 · prototype

```
bool rtc::FirewallSocketServer::IsBindableIp(const rtc::IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022402"></a>

## rtc::FirewallSocketServer::CreateSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 79 · prototype

```
Socket * rtc::FirewallSocketServer::CreateSocket(int family,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022403"></a>

## rtc::FirewallSocketServer::SetMessageQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 81 · prototype

```
void rtc::FirewallSocketServer::SetMessageQueue(Thread * queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022404"></a>

## rtc::FirewallSocketServer::Wait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 82 · prototype

```
bool rtc::FirewallSocketServer::Wait(webrtc::TimeDelta max_wait_duration,bool process_io)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022405"></a>

## rtc::FirewallSocketServer::WakeUp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 83 · prototype

```
void rtc::FirewallSocketServer::WakeUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022406"></a>

## rtc::FirewallSocketServer::WrapSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 85 · prototype

```
Socket * rtc::FirewallSocketServer::WrapSocket(Socket * sock,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022407"></a>

## rtc::FirewallManager::FirewallManager

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 110 · prototype

```
rtc::FirewallManager::FirewallManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022408"></a>

## rtc::FirewallManager::~FirewallManager

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 111 · prototype

```
rtc::FirewallManager::~FirewallManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022409"></a>

## rtc::FirewallManager::AddServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 113 · prototype

```
void rtc::FirewallManager::AddServer(FirewallSocketServer * server)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022410"></a>

## rtc::FirewallManager::RemoveServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 114 · prototype

```
void rtc::FirewallManager::RemoveServer(FirewallSocketServer * server)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022411"></a>

## rtc::FirewallManager::AddRule

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 116 · prototype

```
void rtc::FirewallManager::AddRule(bool allow,FirewallProtocol p=FP_ANY,FirewallDirection d=FD_ANY,const SocketAddress & addr=SocketAddress ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2022412"></a>

## rtc::FirewallManager::ClearRules

Source/ThirdParty/WebRTC/5414/Include/rtc_base/firewall_socket_server.h, строка 120 · prototype

```
void rtc::FirewallManager::ClearRules()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022413"></a>

## AssertStartsWith

Source/ThirdParty/WebRTC/5414/Include/rtc_base/gunit.h, строка 158 · prototype

```
testing::AssertionResult AssertStartsWith(const char * text_expr,const char * prefix_expr,absl::string_view text,absl::string_view prefix)
```

Комментарий исходника

```
Usage: EXPECT_PRED_FORMAT2(AssertStartsWith, text, "prefix");
```

<a id="sym-2022414"></a>

## AssertStringContains

Source/ThirdParty/WebRTC/5414/Include/rtc_base/gunit.h, строка 164 · prototype

```
testing::AssertionResult AssertStringContains(const char * str_expr,const char * substr_expr,absl::string_view str,absl::string_view substr)
```

Комментарий исходника

```
Usage: EXPECT_PRED_FORMAT2(AssertStringContains, str, "substring");
```

<a id="sym-2022415"></a>

## rtc::SetRandomTestMode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 25 · prototype

```
void rtc::SetRandomTestMode(bool test)
```

Комментарий исходника

```
For testing, we can return predictable data.
```

<a id="sym-2022416"></a>

## rtc::InitRandom

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 28 · prototype

```
bool rtc::InitRandom(int seed)
```

Комментарий исходника

```
Initializes the RNG, and seeds it with the specified entropy.
```

<a id="sym-2022417"></a>

## rtc::InitRandom

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 29 · prototype

```
bool rtc::InitRandom(const char * seed,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022418"></a>

## rtc::CreateRandomString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 33 · prototype

```
RTC_EXPORT std::string rtc::CreateRandomString(size_t length)
```

Комментарий исходника

```
Generates a (cryptographically) random string of the given length.
We generate base64 values so that they will be printable.
```

<a id="sym-2022419"></a>

## rtc::CreateRandomString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 38 · prototype

```
RTC_EXPORT bool rtc::CreateRandomString(size_t length,std::string * str)
```

Комментарий исходника

```
Generates a (cryptographically) random string of the given length.
We generate base64 values so that they will be printable.
Return false if the random number generator failed.
```

<a id="sym-2022420"></a>

## rtc::CreateRandomString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 45 · prototype

```
RTC_EXPORT bool rtc::CreateRandomString(size_t length,absl::string_view table,std::string * str)
```

Комментарий исходника

```
Generates a (cryptographically) random string of the given length,
with characters from the given table. Return false if the random
number generator failed.
For ease of implementation, the function requires that the table
size evenly divide 256; otherwise, it returns false.
```

<a id="sym-2022421"></a>

## rtc::CreateRandomData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 51 · prototype

```
bool rtc::CreateRandomData(size_t length,std::string * data)
```

Комментарий исходника

```
Generates (cryptographically) random data of the given length.
Return false if the random number generator failed.
```

<a id="sym-2022422"></a>

## rtc::CreateRandomUuid

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 54 · prototype

```
std::string rtc::CreateRandomUuid()
```

Комментарий исходника

```
Generates a (cryptographically) random UUID version 4 string.
```

<a id="sym-2022423"></a>

## rtc::CreateRandomId

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 57 · prototype

```
uint32_t rtc::CreateRandomId()
```

Комментарий исходника

```
Generates a random id.
```

<a id="sym-2022424"></a>

## rtc::CreateRandomId64

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 60 · prototype

```
RTC_EXPORT uint64_t rtc::CreateRandomId64()
```

Комментарий исходника

```
Generates a 64 bit random id.
```

<a id="sym-2022425"></a>

## rtc::CreateRandomNonZeroId

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 63 · prototype

```
uint32_t rtc::CreateRandomNonZeroId()
```

Комментарий исходника

```
Generates a random id > 0.
```

<a id="sym-2022426"></a>

## rtc::CreateRandomDouble

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 66 · prototype

```
double rtc::CreateRandomDouble()
```

Комментарий исходника

```
Generates a random double between 0.0 (inclusive) and 1.0 (exclusive).
```

<a id="sym-2022427"></a>

## rtc::GetNextMovingAverage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/helpers.h, строка 70 · prototype

```
double rtc::GetNextMovingAverage(double prev_average,double cur,double ratio)
```

Комментарий исходника

```
Compute moving average with the given ratio between the previous average
value and the current value.
```

<a id="sym-2022428"></a>

## rtc::HttpAuthContext::HttpAuthContext

Source/ThirdParty/WebRTC/5414/Include/rtc_base/http_common.h, строка 29 · function

```
rtc::HttpAuthContext::HttpAuthContext(absl::string_view auth)
```

AST · строки 29–29

```
29 Инициализирует — : auth_method(auth)
29 Пустое тело функции.
```

<a id="sym-2022429"></a>

## rtc::HttpAuthContext::~HttpAuthContext

Source/ThirdParty/WebRTC/5414/Include/rtc_base/http_common.h, строка 30 · function

```
rtc::HttpAuthContext::~HttpAuthContext()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-2022430"></a>

## rtc::HttpAuthenticate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/http_common.h, строка 39 · prototype

```
HttpAuthResult rtc::HttpAuthenticate(absl::string_view challenge,const SocketAddress & server,absl::string_view method,absl::string_view uri,absl::string_view username,const CryptString & password,HttpAuthContext * & context,std::string & response,std::string & auth_method)
```

Комментарий исходника

```
'context' is used by this function to record information between calls.
Start by passing a null pointer, then pass the same pointer each additional
call.  When the authentication attempt is finished, delete the context.
TODO(bugs.webrtc.org/8905): Change "response" to "ZeroOnFreeBuffer".
```

<a id="sym-2022431"></a>

## rtc::getifaddrs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ifaddrs_android.h, строка 33 · prototype

```
int rtc::getifaddrs(struct ifaddrs ** result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022432"></a>

## rtc::freeifaddrs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ifaddrs_android.h, строка 34 · prototype

```
void rtc::freeifaddrs(struct ifaddrs * addrs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022433"></a>

## rtc::IfAddrsConverter::IfAddrsConverter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ifaddrs_converter.h, строка 29 · prototype

```
rtc::IfAddrsConverter::IfAddrsConverter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022434"></a>

## rtc::IfAddrsConverter::~IfAddrsConverter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ifaddrs_converter.h, строка 30 · prototype

```
rtc::IfAddrsConverter::~IfAddrsConverter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022435"></a>

## rtc::IfAddrsConverter::ConvertIfAddrsToIPAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ifaddrs_converter.h, строка 31 · prototype

```
bool rtc::IfAddrsConverter::ConvertIfAddrsToIPAddress(const struct ifaddrs * interface,InterfaceAddress * ipaddress,IPAddress * mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022436"></a>

## rtc::IfAddrsConverter::ConvertNativeAttributesToIPAttributes

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ifaddrs_converter.h, строка 36 · prototype

```
bool rtc::IfAddrsConverter::ConvertNativeAttributesToIPAttributes(const struct ifaddrs * interface,int * ip_attributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022437"></a>

## rtc::CreateIfAddrsConverter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ifaddrs_converter.h, строка 41 · prototype

```
IfAddrsConverter * rtc::CreateIfAddrsConverter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022438"></a>

## rtc::CreateDefaultSocketServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/internal/default_socket_server.h, строка 20 · prototype

```
std::unique_ptr<SocketServer> rtc::CreateDefaultSocketServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022439"></a>

## rtc::IPAddress::IPAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 54 · function

```
rtc::IPAddress::IPAddress()
```

AST · строки 54–54

```
54 Инициализирует — : family_(AF_UNSPEC)
54 Вызывает ::memset(&u_, 0, sizeof(u_))
```

<a id="sym-2022440"></a>

## rtc::IPAddress::IPAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 56 · function

```
rtc::IPAddress::IPAddress(const in_addr & ip4)
```

AST · строки 56–59

```
56 Инициализирует — : family_(AF_INET)
57 Вызывает memset(&u_, 0, sizeof(u_))
58 Записывает в u_.ip4 значение ip4
```

<a id="sym-2022441"></a>

## rtc::IPAddress::IPAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 61 · function

```
rtc::IPAddress::IPAddress(const in6_addr & ip6)
```

AST · строки 61–61

```
61 Инициализирует — : family_(AF_INET6)
61 Записывает в u_.ip6 значение ip6
```

<a id="sym-2022442"></a>

## rtc::IPAddress::IPAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 63 · function

```
rtc::IPAddress::IPAddress(uint32_t ip_in_host_byte_order)
```

AST · строки 63–66

```
63 Инициализирует — : family_(AF_INET)
64 Вызывает memset(&u_, 0, sizeof(u_))
65 Записывает в u_.ip4.s_addr значение HostToNetwork32(ip_in_host_byte_order)
```

<a id="sym-2022443"></a>

## rtc::IPAddress::IPAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 68 · function

```
rtc::IPAddress::IPAddress(const IPAddress & other)
```

AST · строки 68–70

```
68 Инициализирует — : family_(other.family_)
69 Вызывает ::memcpy(&u_, &other.u_, sizeof(u_))
```

<a id="sym-2022444"></a>

## rtc::IPAddress::~IPAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 72 · function

```
rtc::IPAddress::~IPAddress()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-2022445"></a>

## rtc::IPAddress::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 74 · function

```
const IPAddress & rtc::IPAddress::operator =(const IPAddress & other)
```

Границы Ctags · строки 74–78

```
75 Записывает в family_ значение other.family_
76 Вызывает ::memcpy(&u_, &other.u_, sizeof(u_))
77 Возвращает *this
```

<a id="sym-2022446"></a>

## rtc::IPAddress::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 80 · prototype

```
bool rtc::IPAddress::operator ==(const IPAddress & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022447"></a>

## rtc::IPAddress::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 81 · prototype

```
bool rtc::IPAddress::operator !=(const IPAddress & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022448"></a>

## rtc::IPAddress::operator <

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 82 · prototype

```
bool rtc::IPAddress::operator <(const IPAddress & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022449"></a>

## rtc::IPAddress::operator >

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 83 · prototype

```
bool rtc::IPAddress::operator >(const IPAddress & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022450"></a>

## rtc::IPAddress::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 86 · function

```
std::ostream & rtc::IPAddress::operator <<(std::ostream & os)
```

Границы Ctags · строки 86–89

```
88 Возвращает os << ToString()
```

<a id="sym-2022451"></a>

## rtc::IPAddress::family

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 92 · function

```
int rtc::IPAddress::family() const
```

AST · строки 92–92

```
92 Возвращает family_
```

<a id="sym-2022452"></a>

## rtc::IPAddress::ipv4_address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 93 · prototype

```
in_addr rtc::IPAddress::ipv4_address() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022453"></a>

## rtc::IPAddress::ipv6_address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 94 · prototype

```
in6_addr rtc::IPAddress::ipv6_address() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022454"></a>

## rtc::IPAddress::Size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 97 · prototype

```
size_t rtc::IPAddress::Size() const
```

Комментарий исходника

```
Returns the number of bytes needed to store the raw address.
```

<a id="sym-2022455"></a>

## rtc::IPAddress::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 100 · prototype

```
std::string rtc::IPAddress::ToString() const
```

Комментарий исходника

```
Wraps inet_ntop.
```

<a id="sym-2022456"></a>

## rtc::IPAddress::ToSensitiveString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 103 · prototype

```
std::string rtc::IPAddress::ToSensitiveString() const
```

Комментарий исходника

```
Same as ToString but anonymizes it by hiding the last part.
```

<a id="sym-2022457"></a>

## rtc::IPAddress::Normalized

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 107 · prototype

```
IPAddress rtc::IPAddress::Normalized() const
```

Комментарий исходника

```
Returns an unmapped address from a possibly-mapped address.
Returns the same address if this isn't a mapped address.
```

<a id="sym-2022458"></a>

## rtc::IPAddress::AsIPv6Address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 111 · prototype

```
IPAddress rtc::IPAddress::AsIPv6Address() const
```

Комментарий исходника

```
Returns this address as an IPv6 address.
Maps v4 addresses (as ::ffff:a.b.c.d), returns v6 addresses unchanged.
```

<a id="sym-2022459"></a>

## rtc::IPAddress::v4AddressAsHostOrderInteger

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 114 · prototype

```
uint32_t rtc::IPAddress::v4AddressAsHostOrderInteger() const
```

Комментарий исходника

```
For socketaddress' benefit. Returns the IP in host byte order.
```

<a id="sym-2022460"></a>

## rtc::IPAddress::overhead

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 117 · prototype

```
int rtc::IPAddress::overhead() const
```

Комментарий исходника

```
Get the network layer overhead per packet based on the IP address family.
```

<a id="sym-2022461"></a>

## rtc::IPAddress::IsNil

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 120 · prototype

```
bool rtc::IPAddress::IsNil() const
```

Комментарий исходника

```
Whether this is an unspecified IP address.
```

<a id="sym-2022462"></a>

## rtc::InterfaceAddress::InterfaceAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 134 · function

```
rtc::InterfaceAddress::InterfaceAddress()
```

AST · строки 134–134

```
134 Инициализирует — : ipv6_flags_(IPV6_ADDRESS_FLAG_NONE)
134 Пустое тело функции.
```

<a id="sym-2022463"></a>

## rtc::InterfaceAddress::InterfaceAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 136 · function

```
rtc::InterfaceAddress::InterfaceAddress(IPAddress ip)
```

AST · строки 136–137

```
137 Инициализирует — : IPAddress(ip), ipv6_flags_(IPV6_ADDRESS_FLAG_NONE)
137 Пустое тело функции.
```

<a id="sym-2022464"></a>

## rtc::InterfaceAddress::InterfaceAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 139 · function

```
rtc::InterfaceAddress::InterfaceAddress(IPAddress addr,int ipv6_flags)
```

AST · строки 139–140

```
140 Инициализирует — : IPAddress(addr), ipv6_flags_(ipv6_flags)
140 Пустое тело функции.
```

<a id="sym-2022465"></a>

## rtc::InterfaceAddress::InterfaceAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 142 · function

```
rtc::InterfaceAddress::InterfaceAddress(const in6_addr & ip6,int ipv6_flags)
```

AST · строки 142–143

```
143 Инициализирует — : IPAddress(ip6), ipv6_flags_(ipv6_flags)
143 Пустое тело функции.
```

<a id="sym-2022466"></a>

## rtc::InterfaceAddress::InterfaceAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 145 · prototype

```
rtc::InterfaceAddress::InterfaceAddress(const InterfaceAddress & other)
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022467"></a>

## rtc::InterfaceAddress::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 146 · prototype

```
const InterfaceAddress & rtc::InterfaceAddress::operator =(const InterfaceAddress & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022468"></a>

## rtc::InterfaceAddress::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 148 · prototype

```
bool rtc::InterfaceAddress::operator ==(const InterfaceAddress & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022469"></a>

## rtc::InterfaceAddress::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 149 · prototype

```
bool rtc::InterfaceAddress::operator !=(const InterfaceAddress & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022470"></a>

## rtc::InterfaceAddress::ipv6_flags

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 151 · function

```
int rtc::InterfaceAddress::ipv6_flags() const
```

AST · строки 151–151

```
151 Возвращает ipv6_flags_
```

<a id="sym-2022471"></a>

## rtc::InterfaceAddress::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 153 · prototype

```
std::string rtc::InterfaceAddress::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022472"></a>

## rtc::IPFromAddrInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 159 · prototype

```
bool rtc::IPFromAddrInfo(struct addrinfo * info,IPAddress * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022473"></a>

## rtc::IPFromString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 160 · prototype

```
RTC_EXPORT bool rtc::IPFromString(absl::string_view str,IPAddress * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022474"></a>

## rtc::IPFromString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 161 · prototype

```
RTC_EXPORT bool rtc::IPFromString(absl::string_view str,int flags,InterfaceAddress * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022475"></a>

## rtc::IPIsAny

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 164 · prototype

```
bool rtc::IPIsAny(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022476"></a>

## rtc::IPIsLoopback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 165 · prototype

```
bool rtc::IPIsLoopback(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022477"></a>

## rtc::IPIsLinkLocal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 166 · prototype

```
bool rtc::IPIsLinkLocal(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022478"></a>

## rtc::IPIsPrivateNetwork

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 169 · prototype

```
bool rtc::IPIsPrivateNetwork(const IPAddress & ip)
```

Комментарий исходника

```
Identify a private network address like "192.168.111.222"
(see https://en.wikipedia.org/wiki/Private_network )
```

<a id="sym-2022479"></a>

## rtc::IPIsSharedNetwork

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 172 · prototype

```
bool rtc::IPIsSharedNetwork(const IPAddress & ip)
```

Комментарий исходника

```
Identify a shared network address like "100.72.16.122"
(see RFC6598)
```

<a id="sym-2022480"></a>

## rtc::IPIsPrivate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 176 · prototype

```
RTC_EXPORT bool rtc::IPIsPrivate(const IPAddress & ip)
```

Комментарий исходника

```
Identify if an IP is "private", that is a loopback
or an address belonging to a link-local, a private network or a shared
network.
```

<a id="sym-2022481"></a>

## rtc::IPIsUnspec

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 177 · prototype

```
bool rtc::IPIsUnspec(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022482"></a>

## rtc::HashIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 178 · prototype

```
size_t rtc::HashIP(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022483"></a>

## rtc::IPIs6Bone

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 181 · prototype

```
bool rtc::IPIs6Bone(const IPAddress & ip)
```

Комментарий исходника

```
These are only really applicable for IPv6 addresses.
```

<a id="sym-2022484"></a>

## rtc::IPIs6To4

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 182 · prototype

```
bool rtc::IPIs6To4(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022485"></a>

## rtc::IPIsMacBased

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 183 · prototype

```
RTC_EXPORT bool rtc::IPIsMacBased(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022486"></a>

## rtc::IPIsSiteLocal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 184 · prototype

```
bool rtc::IPIsSiteLocal(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022487"></a>

## rtc::IPIsTeredo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 185 · prototype

```
bool rtc::IPIsTeredo(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022488"></a>

## rtc::IPIsULA

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 186 · prototype

```
bool rtc::IPIsULA(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022489"></a>

## rtc::IPIsV4Compatibility

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 187 · prototype

```
bool rtc::IPIsV4Compatibility(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022490"></a>

## rtc::IPIsV4Mapped

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 188 · prototype

```
bool rtc::IPIsV4Mapped(const IPAddress & ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022491"></a>

## rtc::IPAddressPrecedence

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 191 · prototype

```
int rtc::IPAddressPrecedence(const IPAddress & ip)
```

Комментарий исходника

```
Returns the precedence value for this IP as given in RFC3484.
```

<a id="sym-2022492"></a>

## rtc::TruncateIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 194 · prototype

```
RTC_EXPORT IPAddress rtc::TruncateIP(const IPAddress & ip,int length)
```

Комментарий исходника

```
Returns 'ip' truncated to be 'length' bits long.
```

<a id="sym-2022493"></a>

## rtc::GetLoopbackIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 196 · prototype

```
IPAddress rtc::GetLoopbackIP(int family)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022494"></a>

## rtc::GetAnyIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 197 · prototype

```
IPAddress rtc::GetAnyIP(int family)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022495"></a>

## rtc::CountIPMaskBits

Source/ThirdParty/WebRTC/5414/Include/rtc_base/ip_address.h, строка 202 · prototype

```
int rtc::CountIPMaskBits(const IPAddress & mask)
```

Комментарий исходника

```
Returns the number of contiguously set bits, counting from the MSB in network
byte order, in this IPAddress. Bits after the first 0 encountered are not
counted.
```

<a id="sym-2022496"></a>

## rtc::FileRotatingLogSink::FileRotatingLogSink

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 31 · prototype

```
rtc::FileRotatingLogSink::FileRotatingLogSink(absl::string_view log_dir_path,absl::string_view log_prefix,size_t max_log_size,size_t num_log_files)
```

Комментарий исходника

```
`num_log_files` must be greater than 1 and `max_log_size` must be greater
than 0.
```

<a id="sym-2022497"></a>

## rtc::FileRotatingLogSink::FileRotatingLogSink

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 37 · prototype

```
rtc::FileRotatingLogSink::FileRotatingLogSink(const FileRotatingLogSink &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022498"></a>

## rtc::FileRotatingLogSink::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 38 · prototype

```
FileRotatingLogSink & rtc::FileRotatingLogSink::operator =(const FileRotatingLogSink &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022499"></a>

## rtc::FileRotatingLogSink::OnLogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 42 · prototype

```
void rtc::FileRotatingLogSink::OnLogMessage(const std::string & message)
```

Комментарий исходника

```
Writes the message to the current file. It will spill over to the next
file if needed.
```

<a id="sym-2022500"></a>

## rtc::FileRotatingLogSink::OnLogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 43 · prototype

```
void rtc::FileRotatingLogSink::OnLogMessage(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022501"></a>

## rtc::FileRotatingLogSink::OnLogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 44 · prototype

```
void rtc::FileRotatingLogSink::OnLogMessage(const std::string & message,LoggingSeverity sev,const char * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022502"></a>

## rtc::FileRotatingLogSink::OnLogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 47 · prototype

```
void rtc::FileRotatingLogSink::OnLogMessage(absl::string_view message,LoggingSeverity sev,const char * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022503"></a>

## rtc::FileRotatingLogSink::Init

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 52 · prototype

```
bool rtc::FileRotatingLogSink::Init()
```

Комментарий исходника

```
Deletes any existing files in the directory and creates a new log file.
```

<a id="sym-2022504"></a>

## rtc::FileRotatingLogSink::DisableBuffering

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 55 · prototype

```
bool rtc::FileRotatingLogSink::DisableBuffering()
```

Комментарий исходника

```
Disables buffering on the underlying stream.
```

<a id="sym-2022505"></a>

## rtc::FileRotatingLogSink::FileRotatingLogSink

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 58 · prototype

```
rtc::FileRotatingLogSink::FileRotatingLogSink(FileRotatingStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022506"></a>

## rtc::CallSessionFileRotatingLogSink::CallSessionFileRotatingLogSink

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 68 · prototype

```
rtc::CallSessionFileRotatingLogSink::CallSessionFileRotatingLogSink(absl::string_view log_dir_path,size_t max_total_log_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022507"></a>

## rtc::CallSessionFileRotatingLogSink::CallSessionFileRotatingLogSink

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 72 · prototype

```
rtc::CallSessionFileRotatingLogSink::CallSessionFileRotatingLogSink(const CallSessionFileRotatingLogSink &)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022508"></a>

## rtc::CallSessionFileRotatingLogSink::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/log_sinks.h, строка 74 · prototype

```
CallSessionFileRotatingLogSink & rtc::CallSessionFileRotatingLogSink::operator =(const CallSessionFileRotatingLogSink &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022509"></a>

## rtc::LogLineRef::message

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 118 · function

```
absl::string_view rtc::LogLineRef::message() const
```

AST · строки 118–118

```
118 Возвращает message_
```

<a id="sym-2022510"></a>

## rtc::LogLineRef::filename

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 119 · function

```
absl::string_view rtc::LogLineRef::filename() const
```

AST · строки 119–119

```
119 Возвращает filename_
```

<a id="sym-2022511"></a>

## rtc::LogLineRef::line

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 120 · function

```
int rtc::LogLineRef::line() const
```

AST · строки 120–120

```
120 Возвращает line_
```

<a id="sym-2022512"></a>

## rtc::LogLineRef::thread_id

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 121 · function

```
absl::optional<PlatformThreadId> rtc::LogLineRef::thread_id() const
```

AST · строки 121–121

```
121 Возвращает thread_id_
```

<a id="sym-2022513"></a>

## rtc::LogLineRef::timestamp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 122 · function

```
webrtc::Timestamp rtc::LogLineRef::timestamp() const
```

AST · строки 122–122

```
122 Возвращает timestamp_
```

<a id="sym-2022514"></a>

## rtc::LogLineRef::tag

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 123 · function

```
absl::string_view rtc::LogLineRef::tag() const
```

AST · строки 123–123

```
123 Возвращает tag_
```

<a id="sym-2022515"></a>

## rtc::LogLineRef::severity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 124 · function

```
LoggingSeverity rtc::LogLineRef::severity() const
```

AST · строки 124–124

```
124 Возвращает severity_
```

<a id="sym-2022516"></a>

## rtc::LogLineRef::DefaultLogLine

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 127 · prototype

```
std::string rtc::LogLineRef::DefaultLogLine() const
```

[Разбор связанной реализации](symbols-2023.md#sym-2022517)

<a id="sym-2022517"></a>

## rtc::LogLineRef::DefaultLogLine

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 129 · function

```
std::string rtc::LogLineRef::DefaultLogLine() const
```

AST · строки 129–129

```
129 Возвращает ""
```

<a id="sym-2022518"></a>

## rtc::LogLineRef::set_message

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 134 · function

```
void rtc::LogLineRef::set_message(std::string message)
```

AST · строки 134–134

```
134 Записывает в message_ значение std::move(message)
```

<a id="sym-2022519"></a>

## rtc::LogLineRef::set_filename

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 135 · function

```
void rtc::LogLineRef::set_filename(absl::string_view filename)
```

Выполняет присваивание filename_ из filename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в filename_ значение filename
```

<a id="sym-2022520"></a>

## rtc::LogLineRef::set_line

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 136 · function

```
void rtc::LogLineRef::set_line(int line)
```

Выполняет присваивание line_ из line. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–136

```
136 Записывает в line_ значение line
```

<a id="sym-2022521"></a>

## rtc::LogLineRef::set_thread_id

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 137 · function

```
void rtc::LogLineRef::set_thread_id(absl::optional<PlatformThreadId> thread_id)
```

Выполняет присваивание thread_id_ из thread_id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–139

```
138 Записывает в thread_id_ значение thread_id
```

<a id="sym-2022522"></a>

## rtc::LogLineRef::set_timestamp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 140 · function

```
void rtc::LogLineRef::set_timestamp(webrtc::Timestamp timestamp)
```

Выполняет присваивание timestamp_ из timestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в timestamp_ значение timestamp
```

<a id="sym-2022523"></a>

## rtc::LogLineRef::set_tag

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 141 · function

```
void rtc::LogLineRef::set_tag(absl::string_view tag)
```

Выполняет присваивание tag_ из tag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в tag_ значение tag
```

<a id="sym-2022524"></a>

## rtc::LogLineRef::set_severity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 142 · function

```
void rtc::LogLineRef::set_severity(LoggingSeverity severity)
```

Выполняет присваивание severity_ из severity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в severity_ значение severity
```

<a id="sym-2022525"></a>

## rtc::LogSink::LogSink

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 158 · function

```
rtc::LogSink::LogSink()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-2022526"></a>

## rtc::LogSink::~LogSink

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 159 · function

```
rtc::LogSink::~LogSink()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-2022527"></a>

## rtc::LogSink::OnLogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 160 · prototype

```
void rtc::LogSink::OnLogMessage(const std::string & msg,LoggingSeverity severity,const char * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022528"></a>

## rtc::LogSink::OnLogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 163 · prototype

```
void rtc::LogSink::OnLogMessage(const std::string & message,LoggingSeverity severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022529"></a>

## rtc::LogSink::OnLogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 165 · prototype

```
void rtc::LogSink::OnLogMessage(const std::string & message)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022530"></a>

## rtc::LogSink::OnLogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 167 · prototype

```
void rtc::LogSink::OnLogMessage(absl::string_view msg,LoggingSeverity severity,const char * tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022531"></a>

## rtc::LogSink::OnLogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 170 · prototype

```
void rtc::LogSink::OnLogMessage(absl::string_view message,LoggingSeverity severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022532"></a>

## rtc::LogSink::OnLogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 172 · prototype

```
void rtc::LogSink::OnLogMessage(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022533"></a>

## rtc::LogSink::OnLogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 173 · prototype

```
void rtc::LogSink::OnLogMessage(const LogLineRef & line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022534"></a>

## rtc::webrtc_logging_impl::LogMetadata::LogMetadata

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 188 · function

```
rtc::webrtc_logging_impl::LogMetadata::LogMetadata(const char * file,int line,LoggingSeverity severity)
```

AST · строки 188–190

```
189 Инициализирует — : file_(file), line_and_sev_(static_cast<uint32_t>(line) << 3 | severity)
190 Пустое тело функции.
```

<a id="sym-2022535"></a>

## rtc::webrtc_logging_impl::LogMetadata::LogMetadata

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 191 · prototype

```
rtc::webrtc_logging_impl::LogMetadata::LogMetadata()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022536"></a>

## rtc::webrtc_logging_impl::LogMetadata::File

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 193 · function

```
const char * rtc::webrtc_logging_impl::LogMetadata::File() const
```

AST · строки 193–193

```
193 Возвращает file_
```

<a id="sym-2022537"></a>

## rtc::webrtc_logging_impl::LogMetadata::Line

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 194 · function

```
int rtc::webrtc_logging_impl::LogMetadata::Line() const
```

AST · строки 194–194

```
194 Возвращает line_and_sev_ >> 3
```

<a id="sym-2022538"></a>

## rtc::webrtc_logging_impl::LogMetadata::Severity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 195 · function

```
LoggingSeverity rtc::webrtc_logging_impl::LogMetadata::Severity() const
```

AST · строки 195–197

```
196 Возвращает static_cast<LoggingSeverity>(line_and_sev_ & 0x7)
```

<a id="sym-2022539"></a>

## rtc::webrtc_logging_impl::Val::Type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 248 · function

```
LogArgType rtc::webrtc_logging_impl::Val::Type()
```

AST · строки 248–248

```
248 Возвращает N
```

<a id="sym-2022540"></a>

## rtc::webrtc_logging_impl::Val::GetVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 249 · function

```
T rtc::webrtc_logging_impl::Val::GetVal() const
```

AST · строки 249–249

```
249 Возвращает val
```

<a id="sym-2022541"></a>

## rtc::webrtc_logging_impl::ToStringVal::Type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 257 · function

```
LogArgType rtc::webrtc_logging_impl::ToStringVal::Type()
```

AST · строки 257–257

```
257 Возвращает LogArgType::kStdString
```

<a id="sym-2022542"></a>

## rtc::webrtc_logging_impl::ToStringVal::GetVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 258 · function

```
const std::string * rtc::webrtc_logging_impl::ToStringVal::GetVal() const
```

Применяет унарный оператор & к val и возвращает результат.

AST · строки 258–258

```
258 Возвращает &val
```

<a id="sym-2022543"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 262 · function

```
Val<LogArgType::kInt,int> rtc::webrtc_logging_impl::MakeVal(int x)
```

AST · строки 262–264

```
263 Возвращает {x}
```

<a id="sym-2022544"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 265 · function

```
Val<LogArgType::kLong,long> rtc::webrtc_logging_impl::MakeVal(long x)
```

AST · строки 265–267

```
266 Возвращает {x}
```

<a id="sym-2022545"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 268 · function

```
Val<LogArgType::kLongLong,long long> rtc::webrtc_logging_impl::MakeVal(long long x)
```

AST · строки 268–270

```
269 Возвращает {x}
```

<a id="sym-2022546"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 271 · function

```
Val<LogArgType::kUInt,unsigned int> rtc::webrtc_logging_impl::MakeVal(unsigned int x)
```

AST · строки 271–273

```
272 Возвращает {x}
```

<a id="sym-2022547"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 274 · function

```
Val<LogArgType::kULong,unsigned long> rtc::webrtc_logging_impl::MakeVal(unsigned long x)
```

AST · строки 274–276

```
275 Возвращает {x}
```

<a id="sym-2022548"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 277 · function

```
Val<LogArgType::kULongLong,unsigned long long> rtc::webrtc_logging_impl::MakeVal(unsigned long long x)
```

AST · строки 277–280

```
279 Возвращает {x}
```

<a id="sym-2022549"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 282 · function

```
Val<LogArgType::kDouble,double> rtc::webrtc_logging_impl::MakeVal(double x)
```

AST · строки 282–284

```
283 Возвращает {x}
```

<a id="sym-2022550"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 285 · function

```
Val<LogArgType::kLongDouble,long double> rtc::webrtc_logging_impl::MakeVal(long double x)
```

AST · строки 285–287

```
286 Возвращает {x}
```

<a id="sym-2022551"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 289 · function

```
Val<LogArgType::kCharP,const char * > rtc::webrtc_logging_impl::MakeVal(const char * x)
```

AST · строки 289–291

```
290 Возвращает {x}
```

<a id="sym-2022552"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 292 · function

```
Val<LogArgType::kStdString,const std::string * > rtc::webrtc_logging_impl::MakeVal(const std::string & x)
```

AST · строки 292–295

```
294 Возвращает {&x}
```

<a id="sym-2022553"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 296 · function

```
Val<LogArgType::kStringView,const absl::string_view * > rtc::webrtc_logging_impl::MakeVal(const absl::string_view & x)
```

AST · строки 296–299

```
298 Возвращает {&x}
```

<a id="sym-2022554"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 301 · function

```
Val<LogArgType::kVoidP,const void * > rtc::webrtc_logging_impl::MakeVal(const void * x)
```

AST · строки 301–303

```
302 Возвращает {x}
```

<a id="sym-2022555"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 305 · function

```
Val<LogArgType::kLogMetadata,LogMetadata> rtc::webrtc_logging_impl::MakeVal(const LogMetadata & x)
```

AST · строки 305–308

```
307 Возвращает {x}
```

<a id="sym-2022556"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 309 · function

```
Val<LogArgType::kLogMetadataErr,LogMetadataErr> rtc::webrtc_logging_impl::MakeVal(const LogMetadataErr & x)
```

AST · строки 309–312

```
311 Возвращает {x}
```

<a id="sym-2022557"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 318 · function

```
decltype() MakeVal (T x) rtc::webrtc_logging_impl::MakeVal(std::declval<absl::underlying_type_t<T>> ())
```

AST · строки 318–321

```
320 Возвращает {static_cast<absl::underlying_type_t<T>>(x)}
```

<a id="sym-2022558"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 324 · function

```
Val<LogArgType::kLogMetadataTag,LogMetadataTag> rtc::webrtc_logging_impl::MakeVal(const LogMetadataTag & x)
```

AST · строки 324–327

```
326 Возвращает {x}
```

<a id="sym-2022559"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 339 · function

```
ToStringVal rtc::webrtc_logging_impl::MakeVal(const T & x)
```

AST · строки 339–341

```
340 Возвращает {ToLogString(x)}
```

<a id="sym-2022560"></a>

## rtc::webrtc_logging_impl::MakeVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 357 · function

```
ToStringVal rtc::webrtc_logging_impl::MakeVal(const T & x)
```

AST · строки 357–361

```
358 Объявляет — std::ostringstream os;
359 Операция — os << x
360 Возвращает {os.str()}
```

<a id="sym-2022561"></a>

## rtc::webrtc_logging_impl::Log

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 364 · prototype

```
void rtc::webrtc_logging_impl::Log(const LogArgType * fmt,...)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022562)

<a id="sym-2022562"></a>

## rtc::webrtc_logging_impl::Log

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 366 · function

```
void rtc::webrtc_logging_impl::Log(const LogArgType * fmt,...)
```

AST · строки 366–368

```
366 Пустое тело функции.
```

<a id="sym-2022563"></a>

## rtc::webrtc_logging_impl::LogStreamer::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 383 · function

```
RTC_FORCE_INLINE LogStreamer<V> rtc::webrtc_logging_impl::LogStreamer::operator <<(U arg) const
```

AST · строки 383–385

```
384 Возвращает LogStreamer<V>(MakeVal(arg), this)
```

<a id="sym-2022564"></a>

## rtc::webrtc_logging_impl::LogStreamer::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 391 · function

```
RTC_FORCE_INLINE LogStreamer<V> rtc::webrtc_logging_impl::LogStreamer::operator <<(const U & arg) const
```

AST · строки 391–393

```
392 Возвращает LogStreamer<V>(MakeVal(arg), this)
```

<a id="sym-2022565"></a>

## rtc::webrtc_logging_impl::LogStreamer::Call

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 396 · function

```
RTC_FORCE_INLINE void rtc::webrtc_logging_impl::LogStreamer::Call(const Us &...args)
```

AST · строки 396–399

```
397 Объявляет — static constexpr LogArgType t[] = {Us::Type()..., LogArgType::kEnd};
398 Вызывает Log(t, args.GetVal()...)
```

<a id="sym-2022566"></a>

## rtc::webrtc_logging_impl::LogStreamer::LogStreamer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 407 · function

```
RTC_FORCE_INLINE rtc::webrtc_logging_impl::LogStreamer::LogStreamer(T arg,const LogStreamer<Ts...> * prior)
```

Границы Ctags · строки 407–408

```
408 Пустое тело функции.
```

<a id="sym-2022567"></a>

## rtc::webrtc_logging_impl::LogStreamer::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 414 · function

```
RTC_FORCE_INLINE LogStreamer<V,T,Ts...> rtc::webrtc_logging_impl::LogStreamer::operator <<(U arg) const
```

AST · строки 414–416

```
415 Возвращает LogStreamer<V, T, Ts...>(MakeVal(arg), this)
```

<a id="sym-2022568"></a>

## rtc::webrtc_logging_impl::LogStreamer::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 422 · function

```
RTC_FORCE_INLINE LogStreamer<V,T,Ts...> rtc::webrtc_logging_impl::LogStreamer::operator <<(const U & arg) const
```

AST · строки 422–424

```
423 Возвращает LogStreamer<V, T, Ts...>(MakeVal(arg), this)
```

<a id="sym-2022569"></a>

## rtc::webrtc_logging_impl::LogStreamer::Call

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 427 · function

```
RTC_FORCE_INLINE void rtc::webrtc_logging_impl::LogStreamer::Call(const Us &...args) const
```

Передаёт управление prior_->Call с аргументами arg_, args.... Сам вызов записан как отдельная инструкция.

AST · строки 427–429

```
428 Вызывает prior_->Call(arg_, args...)
```

<a id="sym-2022570"></a>

## rtc::webrtc_logging_impl::LogCall::operator &

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 445 · function

```
RTC_FORCE_INLINE bool rtc::webrtc_logging_impl::LogCall::operator &(const LogStreamer<Ts...> & streamer)
```

AST · строки 445–448

```
446 Вызывает streamer.Call()
447 Возвращает true
```

<a id="sym-2022571"></a>

## rtc::webrtc_logging_impl::LogMessageVoidify::LogMessageVoidify

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 456 · prototype

```
rtc::webrtc_logging_impl::LogMessageVoidify::LogMessageVoidify()
```

Явное объявление · строки 456–456

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022572"></a>

## rtc::webrtc_logging_impl::LogMessageVoidify::operator &

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 460 · function

```
void rtc::webrtc_logging_impl::LogMessageVoidify::operator &(LogStreamer<Ts...> && streamer)
```

AST · строки 460–460

```
460 Пустое тело функции.
```

<a id="sym-2022573"></a>

## rtc::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 475 · function

```
RTC_NO_INLINE rtc::LogMessage::LogMessage(const char * file,int line,std::integral_constant<LoggingSeverity,S>)
```

AST · строки 475–478

```
478 Пустое тело функции.
```

<a id="sym-2022574"></a>

## rtc::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 481 · prototype

```
rtc::LogMessage::LogMessage(const char * file,int line,LoggingSeverity sev)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022596)

<a id="sym-2022575"></a>

## rtc::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 482 · prototype

```
rtc::LogMessage::LogMessage(const char * file,int line,LoggingSeverity sev,LogErrorContext err_ctx,int err)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022597)

<a id="sym-2022576"></a>

## rtc::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 488 · prototype

```
rtc::LogMessage::LogMessage(const char * file,int line,LoggingSeverity sev,const char * tag)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022598)

<a id="sym-2022577"></a>

## rtc::LogMessage::~LogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 490 · prototype

```
rtc::LogMessage::~LogMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022578"></a>

## rtc::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 492 · prototype

```
rtc::LogMessage::LogMessage(const LogMessage &)
```

Явное объявление · строки 492–492

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022579"></a>

## rtc::LogMessage::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 493 · prototype

```
LogMessage & rtc::LogMessage::operator =(const LogMessage &)
```

Явное объявление · строки 493–493

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022580"></a>

## rtc::LogMessage::AddTag

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 495 · prototype

```
void rtc::LogMessage::AddTag(const char * tag)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022600)

<a id="sym-2022581"></a>

## rtc::LogMessage::stream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 496 · prototype

```
rtc::StringBuilder & rtc::LogMessage::stream()
```

[Разбор связанной реализации](symbols-2023.md#sym-2022601)

<a id="sym-2022582"></a>

## rtc::LogMessage::LogStartTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 502 · prototype

```
int64_t rtc::LogMessage::LogStartTime()
```

[Разбор связанной реализации](symbols-2023.md#sym-2022602)

Комментарий исходника

```
Returns the time at which this function was called for the first time.
The time will be used as the logging start time.
If this is not called externally, the LogMessage ctor also calls it, in
which case the logging start time will be the time of the first LogMessage
instance is created.
```

<a id="sym-2022583"></a>

## rtc::LogMessage::WallClockStartTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 505 · prototype

```
uint32_t rtc::LogMessage::WallClockStartTime()
```

[Разбор связанной реализации](symbols-2023.md#sym-2022603)

Комментарий исходника

```
Returns the wall clock equivalent of `LogStartTime`, in seconds from the
epoch.
```

<a id="sym-2022584"></a>

## rtc::LogMessage::LogThreads

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 507 · prototype

```
void rtc::LogMessage::LogThreads(bool on=true)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022604)

Комментарий исходника

```
LogThreads: Display the thread identifier of the current thread
```

<a id="sym-2022585"></a>

## rtc::LogMessage::LogTimestamps

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 509 · prototype

```
void rtc::LogMessage::LogTimestamps(bool on=true)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022605)

Комментарий исходника

```
LogTimestamps: Display the elapsed time of the program
```

<a id="sym-2022586"></a>

## rtc::LogMessage::LogToDebug

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 512 · prototype

```
void rtc::LogMessage::LogToDebug(LoggingSeverity min_sev)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022606)

Комментарий исходника

```
These are the available logging channels
Debug: Debug console on Windows, otherwise stderr
```

<a id="sym-2022587"></a>

## rtc::LogMessage::GetLogToDebug

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 513 · prototype

```
LoggingSeverity rtc::LogMessage::GetLogToDebug()
```

[Разбор связанной реализации](symbols-2023.md#sym-2022607)

<a id="sym-2022588"></a>

## rtc::LogMessage::SetLogToStderr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 515 · prototype

```
void rtc::LogMessage::SetLogToStderr(bool log_to_stderr)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022608)

Комментарий исходника

```
Sets whether logs will be directed to stderr in debug mode.
```

<a id="sym-2022589"></a>

## rtc::LogMessage::AddLogToStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 522 · prototype

```
void rtc::LogMessage::AddLogToStream(LogSink * stream,LoggingSeverity min_sev)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022609)

Комментарий исходника

```
Stream: Any non-blocking stream interface.
Installs the `stream` to collect logs with severtiy `min_sev` or higher.
`stream` must live until deinstalled by RemoveLogToStream.
If `stream` is the first stream added to the system, we might miss some
early concurrent log statement happening from another thread happening near
this instant.
```

<a id="sym-2022590"></a>

## rtc::LogMessage::RemoveLogToStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 526 · prototype

```
void rtc::LogMessage::RemoveLogToStream(LogSink * stream)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022610)

Комментарий исходника

```
Removes the specified stream, without destroying it. When the method
has completed, it's guaranteed that `stream` will receive no more logging
calls.
```

<a id="sym-2022591"></a>

## rtc::LogMessage::GetLogToStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 529 · prototype

```
int rtc::LogMessage::GetLogToStream(LogSink * stream=nullptr)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022611)

Комментарий исходника

```
Returns the severity for the specified stream, of if none is specified,
the minimum stream severity.
```

<a id="sym-2022592"></a>

## rtc::LogMessage::GetMinLogSeverity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 532 · prototype

```
int rtc::LogMessage::GetMinLogSeverity()
```

[Разбор связанной реализации](symbols-2023.md#sym-2022612)

Комментарий исходника

```
Testing against MinLogSeverity allows code to avoid potentially expensive
logging operations by pre-checking the logging level.
```

<a id="sym-2022593"></a>

## rtc::LogMessage::ConfigureLogging

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 535 · prototype

```
void rtc::LogMessage::ConfigureLogging(absl::string_view params)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022613)

Комментарий исходника

```
Parses the provided parameter stream to configure the options above.
Useful for configuring logging from the command line.
```

<a id="sym-2022594"></a>

## rtc::LogMessage::IsNoop

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 540 · prototype

```
bool rtc::LogMessage::IsNoop(LoggingSeverity severity)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022614)

Комментарий исходника

```
Checks the current global debug severity and if the `streams_` collection
is empty. If `severity` is smaller than the global severity and if the
`streams_` collection is empty, the LogMessage will be considered a noop
LogMessage.
```

<a id="sym-2022595"></a>

## rtc::LogMessage::IsNoop

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 544 · function

```
RTC_NO_INLINE bool rtc::LogMessage::IsNoop()
```

Возвращает результат IsNoop с аргументами S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–546

```
545 Возвращает IsNoop(S)
```

<a id="sym-2022596"></a>

## rtc::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 549 · function

```
rtc::LogMessage::LogMessage(const char * file,int line,LoggingSeverity sev)
```

AST · строки 549–549

```
549 Пустое тело функции.
```

<a id="sym-2022597"></a>

## rtc::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 550 · function

```
rtc::LogMessage::LogMessage(const char * file,int line,LoggingSeverity sev,LogErrorContext err_ctx,int err)
```

AST · строки 550–554

```
554 Пустое тело функции.
```

<a id="sym-2022598"></a>

## rtc::LogMessage::LogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 556 · function

```
rtc::LogMessage::LogMessage(const char * file,int line,LoggingSeverity sev,const char * tag)
```

AST · строки 556–557

```
556 Пустое тело функции.
```

<a id="sym-2022599"></a>

## rtc::LogMessage::~LogMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 559 · prototype

```
rtc::LogMessage::~LogMessage()
```

Явное объявление · строки 559–559

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022600"></a>

## rtc::LogMessage::AddTag

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 561 · function

```
void rtc::LogMessage::AddTag(const char * tag)
```

AST · строки 561–561

```
561 Пустое тело функции.
```

<a id="sym-2022601"></a>

## rtc::LogMessage::stream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 562 · function

```
rtc::StringBuilder & rtc::LogMessage::stream()
```

Границы Ctags · строки 562–562

```
562 Возвращает print_stream_
```

<a id="sym-2022602"></a>

## rtc::LogMessage::LogStartTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 563 · function

```
int64_t rtc::LogMessage::LogStartTime()
```

AST · строки 563–563

```
563 Возвращает 0
```

<a id="sym-2022603"></a>

## rtc::LogMessage::WallClockStartTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 564 · function

```
uint32_t rtc::LogMessage::WallClockStartTime()
```

AST · строки 564–564

```
564 Возвращает 0
```

<a id="sym-2022604"></a>

## rtc::LogMessage::LogThreads

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 565 · function

```
void rtc::LogMessage::LogThreads(bool on=true)
```

AST · строки 565–565

```
565 Пустое тело функции.
```

<a id="sym-2022605"></a>

## rtc::LogMessage::LogTimestamps

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 566 · function

```
void rtc::LogMessage::LogTimestamps(bool on=true)
```

AST · строки 566–566

```
566 Пустое тело функции.
```

<a id="sym-2022606"></a>

## rtc::LogMessage::LogToDebug

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 567 · function

```
void rtc::LogMessage::LogToDebug(LoggingSeverity min_sev)
```

AST · строки 567–567

```
567 Пустое тело функции.
```

<a id="sym-2022607"></a>

## rtc::LogMessage::GetLogToDebug

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 568 · function

```
LoggingSeverity rtc::LogMessage::GetLogToDebug()
```

AST · строки 568–570

```
569 Возвращает LoggingSeverity::LS_INFO
```

<a id="sym-2022608"></a>

## rtc::LogMessage::SetLogToStderr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 571 · function

```
void rtc::LogMessage::SetLogToStderr(bool log_to_stderr)
```

AST · строки 571–571

```
571 Пустое тело функции.
```

<a id="sym-2022609"></a>

## rtc::LogMessage::AddLogToStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 572 · function

```
void rtc::LogMessage::AddLogToStream(LogSink * stream,LoggingSeverity min_sev)
```

AST · строки 572–572

```
572 Пустое тело функции.
```

<a id="sym-2022610"></a>

## rtc::LogMessage::RemoveLogToStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 573 · function

```
void rtc::LogMessage::RemoveLogToStream(LogSink * stream)
```

AST · строки 573–573

```
573 Пустое тело функции.
```

<a id="sym-2022611"></a>

## rtc::LogMessage::GetLogToStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 574 · function

```
int rtc::LogMessage::GetLogToStream(LogSink * stream=nullptr)
```

AST · строки 574–574

```
574 Возвращает 0
```

<a id="sym-2022612"></a>

## rtc::LogMessage::GetMinLogSeverity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 575 · function

```
int rtc::LogMessage::GetMinLogSeverity()
```

AST · строки 575–575

```
575 Возвращает 0
```

<a id="sym-2022613"></a>

## rtc::LogMessage::ConfigureLogging

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 576 · function

```
void rtc::LogMessage::ConfigureLogging(absl::string_view params)
```

AST · строки 576–576

```
576 Пустое тело функции.
```

<a id="sym-2022614"></a>

## rtc::LogMessage::IsNoop

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 577 · function

```
bool rtc::LogMessage::IsNoop(LoggingSeverity severity)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 577–577

```
577 Возвращает true
```

<a id="sym-2022615"></a>

## rtc::LogMessage::IsNoop

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 579 · function

```
bool rtc::LogMessage::IsNoop()
```

Возвращает результат IsNoop с аргументами S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–581

```
580 Возвращает IsNoop(S)
```

<a id="sym-2022616"></a>

## rtc::LogMessage::UpdateMinLogSeverity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 589 · prototype

```
void rtc::LogMessage::UpdateMinLogSeverity()
```

[Разбор связанной реализации](symbols-2023.md#sym-2022619)

Комментарий исходника

```
Updates min_sev_ appropriately when debug sinks change.
```

<a id="sym-2022617"></a>

## rtc::LogMessage::OutputToDebug

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 592 · prototype

```
void rtc::LogMessage::OutputToDebug(const LogLineRef & log_line_ref)
```

Комментарий исходника

```
This writes out the actual log messages.
```

<a id="sym-2022618"></a>

## rtc::LogMessage::FinishPrintStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 596 · prototype

```
void rtc::LogMessage::FinishPrintStream()
```

[Разбор связанной реализации](symbols-2023.md#sym-2022622)

Комментарий исходника

```
Called from the dtor (or from a test) to append optional extra error
information to the log stream and a newline character.
```

<a id="sym-2022619"></a>

## rtc::LogMessage::UpdateMinLogSeverity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 621 · function

```
void rtc::LogMessage::UpdateMinLogSeverity()
```

AST · строки 621–621

```
621 Пустое тело функции.
```

<a id="sym-2022620"></a>

## rtc::LogMessage::OutputToDebug

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 623 · function

```
void rtc::LogMessage::OutputToDebug(absl::string_view filename,int line,absl::string_view msg,LoggingSeverity severity,const char * tag)
```

AST · строки 623–627

```
627 Пустое тело функции.
```

<a id="sym-2022621"></a>

## rtc::LogMessage::OutputToDebug

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 629 · function

```
void rtc::LogMessage::OutputToDebug(absl::string_view filename,int line,absl::string_view msg,LoggingSeverity severity)
```

AST · строки 629–632

```
632 Пустое тело функции.
```

<a id="sym-2022622"></a>

## rtc::LogMessage::FinishPrintStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 634 · function

```
void rtc::LogMessage::FinishPrintStream()
```

AST · строки 634–634

```
634 Пустое тело функции.
```

<a id="sym-2022623"></a>

## rtc::LogCheckLevel

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 679 · function

```
bool rtc::LogCheckLevel(LoggingSeverity sev)
```

AST · строки 679–681

```
680 Возвращает (LogMessage::GetMinLogSeverity() <= sev)
```

<a id="sym-2022624"></a>

## rtc::webrtc_logging_impl::AdaptString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 713 · function

```
const char * rtc::webrtc_logging_impl::AdaptString(const char * str)
```

AST · строки 713–715

```
714 Возвращает str
```

<a id="sym-2022625"></a>

## rtc::webrtc_logging_impl::AdaptString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/logging.h, строка 716 · function

```
const char * rtc::webrtc_logging_impl::AdaptString(const std::string & str)
```

Возвращает результат str.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–718

```
717 Возвращает str.c_str()
```

<a id="sym-2022626"></a>

## webrtc::MdnsResponderInterface::MdnsResponderInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/mdns_responder_interface.h, строка 30 · prototype

```
webrtc::MdnsResponderInterface::MdnsResponderInterface()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022627"></a>

## webrtc::MdnsResponderInterface::~MdnsResponderInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/mdns_responder_interface.h, строка 31 · prototype

```
webrtc::MdnsResponderInterface::~MdnsResponderInterface()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022628"></a>

## webrtc::MdnsResponderInterface::CreateNameForAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/mdns_responder_interface.h, строка 37 · prototype

```
void webrtc::MdnsResponderInterface::CreateNameForAddress(const rtc::IPAddress & addr,NameCreatedCallback callback)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022629"></a>

## webrtc::MdnsResponderInterface::RemoveNameForAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/mdns_responder_interface.h, строка 45 · prototype

```
void webrtc::MdnsResponderInterface::RemoveNameForAddress(const rtc::IPAddress & addr,NameRemovedCallback callback)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022630"></a>

## webrtc::GetRightAlign

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/aligned_malloc.h, строка 28 · prototype

```
void * webrtc::GetRightAlign(const void * ptr,size_t alignment)
```

Комментарий исходника

```
Returns a pointer to the first boundry of `alignment` bytes following the
address of `ptr`.
Note that there is no guarantee that the memory in question is available.
`ptr` has no requirements other than it can't be NULL.
```

<a id="sym-2022631"></a>

## webrtc::AlignedMalloc

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/aligned_malloc.h, строка 33 · prototype

```
void * webrtc::AlignedMalloc(size_t size,size_t alignment)
```

Комментарий исходника

```
Allocates memory of `size` bytes aligned on an `alignment` boundry.
The return value is a pointer to the memory. Note that the memory must
be de-allocated using AlignedFree.
```

<a id="sym-2022632"></a>

## webrtc::AlignedFree

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/aligned_malloc.h, строка 35 · prototype

```
void webrtc::AlignedFree(void * mem_block)
```

Комментарий исходника

```
De-allocates memory created using the AlignedMalloc() API.
```

<a id="sym-2022633"></a>

## webrtc::GetRightAlign

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/aligned_malloc.h, строка 40 · function

```
T * webrtc::GetRightAlign(const T * ptr,size_t alignment)
```

AST · строки 40–43

```
41 Возвращает reinterpret_cast<T*>( GetRightAlign(reinterpret_cast<const void*>(ptr), alignment))
```

<a id="sym-2022634"></a>

## webrtc::AlignedMalloc

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/aligned_malloc.h, строка 45 · function

```
T * webrtc::AlignedMalloc(size_t size,size_t alignment)
```

AST · строки 45–47

```
46 Возвращает reinterpret_cast<T*>(AlignedMalloc(size, alignment))
```

<a id="sym-2022635"></a>

## webrtc::AlignedFreeDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/aligned_malloc.h, строка 52 · function

```
void webrtc::AlignedFreeDeleter::operator ()(void * ptr) const
```

Передаёт управление AlignedFree с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает AlignedFree(ptr)
```

<a id="sym-2022636"></a>

## webrtc::base_memory_set_custom_hooks

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/aligned_mallochooks.h, строка 17 · prototype

```
void webrtc::base_memory_set_custom_hooks(void * (* alloc_hook)(size_t),void (* free_hook)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-2022637"></a>

## webrtc::AlwaysValidPointer::AlwaysValidPointer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 26 · function

```
webrtc::AlwaysValidPointer::AlwaysValidPointer(Interface * pointer)
```

AST · строки 26–30

```
27 Инициализирует — : owned_instance_(pointer ? nullptr : std::make_unique<Default>()), pointer_(pointer ? pointer : owned_instance_.get())
29 Вызывает RTC_DCHECK(pointer_)
```

<a id="sym-2022638"></a>

## webrtc::AlwaysValidPointer::AlwaysValidPointer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 35 · function

```
webrtc::AlwaysValidPointer::AlwaysValidPointer(Interface * pointer,Arg arg)
```

AST · строки 35–40

```
36 Инициализирует — : owned_instance_(pointer ? nullptr : std::make_unique<Default>(std::move(arg))), pointer_(pointer ? pointer : owned_instance_.get())
39 Вызывает RTC_DCHECK(pointer_)
```

<a id="sym-2022639"></a>

## webrtc::AlwaysValidPointer::AlwaysValidPointer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 44 · function

```
webrtc::AlwaysValidPointer::AlwaysValidPointer(Interface * pointer,Arg1 arg1,Args...args)
```

AST · строки 44–51

```
45 Инициализирует — : owned_instance_(pointer ? nullptr : std::make_unique<Default>(std::move(arg1), std::move(args...))), pointer_(pointer ? pointer : owned_instance_.get())
50 Вызывает RTC_DCHECK(pointer_)
```

<a id="sym-2022640"></a>

## webrtc::AlwaysValidPointer::AlwaysValidPointer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 59 · function

```
webrtc::AlwaysValidPointer::AlwaysValidPointer(Interface * pointer,Func function)
```

AST · строки 59–63

```
60 Инициализирует — : owned_instance_(pointer ? nullptr : function()), pointer_(owned_instance_ ? owned_instance_.get() : pointer)
62 Вызывает RTC_DCHECK(pointer_)
```

<a id="sym-2022641"></a>

## webrtc::AlwaysValidPointer::AlwaysValidPointer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 69 · function

```
webrtc::AlwaysValidPointer::AlwaysValidPointer(std::unique_ptr<Interface> && instance,Interface * pointer)
```

AST · строки 69–76

```
70 Инициализирует — : owned_instance_( instance ? std::move(instance) : (pointer == nullptr ? std::make_unique<Default>() : nullptr)), pointer_(owned_instance_ ? owned_instance_.get() : pointer)
75 Вызывает RTC_DCHECK(pointer_)
```

<a id="sym-2022642"></a>

## webrtc::AlwaysValidPointer::AlwaysValidPointer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 83 · function

```
webrtc::AlwaysValidPointer::AlwaysValidPointer(std::unique_ptr<Interface> && instance,Interface * pointer,Args...args)
```

AST · строки 83–93

```
86 Инициализирует — : owned_instance_( instance ? std::move(instance) : (pointer == nullptr ? std::make_unique<Default>(std::move(args...)) : nullptr)), pointer_(owned_instance_ ? owned_instance_.get() : pointer)
92 Вызывает RTC_DCHECK(pointer_)
```

<a id="sym-2022643"></a>

## webrtc::AlwaysValidPointer::get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 95 · function

```
Interface * webrtc::AlwaysValidPointer::get()
```

AST · строки 95–95

```
95 Возвращает pointer_
```

<a id="sym-2022644"></a>

## webrtc::AlwaysValidPointer::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 96 · function

```
Interface * webrtc::AlwaysValidPointer::operator ->()
```

AST · строки 96–96

```
96 Возвращает pointer_
```

<a id="sym-2022645"></a>

## webrtc::AlwaysValidPointer::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 97 · function

```
Interface & webrtc::AlwaysValidPointer::operator *()
```

Границы Ctags · строки 97–97

```
97 Возвращает *pointer_
```

<a id="sym-2022646"></a>

## webrtc::AlwaysValidPointer::get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 99 · function

```
Interface * webrtc::AlwaysValidPointer::get() const
```

AST · строки 99–99

```
99 Возвращает pointer_
```

<a id="sym-2022647"></a>

## webrtc::AlwaysValidPointer::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 100 · function

```
Interface * webrtc::AlwaysValidPointer::operator ->() const
```

AST · строки 100–100

```
100 Возвращает pointer_
```

<a id="sym-2022648"></a>

## webrtc::AlwaysValidPointer::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 101 · function

```
Interface & webrtc::AlwaysValidPointer::operator *() const
```

Границы Ctags · строки 101–101

```
101 Возвращает *pointer_
```

<a id="sym-2022649"></a>

## webrtc::AlwaysValidPointerNoDefault::AlwaysValidPointerNoDefault

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 113 · function

```
webrtc::AlwaysValidPointerNoDefault::AlwaysValidPointerNoDefault(Interface * pointer)
```

AST · строки 113–115

```
113 Инициализирует — : pointer_(pointer)
114 Вызывает RTC_CHECK(pointer_)
```

<a id="sym-2022650"></a>

## webrtc::AlwaysValidPointerNoDefault::AlwaysValidPointerNoDefault

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 121 · function

```
webrtc::AlwaysValidPointerNoDefault::AlwaysValidPointerNoDefault(std::unique_ptr<Interface> instance,Interface * pointer=nullptr)
```

AST · строки 121–126

```
123 Инициализирует — : owned_instance_(std::move(instance)), pointer_(owned_instance_ ? owned_instance_.get() : pointer)
125 Вызывает RTC_CHECK(pointer_)
```

<a id="sym-2022651"></a>

## webrtc::AlwaysValidPointerNoDefault::get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 128 · function

```
Interface * webrtc::AlwaysValidPointerNoDefault::get()
```

AST · строки 128–128

```
128 Возвращает pointer_
```

<a id="sym-2022652"></a>

## webrtc::AlwaysValidPointerNoDefault::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 129 · function

```
Interface * webrtc::AlwaysValidPointerNoDefault::operator ->()
```

AST · строки 129–129

```
129 Возвращает pointer_
```

<a id="sym-2022653"></a>

## webrtc::AlwaysValidPointerNoDefault::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 130 · function

```
Interface & webrtc::AlwaysValidPointerNoDefault::operator *()
```

Границы Ctags · строки 130–130

```
130 Возвращает *pointer_
```

<a id="sym-2022654"></a>

## webrtc::AlwaysValidPointerNoDefault::get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 132 · function

```
Interface * webrtc::AlwaysValidPointerNoDefault::get() const
```

AST · строки 132–132

```
132 Возвращает pointer_
```

<a id="sym-2022655"></a>

## webrtc::AlwaysValidPointerNoDefault::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 133 · function

```
Interface * webrtc::AlwaysValidPointerNoDefault::operator ->() const
```

AST · строки 133–133

```
133 Возвращает pointer_
```

<a id="sym-2022656"></a>

## webrtc::AlwaysValidPointerNoDefault::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 134 · function

```
Interface & webrtc::AlwaysValidPointerNoDefault::operator *() const
```

Границы Ctags · строки 134–134

```
134 Возвращает *pointer_
```

<a id="sym-2022657"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 142 · function

```
bool webrtc::operator ==(const AlwaysValidPointer<T,U> & a,const AlwaysValidPointer<V,W> & b)
```

AST · строки 142–145

```
144 Возвращает a.get() == b.get()
```

<a id="sym-2022658"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 148 · function

```
bool webrtc::operator !=(const AlwaysValidPointer<T,U> & a,const AlwaysValidPointer<V,W> & b)
```

AST · строки 148–151

```
150 Возвращает !(a == b)
```

<a id="sym-2022659"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 154 · function

```
bool webrtc::operator ==(const AlwaysValidPointer<T,U> & a,std::nullptr_t)
```

AST · строки 154–156

```
155 Возвращает a.get() == nullptr
```

<a id="sym-2022660"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 159 · function

```
bool webrtc::operator !=(const AlwaysValidPointer<T,U> & a,std::nullptr_t)
```

AST · строки 159–161

```
160 Возвращает !(a == nullptr)
```

<a id="sym-2022661"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 164 · function

```
bool webrtc::operator ==(std::nullptr_t,const AlwaysValidPointer<T,U> & a)
```

AST · строки 164–166

```
165 Возвращает a.get() == nullptr
```

<a id="sym-2022662"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 169 · function

```
bool webrtc::operator !=(std::nullptr_t,const AlwaysValidPointer<T,U> & a)
```

AST · строки 169–171

```
170 Возвращает !(a == nullptr)
```

<a id="sym-2022663"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 174 · function

```
bool webrtc::operator ==(const AlwaysValidPointerNoDefault<T> & a,const AlwaysValidPointerNoDefault<U> & b)
```

AST · строки 174–177

```
176 Возвращает a.get() == b.get()
```

<a id="sym-2022664"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 180 · function

```
bool webrtc::operator !=(const AlwaysValidPointerNoDefault<T> & a,const AlwaysValidPointerNoDefault<U> & b)
```

AST · строки 180–183

```
182 Возвращает !(a == b)
```

<a id="sym-2022665"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 186 · function

```
bool webrtc::operator ==(const AlwaysValidPointerNoDefault<T> & a,std::nullptr_t)
```

AST · строки 186–188

```
187 Возвращает a.get() == nullptr
```

<a id="sym-2022666"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 191 · function

```
bool webrtc::operator !=(const AlwaysValidPointerNoDefault<T> & a,std::nullptr_t)
```

AST · строки 191–193

```
192 Возвращает !(a == nullptr)
```

<a id="sym-2022667"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 196 · function

```
bool webrtc::operator ==(std::nullptr_t,const AlwaysValidPointerNoDefault<T> & a)
```

AST · строки 196–198

```
197 Возвращает a.get() == nullptr
```

<a id="sym-2022668"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 201 · function

```
bool webrtc::operator !=(std::nullptr_t,const AlwaysValidPointerNoDefault<T> & a)
```

AST · строки 201–203

```
202 Возвращает !(a == nullptr)
```

<a id="sym-2022669"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 207 · function

```
bool webrtc::operator ==(const AlwaysValidPointer<T,U> & a,const V * b)
```

AST · строки 207–209

```
208 Возвращает a.get() == b
```

<a id="sym-2022670"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 212 · function

```
bool webrtc::operator !=(const AlwaysValidPointer<T,U> & a,const V * b)
```

AST · строки 212–214

```
213 Возвращает !(a == b)
```

<a id="sym-2022671"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 217 · function

```
bool webrtc::operator ==(const T * a,const AlwaysValidPointer<U,V> & b)
```

AST · строки 217–219

```
218 Возвращает a == b.get()
```

<a id="sym-2022672"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 222 · function

```
bool webrtc::operator !=(const T * a,const AlwaysValidPointer<U,V> & b)
```

AST · строки 222–224

```
223 Возвращает !(a == b)
```

<a id="sym-2022673"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 227 · function

```
bool webrtc::operator ==(const AlwaysValidPointerNoDefault<T> & a,const U * b)
```

AST · строки 227–229

```
228 Возвращает a.get() == b
```

<a id="sym-2022674"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 232 · function

```
bool webrtc::operator !=(const AlwaysValidPointerNoDefault<T> & a,const U * b)
```

AST · строки 232–234

```
233 Возвращает !(a == b)
```

<a id="sym-2022675"></a>

## webrtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 237 · function

```
bool webrtc::operator ==(const T * a,const AlwaysValidPointerNoDefault<U> & b)
```

AST · строки 237–239

```
238 Возвращает a == b.get()
```

<a id="sym-2022676"></a>

## webrtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/always_valid_pointer.h, строка 242 · function

```
bool webrtc::operator !=(const T * a,const AlwaysValidPointerNoDefault<U> & b)
```

AST · строки 242–244

```
243 Возвращает !(a == b)
```

<a id="sym-2022677"></a>

## rtc::FifoBuffer::FifoBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 27 · prototype

```
rtc::FifoBuffer::FifoBuffer(size_t length)
```

Комментарий исходника

```
Creates a FIFO buffer with the specified capacity.
```

<a id="sym-2022678"></a>

## rtc::FifoBuffer::FifoBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 29 · prototype

```
rtc::FifoBuffer::FifoBuffer(size_t length,Thread * owner)
```

Комментарий исходника

```
Creates a FIFO buffer with the specified capacity and owner
```

<a id="sym-2022679"></a>

## rtc::FifoBuffer::FifoBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 32 · prototype

```
rtc::FifoBuffer::FifoBuffer(const FifoBuffer &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022680"></a>

## rtc::FifoBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 33 · prototype

```
FifoBuffer & rtc::FifoBuffer::operator =(const FifoBuffer &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022681"></a>

## rtc::FifoBuffer::GetBuffered

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 36 · prototype

```
bool rtc::FifoBuffer::GetBuffered(size_t * data_len) const
```

Комментарий исходника

```
Gets the amount of data currently readable from the buffer.
```

<a id="sym-2022682"></a>

## rtc::FifoBuffer::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 39 · prototype

```
StreamState rtc::FifoBuffer::GetState() const
```

Комментарий исходника

```
StreamInterface methods
```

<a id="sym-2022683"></a>

## rtc::FifoBuffer::Read

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 40 · prototype

```
StreamResult rtc::FifoBuffer::Read(void * buffer,size_t bytes,size_t * bytes_read,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022684"></a>

## rtc::FifoBuffer::Write

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 44 · prototype

```
StreamResult rtc::FifoBuffer::Write(const void * buffer,size_t bytes,size_t * bytes_written,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022685"></a>

## rtc::FifoBuffer::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 48 · prototype

```
void rtc::FifoBuffer::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022686"></a>

## rtc::FifoBuffer::SetPosition

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 53 · prototype

```
bool rtc::FifoBuffer::SetPosition(size_t position)
```

Комментарий исходника

```
Seek to a byte offset from the beginning of the stream.  Returns false if
the stream does not support seeking, or cannot seek to the specified
position.
```

<a id="sym-2022687"></a>

## rtc::FifoBuffer::GetPosition

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 57 · prototype

```
bool rtc::FifoBuffer::GetPosition(size_t * position) const
```

Комментарий исходника

```
Get the byte offset of the current position from the start of the stream.
Returns false if the position is not known.
```

<a id="sym-2022688"></a>

## rtc::FifoBuffer::Rewind

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 60 · function

```
bool rtc::FifoBuffer::Rewind()
```

Возвращает результат SetPosition с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает SetPosition(0)
```

<a id="sym-2022689"></a>

## rtc::FifoBuffer::GetReadData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 69 · prototype

```
const void * rtc::FifoBuffer::GetReadData(size_t * data_len)
```

Комментарий исходника

```
GetReadData returns a pointer to a buffer which is owned by the stream.
The buffer contains data_len bytes.  null is returned if no data is
available, or if the method fails.  If the caller processes the data, it
must call ConsumeReadData with the number of processed bytes.  GetReadData
does not require a matching call to ConsumeReadData if the data is not
processed.  Read and ConsumeReadData invalidate the buffer returned by
GetReadData.
```

<a id="sym-2022690"></a>

## rtc::FifoBuffer::ConsumeReadData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 70 · prototype

```
void rtc::FifoBuffer::ConsumeReadData(size_t used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022691"></a>

## rtc::FifoBuffer::GetWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 78 · prototype

```
void * rtc::FifoBuffer::GetWriteBuffer(size_t * buf_len)
```

Комментарий исходника

```
GetWriteBuffer returns a pointer to a buffer which is owned by the stream.
The buffer has a capacity of buf_len bytes.  null is returned if there is
no buffer available, or if the method fails.  The call may write data to
the buffer, and then call ConsumeWriteBuffer with the number of bytes
written.  GetWriteBuffer does not require a matching call to
ConsumeWriteData if no data is written.  Write and
ConsumeWriteData invalidate the buffer returned by GetWriteBuffer.
```

<a id="sym-2022692"></a>

## rtc::FifoBuffer::ConsumeWriteBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 79 · prototype

```
void rtc::FifoBuffer::ConsumeWriteBuffer(size_t used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022693"></a>

## rtc::FifoBuffer::PostEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 82 · function

```
void rtc::FifoBuffer::PostEvent(int events,int err)
```

AST · строки 82–86

```
83 Вызывает owner_->PostTask(webrtc::SafeTask( task_safety_.flag(), [this, events, err]() { SignalEvent(this, events, err); }))
```

<a id="sym-2022694"></a>

## rtc::FifoBuffer::PostEvent::__anon073b27f20102

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 85 · function

```
rtc::FifoBuffer::PostEvent::__anon073b27f20102()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this, events, err]
85 Вызывает SignalEvent(this, events, err)
```

<a id="sym-2022695"></a>

## rtc::FifoBuffer::ReadLocked

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 90 · prototype

```
StreamResult rtc::FifoBuffer::ReadLocked(void * buffer,size_t bytes,size_t * bytes_read)
```

Комментарий исходника

```
Helper method that implements Read. Caller must acquire a lock
when calling this method.
```

<a id="sym-2022696"></a>

## rtc::FifoBuffer::WriteLocked

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 95 · prototype

```
StreamResult rtc::FifoBuffer::WriteLocked(const void * buffer,size_t bytes,size_t * bytes_written)
```

Комментарий исходника

```
Helper method that implements Write. Caller must acquire a lock
when calling this method.
```

<a id="sym-2022697"></a>

## rtc::FifoBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 103 · prototype

```
StreamState state_ rtc::FifoBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
keeps the opened/closed state of the stream
```

<a id="sym-2022698"></a>

## rtc::FifoBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 105 · prototype

```
std::unique_ptr<char[]> buffer_ rtc::FifoBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
the allocated buffer
```

<a id="sym-2022699"></a>

## rtc::FifoBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 109 · prototype

```
size_t data_length_ rtc::FifoBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
amount of readable data in the buffer
```

<a id="sym-2022700"></a>

## rtc::FifoBuffer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory/fifo_buffer.h, строка 111 · prototype

```
size_t read_position_ rtc::FifoBuffer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
offset to the readable data
```

<a id="sym-2022701"></a>

## rtc::SetMemoryAllocationFunctions

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_functionhooks.h, строка 24 · prototype

```
void rtc::SetMemoryAllocationFunctions(const MemoryHookFunctions & MemHookFunctions)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022702"></a>

## rtc::MemoryStream::MemoryStream

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 24 · prototype

```
rtc::MemoryStream::MemoryStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022703"></a>

## rtc::MemoryStream::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 27 · prototype

```
StreamState rtc::MemoryStream::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022704"></a>

## rtc::MemoryStream::Read

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 28 · prototype

```
StreamResult rtc::MemoryStream::Read(void * buffer,size_t bytes,size_t * bytes_read,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022705"></a>

## rtc::MemoryStream::Write

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 32 · prototype

```
StreamResult rtc::MemoryStream::Write(const void * buffer,size_t bytes,size_t * bytes_written,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022706"></a>

## rtc::MemoryStream::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 36 · prototype

```
void rtc::MemoryStream::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022707"></a>

## rtc::MemoryStream::GetSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 37 · prototype

```
bool rtc::MemoryStream::GetSize(size_t * size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022708"></a>

## rtc::MemoryStream::ReserveSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 38 · prototype

```
bool rtc::MemoryStream::ReserveSize(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022709"></a>

## rtc::MemoryStream::SetPosition

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 40 · prototype

```
bool rtc::MemoryStream::SetPosition(size_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022710"></a>

## rtc::MemoryStream::GetPosition

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 41 · prototype

```
bool rtc::MemoryStream::GetPosition(size_t * position) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022711"></a>

## rtc::MemoryStream::Rewind

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 42 · prototype

```
void rtc::MemoryStream::Rewind()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022712"></a>

## rtc::MemoryStream::GetBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 44 · function

```
char * rtc::MemoryStream::GetBuffer()
```

AST · строки 44–44

```
44 Возвращает buffer_
```

<a id="sym-2022713"></a>

## rtc::MemoryStream::GetBuffer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 45 · function

```
const char * rtc::MemoryStream::GetBuffer() const
```

AST · строки 45–45

```
45 Возвращает buffer_
```

<a id="sym-2022714"></a>

## rtc::MemoryStream::SetData

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 47 · prototype

```
void rtc::MemoryStream::SetData(const void * data,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022715"></a>

## rtc::MemoryStream::DoReserve

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_stream.h, строка 50 · prototype

```
StreamResult rtc::MemoryStream::DoReserve(size_t size,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022716"></a>

## rtc::GetProcessResidentSizeBytes

Source/ThirdParty/WebRTC/5414/Include/rtc_base/memory_usage.h, строка 20 · prototype

```
int64_t rtc::GetProcessResidentSizeBytes()
```

Комментарий исходника

```
Returns current memory used by the process in bytes (working set size on
Windows and resident set size on other platforms).
Returns -1 on failure.
```

<a id="sym-2022717"></a>

## rtc::MessageDigest::~MessageDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 34 · function

```
rtc::MessageDigest::~MessageDigest()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-2022718"></a>

## rtc::MessageDigest::Size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 36 · prototype

```
size_t rtc::MessageDigest::Size() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022719"></a>

## rtc::MessageDigest::Update

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 38 · prototype

```
void rtc::MessageDigest::Update(const void * buf,size_t len)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022720"></a>

## rtc::MessageDigest::Finish

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 41 · prototype

```
size_t rtc::MessageDigest::Finish(void * buf,size_t len)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022721"></a>

## rtc::MessageDigestFactory::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 47 · prototype

```
MessageDigest * rtc::MessageDigestFactory::Create(absl::string_view alg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022722"></a>

## rtc::IsFips180DigestAlgorithm

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 52 · prototype

```
bool rtc::IsFips180DigestAlgorithm(absl::string_view alg)
```

Комментарий исходника

```
A check that an algorithm is in a list of approved digest algorithms
from RFC 4572 (FIPS 180).
```

<a id="sym-2022723"></a>

## rtc::ComputeDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 60 · prototype

```
size_t rtc::ComputeDigest(MessageDigest * digest,const void * input,size_t in_len,void * output,size_t out_len)
```

Комментарий исходника

```
Computes the hash of `in_len` bytes of `input`, using the `digest` hash
implementation, and outputs the hash to the buffer `output`, which is
`out_len` bytes long. Returns the number of bytes written to `output` if
successful, or 0 if `out_len` was too small.
```

<a id="sym-2022724"></a>

## rtc::ComputeDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 68 · prototype

```
size_t rtc::ComputeDigest(absl::string_view alg,const void * input,size_t in_len,void * output,size_t out_len)
```

Комментарий исходника

```
Like the previous function, but creates a digest implementation based on
the desired digest name `alg`, e.g. DIGEST_SHA_1. Returns 0 if there is no
digest with the given name.
```

<a id="sym-2022725"></a>

## rtc::ComputeDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 75 · prototype

```
std::string rtc::ComputeDigest(MessageDigest * digest,absl::string_view input)
```

Комментарий исходника

```
Computes the hash of `input` using the `digest` hash implementation, and
returns it as a hex-encoded string.
```

<a id="sym-2022726"></a>

## rtc::ComputeDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 79 · prototype

```
std::string rtc::ComputeDigest(absl::string_view alg,absl::string_view input)
```

Комментарий исходника

```
Like the previous function, but creates a digest implementation based on
the desired digest name `alg`, e.g. DIGEST_SHA_1. Returns empty string if
there is no digest with the given name.
```

<a id="sym-2022727"></a>

## rtc::ComputeDigest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 81 · prototype

```
bool rtc::ComputeDigest(absl::string_view alg,absl::string_view input,std::string * output)
```

Комментарий исходника

```
Like the previous function, but returns an explicit result code.
```

<a id="sym-2022728"></a>

## rtc::MD5

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 86 · function

```
std::string rtc::MD5(absl::string_view input)
```

Возвращает результат ComputeDigest с аргументами DIGEST_MD5, input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает ComputeDigest(DIGEST_MD5, input)
```

<a id="sym-2022729"></a>

## rtc::ComputeHmac

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 97 · prototype

```
size_t rtc::ComputeHmac(MessageDigest * digest,const void * key,size_t key_len,const void * input,size_t in_len,void * output,size_t out_len)
```

Комментарий исходника

```
Computes the HMAC of `in_len` bytes of `input`, using the `digest` hash
implementation and `key_len` bytes of `key` to key the HMAC, and outputs
the HMAC to the buffer `output`, which is `out_len` bytes long. Returns the
number of bytes written to `output` if successful, or 0 if `out_len` was too
small.
```

<a id="sym-2022730"></a>

## rtc::ComputeHmac

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 107 · prototype

```
size_t rtc::ComputeHmac(absl::string_view alg,const void * key,size_t key_len,const void * input,size_t in_len,void * output,size_t out_len)
```

Комментарий исходника

```
Like the previous function, but creates a digest implementation based on
the desired digest name `alg`, e.g. DIGEST_SHA_1. Returns 0 if there is no
digest with the given name.
```

<a id="sym-2022731"></a>

## rtc::ComputeHmac

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 116 · prototype

```
std::string rtc::ComputeHmac(MessageDigest * digest,absl::string_view key,absl::string_view input)
```

Комментарий исходника

```
Computes the HMAC of `input` using the `digest` hash implementation and `key`
to key the HMAC, and returns it as a hex-encoded string.
```

<a id="sym-2022732"></a>

## rtc::ComputeHmac

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 122 · prototype

```
std::string rtc::ComputeHmac(absl::string_view alg,absl::string_view key,absl::string_view input)
```

Комментарий исходника

```
Like the previous function, but creates a digest implementation based on
the desired digest name `alg`, e.g. DIGEST_SHA_1. Returns empty string if
there is no digest with the given name.
```

<a id="sym-2022733"></a>

## rtc::ComputeHmac

Source/ThirdParty/WebRTC/5414/Include/rtc_base/message_digest.h, строка 126 · prototype

```
bool rtc::ComputeHmac(absl::string_view alg,absl::string_view key,absl::string_view input,std::string * output)
```

Комментарий исходника

```
Like the previous function, but returns an explicit result code.
```

<a id="sym-2022734"></a>

## rtc::RouteCmp::RouteCmp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 31 · prototype

```
rtc::RouteCmp::RouteCmp(NAT * nat)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022735"></a>

## rtc::RouteCmp::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 32 · prototype

```
size_t rtc::RouteCmp::operator ()(const SocketAddressPair & r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022736"></a>

## rtc::RouteCmp::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 33 · prototype

```
bool rtc::RouteCmp::operator ()(const SocketAddressPair & r1,const SocketAddressPair & r2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022737"></a>

## rtc::AddrCmp::AddrCmp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 41 · prototype

```
rtc::AddrCmp::AddrCmp(NAT * nat)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022738"></a>

## rtc::AddrCmp::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 42 · prototype

```
size_t rtc::AddrCmp::operator ()(const SocketAddress & r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022739"></a>

## rtc::AddrCmp::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 43 · prototype

```
bool rtc::AddrCmp::operator ()(const SocketAddress & r1,const SocketAddress & r2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022740"></a>

## rtc::NATServer::NATServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 63 · prototype

```
rtc::NATServer::NATServer(NATType type,SocketFactory * internal,const SocketAddress & internal_udp_addr,const SocketAddress & internal_tcp_addr,SocketFactory * external,const SocketAddress & external_ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022741"></a>

## rtc::NATServer::NATServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 71 · prototype

```
rtc::NATServer::NATServer(const NATServer &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022742"></a>

## rtc::NATServer::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 72 · prototype

```
NATServer & rtc::NATServer::operator =(const NATServer &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022743"></a>

## rtc::NATServer::internal_udp_address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 74 · function

```
SocketAddress rtc::NATServer::internal_udp_address() const
```

Возвращает результат udp_server_socket_->GetLocalAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает udp_server_socket_->GetLocalAddress()
```

<a id="sym-2022744"></a>

## rtc::NATServer::internal_tcp_address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 78 · function

```
SocketAddress rtc::NATServer::internal_tcp_address() const
```

Возвращает результат tcp_proxy_server_->GetServerAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает tcp_proxy_server_->GetServerAddress()
```

<a id="sym-2022745"></a>

## rtc::NATServer::OnInternalUDPPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 83 · prototype

```
void rtc::NATServer::OnInternalUDPPacket(AsyncPacketSocket * socket,const char * buf,size_t size,const SocketAddress & addr,const int64_t & packet_time_us)
```

Комментарий исходника

```
Packets received on one of the networks.
```

<a id="sym-2022746"></a>

## rtc::NATServer::OnExternalUDPPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 88 · prototype

```
void rtc::NATServer::OnExternalUDPPacket(AsyncPacketSocket * socket,const char * buf,size_t size,const SocketAddress & remote_addr,const int64_t & packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022747"></a>

## rtc::NATServer::TransEntry::TransEntry

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 99 · prototype

```
rtc::NATServer::TransEntry::TransEntry(const SocketAddressPair & r,AsyncUDPSocket * s,NAT * nat)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022748"></a>

## rtc::NATServer::TransEntry::~TransEntry

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 100 · prototype

```
rtc::NATServer::TransEntry::~TransEntry()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022749"></a>

## rtc::NATServer::TransEntry::AllowlistInsert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 102 · prototype

```
void rtc::NATServer::TransEntry::AllowlistInsert(const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022750"></a>

## rtc::NATServer::TransEntry::AllowlistContains

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 103 · prototype

```
bool rtc::NATServer::TransEntry::AllowlistContains(const SocketAddress & ext_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022751"></a>

## rtc::NATServer::Translate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 115 · prototype

```
void rtc::NATServer::Translate(const SocketAddressPair & route)
```

Комментарий исходника

```
Creates a new entry that translates the given route.
```

<a id="sym-2022752"></a>

## rtc::NATServer::ShouldFilterOut

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_server.h, строка 118 · prototype

```
bool rtc::NATServer::ShouldFilterOut(TransEntry * entry,const SocketAddress & ext_addr)
```

Комментарий исходника

```
Determines whether the NAT would filter out a packet from this address.
```

<a id="sym-2022753"></a>

## rtc::NATInternalSocketFactory::~NATInternalSocketFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 36 · function

```
rtc::NATInternalSocketFactory::~NATInternalSocketFactory()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-2022754"></a>

## rtc::NATInternalSocketFactory::CreateInternalSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 37 · prototype

```
Socket * rtc::NATInternalSocketFactory::CreateInternalSocket(int family,int type,const SocketAddress & local_addr,SocketAddress * nat_addr)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022755"></a>

## rtc::NATSocketFactory::NATSocketFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 48 · prototype

```
rtc::NATSocketFactory::NATSocketFactory(SocketFactory * factory,const SocketAddress & nat_udp_addr,const SocketAddress & nat_tcp_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022756"></a>

## rtc::NATSocketFactory::NATSocketFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 52 · prototype

```
rtc::NATSocketFactory::NATSocketFactory(const NATSocketFactory &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022757"></a>

## rtc::NATSocketFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 53 · prototype

```
NATSocketFactory & rtc::NATSocketFactory::operator =(const NATSocketFactory &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022758"></a>

## rtc::NATSocketFactory::CreateSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 56 · prototype

```
Socket * rtc::NATSocketFactory::CreateSocket(int family,int type)
```

Комментарий исходника

```
SocketFactory implementation
```

<a id="sym-2022759"></a>

## rtc::NATSocketFactory::CreateInternalSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 59 · prototype

```
Socket * rtc::NATSocketFactory::CreateInternalSocket(int family,int type,const SocketAddress & local_addr,SocketAddress * nat_addr)
```

Комментарий исходника

```
NATInternalSocketFactory implementation
```

<a id="sym-2022760"></a>

## rtc::NATSocketServer::TranslatorMap::~TranslatorMap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 92 · prototype

```
rtc::NATSocketServer::TranslatorMap::~TranslatorMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022761"></a>

## rtc::NATSocketServer::TranslatorMap::Get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 93 · prototype

```
Translator * rtc::NATSocketServer::TranslatorMap::Get(const SocketAddress & ext_ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022762"></a>

## rtc::NATSocketServer::TranslatorMap::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 94 · prototype

```
Translator * rtc::NATSocketServer::TranslatorMap::Add(const SocketAddress & ext_ip,Translator *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022763"></a>

## rtc::NATSocketServer::TranslatorMap::Remove

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 95 · prototype

```
void rtc::NATSocketServer::TranslatorMap::Remove(const SocketAddress & ext_ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022764"></a>

## rtc::NATSocketServer::TranslatorMap::FindClient

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 96 · prototype

```
Translator * rtc::NATSocketServer::TranslatorMap::FindClient(const SocketAddress & int_ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022765"></a>

## rtc::NATSocketServer::Translator::Translator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 102 · prototype

```
rtc::NATSocketServer::Translator::Translator(NATSocketServer * server,NATType type,const SocketAddress & int_addr,SocketFactory * ext_factory,const SocketAddress & ext_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022766"></a>

## rtc::NATSocketServer::Translator::~Translator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 107 · prototype

```
rtc::NATSocketServer::Translator::~Translator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022767"></a>

## rtc::NATSocketServer::Translator::internal_factory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 109 · function

```
SocketFactory * rtc::NATSocketServer::Translator::internal_factory()
```

Возвращает результат internal_server_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает internal_server_.get()
```

<a id="sym-2022768"></a>

## rtc::NATSocketServer::Translator::internal_udp_address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 110 · function

```
SocketAddress rtc::NATSocketServer::Translator::internal_udp_address() const
```

Возвращает результат nat_server_->internal_udp_address без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–112

```
111 Возвращает nat_server_->internal_udp_address()
```

<a id="sym-2022769"></a>

## rtc::NATSocketServer::Translator::internal_tcp_address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 113 · function

```
SocketAddress rtc::NATSocketServer::Translator::internal_tcp_address() const
```

Возвращает результат SocketAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает SocketAddress()
```

<a id="sym-2022770"></a>

## rtc::NATSocketServer::Translator::GetTranslator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 117 · prototype

```
Translator * rtc::NATSocketServer::Translator::GetTranslator(const SocketAddress & ext_ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022771"></a>

## rtc::NATSocketServer::Translator::AddTranslator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 118 · prototype

```
Translator * rtc::NATSocketServer::Translator::AddTranslator(const SocketAddress & ext_ip,const SocketAddress & int_ip,NATType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022772"></a>

## rtc::NATSocketServer::Translator::RemoveTranslator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 121 · prototype

```
void rtc::NATSocketServer::Translator::RemoveTranslator(const SocketAddress & ext_ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022773"></a>

## rtc::NATSocketServer::Translator::AddClient

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 123 · prototype

```
bool rtc::NATSocketServer::Translator::AddClient(const SocketAddress & int_ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022774"></a>

## rtc::NATSocketServer::Translator::RemoveClient

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 124 · prototype

```
void rtc::NATSocketServer::Translator::RemoveClient(const SocketAddress & int_ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022775"></a>

## rtc::NATSocketServer::Translator::FindClient

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 127 · prototype

```
Translator * rtc::NATSocketServer::Translator::FindClient(const SocketAddress & int_ip)
```

Комментарий исходника

```
Looks for the specified client in this or a child NAT.
```

<a id="sym-2022776"></a>

## rtc::NATSocketServer::NATSocketServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 137 · prototype

```
rtc::NATSocketServer::NATSocketServer(SocketServer * ss)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022777"></a>

## rtc::NATSocketServer::NATSocketServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 139 · prototype

```
rtc::NATSocketServer::NATSocketServer(const NATSocketServer &)
```

Явное объявление · строки 139–139

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022778"></a>

## rtc::NATSocketServer::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 140 · prototype

```
NATSocketServer & rtc::NATSocketServer::operator =(const NATSocketServer &)
```

Явное объявление · строки 140–140

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022779"></a>

## rtc::NATSocketServer::socketserver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 142 · function

```
SocketServer * rtc::NATSocketServer::socketserver()
```

AST · строки 142–142

```
142 Возвращает server_
```

<a id="sym-2022780"></a>

## rtc::NATSocketServer::queue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 143 · function

```
Thread * rtc::NATSocketServer::queue()
```

AST · строки 143–143

```
143 Возвращает msg_queue_
```

<a id="sym-2022781"></a>

## rtc::NATSocketServer::GetTranslator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 145 · prototype

```
Translator * rtc::NATSocketServer::GetTranslator(const SocketAddress & ext_ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022782"></a>

## rtc::NATSocketServer::AddTranslator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 146 · prototype

```
Translator * rtc::NATSocketServer::AddTranslator(const SocketAddress & ext_ip,const SocketAddress & int_ip,NATType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022783"></a>

## rtc::NATSocketServer::RemoveTranslator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 149 · prototype

```
void rtc::NATSocketServer::RemoveTranslator(const SocketAddress & ext_ip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022784"></a>

## rtc::NATSocketServer::CreateSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 152 · prototype

```
Socket * rtc::NATSocketServer::CreateSocket(int family,int type)
```

Комментарий исходника

```
SocketServer implementation
```

<a id="sym-2022785"></a>

## rtc::NATSocketServer::SetMessageQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 154 · prototype

```
void rtc::NATSocketServer::SetMessageQueue(Thread * queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022786"></a>

## rtc::NATSocketServer::Wait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 155 · prototype

```
bool rtc::NATSocketServer::Wait(webrtc::TimeDelta max_wait_duration,bool process_io)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022787"></a>

## rtc::NATSocketServer::WakeUp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 156 · prototype

```
void rtc::NATSocketServer::WakeUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022788"></a>

## rtc::NATSocketServer::CreateInternalSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 159 · prototype

```
Socket * rtc::NATSocketServer::CreateInternalSocket(int family,int type,const SocketAddress & local_addr,SocketAddress * nat_addr)
```

Комментарий исходника

```
NATInternalSocketFactory implementation
```

<a id="sym-2022789"></a>

## rtc::PackAddressForNAT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 171 · prototype

```
size_t rtc::PackAddressForNAT(char * buf,size_t buf_size,const SocketAddress & remote_addr)
```

Комментарий исходника

```
Free-standing NAT helper functions.
```

<a id="sym-2022790"></a>

## rtc::UnpackAddressFromNAT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_socket_factory.h, строка 174 · prototype

```
size_t rtc::UnpackAddressFromNAT(const char * buf,size_t buf_size,SocketAddress * remote_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022791"></a>

## rtc::NAT::~NAT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_types.h, строка 27 · function

```
rtc::NAT::~NAT()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2022792"></a>

## rtc::NAT::IsSymmetric

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_types.h, строка 31 · prototype

```
bool rtc::NAT::IsSymmetric()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022793"></a>

## rtc::NAT::FiltersIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_types.h, строка 35 · prototype

```
bool rtc::NAT::FiltersIP()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022794"></a>

## rtc::NAT::FiltersPort

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_types.h, строка 39 · prototype

```
bool rtc::NAT::FiltersPort()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022795"></a>

## rtc::NAT::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/nat_types.h, строка 42 · prototype

```
NAT * rtc::NAT::Create(NATType type)
```

Комментарий исходника

```
Returns an implementation of the given type of NAT.
```

<a id="sym-2022796"></a>

## cricket::GetProtocolOverhead

Source/ThirdParty/WebRTC/5414/Include/rtc_base/net_helper.h, строка 30 · prototype

```
int cricket::GetProtocolOverhead(absl::string_view protocol)
```

Комментарий исходника

```
Get the transport layer overhead per packet based on the protocol.
```

<a id="sym-2022797"></a>

## rtc::inet_ntop

Source/ThirdParty/WebRTC/5414/Include/rtc_base/net_helpers.h, строка 28 · prototype

```
const char * rtc::inet_ntop(int af,const void * src,char * dst,socklen_t size)
```

Комментарий исходника

```
rtc namespaced wrappers for inet_ntop and inet_pton so we can avoid
the windows-native versions of these.
```

<a id="sym-2022798"></a>

## rtc::inet_pton

Source/ThirdParty/WebRTC/5414/Include/rtc_base/net_helpers.h, строка 29 · prototype

```
int rtc::inet_pton(int af,absl::string_view src,void * dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022799"></a>

## rtc::HasIPv4Enabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/net_helpers.h, строка 31 · prototype

```
bool rtc::HasIPv4Enabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022800"></a>

## rtc::HasIPv6Enabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/net_helpers.h, строка 32 · prototype

```
bool rtc::HasIPv6Enabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022801"></a>

## rtc::webrtc_network_internal::CompareNetworks

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 57 · prototype

```
bool rtc::webrtc_network_internal::CompareNetworks(const std::unique_ptr<Network> & a,const std::unique_ptr<Network> & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022802"></a>

## rtc::MakeNetworkKey

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 64 · prototype

```
std::string rtc::MakeNetworkKey(absl::string_view name,const IPAddress & prefix,int prefix_length)
```

Комментарий исходника

```
Makes a string key for this network. Used in the network manager's maps.
Network objects are keyed on interface name, network prefix and the
length of that prefix.
```

<a id="sym-2022803"></a>

## rtc::GetAdapterTypeFromName

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 71 · prototype

```
RTC_EXPORT AdapterType rtc::GetAdapterTypeFromName(absl::string_view network_name)
```

Комментарий исходника

```
Utility function that attempts to determine an adapter type by an interface
name (e.g., "wlan0"). Can be used by NetworkManager subclasses when other
mechanisms fail to determine the type.
```

<a id="sym-2022804"></a>

## rtc::DefaultLocalAddressProvider::~DefaultLocalAddressProvider

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 75 · prototype

```
rtc::DefaultLocalAddressProvider::~DefaultLocalAddressProvider()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022805"></a>

## rtc::DefaultLocalAddressProvider::GetDefaultLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 80 · prototype

```
bool rtc::DefaultLocalAddressProvider::GetDefaultLocalAddress(int family,IPAddress * ipaddr) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022806"></a>

## rtc::MdnsResponderProvider::~MdnsResponderProvider

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 85 · prototype

```
rtc::MdnsResponderProvider::~MdnsResponderProvider()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022807"></a>

## rtc::MdnsResponderProvider::GetMdnsResponder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 91 · prototype

```
webrtc::MdnsResponderInterface * rtc::MdnsResponderProvider::GetMdnsResponder() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022808"></a>

## rtc::NetworkMask::NetworkMask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 97 · function

```
rtc::NetworkMask::NetworkMask(const IPAddress & addr,int prefix_length)
```

AST · строки 97–98

```
98 Инициализирует — : address_(addr), prefix_length_(prefix_length)
98 Пустое тело функции.
```

<a id="sym-2022809"></a>

## rtc::NetworkMask::address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 100 · function

```
const IPAddress & rtc::NetworkMask::address() const
```

Границы Ctags · строки 100–100

```
100 Возвращает address_
```

<a id="sym-2022810"></a>

## rtc::NetworkMask::prefix_length

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 101 · function

```
int rtc::NetworkMask::prefix_length() const
```

AST · строки 101–101

```
101 Возвращает prefix_length_
```

<a id="sym-2022811"></a>

## rtc::NetworkMask::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 103 · function

```
bool rtc::NetworkMask::operator ==(const NetworkMask & o) const
```

AST · строки 103–105

```
104 Возвращает address_ == o.address_ && prefix_length_ == o.prefix_length_
```

<a id="sym-2022812"></a>

## rtc::NetworkManager::Initialize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 142 · function

```
void rtc::NetworkManager::Initialize()
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-2022813"></a>

## rtc::NetworkManager::StartUpdating

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 148 · prototype

```
void rtc::NetworkManager::StartUpdating()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022814"></a>

## rtc::NetworkManager::StopUpdating

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 149 · prototype

```
void rtc::NetworkManager::StopUpdating()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022815"></a>

## rtc::NetworkManager::GetNetworks

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 158 · prototype

```
std::vector<const Network * > rtc::NetworkManager::GetNetworks() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022816"></a>

## rtc::NetworkManager::enumeration_permission

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 161 · prototype

```
EnumerationPermission rtc::NetworkManager::enumeration_permission() const
```

Комментарий исходника

```
Returns the current permission state of GetNetworks().
```

<a id="sym-2022817"></a>

## rtc::NetworkManager::GetAnyAddressNetworks

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 170 · prototype

```
std::vector<const Network * > rtc::NetworkManager::GetAnyAddressNetworks()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022818"></a>

## rtc::NetworkManager::DumpNetworks

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 173 · function

```
void rtc::NetworkManager::DumpNetworks()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-2022819"></a>

## rtc::NetworkManager::GetDefaultLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 174 · prototype

```
bool rtc::NetworkManager::GetDefaultLocalAddress(int family,IPAddress * ipaddr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022820"></a>

## rtc::NetworkManager::Stats::Stats

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 179 · function

```
rtc::NetworkManager::Stats::Stats()
```

AST · строки 179–182

```
180 Записывает в ipv4_network_count значение 0
181 Записывает в ipv6_network_count значение 0
```

<a id="sym-2022821"></a>

## rtc::NetworkManager::GetMdnsResponder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 186 · prototype

```
webrtc::MdnsResponderInterface * rtc::NetworkManager::GetMdnsResponder() const
```

Комментарий исходника

```
MdnsResponderProvider interface.
```

<a id="sym-2022822"></a>

## rtc::NetworkManager::set_vpn_list

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 188 · function

```
void rtc::NetworkManager::set_vpn_list(const std::vector<NetworkMask> & vpn)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-2022823"></a>

## rtc::NetworkManagerBase::NetworkManagerBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 194 · prototype

```
rtc::NetworkManagerBase::NetworkManagerBase(const webrtc::FieldTrialsView * field_trials=nullptr)
```

Вхождение вызова · строки 194–194

```
194 В теле другой функции вызывается NetworkManagerBase(const webrtc::FieldTrialsView* field_trials = nullptr). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2022824"></a>

## rtc::NetworkManagerBase::GetNetworks

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 196 · prototype

```
std::vector<const Network * > rtc::NetworkManagerBase::GetNetworks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022825"></a>

## rtc::NetworkManagerBase::GetAnyAddressNetworks

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 197 · prototype

```
std::vector<const Network * > rtc::NetworkManagerBase::GetAnyAddressNetworks()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022826"></a>

## rtc::NetworkManagerBase::enumeration_permission

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 199 · prototype

```
EnumerationPermission rtc::NetworkManagerBase::enumeration_permission() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022827"></a>

## rtc::NetworkManagerBase::GetDefaultLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 201 · prototype

```
bool rtc::NetworkManagerBase::GetDefaultLocalAddress(int family,IPAddress * ipaddr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022828"></a>

## rtc::NetworkManagerBase::IsVpnMacAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 205 · prototype

```
bool rtc::NetworkManagerBase::IsVpnMacAddress(rtc::ArrayView<const uint8_t> address)
```

Комментарий исходника

```
Check if MAC address in |bytes| is one of the pre-defined
MAC addresses for know VPNs.
```

<a id="sym-2022829"></a>

## rtc::NetworkManagerBase::MergeNetworkList

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 213 · prototype

```
void rtc::NetworkManagerBase::MergeNetworkList(std::vector<std::unique_ptr<Network>> list,bool * changed)
```

Комментарий исходника

```
Updates `networks_` with the networks listed in `list`. If
`networks_map_` already has a Network object for a network listed
in the `list` then it is reused. Accept ownership of the Network
objects in the `list`. `changed` will be set to true if there is
any change in the network list.
```

<a id="sym-2022830"></a>

## rtc::NetworkManagerBase::MergeNetworkList

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 217 · prototype

```
void rtc::NetworkManagerBase::MergeNetworkList(std::vector<std::unique_ptr<Network>> list,bool * changed,NetworkManager::Stats * stats)
```

Комментарий исходника

```
`stats` will be populated even if |*changed| is false.
```

<a id="sym-2022831"></a>

## rtc::NetworkManagerBase::set_enumeration_permission

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 221 · function

```
void rtc::NetworkManagerBase::set_enumeration_permission(EnumerationPermission state)
```

Выполняет присваивание enumeration_permission_ из state. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–223

```
222 Записывает в enumeration_permission_ значение state
```

<a id="sym-2022832"></a>

## rtc::NetworkManagerBase::set_default_local_addresses

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 225 · prototype

```
void rtc::NetworkManagerBase::set_default_local_addresses(const IPAddress & ipv4,const IPAddress & ipv6)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022833"></a>

## rtc::NetworkManagerBase::GetNetworkFromAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 228 · prototype

```
Network * rtc::NetworkManagerBase::GetNetworkFromAddress(const rtc::IPAddress & ip) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022834"></a>

## rtc::NetworkManagerBase::GetNetworksInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 232 · function

```
const std::vector<Network * > & rtc::NetworkManagerBase::GetNetworksInternal() const
```

Границы Ctags · строки 232–232

```
232 Возвращает networks_
```

<a id="sym-2022835"></a>

## rtc::BasicNetworkManager::BasicNetworkManager

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 266 · function

```
rtc::BasicNetworkManager::BasicNetworkManager(SocketFactory * socket_factory,const webrtc::FieldTrialsView * field_trials=nullptr)
```

AST · строки 266–270

```
268 Инициализирует — : BasicNetworkManager(/* network_monitor_factory= */ nullptr, socket_factory, field_trials)
270 Пустое тело функции.
```

<a id="sym-2022836"></a>

## rtc::BasicNetworkManager::BasicNetworkManager

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 272 · prototype

```
rtc::BasicNetworkManager::BasicNetworkManager(NetworkMonitorFactory * network_monitor_factory,SocketFactory * socket_factory,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022837"></a>

## rtc::BasicNetworkManager::StartUpdating

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 277 · prototype

```
void rtc::BasicNetworkManager::StartUpdating()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022838"></a>

## rtc::BasicNetworkManager::StopUpdating

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 278 · prototype

```
void rtc::BasicNetworkManager::StopUpdating()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022839"></a>

## rtc::BasicNetworkManager::DumpNetworks

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 280 · prototype

```
void rtc::BasicNetworkManager::DumpNetworks()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022840"></a>

## rtc::BasicNetworkManager::started

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 282 · function

```
bool rtc::BasicNetworkManager::started()
```

Результат определяет оператор > для левого операнда start_count_ и правого операнда 0.

AST · строки 282–282

```
282 Возвращает start_count_ > 0
```

<a id="sym-2022841"></a>

## rtc::BasicNetworkManager::set_network_ignore_list

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 287 · function

```
void rtc::BasicNetworkManager::set_network_ignore_list(const std::vector<std::string> & list)
```

AST · строки 287–290

```
288 Вызывает RTC_DCHECK(thread_ == nullptr)
289 Записывает в network_ignore_list_ значение list
```

<a id="sym-2022842"></a>

## rtc::BasicNetworkManager::set_vpn_list

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 293 · prototype

```
void rtc::BasicNetworkManager::set_vpn_list(const std::vector<NetworkMask> & vpn)
```

Комментарий исходника

```
Set a list of manually configured VPN's.
```

<a id="sym-2022843"></a>

## rtc::BasicNetworkManager::IsConfiguredVpn

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 296 · prototype

```
bool rtc::BasicNetworkManager::IsConfiguredVpn(IPAddress prefix,int prefix_length) const
```

Комментарий исходника

```
Check if |prefix| is configured as VPN.
```

<a id="sym-2022844"></a>

## rtc::BasicNetworkManager::BindSocketToNetwork

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 304 · prototype

```
NetworkBindingResult rtc::BasicNetworkManager::BindSocketToNetwork(int socket_fd,const IPAddress & address)
```

Комментарий исходника

```
Bind a socket to interface that ip address belong to.
Implementation look up interface name and calls
BindSocketToNetwork on NetworkMonitor.
The interface name is needed as e.g ipv4 over ipv6 addresses
are not exposed using Android functions, but it is possible
bind an ipv4 address to the interface.
```

<a id="sym-2022845"></a>

## rtc::BasicNetworkManager::ConvertIfAddrs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 310 · prototype

```
void rtc::BasicNetworkManager::ConvertIfAddrs(ifaddrs * interfaces,IfAddrsConverter * converter,bool include_ignored,std::vector<std::unique_ptr<Network>> * networks) const
```

Комментарий исходника

```
Separated from CreateNetworks for tests.
```

<a id="sym-2022846"></a>

## rtc::BasicNetworkManager::GetInterfaceInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 315 · prototype

```
NetworkMonitorInterface::InterfaceInfo rtc::BasicNetworkManager::GetInterfaceInfo(struct ifaddrs * cursor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022847"></a>

## rtc::BasicNetworkManager::CreateNetworks

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 320 · prototype

```
bool rtc::BasicNetworkManager::CreateNetworks(bool include_ignored,std::vector<std::unique_ptr<Network>> * networks) const
```

Комментарий исходника

```
Creates a network object for each network available on the machine.
```

<a id="sym-2022848"></a>

## rtc::BasicNetworkManager::IsIgnoredNetwork

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 326 · prototype

```
bool rtc::BasicNetworkManager::IsIgnoredNetwork(const Network & network) const
```

Комментарий исходника

```
Determines if a network should be ignored. This should only be determined
based on the network's property instead of any individual IP.
```

<a id="sym-2022849"></a>

## rtc::BasicNetworkManager::QueryDefaultLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 331 · prototype

```
IPAddress rtc::BasicNetworkManager::QueryDefaultLocalAddress(int family) const
```

Комментарий исходника

```
This function connects a UDP socket to a public address and returns the
local address associated it. Since it binds to the "any" address
internally, it returns the default local address on a multi-homed endpoint.
```

<a id="sym-2022850"></a>

## rtc::BasicNetworkManager::StartNetworkMonitor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 337 · prototype

```
void rtc::BasicNetworkManager::StartNetworkMonitor()
```

Комментарий исходника

```
Creates a network monitor and listens for network updates.
```

<a id="sym-2022851"></a>

## rtc::BasicNetworkManager::StopNetworkMonitor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 339 · prototype

```
void rtc::BasicNetworkManager::StopNetworkMonitor()
```

Комментарий исходника

```
Stops and removes the network monitor.
```

<a id="sym-2022852"></a>

## rtc::BasicNetworkManager::OnNetworksChanged

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 341 · prototype

```
void rtc::BasicNetworkManager::OnNetworksChanged()
```

Комментарий исходника

```
Called when it receives updates from the network monitor.
```

<a id="sym-2022853"></a>

## rtc::BasicNetworkManager::UpdateNetworksContinually

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 344 · prototype

```
void rtc::BasicNetworkManager::UpdateNetworksContinually()
```

Комментарий исходника

```
Updates the networks and reschedules the next update.
```

<a id="sym-2022854"></a>

## rtc::BasicNetworkManager::UpdateNetworksOnce

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 346 · prototype

```
void rtc::BasicNetworkManager::UpdateNetworksOnce()
```

Комментарий исходника

```
Only updates the networks; does not reschedule the next update.
```

<a id="sym-2022855"></a>

## rtc::BasicNetworkManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 359 · prototype

```
std::unique_ptr<NetworkMonitorInterface> network_monitor_ rtc::BasicNetworkManager::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2022856"></a>

## rtc::BasicNetworkManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 360 · prototype

```
bool allow_mac_based_ipv6_ rtc::BasicNetworkManager::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2022857"></a>

## rtc::BasicNetworkManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 361 · prototype

```
bool bind_using_ifname_ rtc::BasicNetworkManager::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2022858"></a>

## rtc::Network::Network

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 370 · function

```
rtc::Network::Network(absl::string_view name,absl::string_view description,const IPAddress & prefix,int prefix_length,const webrtc::FieldTrialsView * field_trials=nullptr)
```

AST · строки 370–380

```
375 Инициализирует — : Network(name, description, prefix, prefix_length, rtc::ADAPTER_TYPE_UNKNOWN, field_trials)
380 Пустое тело функции.
```

<a id="sym-2022859"></a>

## rtc::Network::Network

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 382 · prototype

```
rtc::Network::Network(absl::string_view name,absl::string_view description,const IPAddress & prefix,int prefix_length,AdapterType type,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022860"></a>

## rtc::Network::Network

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 389 · prototype

```
rtc::Network::Network(const Network &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022861"></a>

## rtc::Network::~Network

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 390 · prototype

```
rtc::Network::~Network()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022862"></a>

## rtc::Network::default_local_address_provider

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 400 · function

```
const DefaultLocalAddressProvider * rtc::Network::default_local_address_provider() const
```

AST · строки 400–402

```
401 Возвращает default_local_address_provider_
```

<a id="sym-2022863"></a>

## rtc::Network::set_default_local_address_provider

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 403 · function

```
void rtc::Network::set_default_local_address_provider(const DefaultLocalAddressProvider * provider)
```

Выполняет присваивание default_local_address_provider_ из provider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 403–406

```
405 Записывает в default_local_address_provider_ значение provider
```

<a id="sym-2022864"></a>

## rtc::Network::set_mdns_responder_provider

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 408 · function

```
void rtc::Network::set_mdns_responder_provider(const MdnsResponderProvider * provider)
```

Выполняет присваивание mdns_responder_provider_ из provider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 408–410

```
409 Записывает в mdns_responder_provider_ значение provider
```

<a id="sym-2022865"></a>

## rtc::Network::name

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 413 · function

```
const std::string & rtc::Network::name() const
```

Границы Ctags · строки 413–413

```
413 Возвращает name_
```

<a id="sym-2022866"></a>

## rtc::Network::description

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 417 · function

```
const std::string & rtc::Network::description() const
```

Границы Ctags · строки 417–417

```
417 Возвращает description_
```

<a id="sym-2022867"></a>

## rtc::Network::prefix

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 420 · function

```
const IPAddress & rtc::Network::prefix() const
```

Границы Ctags · строки 420–420

```
420 Возвращает prefix_
```

<a id="sym-2022868"></a>

## rtc::Network::prefix_length

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 422 · function

```
int rtc::Network::prefix_length() const
```

AST · строки 422–422

```
422 Возвращает prefix_length_
```

<a id="sym-2022869"></a>

## rtc::Network::family

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 425 · function

```
int rtc::Network::family() const
```

Возвращает результат prefix_.family без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–425

```
425 Возвращает prefix_.family()
```

<a id="sym-2022870"></a>

## rtc::Network::key

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 429 · function

```
std::string rtc::Network::key() const
```

AST · строки 429–429

```
429 Возвращает key_
```

<a id="sym-2022871"></a>

## rtc::Network::GetBestIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 451 · prototype

```
IPAddress rtc::Network::GetBestIP() const
```

Комментарий исходника

```
Note that when not specifying any flag, it's treated as case global
IPv6 address
```

<a id="sym-2022872"></a>

## rtc::Network::AddIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 454 · function

```
void rtc::Network::AddIP(const InterfaceAddress & ip)
```

Передаёт управление ips_.push_back с аргументами ip. Сам вызов записан как отдельная инструкция.

AST · строки 454–454

```
454 Вызывает ips_.push_back(ip)
```

<a id="sym-2022873"></a>

## rtc::Network::AddIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 455 · function

```
void rtc::Network::AddIP(const IPAddress & ip)
```

AST · строки 455–455

```
455 Вызывает ips_.push_back(rtc::InterfaceAddress(ip))
```

<a id="sym-2022874"></a>

## rtc::Network::SetIPs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 459 · prototype

```
bool rtc::Network::SetIPs(const std::vector<InterfaceAddress> & ips,bool already_changed)
```

Комментарий исходника

```
Sets the network's IP address list. Returns true if new IP addresses were
detected. Passing true to already_changed skips this check.
```

<a id="sym-2022875"></a>

## rtc::Network::GetIPs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 461 · function

```
const std::vector<InterfaceAddress> & rtc::Network::GetIPs() const
```

Границы Ctags · строки 461–461

```
461 Возвращает ips_
```

<a id="sym-2022876"></a>

## rtc::Network::ClearIPs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 463 · function

```
void rtc::Network::ClearIPs()
```

Передаёт управление ips_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 463–463

```
463 Вызывает ips_.clear()
```

<a id="sym-2022877"></a>

## rtc::Network::GetMdnsResponder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 468 · prototype

```
webrtc::MdnsResponderInterface * rtc::Network::GetMdnsResponder() const
```

Комментарий исходника

```
Returns the mDNS responder that can be used to obfuscate the local IP
addresses of host candidates by mDNS names in ICE gathering. After a
name-address mapping is created by the mDNS responder, queries for the
created name will be resolved by the responder.
```

<a id="sym-2022878"></a>

## rtc::Network::scope_id

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 472 · function

```
int rtc::Network::scope_id() const
```

AST · строки 472–472

```
472 Возвращает scope_id_
```

<a id="sym-2022879"></a>

## rtc::Network::set_scope_id

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 473 · function

```
void rtc::Network::set_scope_id(int id)
```

Выполняет присваивание scope_id_ из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 473–473

```
473 Записывает в scope_id_ значение id
```

<a id="sym-2022880"></a>

## rtc::Network::ignored

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 477 · function

```
bool rtc::Network::ignored() const
```

AST · строки 477–477

```
477 Возвращает ignored_
```

<a id="sym-2022881"></a>

## rtc::Network::set_ignored

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 478 · function

```
void rtc::Network::set_ignored(bool ignored)
```

Выполняет присваивание ignored_ из ignored. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 478–478

```
478 Записывает в ignored_ значение ignored
```

<a id="sym-2022882"></a>

## rtc::Network::type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 480 · function

```
AdapterType rtc::Network::type() const
```

AST · строки 480–480

```
480 Возвращает type_
```

<a id="sym-2022883"></a>

## rtc::Network::underlying_type_for_vpn

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 487 · function

```
AdapterType rtc::Network::underlying_type_for_vpn() const
```

AST · строки 487–489

```
488 Возвращает underlying_type_for_vpn_
```

<a id="sym-2022884"></a>

## rtc::Network::set_type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 490 · function

```
void rtc::Network::set_type(AdapterType type)
```

AST · строки 490–499

```
491 Если (type_ == type)
492   Завершает вызов без значения
494 Записывает в type_ значение type
495 Если (type != ADAPTER_TYPE_VPN)
496   Записывает в underlying_type_for_vpn_ значение ADAPTER_TYPE_UNKNOWN
498 Вызывает SignalTypeChanged(this)
```

<a id="sym-2022885"></a>

## rtc::Network::set_underlying_type_for_vpn

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 501 · function

```
void rtc::Network::set_underlying_type_for_vpn(AdapterType type)
```

AST · строки 501–507

```
502 Если (underlying_type_for_vpn_ == type)
503   Завершает вызов без значения
505 Записывает в underlying_type_for_vpn_ значение type
506 Вызывает SignalTypeChanged(this)
```

<a id="sym-2022886"></a>

## rtc::Network::IsVpn

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 509 · function

```
bool rtc::Network::IsVpn() const
```

Результат определяет оператор == для левого операнда type_ и правого операнда ADAPTER_TYPE_VPN.

AST · строки 509–509

```
509 Возвращает type_ == ADAPTER_TYPE_VPN
```

<a id="sym-2022887"></a>

## rtc::Network::IsCellular

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 511 · function

```
bool rtc::Network::IsCellular() const
```

Возвращает результат IsCellular с аргументами type_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 511–511

```
511 Возвращает IsCellular(type_)
```

<a id="sym-2022888"></a>

## rtc::Network::IsCellular

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 513 · function

```
bool rtc::Network::IsCellular(AdapterType type)
```

AST · строки 513–524

```
514 Выбор ветви — switch (type)
515   Ветка ADAPTER_TYPE_CELLULAR
516   Ветка ADAPTER_TYPE_CELLULAR_2G
517   Ветка ADAPTER_TYPE_CELLULAR_3G
518   Ветка ADAPTER_TYPE_CELLULAR_4G
519   Ветка ADAPTER_TYPE_CELLULAR_5G
520     Возвращает true
521   Ветка default
522     Возвращает false
```

<a id="sym-2022889"></a>

## rtc::Network::GetCost

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 532 · prototype

```
rtc::Network::GetCost(const webrtc::FieldTrialsView * field_trials=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022890"></a>

## rtc::Network::GetCost

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 533 · prototype

```
uint16_t rtc::Network::GetCost(const webrtc::FieldTrialsView & field_trials) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022891"></a>

## rtc::Network::id

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 537 · function

```
uint16_t rtc::Network::id() const
```

AST · строки 537–537

```
537 Возвращает id_
```

<a id="sym-2022892"></a>

## rtc::Network::set_id

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 538 · function

```
void rtc::Network::set_id(uint16_t id)
```

Выполняет присваивание id_ из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 538–538

```
538 Записывает в id_ значение id
```

<a id="sym-2022893"></a>

## rtc::Network::preference

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 540 · function

```
int rtc::Network::preference() const
```

AST · строки 540–540

```
540 Возвращает preference_
```

<a id="sym-2022894"></a>

## rtc::Network::set_preference

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 541 · function

```
void rtc::Network::set_preference(int preference)
```

Выполняет присваивание preference_ из preference. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 541–541

```
541 Записывает в preference_ значение preference
```

<a id="sym-2022895"></a>

## rtc::Network::active

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 546 · function

```
bool rtc::Network::active() const
```

AST · строки 546–546

```
546 Возвращает active_
```

<a id="sym-2022896"></a>

## rtc::Network::set_active

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 547 · function

```
void rtc::Network::set_active(bool active)
```

AST · строки 547–551

```
548 Если (active_ != active)
549   Записывает в active_ значение active
```

<a id="sym-2022897"></a>

## rtc::Network::network_preference

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 555 · function

```
NetworkPreference rtc::Network::network_preference() const
```

AST · строки 555–555

```
555 Возвращает network_preference_
```

<a id="sym-2022898"></a>

## rtc::Network::set_network_preference

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 556 · function

```
void rtc::Network::set_network_preference(NetworkPreference val)
```

AST · строки 556–562

```
557 Если (network_preference_ == val)
558   Завершает вызов без значения
560 Записывает в network_preference_ значение val
561 Вызывает SignalNetworkPreferenceChanged(this)
```

<a id="sym-2022899"></a>

## rtc::Network::GuessAdapterFromNetworkCost

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 565 · prototype

```
std::pair<rtc::AdapterType,bool> rtc::Network::GuessAdapterFromNetworkCost(int network_cost)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022900"></a>

## rtc::Network::ToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network.h, строка 568 · prototype

```
std::string rtc::Network::ToString() const
```

Комментарий исходника

```
Debugging description of this network
```

<a id="sym-2022901"></a>

## rtc::PacketInfo::PacketInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network/sent_packet.h, строка 40 · prototype

```
rtc::PacketInfo::PacketInfo()
```

Вхождение вызова · строки 40–40

```
40 В теле другой функции вызывается PacketInfo(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2022902"></a>

## rtc::PacketInfo::PacketInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network/sent_packet.h, строка 41 · prototype

```
rtc::PacketInfo::PacketInfo(const PacketInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022903"></a>

## rtc::PacketInfo::~PacketInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network/sent_packet.h, строка 42 · prototype

```
rtc::PacketInfo::~PacketInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022904"></a>

## rtc::SentPacket::SentPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network/sent_packet.h, строка 56 · prototype

```
rtc::SentPacket::SentPacket()
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается SentPacket(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2022905"></a>

## rtc::SentPacket::SentPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network/sent_packet.h, строка 57 · prototype

```
rtc::SentPacket::SentPacket(int64_t packet_id,int64_t send_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022906"></a>

## rtc::SentPacket::SentPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network/sent_packet.h, строка 58 · prototype

```
rtc::SentPacket::SentPacket(int64_t packet_id,int64_t send_time_ms,const rtc::PacketInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022907"></a>

## rtc::AdapterTypeToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_constants.h, строка 58 · prototype

```
std::string rtc::AdapterTypeToString(AdapterType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022908"></a>

## rtc::NetworkPreferenceToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 40 · prototype

```
const char * rtc::NetworkPreferenceToString(NetworkPreference preference)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022909"></a>

## rtc::NetworkBinderInterface::BindSocketToNetwork

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 50 · prototype

```
NetworkBindingResult rtc::NetworkBinderInterface::BindSocketToNetwork(int socket_fd,const IPAddress & address)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022910"></a>

## rtc::NetworkBinderInterface::~NetworkBinderInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 53 · function

```
rtc::NetworkBinderInterface::~NetworkBinderInterface()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-2022911"></a>

## rtc::NetworkMonitorInterface::NetworkMonitorInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 98 · prototype

```
rtc::NetworkMonitorInterface::NetworkMonitorInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022912"></a>

## rtc::NetworkMonitorInterface::~NetworkMonitorInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 99 · prototype

```
rtc::NetworkMonitorInterface::~NetworkMonitorInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022913"></a>

## rtc::NetworkMonitorInterface::Start

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 101 · prototype

```
void rtc::NetworkMonitorInterface::Start()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022914"></a>

## rtc::NetworkMonitorInterface::Stop

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 102 · prototype

```
void rtc::NetworkMonitorInterface::Stop()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022915"></a>

## rtc::NetworkMonitorInterface::GetInterfaceInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 107 · prototype

```
InterfaceInfo rtc::NetworkMonitorInterface::GetInterfaceInfo(absl::string_view interface_name)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022916"></a>

## rtc::NetworkMonitorInterface::SupportsBindSocketToNetwork

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 111 · function

```
bool rtc::NetworkMonitorInterface::SupportsBindSocketToNetwork() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–111

```
111 Возвращает false
```

<a id="sym-2022917"></a>

## rtc::NetworkMonitorInterface::BindSocketToNetwork

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 115 · function

```
NetworkBindingResult rtc::NetworkMonitorInterface::BindSocketToNetwork(int socket_fd,const IPAddress & address,absl::string_view interface_name)
```

AST · строки 115–120

```
119 Возвращает NetworkBindingResult::NOT_IMPLEMENTED
```

<a id="sym-2022918"></a>

## rtc::NetworkMonitorInterface::SetNetworksChangedCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 122 · function

```
void rtc::NetworkMonitorInterface::SetNetworksChangedCallback(std::function<void ()> callback)
```

AST · строки 122–124

```
123 Записывает в networks_changed_callback_ значение std::move(callback)
```

<a id="sym-2022919"></a>

## rtc::NetworkMonitorInterface::InvokeNetworksChangedCallback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor.h, строка 127 · function

```
void rtc::NetworkMonitorInterface::InvokeNetworksChangedCallback()
```

AST · строки 127–131

```
128 Если (networks_changed_callback_)
129   Вызывает networks_changed_callback_()
```

<a id="sym-2022920"></a>

## rtc::NetworkMonitorFactory::CreateNetworkMonitor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor_factory.h, строка 31 · prototype

```
NetworkMonitorInterface * rtc::NetworkMonitorFactory::CreateNetworkMonitor(const webrtc::FieldTrialsView & field_trials)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2022921"></a>

## rtc::NetworkMonitorFactory::~NetworkMonitorFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor_factory.h, строка 34 · prototype

```
rtc::NetworkMonitorFactory::~NetworkMonitorFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022922"></a>

## rtc::NetworkMonitorFactory::NetworkMonitorFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_monitor_factory.h, строка 37 · prototype

```
rtc::NetworkMonitorFactory::NetworkMonitorFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022923"></a>

## rtc::RouteEndpoint::RouteEndpoint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 30 · function

```
rtc::RouteEndpoint::RouteEndpoint()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-2022924"></a>

## rtc::RouteEndpoint::RouteEndpoint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 31 · function

```
rtc::RouteEndpoint::RouteEndpoint(AdapterType adapter_type,uint16_t adapter_id,uint16_t network_id,bool uses_turn)
```

AST · строки 31–38

```
35 Инициализирует — : adapter_type_(adapter_type), adapter_id_(adapter_id), network_id_(network_id), uses_turn_(uses_turn)
38 Пустое тело функции.
```

<a id="sym-2022925"></a>

## rtc::RouteEndpoint::RouteEndpoint

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 40 · prototype

```
rtc::RouteEndpoint::RouteEndpoint(const RouteEndpoint &)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2022926"></a>

## rtc::RouteEndpoint::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 41 · prototype

```
RouteEndpoint & rtc::RouteEndpoint::operator =(const RouteEndpoint &)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2022927"></a>

## rtc::RouteEndpoint::CreateWithNetworkId

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 44 · function

```
RouteEndpoint rtc::RouteEndpoint::CreateWithNetworkId(uint16_t network_id)
```

Возвращает результат RouteEndpoint с аргументами ADAPTER_TYPE_UNKNOWN, /* adapter_id = */ 0, network_id, /* uses_turn = */ false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–48

```
45 Возвращает RouteEndpoint(ADAPTER_TYPE_UNKNOWN, /* adapter_id = */ 0, network_id, /* uses_turn = */ false)
```

<a id="sym-2022928"></a>

## rtc::RouteEndpoint::CreateWithTurn

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 49 · function

```
RouteEndpoint rtc::RouteEndpoint::CreateWithTurn(bool uses_turn) const
```

Возвращает результат RouteEndpoint с аргументами adapter_type_, adapter_id_, network_id_, uses_turn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–51

```
50 Возвращает RouteEndpoint(adapter_type_, adapter_id_, network_id_, uses_turn)
```

<a id="sym-2022929"></a>

## rtc::RouteEndpoint::adapter_type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 53 · function

```
AdapterType rtc::RouteEndpoint::adapter_type() const
```

AST · строки 53–53

```
53 Возвращает adapter_type_
```

<a id="sym-2022930"></a>

## rtc::RouteEndpoint::adapter_id

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 54 · function

```
uint16_t rtc::RouteEndpoint::adapter_id() const
```

AST · строки 54–54

```
54 Возвращает adapter_id_
```

<a id="sym-2022931"></a>

## rtc::RouteEndpoint::network_id

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 55 · function

```
uint16_t rtc::RouteEndpoint::network_id() const
```

AST · строки 55–55

```
55 Возвращает network_id_
```

<a id="sym-2022932"></a>

## rtc::RouteEndpoint::uses_turn

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 56 · function

```
bool rtc::RouteEndpoint::uses_turn() const
```

AST · строки 56–56

```
56 Возвращает uses_turn_
```

<a id="sym-2022933"></a>

## rtc::RouteEndpoint::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 58 · prototype

```
bool rtc::RouteEndpoint::operator ==(const RouteEndpoint & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022934"></a>

## rtc::NetworkRoute::DebugString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 77 · function

```
RTC_NO_INLINE std::string rtc::NetworkRoute::DebugString() const
```

Границы Ctags · строки 77–88

```
78 Объявляет — rtc::StringBuilder oss;
79 Операция — oss << "[ connected: " << connected << " local: [ " << local.adapter_id() << "/" << local.network_id() << " " << AdapterTypeToString(local.adapter_type()) << " turn: " << local.uses_turn() << " ] remote: [ " << remote.adapter_id() << "/" << remote.network_id() << " " << AdapterTypeToString(remote.adapter_type()) << " turn: " << remote.uses_turn() << " ] packet_overhead_bytes: " << packet_overhead << " ]"
87 Возвращает oss.Release()
```

<a id="sym-2022935"></a>

## rtc::NetworkRoute::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/network_route.h, строка 90 · prototype

```
bool rtc::NetworkRoute::operator ==(const NetworkRoute & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022936"></a>

## rtc::NullSocketServer::NullSocketServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/null_socket_server.h, строка 23 · prototype

```
rtc::NullSocketServer::NullSocketServer()
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается NullSocketServer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2022937"></a>

## rtc::NullSocketServer::Wait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/null_socket_server.h, строка 26 · prototype

```
bool rtc::NullSocketServer::Wait(webrtc::TimeDelta max_wait_duration,bool process_io)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022938"></a>

## rtc::NullSocketServer::WakeUp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/null_socket_server.h, строка 27 · prototype

```
void rtc::NullSocketServer::WakeUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022939"></a>

## rtc::NullSocketServer::CreateSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/null_socket_server.h, строка 29 · prototype

```
Socket * rtc::NullSocketServer::CreateSocket(int family,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022940"></a>

## webrtc::DivideRoundUp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/divide_round.h, строка 22 · function

```
auto  webrtc::DivideRoundUp(Dividend dividend,Divisor divisor)
```

AST · строки 22–31

```
23 Операция — static_assert(std::is_integral<Dividend>(), "");
24 Операция — static_assert(std::is_integral<Divisor>(), "");
25 Вызывает RTC_DCHECK_GE(dividend, 0)
26 Вызывает RTC_DCHECK_GT(divisor, 0)
28 Объявляет — auto quotient = dividend / divisor;
29 Объявляет — auto remainder = dividend % divisor;
30 Возвращает quotient + (remainder > 0 ? 1 : 0)
```

<a id="sym-2022941"></a>

## webrtc::DivideRoundToNearest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/divide_round.h, строка 34 · function

```
auto  webrtc::DivideRoundToNearest(Dividend dividend,Divisor divisor)
```

AST · строки 34–44

```
35 Операция — static_assert(std::is_integral<Dividend>(), "");
36 Операция — static_assert(std::is_integral<Divisor>(), "");
37 Вызывает RTC_DCHECK_GE(dividend, 0)
38 Вызывает RTC_DCHECK_GT(divisor, 0)
40 Объявляет — auto half_of_divisor = (divisor - 1) / 2;
41 Объявляет — auto quotient = dividend / divisor;
42 Объявляет — auto remainder = dividend % divisor;
43 Возвращает quotient + (rtc::SafeGt(remainder, half_of_divisor) ? 1 : 0)
```

<a id="sym-2022942"></a>

## rtc::EventBasedExponentialMovingAverage::EventBasedExponentialMovingAverage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_based_exponential_moving_average.h, строка 35 · prototype

```
rtc::EventBasedExponentialMovingAverage::EventBasedExponentialMovingAverage(int half_time)
```

Комментарий исходника

```
`half_time` specifies how much weight will be given to old samples,
see example above.
```

<a id="sym-2022943"></a>

## rtc::EventBasedExponentialMovingAverage::AddSample

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_based_exponential_moving_average.h, строка 37 · prototype

```
void rtc::EventBasedExponentialMovingAverage::AddSample(int64_t now,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022944"></a>

## rtc::EventBasedExponentialMovingAverage::GetAverage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_based_exponential_moving_average.h, строка 39 · function

```
double rtc::EventBasedExponentialMovingAverage::GetAverage() const
```

AST · строки 39–39

```
39 Возвращает value_
```

<a id="sym-2022945"></a>

## rtc::EventBasedExponentialMovingAverage::GetVariance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_based_exponential_moving_average.h, строка 40 · function

```
double rtc::EventBasedExponentialMovingAverage::GetVariance() const
```

AST · строки 40–40

```
40 Возвращает sample_variance_
```

<a id="sym-2022946"></a>

## rtc::EventBasedExponentialMovingAverage::GetConfidenceInterval

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_based_exponential_moving_average.h, строка 50 · prototype

```
double rtc::EventBasedExponentialMovingAverage::GetConfidenceInterval() const
```

Комментарий исходника

```
Compute 95% confidence interval assuming that
- variance of samples are normal distributed.
- variance of estimator is normal distributed.

The returned values specifies the distance from the average,
i.e if X = GetAverage(), m = GetConfidenceInterval()
then a there is 95% likelihood that the observed variables is inside
[ X +/- m ].
```

<a id="sym-2022947"></a>

## rtc::EventBasedExponentialMovingAverage::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_based_exponential_moving_average.h, строка 53 · prototype

```
void rtc::EventBasedExponentialMovingAverage::Reset()
```

Комментарий исходника

```
Reset
```

<a id="sym-2022948"></a>

## rtc::EventBasedExponentialMovingAverage::SetHalfTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_based_exponential_moving_average.h, строка 57 · prototype

```
void rtc::EventBasedExponentialMovingAverage::SetHalfTime(int half_time)
```

Комментарий исходника

```
Update the half_time.
NOTE: resets estimate too.
```

<a id="sym-2022949"></a>

## webrtc::EventRateCounter::AddEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_rate_counter.h, строка 24 · prototype

```
void webrtc::EventRateCounter::AddEvent(Timestamp event_time)
```

Комментарий исходника

```
Adds an event based on it's `event_time` for correct updates of the
interval statistics, each event must be added past the previous events.
```

<a id="sym-2022950"></a>

## webrtc::EventRateCounter::AddEvents

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_rate_counter.h, строка 28 · prototype

```
void webrtc::EventRateCounter::AddEvents(EventRateCounter other)
```

Комментарий исходника

```
Adds the events from `other`. Note that the interval stats won't be
recalculated, only merged, so this is not equivalent to if the events would
have been added to the same counter from the start.
```

<a id="sym-2022951"></a>

## webrtc::EventRateCounter::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_rate_counter.h, строка 29 · prototype

```
bool webrtc::EventRateCounter::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022952"></a>

## webrtc::EventRateCounter::Rate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_rate_counter.h, строка 32 · prototype

```
double webrtc::EventRateCounter::Rate() const
```

Комментарий исходника

```
Average number of events per second. Defaults to 0 for no events and NAN
for one event.
```

<a id="sym-2022953"></a>

## webrtc::EventRateCounter::interval

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_rate_counter.h, строка 33 · function

```
SampleStats<TimeDelta> & webrtc::EventRateCounter::interval()
```

Границы Ctags · строки 33–33

```
33 Возвращает interval_
```

<a id="sym-2022954"></a>

## webrtc::EventRateCounter::TotalDuration

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_rate_counter.h, строка 34 · prototype

```
TimeDelta webrtc::EventRateCounter::TotalDuration() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2022955"></a>

## webrtc::EventRateCounter::Count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/event_rate_counter.h, строка 35 · function

```
int webrtc::EventRateCounter::Count() const
```

AST · строки 35–35

```
35 Возвращает event_count_
```

<a id="sym-2022956"></a>

## rtc::ExpFilter::ExpFilter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/exp_filter.h, строка 23 · function

```
rtc::ExpFilter::ExpFilter(float alpha,float max=kValueUndefined)
```

AST · строки 23–25

```
23 Инициализирует — : max_(max)
24 Вызывает Reset(alpha)
```

<a id="sym-2022957"></a>

## rtc::ExpFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/exp_filter.h, строка 29 · prototype

```
void rtc::ExpFilter::Reset(float alpha)
```

Комментарий исходника

```
Resets the filter to its initial state, and resets filter factor base to
the given value `alpha`.
```

<a id="sym-2022958"></a>

## rtc::ExpFilter::Apply

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/exp_filter.h, строка 33 · prototype

```
float rtc::ExpFilter::Apply(float exp,float sample)
```

Комментарий исходника

```
Applies the filter with a given exponent on the provided sample:
y(k) = min(alpha_^ exp * y(k-1) + (1 - alpha_^ exp) * sample, max_).
```

<a id="sym-2022959"></a>

## rtc::ExpFilter::filtered

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/exp_filter.h, строка 36 · function

```
float rtc::ExpFilter::filtered() const
```

AST · строки 36–36

```
36 Возвращает filtered_
```

<a id="sym-2022960"></a>

## rtc::ExpFilter::UpdateBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/exp_filter.h, строка 39 · prototype

```
void rtc::ExpFilter::UpdateBase(float alpha)
```

Комментарий исходника

```
Changes the filter factor base to the given value `alpha`.
```

<a id="sym-2022961"></a>

## rtc::HistogramPercentileCounter::HistogramPercentileCounter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/histogram_percentile_counter.h, строка 29 · prototype

```
rtc::HistogramPercentileCounter::HistogramPercentileCounter(uint32_t long_tail_boundary)
```

Комментарий исходника

```
Values below `long_tail_boundary` are stored as the histogram in an array.
Values above - in a map.
```

<a id="sym-2022962"></a>

## rtc::HistogramPercentileCounter::~HistogramPercentileCounter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/histogram_percentile_counter.h, строка 30 · prototype

```
rtc::HistogramPercentileCounter::~HistogramPercentileCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022963"></a>

## rtc::HistogramPercentileCounter::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/histogram_percentile_counter.h, строка 31 · prototype

```
void rtc::HistogramPercentileCounter::Add(uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022964"></a>

## rtc::HistogramPercentileCounter::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/histogram_percentile_counter.h, строка 32 · prototype

```
void rtc::HistogramPercentileCounter::Add(uint32_t value,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022965"></a>

## rtc::HistogramPercentileCounter::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/histogram_percentile_counter.h, строка 33 · prototype

```
void rtc::HistogramPercentileCounter::Add(const HistogramPercentileCounter & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2022966"></a>

## rtc::HistogramPercentileCounter::GetPercentile

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/histogram_percentile_counter.h, строка 35 · prototype

```
absl::optional<uint32_t> rtc::HistogramPercentileCounter::GetPercentile(float fraction)
```

Комментарий исходника

```
Argument should be from 0 to 1.
```

<a id="sym-2022967"></a>

## webrtc::webrtc_impl::unsigned_difference

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/math_utils.h, строка 24 · function

```
std::make_unsigned<T>::type webrtc::webrtc_impl::unsigned_difference(T x,T y)
```

AST · строки 24–35

```
25 Операция — static_assert( std::is_signed<T>::value, "Function unsigned_difference is only meaningful for signed types.");
28 Вызывает RTC_DCHECK_GE(x, y)
29 Операция — typedef typename std::make_unsigned<T>::type unsigned_type;
34 Возвращает static_cast<unsigned_type>(x) - static_cast<unsigned_type>(y)
```

<a id="sym-2022968"></a>

## webrtc::webrtc_impl::infinity_or_max

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/math_utils.h, строка 42 · function

```
T webrtc::webrtc_impl::infinity_or_max()
```

AST · строки 42–44

```
43 Возвращает std::numeric_limits<T>::infinity()
```

<a id="sym-2022969"></a>

## webrtc::webrtc_impl::infinity_or_max

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/math_utils.h, строка 49 · function

```
T webrtc::webrtc_impl::infinity_or_max()
```

AST · строки 49–52

```
51 Возвращает std::numeric_limits<T>::max()
```

<a id="sym-2022970"></a>

## webrtc::webrtc_impl::minus_infinity_or_min

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/math_utils.h, строка 59 · function

```
T webrtc::webrtc_impl::minus_infinity_or_min()
```

AST · строки 59–62

```
60 Операция — static_assert(std::is_signed<T>::value, "Unsupported. Please open a bug.");
61 Возвращает -std::numeric_limits<T>::infinity()
```

<a id="sym-2022971"></a>

## webrtc::webrtc_impl::minus_infinity_or_min

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/math_utils.h, строка 67 · function

```
T webrtc::webrtc_impl::minus_infinity_or_min()
```

AST · строки 67–70

```
69 Возвращает std::numeric_limits<T>::min()
```

<a id="sym-2022972"></a>

## webrtc::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/mod_ops.h, строка 22 · function

```
unsigned long webrtc::Add(unsigned long a,unsigned long b)
```

AST · строки 22–29

```
23 Вызывает RTC_DCHECK_LT(a, M)
24 Объявляет — unsigned long t = M - b % M;
25 Объявляет — unsigned long res = a - t;
26 Если (t > a)
27   Возвращает res + M
28 Возвращает res
```

<a id="sym-2022973"></a>

## webrtc::Subtract

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/mod_ops.h, строка 32 · function

```
unsigned long webrtc::Subtract(unsigned long a,unsigned long b)
```

AST · строки 32–38

```
33 Вызывает RTC_DCHECK_LT(a, M)
34 Объявляет — unsigned long sub = b % M;
35 Если (a < sub)
36   Возвращает M - (sub - a)
37 Возвращает a - sub
```

<a id="sym-2022974"></a>

## webrtc::ForwardDiff

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/mod_ops.h, строка 65 · function

```
std::enable_if<(M>0),T>::type webrtc::ForwardDiff(T a,T b)
```

AST · строки 65–71

```
66 Операция — static_assert(std::is_unsigned<T>::value, "Type must be an unsigned integer.");
68 Вызывает RTC_DCHECK_LT(a, M)
69 Вызывает RTC_DCHECK_LT(b, M)
70 Возвращает a <= b ? b - a : M - (a - b)
```

<a id="sym-2022975"></a>

## webrtc::ForwardDiff

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/mod_ops.h, строка 74 · function

```
std::enable_if<(M==0),T>::type webrtc::ForwardDiff(T a,T b)
```

AST · строки 74–78

```
75 Операция — static_assert(std::is_unsigned<T>::value, "Type must be an unsigned integer.");
77 Возвращает b - a
```

<a id="sym-2022976"></a>

## webrtc::ForwardDiff

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/mod_ops.h, строка 81 · function

```
T webrtc::ForwardDiff(T a,T b)
```

AST · строки 81–83

```
82 Возвращает ForwardDiff<T, 0>(a, b)
```

<a id="sym-2022977"></a>

## webrtc::ReverseDiff

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/mod_ops.h, строка 110 · function

```
std::enable_if<(M>0),T>::type webrtc::ReverseDiff(T a,T b)
```

AST · строки 110–116

```
111 Операция — static_assert(std::is_unsigned<T>::value, "Type must be an unsigned integer.");
113 Вызывает RTC_DCHECK_LT(a, M)
114 Вызывает RTC_DCHECK_LT(b, M)
115 Возвращает b <= a ? a - b : M - (b - a)
```

<a id="sym-2022978"></a>

## webrtc::ReverseDiff

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/mod_ops.h, строка 119 · function

```
std::enable_if<(M==0),T>::type webrtc::ReverseDiff(T a,T b)
```

AST · строки 119–123

```
120 Операция — static_assert(std::is_unsigned<T>::value, "Type must be an unsigned integer.");
122 Возвращает a - b
```

<a id="sym-2022979"></a>

## webrtc::ReverseDiff

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/mod_ops.h, строка 126 · function

```
T webrtc::ReverseDiff(T a,T b)
```

AST · строки 126–128

```
127 Возвращает ReverseDiff<T, 0>(a, b)
```

<a id="sym-2022980"></a>

## webrtc::MinDiff

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/mod_ops.h, строка 134 · function

```
T webrtc::MinDiff(T a,T b)
```

AST · строки 134–138

```
135 Операция — static_assert(std::is_unsigned<T>::value, "Type must be an unsigned integer.");
137 Возвращает std::min(ForwardDiff<T, M>(a, b), ReverseDiff<T, M>(a, b))
```

<a id="sym-2022981"></a>

## rtc::MovingAverage::MovingAverage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_average.h, строка 29 · prototype

```
rtc::MovingAverage::MovingAverage(size_t window_size)
```

Комментарий исходника

```
Maximum supported window size is 2^32 - 1.
```

<a id="sym-2022982"></a>

## rtc::MovingAverage::~MovingAverage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_average.h, строка 30 · prototype

```
rtc::MovingAverage::~MovingAverage()
```

Реализация для этой записи пока не установлена.

<a id="sym-2022983"></a>

## rtc::MovingAverage::MovingAverage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_average.h, строка 32 · prototype

```
rtc::MovingAverage::MovingAverage(const MovingAverage &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022984"></a>

## rtc::MovingAverage::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_average.h, строка 33 · prototype

```
MovingAverage & rtc::MovingAverage::operator =(const MovingAverage &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022985"></a>

## rtc::MovingAverage::AddSample

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_average.h, строка 36 · prototype

```
void rtc::MovingAverage::AddSample(int sample)
```

Комментарий исходника

```
Adds new sample. If the window is full, the oldest element is pushed out.
```

<a id="sym-2022986"></a>

## rtc::MovingAverage::GetAverageRoundedDown

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_average.h, строка 41 · prototype

```
absl::optional<int> rtc::MovingAverage::GetAverageRoundedDown() const
```

Комментарий исходника

```
Returns rounded down average of last `window_size` elements or all
elements if there are not enough of them. Returns nullopt if there were
no elements added.
```

<a id="sym-2022987"></a>

## rtc::MovingAverage::GetAverageRoundedToClosest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_average.h, строка 44 · prototype

```
absl::optional<int> rtc::MovingAverage::GetAverageRoundedToClosest() const
```

Комментарий исходника

```
Same as above but rounded to the closest integer.
```

<a id="sym-2022988"></a>

## rtc::MovingAverage::GetUnroundedAverage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_average.h, строка 47 · prototype

```
absl::optional<double> rtc::MovingAverage::GetUnroundedAverage() const
```

Комментарий исходника

```
Returns unrounded average over the window.
```

<a id="sym-2022989"></a>

## rtc::MovingAverage::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_average.h, строка 50 · prototype

```
void rtc::MovingAverage::Reset()
```

Комментарий исходника

```
Resets to the initial state before any elements were added.
```

<a id="sym-2022990"></a>

## rtc::MovingAverage::Size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_average.h, строка 53 · prototype

```
size_t rtc::MovingAverage::Size() const
```

Комментарий исходника

```
Returns number of elements in the window.
```

<a id="sym-2022991"></a>

## rtc::MovingMaxCounter::MovingMaxCounter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 35 · prototype

```
rtc::MovingMaxCounter::MovingMaxCounter(int64_t window_length_ms)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022998)

<a id="sym-2022992"></a>

## rtc::MovingMaxCounter::MovingMaxCounter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 37 · prototype

```
rtc::MovingMaxCounter::MovingMaxCounter(const MovingMaxCounter &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2022993"></a>

## rtc::MovingMaxCounter::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 38 · prototype

```
MovingMaxCounter & rtc::MovingMaxCounter::operator =(const MovingMaxCounter &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2022994"></a>

## rtc::MovingMaxCounter::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 42 · prototype

```
void rtc::MovingMaxCounter::Add(const T & sample,int64_t current_time_ms)
```

[Разбор связанной реализации](symbols-2023.md#sym-2022999)

Комментарий исходника

```
Advances the current time, and adds a new sample. The new current time must
be at least as large as the old current time.
```

<a id="sym-2022995"></a>

## rtc::MovingMaxCounter::Max

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 46 · prototype

```
absl::optional<T> rtc::MovingMaxCounter::Max(int64_t current_time_ms)
```

[Разбор связанной реализации](symbols-2023.md#sym-2023000)

Комментарий исходника

```
Advances the current time, and returns the maximum sample in the time
window ending at the current time. The new current time must be at least as
large as the old current time.
```

<a id="sym-2022996"></a>

## rtc::MovingMaxCounter::Reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 47 · prototype

```
void rtc::MovingMaxCounter::Reset()
```

[Разбор связанной реализации](symbols-2024.md#sym-2023001)

<a id="sym-2022997"></a>

## rtc::MovingMaxCounter::RollWindow

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 51 · prototype

```
void rtc::MovingMaxCounter::RollWindow(int64_t new_time_ms)
```

[Разбор связанной реализации](symbols-2024.md#sym-2023002)

Комментарий исходника

```
Throws out obsolete samples.
```

<a id="sym-2022998"></a>

## rtc::MovingMaxCounter::MovingMaxCounter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 66 · function

```
rtc::MovingMaxCounter::MovingMaxCounter(int64_t window_length_ms)
```

AST · строки 66–67

```
67 Инициализирует — : window_length_ms_(window_length_ms)
67 Пустое тело функции.
```

<a id="sym-2022999"></a>

## rtc::MovingMaxCounter::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 70 · function

```
void rtc::MovingMaxCounter::Add(const T & sample,int64_t current_time_ms)
```

AST · строки 70–85

```
71 Вызывает RollWindow(current_time_ms)
76 Цикл с условием — while (!samples_.empty() && samples_.back().second <= sample)
77   Вызывает samples_.pop_back()
82 Если (samples_.empty() || samples_.back().first < current_time_ms)
83   Вызывает samples_.emplace_back(std::make_pair(current_time_ms, sample))
```

<a id="sym-2023000"></a>

## rtc::MovingMaxCounter::Max

Source/ThirdParty/WebRTC/5414/Include/rtc_base/numerics/moving_max_counter.h, строка 88 · function

```
absl::optional<T> rtc::MovingMaxCounter::Max(int64_t current_time_ms)
```

AST · строки 88–95

```
89 Вызывает RollWindow(current_time_ms)
90 Объявляет — absl::optional<T> res;
91 Если (!samples_.empty())
92   Вызывает res.emplace(samples_.front().second)
94 Возвращает res
```

