# Записи 2024001–2025000

[По модулям](README.md) · [Предыдущий том](symbols-2024.md) · [Следующий том](symbols-2026.md)

<a id="sym-2024001"></a>

## rtc::BoolVectorToJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 62 · prototype

```
Json::Value rtc::BoolVectorToJsonArray(const std::vector<bool> & in)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024002"></a>

## rtc::DoubleVectorToJsonArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 63 · prototype

```
Json::Value rtc::DoubleVectorToJsonArray(const std::vector<double> & in)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024003"></a>

## rtc::GetValueFromJsonObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 66 · prototype

```
bool rtc::GetValueFromJsonObject(const Json::Value & in,absl::string_view k,Json::Value * out)
```

Комментарий исходника

```
Pull values out of a JSON object.
```

<a id="sym-2024004"></a>

## rtc::GetIntFromJsonObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 69 · prototype

```
bool rtc::GetIntFromJsonObject(const Json::Value & in,absl::string_view k,int * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024005"></a>

## rtc::GetUIntFromJsonObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 70 · prototype

```
bool rtc::GetUIntFromJsonObject(const Json::Value & in,absl::string_view k,unsigned int * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024006"></a>

## rtc::GetStringFromJsonObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 73 · prototype

```
bool rtc::GetStringFromJsonObject(const Json::Value & in,absl::string_view k,std::string * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024007"></a>

## rtc::GetBoolFromJsonObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 76 · prototype

```
bool rtc::GetBoolFromJsonObject(const Json::Value & in,absl::string_view k,bool * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024008"></a>

## rtc::GetDoubleFromJsonObject

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 79 · prototype

```
bool rtc::GetDoubleFromJsonObject(const Json::Value & in,absl::string_view k,double * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024009"></a>

## rtc::JsonValueToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/json.h, строка 84 · prototype

```
std::string rtc::JsonValueToString(const Json::Value & json)
```

Комментарий исходника

```
Writes out a Json value as a string.
```

<a id="sym-2024010"></a>

## rtc::SimpleStringBuilder::SimpleStringBuilder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 31 · prototype

```
rtc::SimpleStringBuilder::SimpleStringBuilder(rtc::ArrayView<char> buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024011"></a>

## rtc::SimpleStringBuilder::SimpleStringBuilder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 32 · prototype

```
rtc::SimpleStringBuilder::SimpleStringBuilder(const SimpleStringBuilder &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024012"></a>

## rtc::SimpleStringBuilder::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 33 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator =(const SimpleStringBuilder &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024013"></a>

## rtc::SimpleStringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 35 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator <<(char ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024014"></a>

## rtc::SimpleStringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 36 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator <<(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024015"></a>

## rtc::SimpleStringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 37 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator <<(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024016"></a>

## rtc::SimpleStringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 38 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator <<(unsigned i)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024017"></a>

## rtc::SimpleStringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 39 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator <<(long i)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024018"></a>

## rtc::SimpleStringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 40 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator <<(long long i)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024019"></a>

## rtc::SimpleStringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 41 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator <<(unsigned long i)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024020"></a>

## rtc::SimpleStringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 42 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator <<(unsigned long long i)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024021"></a>

## rtc::SimpleStringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 43 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator <<(float f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024022"></a>

## rtc::SimpleStringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 44 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator <<(double f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024023"></a>

## rtc::SimpleStringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 45 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::operator <<(long double f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024024"></a>

## rtc::SimpleStringBuilder::str

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 50 · function

```
const char * rtc::SimpleStringBuilder::str() const
```

Возвращает результат buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает buffer_.data()
```

<a id="sym-2024025"></a>

## rtc::SimpleStringBuilder::size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 54 · function

```
size_t rtc::SimpleStringBuilder::size() const
```

AST · строки 54–54

```
54 Возвращает size_
```

<a id="sym-2024026"></a>

## rtc::SimpleStringBuilder::AppendFormat

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 61 · prototype

```
SimpleStringBuilder & rtc::SimpleStringBuilder::AppendFormat(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024027"></a>

## rtc::SimpleStringBuilder::IsConsistent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 64 · function

```
bool rtc::SimpleStringBuilder::IsConsistent() const
```

AST · строки 64–66

```
65 Возвращает size_ <= buffer_.size() - 1 && buffer_[size_] == '\0'
```

<a id="sym-2024028"></a>

## rtc::StringBuilder::StringBuilder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 86 · function

```
rtc::StringBuilder::StringBuilder()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-2024029"></a>

## rtc::StringBuilder::StringBuilder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 87 · function

```
rtc::StringBuilder::StringBuilder(absl::string_view s)
```

AST · строки 87–87

```
87 Инициализирует — : str_(s)
87 Пустое тело функции.
```

<a id="sym-2024030"></a>

## rtc::StringBuilder::StringBuilder

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 90 · prototype

```
rtc::StringBuilder::StringBuilder(const StringBuilder &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024031"></a>

## rtc::StringBuilder::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 91 · prototype

```
StringBuilder & rtc::StringBuilder::operator =(const StringBuilder &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024032"></a>

## rtc::StringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 93 · function

```
StringBuilder & rtc::StringBuilder::operator <<(const absl::string_view str)
```

Границы Ctags · строки 93–96

```
94 Вызывает str_.append(str.data(), str.length())
95 Возвращает *this
```

<a id="sym-2024033"></a>

## rtc::StringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 98 · prototype

```
StringBuilder & rtc::StringBuilder::operator <<(char c)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024034"></a>

## rtc::StringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 100 · function

```
StringBuilder & rtc::StringBuilder::operator <<(int i)
```

Границы Ctags · строки 100–103

```
101 Обновляет str_ операцией += с rtc::ToString(i)
102 Возвращает *this
```

<a id="sym-2024035"></a>

## rtc::StringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 105 · function

```
StringBuilder & rtc::StringBuilder::operator <<(unsigned i)
```

Границы Ctags · строки 105–108

```
106 Обновляет str_ операцией += с rtc::ToString(i)
107 Возвращает *this
```

<a id="sym-2024036"></a>

## rtc::StringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 110 · function

```
StringBuilder & rtc::StringBuilder::operator <<(long i)
```

Границы Ctags · строки 110–113

```
111 Обновляет str_ операцией += с rtc::ToString(i)
112 Возвращает *this
```

<a id="sym-2024037"></a>

## rtc::StringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 115 · function

```
StringBuilder & rtc::StringBuilder::operator <<(long long i)
```

Границы Ctags · строки 115–118

```
116 Обновляет str_ операцией += с rtc::ToString(i)
117 Возвращает *this
```

<a id="sym-2024038"></a>

## rtc::StringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 120 · function

```
StringBuilder & rtc::StringBuilder::operator <<(unsigned long i)
```

Границы Ctags · строки 120–123

```
121 Обновляет str_ операцией += с rtc::ToString(i)
122 Возвращает *this
```

<a id="sym-2024039"></a>

## rtc::StringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 125 · function

```
StringBuilder & rtc::StringBuilder::operator <<(unsigned long long i)
```

Границы Ctags · строки 125–128

```
126 Обновляет str_ операцией += с rtc::ToString(i)
127 Возвращает *this
```

<a id="sym-2024040"></a>

## rtc::StringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 130 · function

```
StringBuilder & rtc::StringBuilder::operator <<(float f)
```

Границы Ctags · строки 130–133

```
131 Обновляет str_ операцией += с rtc::ToString(f)
132 Возвращает *this
```

<a id="sym-2024041"></a>

## rtc::StringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 135 · function

```
StringBuilder & rtc::StringBuilder::operator <<(double f)
```

Границы Ctags · строки 135–138

```
136 Обновляет str_ операцией += с rtc::ToString(f)
137 Возвращает *this
```

<a id="sym-2024042"></a>

## rtc::StringBuilder::operator <<

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 140 · function

```
StringBuilder & rtc::StringBuilder::operator <<(long double f)
```

Границы Ctags · строки 140–143

```
141 Обновляет str_ операцией += с rtc::ToString(f)
142 Возвращает *this
```

<a id="sym-2024043"></a>

## rtc::StringBuilder::str

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 145 · function

```
const std::string & rtc::StringBuilder::str() const
```

Границы Ctags · строки 145–145

```
145 Возвращает str_
```

<a id="sym-2024044"></a>

## rtc::StringBuilder::Clear

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 147 · function

```
void rtc::StringBuilder::Clear()
```

Передаёт управление str_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–147

```
147 Вызывает str_.clear()
```

<a id="sym-2024045"></a>

## rtc::StringBuilder::size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 149 · function

```
size_t rtc::StringBuilder::size() const
```

Возвращает результат str_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает str_.size()
```

<a id="sym-2024046"></a>

## rtc::StringBuilder::Release

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 151 · function

```
std::string rtc::StringBuilder::Release()
```

AST · строки 151–155

```
152 Объявляет — std::string ret = std::move(str_);
153 Вызывает str_.clear()
154 Возвращает ret
```

<a id="sym-2024047"></a>

## rtc::StringBuilder::AppendFormat

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_builder.h, строка 158 · prototype

```
StringBuilder & rtc::StringBuilder::AppendFormat(const char * fmt,...)
```

Комментарий исходника

```
Allows appending a printf style formatted string.
```

<a id="sym-2024048"></a>

## rtc::StringFormat

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strings/string_format.h, строка 28 · prototype

```
std::string rtc::StringFormat(const char * fmt,...)
```

Комментарий исходника

```
Return a C++ string given printf-like input.
Based on base::StringPrintf() in Chrome but without its fancy dynamic memory
allocation for any size of the input buffer.
```

<a id="sym-2024049"></a>

## webrtc::StrongAlias::StrongAlias

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 29 · prototype

```
webrtc::StrongAlias::StrongAlias()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024050"></a>

## webrtc::StrongAlias::StrongAlias

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 30 · function

```
webrtc::StrongAlias::StrongAlias(const UnderlyingType & v)
```

AST · строки 30–30

```
30 Инициализирует — : value_(v)
30 Пустое тело функции.
```

<a id="sym-2024051"></a>

## webrtc::StrongAlias::StrongAlias

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 31 · function

```
webrtc::StrongAlias::StrongAlias(UnderlyingType && v)
```

AST · строки 31–32

```
32 Инициализирует — : value_(std::move(v))
32 Пустое тело функции.
```

<a id="sym-2024052"></a>

## webrtc::StrongAlias::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 34 · function

```
UnderlyingType * webrtc::StrongAlias::operator ->()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 34–34

```
34 Возвращает &value_
```

<a id="sym-2024053"></a>

## webrtc::StrongAlias::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 35 · function

```
const UnderlyingType * webrtc::StrongAlias::operator ->() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 35–35

```
35 Возвращает &value_
```

<a id="sym-2024054"></a>

## webrtc::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 37 · function

```
UnderlyingType & webrtc::StrongAlias::operator *()
```

Границы Ctags · строки 37–37

```
37 Возвращает value_
```

<a id="sym-2024055"></a>

## webrtc::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 38 · function

```
const UnderlyingType & webrtc::StrongAlias::operator *() const
```

Границы Ctags · строки 38–38

```
38 Возвращает value_
```

<a id="sym-2024056"></a>

## webrtc::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 39 · function

```
UnderlyingType && webrtc::StrongAlias::operator *()
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–39

```
39 Возвращает std::move(value_)
```

<a id="sym-2024057"></a>

## webrtc::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 40 · function

```
const UnderlyingType && webrtc::StrongAlias::operator *() const
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–42

```
41 Возвращает std::move(value_)
```

<a id="sym-2024058"></a>

## webrtc::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 44 · function

```
UnderlyingType & webrtc::StrongAlias::value()
```

Границы Ctags · строки 44–44

```
44 Возвращает value_
```

<a id="sym-2024059"></a>

## webrtc::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 45 · function

```
const UnderlyingType & webrtc::StrongAlias::value() const
```

Границы Ctags · строки 45–45

```
45 Возвращает value_
```

<a id="sym-2024060"></a>

## webrtc::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 46 · function

```
UnderlyingType && webrtc::StrongAlias::value()
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–46

```
46 Возвращает std::move(value_)
```

<a id="sym-2024061"></a>

## webrtc::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 47 · function

```
const UnderlyingType && webrtc::StrongAlias::value() const
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–47

```
47 Возвращает std::move(value_)
```

<a id="sym-2024062"></a>

## webrtc::StrongAlias::operator const UnderlyingType&

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 49 · function

```
webrtc::StrongAlias::operator const UnderlyingType&() const
```

Границы Ctags · строки 49–49

```
49 Возвращает value_
```

<a id="sym-2024063"></a>

## webrtc::StrongAlias::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 51 · function

```
bool webrtc::StrongAlias::operator ==(const StrongAlias & other) const
```

Результат определяет оператор == для левого операнда value_ и правого операнда other.value_.

AST · строки 51–53

```
52 Возвращает value_ == other.value_
```

<a id="sym-2024064"></a>

## webrtc::StrongAlias::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 54 · function

```
bool webrtc::StrongAlias::operator !=(const StrongAlias & other) const
```

Результат определяет оператор != для левого операнда value_ и правого операнда other.value_.

AST · строки 54–56

```
55 Возвращает value_ != other.value_
```

<a id="sym-2024065"></a>

## webrtc::StrongAlias::operator <

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 57 · function

```
bool webrtc::StrongAlias::operator <(const StrongAlias & other) const
```

Результат определяет оператор < для левого операнда value_ и правого операнда other.value_.

AST · строки 57–59

```
58 Возвращает value_ < other.value_
```

<a id="sym-2024066"></a>

## webrtc::StrongAlias::operator <=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 60 · function

```
bool webrtc::StrongAlias::operator <=(const StrongAlias & other) const
```

Результат определяет оператор <= для левого операнда value_ и правого операнда other.value_.

AST · строки 60–62

```
61 Возвращает value_ <= other.value_
```

<a id="sym-2024067"></a>

## webrtc::StrongAlias::operator >

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 63 · function

```
bool webrtc::StrongAlias::operator >(const StrongAlias & other) const
```

Результат определяет оператор > для левого операнда value_ и правого операнда other.value_.

AST · строки 63–65

```
64 Возвращает value_ > other.value_
```

<a id="sym-2024068"></a>

## webrtc::StrongAlias::operator >=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/strong_alias.h, строка 66 · function

```
bool webrtc::StrongAlias::operator >=(const StrongAlias & other) const
```

Результат определяет оператор >= для левого операнда value_ и правого операнда other.value_.

AST · строки 66–68

```
67 Возвращает value_ >= other.value_
```

<a id="sym-2024069"></a>

## webrtc::internal::NoopSwapQueueItemVerifierFunction

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 29 · function

```
bool webrtc::internal::NoopSwapQueueItemVerifierFunction(const T &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–31

```
30 Возвращает true
```

<a id="sym-2024070"></a>

## webrtc::SwapQueueItemVerifier::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 41 · function

```
bool webrtc::SwapQueueItemVerifier::operator ()(const T & t) const
```

Возвращает результат QueueItemVerifierFunction с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает QueueItemVerifierFunction(t)
```

<a id="sym-2024071"></a>

## webrtc::SwapQueue::SwapQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 85 · function

```
webrtc::SwapQueue::SwapQueue(size_t size)
```

AST · строки 85–87

```
85 Инициализирует — : queue_(size)
86 Вызывает RTC_DCHECK(VerifyQueueSlots())
```

<a id="sym-2024072"></a>

## webrtc::SwapQueue::SwapQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 90 · function

```
webrtc::SwapQueue::SwapQueue(size_t size,const QueueItemVerifier & queue_item_verifier)
```

AST · строки 90–93

```
91 Инициализирует — : queue_item_verifier_(queue_item_verifier), queue_(size)
92 Вызывает RTC_DCHECK(VerifyQueueSlots())
```

<a id="sym-2024073"></a>

## webrtc::SwapQueue::SwapQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 96 · function

```
webrtc::SwapQueue::SwapQueue(size_t size,const T & prototype)
```

AST · строки 96–98

```
96 Инициализирует — : queue_(size, prototype)
97 Вызывает RTC_DCHECK(VerifyQueueSlots())
```

<a id="sym-2024074"></a>

## webrtc::SwapQueue::SwapQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 101 · function

```
webrtc::SwapQueue::SwapQueue(size_t size,const T & prototype,const QueueItemVerifier & queue_item_verifier)
```

AST · строки 101–106

```
104 Инициализирует — : queue_item_verifier_(queue_item_verifier), queue_(size, prototype)
105 Вызывает RTC_DCHECK(VerifyQueueSlots())
```

<a id="sym-2024075"></a>

## webrtc::SwapQueue::Clear

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 111 · function

```
void webrtc::SwapQueue::Clear()
```

AST · строки 111–122

```
115 Обновляет next_read_index_ операцией += с std::atomic_exchange_explicit( &num_elements_, size_t{0}, std::memory_order_relaxed)
117 Если (next_read_index_ >= queue_.size())
118   Обновляет next_read_index_ операцией -= с queue_.size()
121 Вызывает RTC_DCHECK_LT(next_read_index_, queue_.size())
```

<a id="sym-2024076"></a>

## webrtc::SwapQueue::Insert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 130 · function

```
ABSL_MUST_USE_RESULT bool webrtc::SwapQueue::Insert(T * input)
```

AST · строки 130–163

```
131 Вызывает RTC_DCHECK(input)
133 Вызывает RTC_DCHECK(queue_item_verifier_(*input))
139 Если (std::atomic_load_explicit(&num_elements_, std::memory_order_acquire) == queue_.size())
141   Возвращает false
144 Объявляет — using std::swap;
145 Вызывает swap(*input, queue_[next_write_index_])
151 Объявляет — const size_t old_num_elements = std::atomic_fetch_add_explicit( &num_elements_, size_t{1}, std::memory_order_release);
154 Операция — ++next_write_index_
155 Если (next_write_index_ == queue_.size())
156   Записывает в next_write_index_ значение 0
159 Вызывает RTC_DCHECK_LT(next_write_index_, queue_.size())
160 Вызывает RTC_DCHECK_LT(old_num_elements, queue_.size())
162 Возвращает true
```

<a id="sym-2024077"></a>

## webrtc::SwapQueue::Remove

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 171 · function

```
ABSL_MUST_USE_RESULT bool webrtc::SwapQueue::Remove(T * output)
```

AST · строки 171–203

```
172 Вызывает RTC_DCHECK(output)
174 Вызывает RTC_DCHECK(queue_item_verifier_(*output))
180 Если (std::atomic_load_explicit(&num_elements_, std::memory_order_acquire) == 0)
182   Возвращает false
185 Объявляет — using std::swap;
186 Вызывает swap(*output, queue_[next_read_index_])
192 Вызывает std::atomic_fetch_sub_explicit(&num_elements_, size_t{1}, std::memory_order_release)
195 Операция — ++next_read_index_
196 Если (next_read_index_ == queue_.size())
197   Записывает в next_read_index_ значение 0
200 Вызывает RTC_DCHECK_LT(next_read_index_, queue_.size())
202 Возвращает true
```

<a id="sym-2024078"></a>

## webrtc::SwapQueue::SizeAtLeast

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 209 · function

```
size_t webrtc::SwapQueue::SizeAtLeast() const
```

Возвращает результат std::atomic_load_explicit с аргументами &num_elements_, std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–213

```
212 Возвращает std::atomic_load_explicit(&num_elements_, std::memory_order_acquire)
```

<a id="sym-2024079"></a>

## webrtc::SwapQueue::VerifyQueueSlots

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 218 · function

```
bool webrtc::SwapQueue::VerifyQueueSlots()
```

AST · строки 218–223

```
219 Перебор — for (const auto& v : queue_)
220   Вызывает RTC_DCHECK(queue_item_verifier_(v))
222 Возвращает true
```

<a id="sym-2024080"></a>

## webrtc::SwapQueue::SwapQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 243 · prototype

```
webrtc::SwapQueue::SwapQueue(const SwapQueue &)
```

Явное объявление · строки 243–243

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024081"></a>

## webrtc::SwapQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/swap_queue.h, строка 244 · prototype

```
SwapQueue & webrtc::SwapQueue::operator =(const SwapQueue &)
```

Явное объявление · строки 244–244

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024082"></a>

## webrtc::Mutex::Mutex

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex.h, строка 37 · prototype

```
webrtc::Mutex::Mutex()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024083"></a>

## webrtc::Mutex::Mutex

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex.h, строка 38 · prototype

```
webrtc::Mutex::Mutex(const Mutex &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024084"></a>

## webrtc::Mutex::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex.h, строка 39 · prototype

```
Mutex & webrtc::Mutex::operator =(const Mutex &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024085"></a>

## webrtc::Mutex::Lock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex.h, строка 41 · function

```
void webrtc::Mutex::Lock()
```

Передаёт управление impl_.Lock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 41–43

```
42 Вызывает impl_.Lock()
```

<a id="sym-2024086"></a>

## webrtc::Mutex::TryLock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex.h, строка 44 · function

```
ABSL_MUST_USE_RESULT bool webrtc::Mutex::TryLock()
```

Возвращает результат impl_.TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 44–46

```
45 Возвращает impl_.TryLock()
```

<a id="sym-2024087"></a>

## webrtc::Mutex::AssertHeld

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex.h, строка 50 · function

```
void webrtc::Mutex::AssertHeld() const
```

Передаёт управление impl_.AssertHeld без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 50–50

```
50 Вызывает impl_.AssertHeld()
```

<a id="sym-2024088"></a>

## webrtc::Mutex::Unlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex.h, строка 51 · function

```
void webrtc::Mutex::Unlock()
```

Передаёт управление impl_.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 51–53

```
52 Вызывает impl_.Unlock()
```

<a id="sym-2024089"></a>

## webrtc::MutexLock::MutexLock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex.h, строка 62 · prototype

```
webrtc::MutexLock::MutexLock(const MutexLock &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024090"></a>

## webrtc::MutexLock::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex.h, строка 63 · prototype

```
MutexLock & webrtc::MutexLock::operator =(const MutexLock &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024091"></a>

## webrtc::MutexLock::RTC_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex.h, строка 65 · function

```
Mutex * mutex webrtc::MutexLock::RTC_EXCLUSIVE_LOCK_FUNCTION(mutex)
```

AST · строки 65–68

```
66 Инициализирует — : mutex_(mutex)
67 Вызывает mutex->Lock()
```

<a id="sym-2024092"></a>

## webrtc::MutexLock::RTC_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex.h, строка 69 · function

```
~MutexLock () webrtc::MutexLock::RTC_UNLOCK_FUNCTION()
```

Передаёт управление mutex_->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает mutex_->Unlock()
```

<a id="sym-2024093"></a>

## webrtc::MutexImpl::MutexImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_abseil.h, строка 22 · prototype

```
webrtc::MutexImpl::MutexImpl()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024094"></a>

## webrtc::MutexImpl::MutexImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_abseil.h, строка 23 · prototype

```
webrtc::MutexImpl::MutexImpl(const MutexImpl &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024095"></a>

## webrtc::MutexImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_abseil.h, строка 24 · prototype

```
MutexImpl & webrtc::MutexImpl::operator =(const MutexImpl &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024096"></a>

## webrtc::MutexImpl::Lock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_abseil.h, строка 26 · function

```
void webrtc::MutexImpl::Lock()
```

Передаёт управление mutex_.Lock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 26–26

```
26 Вызывает mutex_.Lock()
```

<a id="sym-2024097"></a>

## webrtc::MutexImpl::TryLock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_abseil.h, строка 27 · function

```
ABSL_MUST_USE_RESULT bool webrtc::MutexImpl::TryLock()
```

Возвращает результат mutex_.TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–29

```
28 Возвращает mutex_.TryLock()
```

<a id="sym-2024098"></a>

## webrtc::MutexImpl::AssertHeld

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_abseil.h, строка 30 · function

```
void webrtc::MutexImpl::AssertHeld() const
```

Границы Ctags · строки 30–34

```
31 Ветка препроцессора — #if RTC_DCHECK_IS_ON
32   Вызывает mutex_.AssertHeld()
```

<a id="sym-2024099"></a>

## webrtc::MutexImpl::Unlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_abseil.h, строка 35 · function

```
void webrtc::MutexImpl::Unlock()
```

Передаёт управление mutex_.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 35–35

```
35 Вызывает mutex_.Unlock()
```

<a id="sym-2024100"></a>

## webrtc::MutexImpl::MutexImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_critical_section.h, строка 33 · function

```
webrtc::MutexImpl::MutexImpl()
```

Передаёт управление InitializeCriticalSection с аргументами &critical_section_. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает InitializeCriticalSection(&critical_section_)
```

<a id="sym-2024101"></a>

## webrtc::MutexImpl::MutexImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_critical_section.h, строка 34 · prototype

```
webrtc::MutexImpl::MutexImpl(const MutexImpl &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024102"></a>

## webrtc::MutexImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_critical_section.h, строка 35 · prototype

```
MutexImpl & webrtc::MutexImpl::operator =(const MutexImpl &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024103"></a>

## webrtc::MutexImpl::~MutexImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_critical_section.h, строка 36 · function

```
webrtc::MutexImpl::~MutexImpl()
```

Передаёт управление DeleteCriticalSection с аргументами &critical_section_. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает DeleteCriticalSection(&critical_section_)
```

<a id="sym-2024104"></a>

## webrtc::MutexImpl::Lock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_critical_section.h, строка 38 · function

```
void webrtc::MutexImpl::Lock()
```

Передаёт управление EnterCriticalSection с аргументами &critical_section_. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 38–40

```
39 Вызывает EnterCriticalSection(&critical_section_)
```

<a id="sym-2024105"></a>

## webrtc::MutexImpl::TryLock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_critical_section.h, строка 41 · function

```
ABSL_MUST_USE_RESULT bool webrtc::MutexImpl::TryLock()
```

Границы Ctags · строки 41–43

```
42 Возвращает TryEnterCriticalSection(&critical_section_) != FALSE
```

<a id="sym-2024106"></a>

## webrtc::MutexImpl::AssertHeld

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_critical_section.h, строка 44 · function

```
void webrtc::MutexImpl::AssertHeld() const
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-2024107"></a>

## webrtc::MutexImpl::Unlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_critical_section.h, строка 45 · function

```
void webrtc::MutexImpl::Unlock()
```

Передаёт управление LeaveCriticalSection с аргументами &critical_section_. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 45–47

```
46 Вызывает LeaveCriticalSection(&critical_section_)
```

<a id="sym-2024108"></a>

## webrtc::MutexImpl::MutexImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_pthread.h, строка 29 · function

```
webrtc::MutexImpl::MutexImpl()
```

AST · строки 29–38

```
30 Объявляет — pthread_mutexattr_t mutex_attribute;
31 Вызывает pthread_mutexattr_init(&mutex_attribute)
32 Ветка препроцессора — #if defined(WEBRTC_MAC)
33   Вызывает pthread_mutexattr_setpolicy_np(&mutex_attribute, _PTHREAD_MUTEX_POLICY_FIRSTFIT)
36 Вызывает pthread_mutex_init(&mutex_, &mutex_attribute)
37 Вызывает pthread_mutexattr_destroy(&mutex_attribute)
```

<a id="sym-2024109"></a>

## webrtc::MutexImpl::MutexImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_pthread.h, строка 39 · prototype

```
webrtc::MutexImpl::MutexImpl(const MutexImpl &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024110"></a>

## webrtc::MutexImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_pthread.h, строка 40 · prototype

```
MutexImpl & webrtc::MutexImpl::operator =(const MutexImpl &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024111"></a>

## webrtc::MutexImpl::~MutexImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_pthread.h, строка 41 · function

```
webrtc::MutexImpl::~MutexImpl()
```

Передаёт управление pthread_mutex_destroy с аргументами &mutex_. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает pthread_mutex_destroy(&mutex_)
```

<a id="sym-2024112"></a>

## webrtc::MutexImpl::Lock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_pthread.h, строка 43 · function

```
void webrtc::MutexImpl::Lock()
```

Границы Ctags · строки 43–46

```
44 Вызывает pthread_mutex_lock(&mutex_)
45 Вызывает owner_.SetOwner()
```

<a id="sym-2024113"></a>

## webrtc::MutexImpl::TryLock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_pthread.h, строка 47 · function

```
ABSL_MUST_USE_RESULT bool webrtc::MutexImpl::TryLock()
```

Границы Ctags · строки 47–53

```
48 Если (pthread_mutex_trylock(&mutex_) != 0)
49   Возвращает false
51 Вызывает owner_.SetOwner()
52 Возвращает true
```

<a id="sym-2024114"></a>

## webrtc::MutexImpl::AssertHeld

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_pthread.h, строка 54 · function

```
void webrtc::MutexImpl::AssertHeld() const
```

Передаёт управление owner_.AssertOwned без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 54–54

```
54 Вызывает owner_.AssertOwned()
```

<a id="sym-2024115"></a>

## webrtc::MutexImpl::Unlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_pthread.h, строка 55 · function

```
void webrtc::MutexImpl::Unlock()
```

Границы Ctags · строки 55–58

```
56 Вызывает owner_.ClearOwner()
57 Вызывает pthread_mutex_unlock(&mutex_)
```

<a id="sym-2024116"></a>

## webrtc::MutexImpl::OwnerRecord::SetOwner

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_pthread.h, строка 64 · function

```
void webrtc::MutexImpl::OwnerRecord::SetOwner()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-2024117"></a>

## webrtc::MutexImpl::OwnerRecord::ClearOwner

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_pthread.h, строка 65 · function

```
void webrtc::MutexImpl::OwnerRecord::ClearOwner()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-2024118"></a>

## webrtc::MutexImpl::OwnerRecord::AssertOwned

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/mutex_pthread.h, строка 66 · function

```
void webrtc::MutexImpl::OwnerRecord::AssertOwned() const
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-2024119"></a>

## webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::SequenceCheckerImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 33 · prototype

```
webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::SequenceCheckerImpl()
```

Вхождение вызова · строки 33–33

```
33 В теле другой функции вызывается SequenceCheckerImpl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2024120"></a>

## webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::~SequenceCheckerImpl

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 34 · prototype

```
webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::~SequenceCheckerImpl()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024121"></a>

## webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::IsCurrent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 36 · prototype

```
bool webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::IsCurrent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024122"></a>

## webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::Detach

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 40 · prototype

```
void webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::Detach()
```

Комментарий исходника

```
Changes the task queue or thread that is checked for in IsCurrent. This can
be useful when an object may be created on one task queue / thread and then
used exclusively on another thread.
```

<a id="sym-2024123"></a>

## webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::ExpectationToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 45 · prototype

```
std::string webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::ExpectationToString() const
```

Комментарий исходника

```
Returns a string that is formatted to match with the error string printed
by RTC_CHECK() when a condition is not met.
This is used in conjunction with the RTC_DCHECK_RUN_ON() macro.
```

<a id="sym-2024124"></a>

## webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 50 · prototype

```
bool attached_ webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
These are mutable so that IsCurrent can set them.
```

<a id="sym-2024125"></a>

## webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 51 · prototype

```
rtc::PlatformThreadRef valid_thread_ webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024126"></a>

## webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 52 · prototype

```
const TaskQueueBase * valid_queue_ webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024127"></a>

## webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 53 · prototype

```
const void * valid_system_queue_ webrtc::webrtc_sequence_checker_internal::SequenceCheckerImpl::RTC_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024128"></a>

## webrtc::webrtc_sequence_checker_internal::SequenceCheckerDoNothing::IsCurrent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 62 · function

```
bool webrtc::webrtc_sequence_checker_internal::SequenceCheckerDoNothing::IsCurrent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-2024129"></a>

## webrtc::webrtc_sequence_checker_internal::SequenceCheckerDoNothing::Detach

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 63 · function

```
void webrtc::webrtc_sequence_checker_internal::SequenceCheckerDoNothing::Detach()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-2024130"></a>

## webrtc::webrtc_sequence_checker_internal::ExpectationToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 69 · function

```
std::enable_if_t<std::is_base_of_v<SequenceCheckerImpl,ThreadLikeObject>,std::string> webrtc::webrtc_sequence_checker_internal::ExpectationToString(const ThreadLikeObject * checker)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if RTC_DCHECK_IS_ON
71   Возвращает checker->ExpectationToString()
72   Ветка препроцессора — #else
73     Возвращает std::string()
```

<a id="sym-2024131"></a>

## webrtc::webrtc_sequence_checker_internal::ExpectationToString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/sequence_checker_internal.h, строка 81 · function

```
std::enable_if_t<!std::is_base_of_v<SequenceCheckerImpl,ThreadLikeObject>,std::string> webrtc::webrtc_sequence_checker_internal::ExpectationToString(const ThreadLikeObject *)
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает std::string()
```

<a id="sym-2024132"></a>

## webrtc::YieldCurrentThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/yield.h, строка 16 · prototype

```
void webrtc::YieldCurrentThread()
```

Комментарий исходника

```
Request rescheduling of threads.
```

<a id="sym-2024133"></a>

## rtc::YieldInterface::~YieldInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/yield_policy.h, строка 16 · prototype

```
rtc::YieldInterface::~YieldInterface()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024134"></a>

## rtc::YieldInterface::YieldExecution

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/yield_policy.h, строка 17 · prototype

```
void rtc::YieldInterface::YieldExecution()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024135"></a>

## rtc::ScopedYieldPolicy::ScopedYieldPolicy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/yield_policy.h, строка 24 · prototype

```
rtc::ScopedYieldPolicy::ScopedYieldPolicy(YieldInterface * policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024136"></a>

## rtc::ScopedYieldPolicy::ScopedYieldPolicy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/yield_policy.h, строка 25 · prototype

```
rtc::ScopedYieldPolicy::ScopedYieldPolicy(const ScopedYieldPolicy &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024137"></a>

## rtc::ScopedYieldPolicy::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/yield_policy.h, строка 26 · prototype

```
ScopedYieldPolicy & rtc::ScopedYieldPolicy::operator =(const ScopedYieldPolicy &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024138"></a>

## rtc::ScopedYieldPolicy::~ScopedYieldPolicy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/yield_policy.h, строка 27 · prototype

```
rtc::ScopedYieldPolicy::~ScopedYieldPolicy()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024139"></a>

## rtc::ScopedYieldPolicy::YieldExecution

Source/ThirdParty/WebRTC/5414/Include/rtc_base/synchronization/yield_policy.h, строка 30 · prototype

```
void rtc::ScopedYieldPolicy::YieldExecution()
```

Комментарий исходника

```
Will yield as specified by the currently active thread-local yield policy
(which by default is a no-op).
```

<a id="sym-2024140"></a>

## InitCocoaMultiThreading

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/cocoa_threading.h, строка 22 · prototype

```
void InitCocoaMultiThreading()
```

Комментарий исходника

```
If Cocoa is to be used on more than one thread, it must know that the
application is multithreaded.  Since it's possible to enter Cocoa code
from threads created by pthread_thread_create, Cocoa won't necessarily
be aware that the application is multithreaded.  Spawning an NSThread is
enough to get Cocoa to set up for multithreaded operation, so this is done
if necessary before pthread_thread_create spawns any threads.

http://developer.apple.com/documentation/Cocoa/Conceptual/Multithreading/CreatingThreads/chapter_4_section_4.html
```

<a id="sym-2024141"></a>

## webrtc::FileWrapper::OpenReadOnly

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 39 · prototype

```
FileWrapper webrtc::FileWrapper::OpenReadOnly(absl::string_view file_name_utf8)
```

Комментарий исходника

```
Opens a file, in read or write mode. Use the is_open() method on the
returned object to check if the open operation was successful. On failure,
and if `error` is non-null, the system errno value is stored at |*error|.
The file is closed by the destructor.
```

<a id="sym-2024142"></a>

## webrtc::FileWrapper::OpenWriteOnly

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 40 · prototype

```
FileWrapper webrtc::FileWrapper::OpenWriteOnly(absl::string_view file_name_utf8,int * error=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024143"></a>

## webrtc::FileWrapper::FileWrapper

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 43 · prototype

```
webrtc::FileWrapper::FileWrapper()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024144"></a>

## webrtc::FileWrapper::FileWrapper

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 47 · function

```
webrtc::FileWrapper::FileWrapper(FILE * file)
```

AST · строки 47–47

```
47 Инициализирует — : file_(file)
47 Пустое тело функции.
```

<a id="sym-2024145"></a>

## webrtc::FileWrapper::~FileWrapper

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 48 · function

```
webrtc::FileWrapper::~FileWrapper()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает Close()
```

<a id="sym-2024146"></a>

## webrtc::FileWrapper::FileWrapper

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 51 · prototype

```
webrtc::FileWrapper::FileWrapper(const FileWrapper &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024147"></a>

## webrtc::FileWrapper::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 52 · prototype

```
FileWrapper & webrtc::FileWrapper::operator =(const FileWrapper &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024148"></a>

## webrtc::FileWrapper::FileWrapper

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 55 · prototype

```
webrtc::FileWrapper::FileWrapper(FileWrapper &&)
```

Комментарий исходника

```
Support for move semantics.
```

<a id="sym-2024149"></a>

## webrtc::FileWrapper::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 56 · prototype

```
FileWrapper & webrtc::FileWrapper::operator =(FileWrapper &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024150"></a>

## webrtc::FileWrapper::is_open

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 60 · function

```
bool webrtc::FileWrapper::is_open() const
```

Результат определяет оператор != для левого операнда file_ и правого операнда nullptr.

AST · строки 60–60

```
60 Возвращает file_ != nullptr
```

<a id="sym-2024151"></a>

## webrtc::FileWrapper::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 65 · prototype

```
bool webrtc::FileWrapper::Close()
```

Комментарий исходника

```
Closes the file, and implies Flush. Returns true on success, false if
writing buffered data fails. On failure, the file is nevertheless closed.
Calling Close on an already closed file does nothing and returns success.
```

<a id="sym-2024152"></a>

## webrtc::FileWrapper::Release

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 71 · prototype

```
FILE * webrtc::FileWrapper::Release()
```

Комментарий исходника

```
Releases and returns the wrapped file without closing it. This call passes
the ownership of the file to the caller, and the wrapper is no longer
responsible for closing it. Similarly the previously wrapped file is no
longer available for the wrapper to use in any aspect.
```

<a id="sym-2024153"></a>

## webrtc::FileWrapper::Flush

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 75 · prototype

```
bool webrtc::FileWrapper::Flush()
```

Комментарий исходника

```
Write any buffered data to the underlying file. Returns true on success,
false on write error. Note: Flushing when closing, is not required.
```

<a id="sym-2024154"></a>

## webrtc::FileWrapper::Rewind

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 79 · function

```
bool webrtc::FileWrapper::Rewind()
```

Возвращает результат SeekTo с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает SeekTo(0)
```

<a id="sym-2024155"></a>

## webrtc::FileWrapper::SeekRelative

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 84 · prototype

```
bool webrtc::FileWrapper::SeekRelative(int64_t offset)
```

Комментарий исходника

```
TODO(nisse): The seek functions are used only by the WavReader. If that
code is demoted to test code, seek functions can be deleted from this
utility.
Seek relative to current file position.
```

<a id="sym-2024156"></a>

## webrtc::FileWrapper::SeekTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 86 · prototype

```
bool webrtc::FileWrapper::SeekTo(int64_t position)
```

Комментарий исходника

```
Seek to given position.
```

<a id="sym-2024157"></a>

## webrtc::FileWrapper::FileSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 91 · prototype

```
long webrtc::FileWrapper::FileSize()
```

Комментарий исходника

```
Returns the file size or -1 if a size could not be determined.
(A file size might not exists for non-seekable files or file-like
objects, for example /dev/tty on unix.)
```

<a id="sym-2024158"></a>

## webrtc::FileWrapper::Read

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 94 · prototype

```
size_t webrtc::FileWrapper::Read(void * buf,size_t length)
```

Комментарий исходника

```
Returns number of bytes read. Short count indicates EOF or error.
```

<a id="sym-2024159"></a>

## webrtc::FileWrapper::ReadEof

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 99 · prototype

```
bool webrtc::FileWrapper::ReadEof() const
```

Комментарий исходника

```
If the most recent Read() returned a short count, this methods returns true
if the short count was due to EOF, and false it it was due to some i/o
error.
```

<a id="sym-2024160"></a>

## webrtc::FileWrapper::Write

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/file_wrapper.h, строка 104 · prototype

```
bool webrtc::FileWrapper::Write(const void * buf,size_t length)
```

Комментарий исходника

```
Returns true if all data was successfully written (or buffered), or false
if there was an error. Writing buffered data can fail later, and is
reported with return value from Flush or Close.
```

<a id="sym-2024161"></a>

## RTCDispatchQueueCreateWithTarget

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/gcd_helpers.h, строка 21 · prototype

```
DISPATCH_RETURNS_RETAINED DISPATCH_WARN_RESULT DISPATCH_NOTHROW dispatch_queue_t RTCDispatchQueueCreateWithTarget(const char * label,dispatch_queue_attr_t attr,dispatch_queue_t target)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024162"></a>

## webrtc::WarnThatTheCurrentThreadIsProbablyDeadlocked

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system/warn_current_thread_is_deadlocked.h, строка 17 · prototype

```
void webrtc::WarnThatTheCurrentThreadIsProbablyDeadlocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024163"></a>

## rtc::SystemTimeNanos

Source/ThirdParty/WebRTC/5414/Include/rtc_base/system_time.h, строка 20 · prototype

```
int64_t rtc::SystemTimeNanos()
```

Комментарий исходника

```
Returns the actual system time, even if a clock is set for testing.
Useful for timeouts while using a test clock, or for logging.
```

<a id="sym-2024164"></a>

## rtc::TaskQueue::TaskQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue.h, строка 80 · prototype

```
rtc::TaskQueue::TaskQueue(std::unique_ptr<webrtc::TaskQueueBase,webrtc::TaskQueueDeleter> task_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024165"></a>

## rtc::TaskQueue::~TaskQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue.h, строка 82 · prototype

```
rtc::TaskQueue::~TaskQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024166"></a>

## rtc::TaskQueue::TaskQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue.h, строка 84 · prototype

```
rtc::TaskQueue::TaskQueue(const TaskQueue &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024167"></a>

## rtc::TaskQueue::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue.h, строка 85 · prototype

```
TaskQueue & rtc::TaskQueue::operator =(const TaskQueue &)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024168"></a>

## rtc::TaskQueue::IsCurrent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue.h, строка 88 · prototype

```
bool rtc::TaskQueue::IsCurrent() const
```

Комментарий исходника

```
Used for DCHECKing the current queue.
```

<a id="sym-2024169"></a>

## rtc::TaskQueue::Get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue.h, строка 91 · function

```
webrtc::TaskQueueBase * rtc::TaskQueue::Get()
```

AST · строки 91–91

```
91 Возвращает impl_
```

<a id="sym-2024170"></a>

## rtc::TaskQueue::PostTask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue.h, строка 93 · function

```
void rtc::TaskQueue::PostTask(absl::AnyInvocable<void ()&&> task)
```

AST · строки 93–95

```
94 Вызывает impl_->PostTask(std::move(task))
```

<a id="sym-2024171"></a>

## rtc::TaskQueue::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue.h, строка 96 · function

```
void rtc::TaskQueue::PostDelayedTask(absl::AnyInvocable<void ()&&> task,webrtc::TimeDelta delay)
```

AST · строки 96–99

```
98 Вызывает impl_->PostDelayedTask(std::move(task), delay)
```

<a id="sym-2024172"></a>

## rtc::TaskQueue::PostDelayedHighPrecisionTask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue.h, строка 100 · function

```
void rtc::TaskQueue::PostDelayedHighPrecisionTask(absl::AnyInvocable<void ()&&> task,webrtc::TimeDelta delay)
```

AST · строки 100–103

```
102 Вызывает impl_->PostDelayedHighPrecisionTask(std::move(task), delay)
```

<a id="sym-2024173"></a>

## webrtc::SendTask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_for_test.h, строка 27 · function

```
void webrtc::SendTask(TaskQueueBase * task_queue,rtc::FunctionView<void ()> task)
```

AST · строки 27–39

```
29 Если (task_queue->IsCurrent())
30   Вызывает task()
31   Завершает вызов без значения
34 Объявляет — rtc::Event event;
35 Объявляет — absl::Cleanup cleanup = [&event] { event.Set(); };
36 Вызывает task_queue->PostTask([task, cleanup = std::move(cleanup)] { task(); })
37 Вызывает RTC_CHECK(event.Wait(/*give_up_after=*/rtc::Event::kForever, /*warn_after=*/TimeDelta::Seconds(10)))
```

<a id="sym-2024174"></a>

## webrtc::SendTask::__anonfdf52cc90102

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_for_test.h, строка 35 · function

```
webrtc::SendTask::__anonfdf52cc90102
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — [&event]
35 Вызывает event.Set()
```

<a id="sym-2024175"></a>

## webrtc::SendTask::__anonfdf52cc90202

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_for_test.h, строка 36 · function

```
webrtc::SendTask::__anonfdf52cc90202
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [task, cleanup = std::move(cleanup)]
36 Вызывает task()
```

<a id="sym-2024176"></a>

## webrtc::TaskQueueForTest::TaskQueueForTest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_for_test.h, строка 44 · prototype

```
webrtc::TaskQueueForTest::TaskQueueForTest(absl::string_view name="TestQueue",Priority priority=Priority::NORMAL)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024177"></a>

## webrtc::TaskQueueForTest::TaskQueueForTest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_for_test.h, строка 46 · prototype

```
webrtc::TaskQueueForTest::TaskQueueForTest(const TaskQueueForTest &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024178"></a>

## webrtc::TaskQueueForTest::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_for_test.h, строка 47 · prototype

```
TaskQueueForTest & webrtc::TaskQueueForTest::operator =(const TaskQueueForTest &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024179"></a>

## webrtc::TaskQueueForTest::~TaskQueueForTest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_for_test.h, строка 48 · prototype

```
webrtc::TaskQueueForTest::~TaskQueueForTest()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024180"></a>

## webrtc::TaskQueueForTest::SendTask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_for_test.h, строка 52 · function

```
void webrtc::TaskQueueForTest::SendTask(rtc::FunctionView<void ()> task)
```

AST · строки 52–54

```
53 Вызывает ::webrtc::SendTask(Get(), task)
```

<a id="sym-2024181"></a>

## webrtc::TaskQueueForTest::WaitForPreviouslyPostedTasks

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_for_test.h, строка 58 · function

```
void webrtc::TaskQueueForTest::WaitForPreviouslyPostedTasks()
```

AST · строки 58–63

```
59 Вызывает RTC_DCHECK(!Get()->IsCurrent())
62 Вызывает SendTask([]() {})
```

<a id="sym-2024182"></a>

## webrtc::TaskQueueForTest::WaitForPreviouslyPostedTasks::__anonfdf52cc90302

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_for_test.h, строка 62 · function

```
webrtc::TaskQueueForTest::WaitForPreviouslyPostedTasks::__anonfdf52cc90302()
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Пустое тело функции.
```

<a id="sym-2024183"></a>

## webrtc::CreateTaskQueueGcdFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_gcd.h, строка 20 · prototype

```
std::unique_ptr<TaskQueueFactory> webrtc::CreateTaskQueueGcdFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024184"></a>

## webrtc::CreateTaskQueueLibeventFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_libevent.h, строка 20 · prototype

```
std::unique_ptr<TaskQueueFactory> webrtc::CreateTaskQueueLibeventFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024185"></a>

## webrtc::CreateTaskQueueStdlibFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_stdlib.h, строка 20 · prototype

```
std::unique_ptr<TaskQueueFactory> webrtc::CreateTaskQueueStdlibFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024186"></a>

## webrtc::CreateTaskQueueWinFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_queue_win.h, строка 20 · prototype

```
std::unique_ptr<TaskQueueFactory> webrtc::CreateTaskQueueWinFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024187"></a>

## webrtc::webrtc_repeating_task_impl::RepeatingTaskHandleDTraceProbeStart

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 29 · prototype

```
void webrtc::webrtc_repeating_task_impl::RepeatingTaskHandleDTraceProbeStart()
```

Комментарий исходника

```
Methods simplifying external tracing of RepeatingTaskHandle operations.
```

<a id="sym-2024188"></a>

## webrtc::webrtc_repeating_task_impl::RepeatingTaskHandleDTraceProbeDelayedStart

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 30 · prototype

```
void webrtc::webrtc_repeating_task_impl::RepeatingTaskHandleDTraceProbeDelayedStart()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024189"></a>

## webrtc::webrtc_repeating_task_impl::RepeatingTaskImplDTraceProbeRun

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 31 · prototype

```
void webrtc::webrtc_repeating_task_impl::RepeatingTaskImplDTraceProbeRun()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024190"></a>

## webrtc::RepeatingTaskHandle::RepeatingTaskHandle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 42 · prototype

```
webrtc::RepeatingTaskHandle::RepeatingTaskHandle()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024191"></a>

## webrtc::RepeatingTaskHandle::~RepeatingTaskHandle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 43 · prototype

```
webrtc::RepeatingTaskHandle::~RepeatingTaskHandle()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024192"></a>

## webrtc::RepeatingTaskHandle::RepeatingTaskHandle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 44 · prototype

```
webrtc::RepeatingTaskHandle::RepeatingTaskHandle(RepeatingTaskHandle && other)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024193"></a>

## webrtc::RepeatingTaskHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 45 · prototype

```
RepeatingTaskHandle & webrtc::RepeatingTaskHandle::operator =(RepeatingTaskHandle && other)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2024194"></a>

## webrtc::RepeatingTaskHandle::RepeatingTaskHandle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 46 · prototype

```
webrtc::RepeatingTaskHandle::RepeatingTaskHandle(const RepeatingTaskHandle &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024195"></a>

## webrtc::RepeatingTaskHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 47 · prototype

```
RepeatingTaskHandle & webrtc::RepeatingTaskHandle::operator =(const RepeatingTaskHandle &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024196"></a>

## webrtc::RepeatingTaskHandle::Start

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 55 · prototype

```
RepeatingTaskHandle webrtc::RepeatingTaskHandle::Start(TaskQueueBase * task_queue,absl::AnyInvocable<TimeDelta ()> closure,TaskQueueBase::DelayPrecision precision=TaskQueueBase::DelayPrecision::kLow,Clock * clock=Clock::GetRealTimeClock ())
```

Комментарий исходника

```
Start can be used to start a task that will be reposted with a delay
determined by the return value of the provided closure. The actual task is
owned by the TaskQueue and will live until it has been stopped or the
TaskQueue deletes it. It's perfectly fine to destroy the handle while the
task is running, since the repeated task is owned by the TaskQueue.
The tasks are scheduled onto the task queue using the specified precision.
```

<a id="sym-2024197"></a>

## webrtc::RepeatingTaskHandle::DelayedStart

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 63 · prototype

```
RepeatingTaskHandle webrtc::RepeatingTaskHandle::DelayedStart(TaskQueueBase * task_queue,TimeDelta first_delay,absl::AnyInvocable<TimeDelta ()> closure,TaskQueueBase::DelayPrecision precision=TaskQueueBase::DelayPrecision::kLow,Clock * clock=Clock::GetRealTimeClock ())
```

Комментарий исходника

```
DelayedStart is equivalent to Start except that the first invocation of the
closure will be delayed by the given amount.
```

<a id="sym-2024198"></a>

## webrtc::RepeatingTaskHandle::Stop

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 75 · prototype

```
void webrtc::RepeatingTaskHandle::Stop()
```

Комментарий исходника

```
Stops future invocations of the repeating task closure. Can only be called
from the TaskQueue where the task is running. The closure is guaranteed to
not be running after Stop() returns unless Stop() is called from the
closure itself.
```

<a id="sym-2024199"></a>

## webrtc::RepeatingTaskHandle::Running

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 79 · prototype

```
bool webrtc::RepeatingTaskHandle::Running() const
```

Комментарий исходника

```
Returns true until Stop() was called.
Can only be called from the TaskQueue where the task is running.
```

<a id="sym-2024200"></a>

## webrtc::RepeatingTaskHandle::RepeatingTaskHandle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/task_utils/repeating_task.h, строка 82 · function

```
webrtc::RepeatingTaskHandle::RepeatingTaskHandle(rtc::scoped_refptr<PendingTaskSafetyFlag> alive_flag)
```

AST · строки 82–84

```
84 Инициализирует — : repeating_task_(std::move(alive_flag))
84 Пустое тело функции.
```

<a id="sym-2024201"></a>

## rtc::TestCertificateVerifier::TestCertificateVerifier

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_certificate_verifier.h, строка 20 · prototype

```
rtc::TestCertificateVerifier::TestCertificateVerifier()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024202"></a>

## rtc::TestCertificateVerifier::~TestCertificateVerifier

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_certificate_verifier.h, строка 21 · prototype

```
rtc::TestCertificateVerifier::~TestCertificateVerifier()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024203"></a>

## rtc::TestCertificateVerifier::Verify

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_certificate_verifier.h, строка 23 · function

```
bool rtc::TestCertificateVerifier::Verify(const SSLCertificate & certificate)
```

AST · строки 23–26

```
24 Операция — call_count_++
25 Возвращает verify_certificate_
```

<a id="sym-2024204"></a>

## rtc::TestClient::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 29 · prototype

```
rtc::TestClient::Packet::Packet(const SocketAddress & a,const char * b,size_t s,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024205"></a>

## rtc::TestClient::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 33 · prototype

```
rtc::TestClient::Packet::Packet(const Packet & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024206"></a>

## rtc::TestClient::Packet::~Packet

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 34 · prototype

```
rtc::TestClient::Packet::~Packet()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024207"></a>

## rtc::TestClient::TestClient

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 47 · prototype

```
rtc::TestClient::TestClient(std::unique_ptr<AsyncPacketSocket> socket)
```

Комментарий исходника

```
Creates a client that will send and receive with the given socket and
will post itself messages with the given thread.
```

<a id="sym-2024208"></a>

## rtc::TestClient::TestClient

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 51 · prototype

```
rtc::TestClient::TestClient(std::unique_ptr<AsyncPacketSocket> socket,ThreadProcessingFakeClock * fake_clock)
```

Комментарий исходника

```
Create a test client that will use a fake clock. NextPacket needs to wait
for a packet to be received, and thus it needs to advance the fake clock
if the test is using one, rather than just sleeping.
```

<a id="sym-2024209"></a>

## rtc::TestClient::TestClient

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 55 · prototype

```
rtc::TestClient::TestClient(const TestClient &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024210"></a>

## rtc::TestClient::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 56 · prototype

```
TestClient & rtc::TestClient::operator =(const TestClient &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024211"></a>

## rtc::TestClient::address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 58 · function

```
SocketAddress rtc::TestClient::address() const
```

Возвращает результат socket_->GetLocalAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает socket_->GetLocalAddress()
```

<a id="sym-2024212"></a>

## rtc::TestClient::remote_address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 59 · function

```
SocketAddress rtc::TestClient::remote_address() const
```

Возвращает результат socket_->GetRemoteAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает socket_->GetRemoteAddress()
```

<a id="sym-2024213"></a>

## rtc::TestClient::CheckConnState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 62 · prototype

```
bool rtc::TestClient::CheckConnState(AsyncPacketSocket::State state)
```

Комментарий исходника

```
Checks that the socket moves to the specified connect state.
```

<a id="sym-2024214"></a>

## rtc::TestClient::CheckConnected

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 65 · function

```
bool rtc::TestClient::CheckConnected()
```

Возвращает результат CheckConnState с аргументами AsyncPacketSocket::STATE_CONNECTED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–67

```
66 Возвращает CheckConnState(AsyncPacketSocket::STATE_CONNECTED)
```

<a id="sym-2024215"></a>

## rtc::TestClient::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 70 · prototype

```
int rtc::TestClient::Send(const char * buf,size_t size)
```

Комментарий исходника

```
Sends using the clients socket.
```

<a id="sym-2024216"></a>

## rtc::TestClient::SendTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 73 · prototype

```
int rtc::TestClient::SendTo(const char * buf,size_t size,const SocketAddress & dest)
```

Комментарий исходника

```
Sends using the clients socket to the given destination.
```

<a id="sym-2024217"></a>

## rtc::TestClient::NextPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 77 · prototype

```
std::unique_ptr<Packet> rtc::TestClient::NextPacket(int timeout_ms)
```

Комментарий исходника

```
Returns the next packet received by the client or null if none is received
within the specified timeout.
```

<a id="sym-2024218"></a>

## rtc::TestClient::CheckNextPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 81 · prototype

```
bool rtc::TestClient::CheckNextPacket(const char * buf,size_t len,SocketAddress * addr)
```

Комментарий исходника

```
Checks that the next packet has the given contents. Returns the remote
address that the packet was sent from.
```

<a id="sym-2024219"></a>

## rtc::TestClient::CheckNoPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 84 · prototype

```
bool rtc::TestClient::CheckNoPacket()
```

Комментарий исходника

```
Checks that no packets have arrived or will arrive in the next second.
```

<a id="sym-2024220"></a>

## rtc::TestClient::GetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 86 · prototype

```
int rtc::TestClient::GetError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024221"></a>

## rtc::TestClient::SetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 87 · prototype

```
int rtc::TestClient::SetOption(Socket::Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024222"></a>

## rtc::TestClient::ready_to_send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 89 · function

```
bool rtc::TestClient::ready_to_send() const
```

AST · строки 89–89

```
89 Возвращает ready_to_send_count() > 0
```

<a id="sym-2024223"></a>

## rtc::TestClient::ready_to_send_count

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 92 · function

```
int rtc::TestClient::ready_to_send_count() const
```

AST · строки 92–92

```
92 Возвращает ready_to_send_count_
```

<a id="sym-2024224"></a>

## rtc::TestClient::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 98 · prototype

```
Socket::ConnState rtc::TestClient::GetState()
```

Комментарий исходника

```
Workaround for the fact that AsyncPacketSocket::GetConnState doesn't exist.
```

<a id="sym-2024225"></a>

## rtc::TestClient::OnPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 100 · prototype

```
void rtc::TestClient::OnPacket(AsyncPacketSocket * socket,const char * buf,size_t len,const SocketAddress & remote_addr,const int64_t & packet_time_us)
```

Комментарий исходника

```
Slot for packets read on the socket.
```

<a id="sym-2024226"></a>

## rtc::TestClient::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 105 · prototype

```
void rtc::TestClient::OnReadyToSend(AsyncPacketSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024227"></a>

## rtc::TestClient::CheckTimestamp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 106 · prototype

```
bool rtc::TestClient::CheckTimestamp(int64_t packet_timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024228"></a>

## rtc::TestClient::AdvanceTime

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_client.h, строка 107 · prototype

```
void rtc::TestClient::AdvanceTime(int ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024229"></a>

## rtc::TestEchoServer::TestEchoServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_echo_server.h, строка 35 · prototype

```
rtc::TestEchoServer::TestEchoServer(Thread * thread,const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024230"></a>

## rtc::TestEchoServer::TestEchoServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_echo_server.h, строка 38 · prototype

```
rtc::TestEchoServer::TestEchoServer(const TestEchoServer &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024231"></a>

## rtc::TestEchoServer::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_echo_server.h, строка 39 · prototype

```
TestEchoServer & rtc::TestEchoServer::operator =(const TestEchoServer &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024232"></a>

## rtc::TestEchoServer::address

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_echo_server.h, строка 41 · function

```
SocketAddress rtc::TestEchoServer::address() const
```

Возвращает результат server_socket_->GetLocalAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает server_socket_->GetLocalAddress()
```

<a id="sym-2024233"></a>

## rtc::TestEchoServer::OnAccept

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_echo_server.h, строка 44 · function

```
void rtc::TestEchoServer::OnAccept(Socket * socket)
```

AST · строки 44–53

```
45 Объявляет — Socket* raw_socket = socket->Accept(nullptr);
46 Если (raw_socket)
47   Объявляет — AsyncTCPSocket* packet_socket = new AsyncTCPSocket(raw_socket);
48   Вызывает packet_socket->SignalReadPacket.connect(this, &TestEchoServer::OnPacket)
49   Вызывает packet_socket->SubscribeClose( this, [this](AsyncPacketSocket* s, int err) { OnClose(s, err); })
51   Вызывает client_sockets_.push_back(packet_socket)
```

<a id="sym-2024234"></a>

## rtc::TestEchoServer::OnAccept::__anond7e5b0a10102

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_echo_server.h, строка 50 · function

```
rtc::TestEchoServer::OnAccept::__anond7e5b0a10102(AsyncPacketSocket* s, int err)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [this]
50 Вызывает OnClose(s, err)
```

<a id="sym-2024235"></a>

## rtc::TestEchoServer::OnPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_echo_server.h, строка 54 · function

```
void rtc::TestEchoServer::OnPacket(AsyncPacketSocket * socket,const char * buf,size_t size,const SocketAddress & remote_addr,const int64_t &)
```

AST · строки 54–61

```
59 Объявляет — rtc::PacketOptions options;
60 Вызывает socket->Send(buf, size, options)
```

<a id="sym-2024236"></a>

## rtc::TestEchoServer::OnClose

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_echo_server.h, строка 62 · function

```
void rtc::TestEchoServer::OnClose(AsyncPacketSocket * socket,int err)
```

AST · строки 62–68

```
63 Объявляет — ClientList::iterator it = absl::c_find(client_sockets_, socket);
64 Вызывает client_sockets_.erase(it)
67 Вызывает Thread::Current()->PostTask([socket = absl::WrapUnique(socket)] {})
```

<a id="sym-2024237"></a>

## rtc::TestEchoServer::OnClose::__anond7e5b0a10202

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_echo_server.h, строка 67 · function

```
rtc::TestEchoServer::OnClose::__anond7e5b0a10202
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [socket = absl::WrapUnique(socket)]
67 Пустое тело функции.
```

<a id="sym-2024238"></a>

## webrtc::testing::StreamSink::StreamSink

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_utils.h, строка 42 · prototype

```
webrtc::testing::StreamSink::StreamSink()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024239"></a>

## webrtc::testing::StreamSink::Monitor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_utils.h, строка 45 · function

```
void webrtc::testing::StreamSink::Monitor(rtc::Socket * socket)
```

AST · строки 45–52

```
46 Вызывает socket->SignalConnectEvent.connect(this, &StreamSink::OnConnectEvent)
47 Вызывает socket->SignalReadEvent.connect(this, &StreamSink::OnReadEvent)
48 Вызывает socket->SignalWriteEvent.connect(this, &StreamSink::OnWriteEvent)
49 Вызывает socket->SignalCloseEvent.connect(this, &StreamSink::OnCloseEvent)
51 Вызывает events_.erase(socket)
```

<a id="sym-2024240"></a>

## webrtc::testing::StreamSink::Unmonitor

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_utils.h, строка 53 · function

```
void webrtc::testing::StreamSink::Unmonitor(rtc::Socket * socket)
```

AST · строки 53–59

```
54 Вызывает socket->SignalConnectEvent.disconnect(this)
55 Вызывает socket->SignalReadEvent.disconnect(this)
56 Вызывает socket->SignalWriteEvent.disconnect(this)
57 Вызывает socket->SignalCloseEvent.disconnect(this)
58 Вызывает events_.erase(socket)
```

<a id="sym-2024241"></a>

## webrtc::testing::StreamSink::Check

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_utils.h, строка 60 · function

```
bool webrtc::testing::StreamSink::Check(rtc::Socket * socket,StreamSinkEvent event,bool reset=true)
```

Возвращает результат DoCheck с аргументами socket, event, reset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает DoCheck(socket, event, reset)
```

<a id="sym-2024242"></a>

## webrtc::testing::StreamSink::OnConnectEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_utils.h, строка 67 · function

```
void webrtc::testing::StreamSink::OnConnectEvent(rtc::Socket * socket)
```

Передаёт управление AddEvents с аргументами socket, SSE_OPEN. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает AddEvents(socket, SSE_OPEN)
```

<a id="sym-2024243"></a>

## webrtc::testing::StreamSink::OnReadEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_utils.h, строка 68 · function

```
void webrtc::testing::StreamSink::OnReadEvent(rtc::Socket * socket)
```

Передаёт управление AddEvents с аргументами socket, SSE_READ. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает AddEvents(socket, SSE_READ)
```

<a id="sym-2024244"></a>

## webrtc::testing::StreamSink::OnWriteEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_utils.h, строка 69 · function

```
void webrtc::testing::StreamSink::OnWriteEvent(rtc::Socket * socket)
```

Передаёт управление AddEvents с аргументами socket, SSE_WRITE. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает AddEvents(socket, SSE_WRITE)
```

<a id="sym-2024245"></a>

## webrtc::testing::StreamSink::OnCloseEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_utils.h, строка 70 · function

```
void webrtc::testing::StreamSink::OnCloseEvent(rtc::Socket * socket,int error)
```

AST · строки 70–72

```
71 Вызывает AddEvents(socket, (0 == error) ? SSE_CLOSE : SSE_ERROR)
```

<a id="sym-2024246"></a>

## webrtc::testing::StreamSink::AddEvents

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_utils.h, строка 74 · function

```
void webrtc::testing::StreamSink::AddEvents(rtc::Socket * obj,int events)
```

AST · строки 74–81

```
75 Объявляет — EventMap::iterator it = events_.find(obj);
76 Если (events_.end() == it)
77   Вызывает events_.insert(EventMap::value_type(obj, events))
78 Иначе
79   Обновляет it->second операцией |= с events
```

<a id="sym-2024247"></a>

## webrtc::testing::StreamSink::DoCheck

Source/ThirdParty/WebRTC/5414/Include/rtc_base/test_utils.h, строка 82 · function

```
bool webrtc::testing::StreamSink::DoCheck(rtc::Socket * obj,StreamSinkEvent event,bool reset)
```

AST · строки 82–91

```
83 Объявляет — EventMap::iterator it = events_.find(obj);
84 Если ((events_.end() == it) || (0 == (it->second & event)))
85   Возвращает false
87 Если (reset)
88   Обновляет it->second операцией &= с ~event
90 Возвращает true
```

<a id="sym-2024248"></a>

## rtc::Base64::IsBase64Char

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 48 · prototype

```
bool rtc::Base64::IsBase64Char(char ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024249"></a>

## rtc::Base64::GetNextBase64Char

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 56 · prototype

```
bool rtc::Base64::GetNextBase64Char(char ch,char * next_ch)
```

Комментарий исходника

```
Get the char next to the `ch` from the Base64Table.
If the `ch` is the last one in the Base64Table then returns
the first one from the table.
Expects the `ch` be a base64 char.
The result will be saved in `next_ch`.
Returns true on success.
```

<a id="sym-2024250"></a>

## rtc::Base64::IsBase64Encoded

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 60 · prototype

```
bool rtc::Base64::IsBase64Encoded(absl::string_view str)
```

Комментарий исходника

```
Determines whether the given string consists entirely of valid base64
encoded characters.
```

<a id="sym-2024251"></a>

## rtc::Base64::EncodeFromArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 62 · prototype

```
RTC_EXPORT void rtc::Base64::EncodeFromArray(const void * data,size_t len,std::string * result)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-2025.md#sym-2024255)

<a id="sym-2024252"></a>

## rtc::Base64::DecodeFromArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 65 · prototype

```
RTC_EXPORT bool rtc::Base64::DecodeFromArray(const char * data,size_t len,DecodeFlags flags,std::string * result,size_t * data_used)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 89](symbols-2025.md#sym-2024256) · [строка 96](symbols-2025.md#sym-2024257) · [строка 102](symbols-2025.md#sym-2024258)

<a id="sym-2024253"></a>

## rtc::Base64::DecodeFromArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 70 · prototype

```
bool rtc::Base64::DecodeFromArray(const char * data,size_t len,DecodeFlags flags,std::vector<char> * result,size_t * data_used)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 89](symbols-2025.md#sym-2024256) · [строка 96](symbols-2025.md#sym-2024257) · [строка 102](symbols-2025.md#sym-2024258)

<a id="sym-2024254"></a>

## rtc::Base64::DecodeFromArray

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 75 · prototype

```
bool rtc::Base64::DecodeFromArray(const char * data,size_t len,DecodeFlags flags,std::vector<uint8_t> * result,size_t * data_used)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 89](symbols-2025.md#sym-2024256) · [строка 96](symbols-2025.md#sym-2024257) · [строка 102](symbols-2025.md#sym-2024258)

<a id="sym-2024255"></a>

## rtc::Base64::Encode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 82 · function

```
std::string rtc::Base64::Encode(absl::string_view data)
```

AST · строки 82–86

```
83 Объявляет — std::string result;
84 Вызывает EncodeFromArray(data.data(), data.size(), &result)
85 Возвращает result
```

<a id="sym-2024256"></a>

## rtc::Base64::Decode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 87 · function

```
std::string rtc::Base64::Decode(absl::string_view data,DecodeFlags flags)
```

AST · строки 87–91

```
88 Объявляет — std::string result;
89 Вызывает DecodeFromArray(data.data(), data.size(), flags, &result, nullptr)
90 Возвращает result
```

<a id="sym-2024257"></a>

## rtc::Base64::Decode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 92 · function

```
bool rtc::Base64::Decode(absl::string_view data,DecodeFlags flags,std::string * result,size_t * data_used)
```

AST · строки 92–97

```
96 Возвращает DecodeFromArray(data.data(), data.size(), flags, result, data_used)
```

<a id="sym-2024258"></a>

## rtc::Base64::Decode

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 98 · function

```
bool rtc::Base64::Decode(absl::string_view data,DecodeFlags flags,std::vector<char> * result,size_t * data_used)
```

AST · строки 98–103

```
102 Возвращает DecodeFromArray(data.data(), data.size(), flags, result, data_used)
```

<a id="sym-2024259"></a>

## rtc::Base64::GetNextQuantum

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 109 · prototype

```
size_t rtc::Base64::GetNextQuantum(DecodeFlags parse_flags,bool illegal_pads,const char * data,size_t len,size_t * dpos,unsigned char qbuf[4],bool * padded)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024260"></a>

## rtc::Base64::DecodeFromArrayTemplate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/base64/base64.h, строка 117 · prototype

```
bool rtc::Base64::DecodeFromArrayTemplate(const char * data,size_t len,DecodeFlags flags,T * result,size_t * data_used)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024261"></a>

## sigslot::single_threaded::lock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 133 · function

```
void sigslot::single_threaded::lock()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-2024262"></a>

## sigslot::single_threaded::unlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 134 · function

```
void sigslot::single_threaded::unlock()
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-2024263"></a>

## sigslot::multi_threaded_global::multi_threaded_global

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 141 · function

```
sigslot::multi_threaded_global::multi_threaded_global()
```

AST · строки 141–148

```
142 Объявляет — static bool isinitialised = false;
144 Если (!isinitialised)
145   Вызывает InitializeCriticalSection(get_critsec())
146   Записывает в isinitialised значение true
```

<a id="sym-2024264"></a>

## sigslot::multi_threaded_global::lock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 150 · function

```
void sigslot::multi_threaded_global::lock()
```

AST · строки 150–150

```
150 Вызывает EnterCriticalSection(get_critsec())
```

<a id="sym-2024265"></a>

## sigslot::multi_threaded_global::unlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 152 · function

```
void sigslot::multi_threaded_global::unlock()
```

AST · строки 152–152

```
152 Вызывает LeaveCriticalSection(get_critsec())
```

<a id="sym-2024266"></a>

## sigslot::multi_threaded_global::get_critsec

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 155 · function

```
CRITICAL_SECTION * sigslot::multi_threaded_global::get_critsec()
```

AST · строки 155–158

```
156 Объявляет — static CRITICAL_SECTION g_critsec;
157 Возвращает &g_critsec
```

<a id="sym-2024267"></a>

## sigslot::multi_threaded_local::multi_threaded_local

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 163 · function

```
sigslot::multi_threaded_local::multi_threaded_local()
```

Передаёт управление InitializeCriticalSection с аргументами &m_critsec. Сам вызов записан как отдельная инструкция.

AST · строки 163–163

```
163 Вызывает InitializeCriticalSection(&m_critsec)
```

<a id="sym-2024268"></a>

## sigslot::multi_threaded_local::multi_threaded_local

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 165 · function

```
sigslot::multi_threaded_local::multi_threaded_local(const multi_threaded_local &)
```

Передаёт управление InitializeCriticalSection с аргументами &m_critsec. Сам вызов записан как отдельная инструкция.

AST · строки 165–167

```
166 Вызывает InitializeCriticalSection(&m_critsec)
```

<a id="sym-2024269"></a>

## sigslot::multi_threaded_local::~multi_threaded_local

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 169 · function

```
sigslot::multi_threaded_local::~multi_threaded_local()
```

Передаёт управление DeleteCriticalSection с аргументами &m_critsec. Сам вызов записан как отдельная инструкция.

AST · строки 169–169

```
169 Вызывает DeleteCriticalSection(&m_critsec)
```

<a id="sym-2024270"></a>

## sigslot::multi_threaded_local::lock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 171 · function

```
void sigslot::multi_threaded_local::lock()
```

Передаёт управление EnterCriticalSection с аргументами &m_critsec. Сам вызов записан как отдельная инструкция.

AST · строки 171–171

```
171 Вызывает EnterCriticalSection(&m_critsec)
```

<a id="sym-2024271"></a>

## sigslot::multi_threaded_local::unlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 173 · function

```
void sigslot::multi_threaded_local::unlock()
```

Передаёт управление LeaveCriticalSection с аргументами &m_critsec. Сам вызов записан как отдельная инструкция.

AST · строки 173–173

```
173 Вызывает LeaveCriticalSection(&m_critsec)
```

<a id="sym-2024272"></a>

## sigslot::multi_threaded_global::lock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 184 · function

```
void sigslot::multi_threaded_global::lock()
```

AST · строки 184–184

```
184 Вызывает pthread_mutex_lock(get_mutex())
```

<a id="sym-2024273"></a>

## sigslot::multi_threaded_global::unlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 185 · function

```
void sigslot::multi_threaded_global::unlock()
```

AST · строки 185–185

```
185 Вызывает pthread_mutex_unlock(get_mutex())
```

<a id="sym-2024274"></a>

## sigslot::multi_threaded_global::get_mutex

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 188 · prototype

```
pthread_mutex_t * sigslot::multi_threaded_global::get_mutex()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024275"></a>

## sigslot::multi_threaded_local::multi_threaded_local

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 193 · function

```
sigslot::multi_threaded_local::multi_threaded_local()
```

Передаёт управление pthread_mutex_init с аргументами &m_mutex, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 193–193

```
193 Вызывает pthread_mutex_init(&m_mutex, nullptr)
```

<a id="sym-2024276"></a>

## sigslot::multi_threaded_local::multi_threaded_local

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 194 · function

```
sigslot::multi_threaded_local::multi_threaded_local(const multi_threaded_local &)
```

Передаёт управление pthread_mutex_init с аргументами &m_mutex, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 194–196

```
195 Вызывает pthread_mutex_init(&m_mutex, nullptr)
```

<a id="sym-2024277"></a>

## sigslot::multi_threaded_local::~multi_threaded_local

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 197 · function

```
sigslot::multi_threaded_local::~multi_threaded_local()
```

Передаёт управление pthread_mutex_destroy с аргументами &m_mutex. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает pthread_mutex_destroy(&m_mutex)
```

<a id="sym-2024278"></a>

## sigslot::multi_threaded_local::lock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 198 · function

```
void sigslot::multi_threaded_local::lock()
```

Передаёт управление pthread_mutex_lock с аргументами &m_mutex. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает pthread_mutex_lock(&m_mutex)
```

<a id="sym-2024279"></a>

## sigslot::multi_threaded_local::unlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 199 · function

```
void sigslot::multi_threaded_local::unlock()
```

Передаёт управление pthread_mutex_unlock с аргументами &m_mutex. Сам вызов записан как отдельная инструкция.

AST · строки 199–199

```
199 Вызывает pthread_mutex_unlock(&m_mutex)
```

<a id="sym-2024280"></a>

## sigslot::lock_block::lock_block

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 211 · function

```
sigslot::lock_block::lock_block(mt_policy * mtx)
```

AST · строки 211–211

```
211 Инициализирует — : m_mutex(mtx)
211 Вызывает m_mutex->lock()
```

<a id="sym-2024281"></a>

## sigslot::lock_block::~lock_block

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 213 · function

```
sigslot::lock_block::~lock_block()
```

Передаёт управление m_mutex->unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–213

```
213 Вызывает m_mutex->unlock()
```

<a id="sym-2024282"></a>

## sigslot::has_slots_interface::has_slots_interface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 231 · function

```
sigslot::has_slots_interface::has_slots_interface(signal_connect_t conn,signal_disconnect_t disc,disconnect_all_t disc_all)
```

AST · строки 231–236

```
234 Инициализирует — : m_signal_connect(conn), m_signal_disconnect(disc), m_disconnect_all(disc_all)
236 Пустое тело функции.
```

<a id="sym-2024283"></a>

## sigslot::has_slots_interface::~has_slots_interface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 240 · function

```
sigslot::has_slots_interface::~has_slots_interface()
```

AST · строки 240–240

```
240 Пустое тело функции.
```

<a id="sym-2024284"></a>

## sigslot::has_slots_interface::signal_connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 243 · function

```
void sigslot::has_slots_interface::signal_connect(_signal_base_interface * sender)
```

Передаёт управление m_signal_connect с аргументами this, sender. Сам вызов записан как отдельная инструкция.

AST · строки 243–245

```
244 Вызывает m_signal_connect(this, sender)
```

<a id="sym-2024285"></a>

## sigslot::has_slots_interface::signal_disconnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 247 · function

```
void sigslot::has_slots_interface::signal_disconnect(_signal_base_interface * sender)
```

Передаёт управление m_signal_disconnect с аргументами this, sender. Сам вызов записан как отдельная инструкция.

AST · строки 247–249

```
248 Вызывает m_signal_disconnect(this, sender)
```

<a id="sym-2024286"></a>

## sigslot::has_slots_interface::disconnect_all

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 251 · function

```
void sigslot::has_slots_interface::disconnect_all()
```

Передаёт управление m_disconnect_all с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 251–251

```
251 Вызывает m_disconnect_all(this)
```

<a id="sym-2024287"></a>

## sigslot::_signal_base_interface::_signal_base_interface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 266 · function

```
sigslot::_signal_base_interface::_signal_base_interface(slot_disconnect_t disc,slot_duplicate_t dupl)
```

AST · строки 266–267

```
267 Инициализирует — : m_slot_disconnect(disc), m_slot_duplicate(dupl)
267 Пустое тело функции.
```

<a id="sym-2024288"></a>

## sigslot::_signal_base_interface::~_signal_base_interface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 269 · function

```
sigslot::_signal_base_interface::~_signal_base_interface()
```

AST · строки 269–269

```
269 Пустое тело функции.
```

<a id="sym-2024289"></a>

## sigslot::_signal_base_interface::slot_disconnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 272 · function

```
void sigslot::_signal_base_interface::slot_disconnect(has_slots_interface * pslot)
```

Передаёт управление m_slot_disconnect с аргументами this, pslot. Сам вызов записан как отдельная инструкция.

AST · строки 272–274

```
273 Вызывает m_slot_disconnect(this, pslot)
```

<a id="sym-2024290"></a>

## sigslot::_signal_base_interface::slot_duplicate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 276 · function

```
void sigslot::_signal_base_interface::slot_duplicate(const has_slots_interface * poldslot,has_slots_interface * pnewslot)
```

Передаёт управление m_slot_duplicate с аргументами this, poldslot, pnewslot. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает m_slot_duplicate(this, poldslot, pnewslot)
```

<a id="sym-2024291"></a>

## sigslot::_opaque_connection::_opaque_connection

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 303 · function

```
sigslot::_opaque_connection::_opaque_connection(DestT * pd,void (DestT::* pm)(Args...))
```

AST с фрагментами · строки 303–314

```
303 Инициализирует — : pdest(pd)
304 Операция — typedef void (DestT::*pm_t)(Args...);
305 Операция — static_assert(sizeof(pm_t) <= sizeof(pmethod), "Size of slot function pointer too large.");
308 Вызывает std::memcpy(pmethod, &pm, sizeof(pm_t))
310 Операция — typedef void (*em_t)(const _opaque_connection* self, Args...);
311 Объявляет — union_caster<em_t, emit_t> caster2;
312 Записывает в caster2.from значение &_opaque_connection::emitter<DestT, Args...>
313 Записывает в pemit значение caster2.to
```

<a id="sym-2024292"></a>

## sigslot::_opaque_connection::getdest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 316 · function

```
has_slots_interface * sigslot::_opaque_connection::getdest() const
```

AST · строки 316–316

```
316 Возвращает pdest
```

<a id="sym-2024293"></a>

## sigslot::_opaque_connection::duplicate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 318 · function

```
_opaque_connection sigslot::_opaque_connection::duplicate(has_slots_interface * newtarget) const
```

AST · строки 318–322

```
319 Объявляет — _opaque_connection res = *this;
320 Записывает в res.pdest значение newtarget
321 Возвращает res
```

<a id="sym-2024294"></a>

## sigslot::_opaque_connection::emit

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 327 · function

```
void sigslot::_opaque_connection::emit(Args...args) const
```

AST · строки 327–332

```
328 Операция — typedef void (*em_t)(const _opaque_connection*, Args...);
329 Объявляет — union_caster<emit_t, em_t> caster;
330 Записывает в caster.from значение pemit
331 Вызывает (caster.to)(this, args...)
```

<a id="sym-2024295"></a>

## sigslot::_opaque_connection::emitter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 336 · function

```
void sigslot::_opaque_connection::emitter(const _opaque_connection * self,Args...args)
```

AST с фрагментами · строки 336–343

```
337 Операция — typedef void (DestT::*pm_t)(Args...);
338 Объявляет — pm_t pm;
339 Операция — static_assert(sizeof(pm_t) <= sizeof(pmethod), "Size of slot function pointer too large.");
341 Вызывает std::memcpy(&pm, self->pmethod, sizeof(pm_t))
342 Вызывает (static_cast<DestT*>(self->pdest)->*(pm))(args...)
```

<a id="sym-2024296"></a>

## sigslot::_signal_base::_signal_base

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 351 · function

```
sigslot::_signal_base::_signal_base()
```

AST · строки 351–354

```
352 Инициализирует — : _signal_base_interface(&_signal_base::do_slot_disconnect, &_signal_base::do_slot_duplicate), m_current_iterator(m_connected_slots.end())
354 Пустое тело функции.
```

<a id="sym-2024297"></a>

## sigslot::_signal_base::~_signal_base

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 356 · function

```
sigslot::_signal_base::~_signal_base()
```

Передаёт управление disconnect_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 356–356

```
356 Вызывает disconnect_all()
```

<a id="sym-2024298"></a>

## sigslot::_signal_base::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 359 · prototype

```
_signal_base & sigslot::_signal_base::operator =(_signal_base const & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024299"></a>

## sigslot::_signal_base::_signal_base

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 362 · function

```
sigslot::_signal_base::_signal_base(const _signal_base & o)
```

AST · строки 362–371

```
363 Инициализирует — : _signal_base_interface(&_signal_base::do_slot_disconnect, &_signal_base::do_slot_duplicate), m_current_iterator(m_connected_slots.end())
366 Объявляет — lock_block<mt_policy> lock(this);
367 Перебор — for (const auto& connection : o.m_connected_slots)
368   Вызывает connection.getdest()->signal_connect(this)
369   Вызывает m_connected_slots.push_back(connection)
```

<a id="sym-2024300"></a>

## sigslot::_signal_base::is_empty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 373 · function

```
bool sigslot::_signal_base::is_empty()
```

AST · строки 373–376

```
374 Объявляет — lock_block<mt_policy> lock(this);
375 Возвращает m_connected_slots.empty()
```

<a id="sym-2024301"></a>

## sigslot::_signal_base::disconnect_all

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 378 · function

```
void sigslot::_signal_base::disconnect_all()
```

AST · строки 378–390

```
379 Объявляет — lock_block<mt_policy> lock(this);
381 Цикл с условием — while (!m_connected_slots.empty())
382   Объявляет — has_slots_interface* pdest = m_connected_slots.front().getdest();
383   Вызывает m_connected_slots.pop_front()
384   Вызывает pdest->signal_disconnect(static_cast<_signal_base_interface*>(this))
389 Записывает в m_current_iterator значение m_connected_slots.end()
```

<a id="sym-2024302"></a>

## sigslot::_signal_base::connected

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 393 · function

```
bool sigslot::_signal_base::connected(has_slots_interface * pclass)
```

AST · строки 393–403

```
394 Объявляет — lock_block<mt_policy> lock(this);
395 Объявляет — connections_list::const_iterator it = m_connected_slots.begin();
396 Объявляет — connections_list::const_iterator itEnd = m_connected_slots.end();
397 Цикл с условием — while (it != itEnd)
398   Если (it->getdest() == pclass)
399     Возвращает true
400   Операция — ++it
402 Возвращает false
```

<a id="sym-2024303"></a>

## sigslot::_signal_base::disconnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 406 · function

```
void sigslot::_signal_base::disconnect(has_slots_interface * pclass)
```

AST · строки 406–425

```
407 Объявляет — lock_block<mt_policy> lock(this);
408 Объявляет — connections_list::iterator it = m_connected_slots.begin();
409 Объявляет — connections_list::iterator itEnd = m_connected_slots.end();
411 Цикл с условием — while (it != itEnd)
412   Если (it->getdest() == pclass)
415     Если (m_current_iterator == it)
416       Записывает в m_current_iterator значение m_connected_slots.erase(it)
417     Иначе
418       Вызывает m_connected_slots.erase(it)
420     Вызывает pclass->signal_disconnect(static_cast<_signal_base_interface*>(this))
421     Завершает вызов без значения
423   Операция — ++it
```

<a id="sym-2024304"></a>

## sigslot::_signal_base::do_slot_disconnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 428 · function

```
void sigslot::_signal_base::do_slot_disconnect(_signal_base_interface * p,has_slots_interface * pslot)
```

AST · строки 428–451

```
430 Объявляет — _signal_base* const self = static_cast<_signal_base*>(p);
431 Объявляет — lock_block<mt_policy> lock(self);
432 Объявляет — connections_list::iterator it = self->m_connected_slots.begin();
433 Объявляет — connections_list::iterator itEnd = self->m_connected_slots.end();
435 Цикл с условием — while (it != itEnd)
436   Объявляет — connections_list::iterator itNext = it;
437   Операция — ++itNext
439   Если (it->getdest() == pslot)
442     Если (self->m_current_iterator == it)
443       Записывает в self->m_current_iterator значение self->m_connected_slots.erase(it)
444     Иначе
445       Вызывает self->m_connected_slots.erase(it)
449   Записывает в it значение itNext
```

<a id="sym-2024305"></a>

## sigslot::_signal_base::do_slot_duplicate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 453 · function

```
void sigslot::_signal_base::do_slot_duplicate(_signal_base_interface * p,const has_slots_interface * oldtarget,has_slots_interface * newtarget)
```

AST · строки 453–468

```
456 Объявляет — _signal_base* const self = static_cast<_signal_base*>(p);
457 Объявляет — lock_block<mt_policy> lock(self);
458 Объявляет — connections_list::iterator it = self->m_connected_slots.begin();
459 Объявляет — connections_list::iterator itEnd = self->m_connected_slots.end();
461 Цикл с условием — while (it != itEnd)
462   Если (it->getdest() == oldtarget)
463     Вызывает self->m_connected_slots.push_back(it->duplicate(newtarget))
466   Операция — ++it
```

<a id="sym-2024306"></a>

## sigslot::has_slots::has_slots

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 486 · function

```
sigslot::has_slots::has_slots()
```

AST · строки 486–489

```
487 Инициализирует — : has_slots_interface(&has_slots::do_signal_connect, &has_slots::do_signal_disconnect, &has_slots::do_disconnect_all)
489 Пустое тело функции.
```

<a id="sym-2024307"></a>

## sigslot::has_slots::has_slots

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 491 · function

```
sigslot::has_slots::has_slots(has_slots const & o)
```

AST · строки 491–500

```
492 Инициализирует — : has_slots_interface(&has_slots::do_signal_connect, &has_slots::do_signal_disconnect, &has_slots::do_disconnect_all)
495 Объявляет — lock_block<mt_policy> lock(this);
496 Перебор — for (auto* sender : o.m_senders)
497   Вызывает sender->slot_duplicate(&o, this)
498   Вызывает m_senders.insert(sender)
```

<a id="sym-2024308"></a>

## sigslot::has_slots::~has_slots

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 502 · function

```
sigslot::has_slots::~has_slots()
```

Передаёт управление this->disconnect_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 502–502

```
502 Вызывает this->disconnect_all()
```

<a id="sym-2024309"></a>

## sigslot::has_slots::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 505 · prototype

```
has_slots & sigslot::has_slots::operator =(has_slots const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024310"></a>

## sigslot::has_slots::do_signal_connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 507 · function

```
void sigslot::has_slots::do_signal_connect(has_slots_interface * p,_signal_base_interface * sender)
```

AST · строки 507–512

```
509 Объявляет — has_slots* const self = static_cast<has_slots*>(p);
510 Объявляет — lock_block<mt_policy> lock(self);
511 Вызывает self->m_senders.insert(sender)
```

<a id="sym-2024311"></a>

## sigslot::has_slots::do_signal_disconnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 514 · function

```
void sigslot::has_slots::do_signal_disconnect(has_slots_interface * p,_signal_base_interface * sender)
```

AST · строки 514–519

```
516 Объявляет — has_slots* const self = static_cast<has_slots*>(p);
517 Объявляет — lock_block<mt_policy> lock(self);
518 Вызывает self->m_senders.erase(sender)
```

<a id="sym-2024312"></a>

## sigslot::has_slots::do_disconnect_all

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 521 · function

```
void sigslot::has_slots::do_disconnect_all(has_slots_interface * p)
```

AST · строки 521–536

```
522 Объявляет — has_slots* const self = static_cast<has_slots*>(p);
523 Объявляет — lock_block<mt_policy> lock(self);
524 Цикл с условием — while (!self->m_senders.empty())
525   Объявляет — std::set<_signal_base_interface*> senders;
526   Вызывает senders.swap(self->m_senders)
527   Объявляет — const_iterator it = senders.begin();
528   Объявляет — const_iterator itEnd = senders.end();
530   Цикл с условием — while (it != itEnd)
531     Объявляет — _signal_base_interface* s = *it;
532     Операция — ++it
533     Вызывает s->slot_disconnect(p)
```

<a id="sym-2024313"></a>

## sigslot::signal_with_thread_policy::signal_with_thread_policy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 551 · function

```
sigslot::signal_with_thread_policy::signal_with_thread_policy()
```

AST · строки 551–551

```
551 Пустое тело функции.
```

<a id="sym-2024314"></a>

## sigslot::signal_with_thread_policy::connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 554 · function

```
void sigslot::signal_with_thread_policy::connect(desttype * pclass,void (desttype::* pmemfun)(Args...))
```

AST · строки 554–558

```
555 Объявляет — lock_block<mt_policy> lock(this);
556 Вызывает this->m_connected_slots.push_back(_opaque_connection(pclass, pmemfun))
557 Вызывает pclass->signal_connect(static_cast<_signal_base_interface*>(this))
```

<a id="sym-2024315"></a>

## sigslot::signal_with_thread_policy::emit

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 560 · function

```
void sigslot::signal_with_thread_policy::emit(Args...args)
```

AST · строки 560–568

```
561 Объявляет — lock_block<mt_policy> lock(this);
562 Записывает в this->m_current_iterator значение this->m_connected_slots.begin()
563 Цикл с условием — while (this->m_current_iterator != this->m_connected_slots.end())
564   Объявляет — _opaque_connection const& conn = *this->m_current_iterator;
565   Операция — ++(this->m_current_iterator)
566   Вызывает conn.emit<Args...>(args...)
```

<a id="sym-2024316"></a>

## sigslot::signal_with_thread_policy::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/third_party/sigslot/sigslot.h, строка 570 · function

```
void sigslot::signal_with_thread_policy::operator ()(Args...args)
```

Передаёт управление emit с аргументами args.... Сам вызов записан как отдельная инструкция.

AST · строки 570–570

```
570 Вызывает emit(args...)
```

<a id="sym-2024317"></a>

## rtc::ThreadManager::Instance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 89 · prototype

```
ThreadManager * rtc::ThreadManager::Instance()
```

Комментарий исходника

```
Singleton, constructor and destructor are private.
```

<a id="sym-2024318"></a>

## rtc::ThreadManager::Add

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 91 · prototype

```
void rtc::ThreadManager::Add(Thread * message_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024319"></a>

## rtc::ThreadManager::Remove

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 92 · prototype

```
void rtc::ThreadManager::Remove(Thread * message_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024320"></a>

## rtc::ThreadManager::ProcessAllMessageQueuesForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 97 · prototype

```
void rtc::ThreadManager::ProcessAllMessageQueuesForTesting()
```

Комментарий исходника

```
For testing purposes, for use with a simulated clock.
Ensures that all message queues have processed delayed messages
up until the current point in time.
```

<a id="sym-2024321"></a>

## rtc::ThreadManager::CurrentThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 99 · prototype

```
Thread * rtc::ThreadManager::CurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024322"></a>

## rtc::ThreadManager::SetCurrentThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 100 · prototype

```
void rtc::ThreadManager::SetCurrentThread(Thread * thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024323"></a>

## rtc::ThreadManager::ChangeCurrentThreadForTest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 103 · prototype

```
void rtc::ThreadManager::ChangeCurrentThreadForTest(Thread * thread)
```

Комментарий исходника

```
Allows changing the current thread, this is intended for tests where we
want to simulate multiple threads running on a single physical thread.
```

<a id="sym-2024324"></a>

## rtc::ThreadManager::WrapCurrentThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 118 · prototype

```
Thread * rtc::ThreadManager::WrapCurrentThread()
```

Комментарий исходника

```
Returns a thread object with its thread_ ivar set
to whatever the OS uses to represent the thread.
If there already *is* a Thread object corresponding to this thread,
this method will return that.  Otherwise it creates a new Thread
object whose wrapped() method will return true, and whose
handle will, on Win32, be opened with only synchronization privileges -
if you need more privilegs, rather than changing this method, please
write additional code to adjust the privileges, or call a different
factory method of your own devising, because this one gets used in
unexpected contexts (like inside browser plugins) and it would be a
shame to break it.  It is also conceivable on Win32 that we won't even
be able to get synchronization privileges, in which case the result
will have a null handle.
```

<a id="sym-2024325"></a>

## rtc::ThreadManager::UnwrapCurrentThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 119 · prototype

```
void rtc::ThreadManager::UnwrapCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024326"></a>

## rtc::ThreadManager::RegisterSendAndCheckForCycles

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 125 · prototype

```
void rtc::ThreadManager::RegisterSendAndCheckForCycles(Thread * source,Thread * target)
```

Комментарий исходника

```
Registers that a Send operation is to be performed between `source` and
`target`, while checking that this does not cause a send cycle that could
potentially cause a deadlock.
```

<a id="sym-2024327"></a>

## rtc::ThreadManager::ThreadManager

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 129 · prototype

```
rtc::ThreadManager::ThreadManager()
```

Вхождение вызова · строки 129–129

```
129 В теле другой функции вызывается ThreadManager(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2024328"></a>

## rtc::ThreadManager::~ThreadManager

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 130 · prototype

```
rtc::ThreadManager::~ThreadManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024329"></a>

## rtc::ThreadManager::ThreadManager

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 132 · prototype

```
rtc::ThreadManager::ThreadManager(const ThreadManager &)
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024330"></a>

## rtc::ThreadManager::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 133 · prototype

```
ThreadManager & rtc::ThreadManager::operator =(const ThreadManager &)
```

Явное объявление · строки 133–133

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024331"></a>

## rtc::ThreadManager::SetCurrentThreadInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 135 · prototype

```
void rtc::ThreadManager::SetCurrentThreadInternal(Thread * thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024332"></a>

## rtc::ThreadManager::AddInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 136 · prototype

```
void rtc::ThreadManager::AddInternal(Thread * message_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024333"></a>

## rtc::ThreadManager::RemoveInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 137 · prototype

```
void rtc::ThreadManager::RemoveInternal(Thread * message_queue)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024334"></a>

## rtc::ThreadManager::ProcessAllMessageQueuesInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 138 · prototype

```
void rtc::ThreadManager::ProcessAllMessageQueuesInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024335"></a>

## rtc::ThreadManager::RemoveFromSendGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 140 · prototype

```
void rtc::ThreadManager::RemoveFromSendGraph(Thread * thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024336"></a>

## rtc::ThreadManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 144 · prototype

```
std::vector<Thread * > message_queues_ rtc::ThreadManager::RTC_GUARDED_BY(crit_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
This list contains all live Threads.
```

<a id="sym-2024337"></a>

## rtc::ThreadManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 150 · prototype

```
size_t processing_ rtc::ThreadManager::RTC_GUARDED_BY(crit_)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024338"></a>

## rtc::ThreadManager::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 155 · prototype

```
std::map<Thread *,std::set<Thread * >> send_graph_ rtc::ThreadManager::RTC_GUARDED_BY(crit_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Represents all thread seand actions by storing all send targets per thread.
This is used by RegisterSendAndCheckForCycles. This graph has no cycles
since we will trigger a CHECK failure if a cycle is introduced.
```

<a id="sym-2024339"></a>

## rtc::Thread::Thread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 178 · prototype

```
rtc::Thread::Thread(SocketServer * ss)
```

Комментарий исходника

```
Create a new Thread and optionally assign it to the passed
SocketServer. Subclasses that override Clear should pass false for
init_queue and call DoInit() from their constructor to prevent races
with the ThreadManager using the object while the vtable is still
being created.
```

<a id="sym-2024340"></a>

## rtc::Thread::Thread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 179 · prototype

```
rtc::Thread::Thread(std::unique_ptr<SocketServer> ss)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024341"></a>

## rtc::Thread::Thread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 184 · prototype

```
rtc::Thread::Thread(SocketServer * ss,bool do_init)
```

Комментарий исходника

```
Constructors meant for subclasses; they should call DoInit themselves and
pass false for `do_init`, so that DoInit is called only on the fully
instantiated class, which avoids a vptr data race.
```

<a id="sym-2024342"></a>

## rtc::Thread::Thread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 185 · prototype

```
rtc::Thread::Thread(std::unique_ptr<SocketServer> ss,bool do_init)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024343"></a>

## rtc::Thread::Thread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 198 · prototype

```
rtc::Thread::Thread(const Thread &)
```

Явное объявление · строки 198–198

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024344"></a>

## rtc::Thread::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 199 · prototype

```
Thread & rtc::Thread::operator =(const Thread &)
```

Явное объявление · строки 199–199

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024345"></a>

## rtc::Thread::CreateWithSocketServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 201 · prototype

```
std::unique_ptr<Thread> rtc::Thread::CreateWithSocketServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024346"></a>

## rtc::Thread::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 202 · prototype

```
std::unique_ptr<Thread> rtc::Thread::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024347"></a>

## rtc::Thread::Current

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 203 · prototype

```
Thread * rtc::Thread::Current()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1002](symbols-2021.md#sym-2020946) · [строка 1025](symbols-2021.md#sym-2020949)

<a id="sym-2024348"></a>

## rtc::Thread::ScopedDisallowBlockingCalls::ScopedDisallowBlockingCalls

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 211 · prototype

```
rtc::Thread::ScopedDisallowBlockingCalls::ScopedDisallowBlockingCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024349"></a>

## rtc::Thread::ScopedDisallowBlockingCalls::ScopedDisallowBlockingCalls

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 212 · prototype

```
rtc::Thread::ScopedDisallowBlockingCalls::ScopedDisallowBlockingCalls(const ScopedDisallowBlockingCalls &)
```

Явное объявление · строки 212–212

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024350"></a>

## rtc::Thread::ScopedDisallowBlockingCalls::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 213 · prototype

```
ScopedDisallowBlockingCalls & rtc::Thread::ScopedDisallowBlockingCalls::operator =(const ScopedDisallowBlockingCalls &)
```

Явное объявление · строки 213–213

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024351"></a>

## rtc::Thread::ScopedDisallowBlockingCalls::~ScopedDisallowBlockingCalls

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 215 · prototype

```
rtc::Thread::ScopedDisallowBlockingCalls::~ScopedDisallowBlockingCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024352"></a>

## rtc::Thread::ScopedCountBlockingCalls::ScopedCountBlockingCalls

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 225 · prototype

```
rtc::Thread::ScopedCountBlockingCalls::ScopedCountBlockingCalls(std::function<void (uint32_t,uint32_t)> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024353"></a>

## rtc::Thread::ScopedCountBlockingCalls::ScopedCountBlockingCalls

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 226 · prototype

```
rtc::Thread::ScopedCountBlockingCalls::ScopedCountBlockingCalls(const ScopedDisallowBlockingCalls &)
```

Явное объявление · строки 226–226

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024354"></a>

## rtc::Thread::ScopedCountBlockingCalls::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 227 · prototype

```
ScopedCountBlockingCalls & rtc::Thread::ScopedCountBlockingCalls::operator =(const ScopedDisallowBlockingCalls &)
```

Явное объявление · строки 227–227

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024355"></a>

## rtc::Thread::ScopedCountBlockingCalls::~ScopedCountBlockingCalls

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 229 · prototype

```
rtc::Thread::ScopedCountBlockingCalls::~ScopedCountBlockingCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024356"></a>

## rtc::Thread::ScopedCountBlockingCalls::GetBlockingCallCount

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 231 · prototype

```
uint32_t rtc::Thread::ScopedCountBlockingCalls::GetBlockingCallCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024357"></a>

## rtc::Thread::ScopedCountBlockingCalls::GetCouldBeBlockingCallCount

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 232 · prototype

```
uint32_t rtc::Thread::ScopedCountBlockingCalls::GetCouldBeBlockingCallCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024358"></a>

## rtc::Thread::ScopedCountBlockingCalls::GetTotalBlockedCallCount

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 233 · prototype

```
uint32_t rtc::Thread::ScopedCountBlockingCalls::GetTotalBlockedCallCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024359"></a>

## rtc::Thread::ScopedCountBlockingCalls::set_minimum_call_count_for_callback

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 235 · function

```
void rtc::Thread::ScopedCountBlockingCalls::set_minimum_call_count_for_callback(uint32_t minimum)
```

Выполняет присваивание min_blocking_calls_for_callback_ из minimum. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–237

```
236 Записывает в min_blocking_calls_for_callback_ значение minimum
```

<a id="sym-2024360"></a>

## rtc::Thread::GetBlockingCallCount

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 251 · prototype

```
uint32_t rtc::Thread::GetBlockingCallCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024361"></a>

## rtc::Thread::GetCouldBeBlockingCallCount

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 252 · prototype

```
uint32_t rtc::Thread::GetCouldBeBlockingCallCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024362"></a>

## rtc::Thread::socketserver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 255 · prototype

```
SocketServer * rtc::Thread::socketserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024363"></a>

## rtc::Thread::Quit

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 263 · prototype

```
void rtc::Thread::Quit()
```

Комментарий исходника

```
Note: The behavior of Thread has changed.  When a thread is stopped,
futher Posts and Sends will fail.  However, any pending Sends and *ready*
Posts (as opposed to unexpired delayed Posts) will be delivered before
Get (or Peek) returns false.  By guaranteeing delivery of those messages,
we eliminate the race condition when an MessageHandler and Thread
may be destroyed independently of each other.
```

<a id="sym-2024364"></a>

## rtc::Thread::IsQuitting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 264 · prototype

```
bool rtc::Thread::IsQuitting()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024365"></a>

## rtc::Thread::Restart

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 265 · prototype

```
void rtc::Thread::Restart()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024366"></a>

## rtc::Thread::IsProcessingMessagesForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 269 · prototype

```
bool rtc::Thread::IsProcessingMessagesForTesting()
```

Комментарий исходника

```
Not all message queues actually process messages (such as SignalThread).
In those cases, it's important to know, before posting, that it won't be
Processed.  Normally, this would be true until IsQuitting() is true.
```

<a id="sym-2024367"></a>

## rtc::Thread::GetDelay

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 272 · prototype

```
int rtc::Thread::GetDelay()
```

Комментарий исходника

```
Amount of time until the next message can be retrieved
```

<a id="sym-2024368"></a>

## rtc::Thread::empty

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 274 · function

```
bool rtc::Thread::empty() const
```

AST · строки 274–274

```
274 Возвращает size() == 0u
```

<a id="sym-2024369"></a>

## rtc::Thread::size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 275 · function

```
size_t rtc::Thread::size() const
```

AST · строки 275–278

```
276 Объявляет — webrtc::MutexLock lock(&mutex_);
277 Возвращает messages_.size() + delayed_messages_.size()
```

<a id="sym-2024370"></a>

## rtc::Thread::IsCurrent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 280 · prototype

```
bool rtc::Thread::IsCurrent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024371"></a>

## rtc::Thread::SleepMs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 285 · prototype

```
bool rtc::Thread::SleepMs(int millis)
```

Комментарий исходника

```
Sleeps the calling thread for the specified number of milliseconds, during
which time no processing is performed. Returns false if sleeping was
interrupted by a signal (POSIX only).
```

<a id="sym-2024372"></a>

## rtc::Thread::name

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 289 · function

```
const std::string & rtc::Thread::name() const
```

Границы Ctags · строки 289–289

```
289 Возвращает name_
```

<a id="sym-2024373"></a>

## rtc::Thread::SetName

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 290 · prototype

```
bool rtc::Thread::SetName(absl::string_view name,const void * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024374"></a>

## rtc::Thread::GetAffinityMask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 293 · prototype

```
absl::optional<ThreadAffinityMask> rtc::Thread::GetAffinityMask() const
```

Комментарий исходника

```
Sets thread affinitt mask
```

<a id="sym-2024375"></a>

## rtc::Thread::SetAffinityMask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 294 · prototype

```
void rtc::Thread::SetAffinityMask(absl::optional<ThreadAffinityMask> affinity_mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024376"></a>

## rtc::Thread::SetDispatchWarningMs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 299 · prototype

```
void rtc::Thread::SetDispatchWarningMs(int deadline)
```

Комментарий исходника

```
Sets the expected processing time in ms. The thread will write
log messages when Dispatch() takes more time than this.
Default is 50 ms.
```

<a id="sym-2024377"></a>

## rtc::Thread::Start

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 302 · prototype

```
bool rtc::Thread::Start()
```

Комментарий исходника

```
Starts the execution of the thread.
```

<a id="sym-2024378"></a>

## rtc::Thread::Stop

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 308 · prototype

```
void rtc::Thread::Stop()
```

Комментарий исходника

```
Tells the thread to stop and waits until it is joined.
Never call Stop on the current thread.  Instead use the inherited Quit
function which will exit the base Thread without terminating the
underlying OS thread.
```

<a id="sym-2024379"></a>

## rtc::Thread::Run

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 313 · prototype

```
void rtc::Thread::Run()
```

Комментарий исходника

```
By default, Thread::Run() calls ProcessMessages(kForever).  To do other
work, override Run().  To receive and dispatch messages, call
ProcessMessages occasionally.
```

<a id="sym-2024380"></a>

## rtc::Thread::BlockingCall

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 322 · prototype

```
void rtc::Thread::BlockingCall(FunctionView<void ()> functor)
```

Комментарий исходника

```
Convenience method to invoke a functor on another thread.
Blocks the current thread until execution is complete.
Ex: thread.BlockingCall([&] { result = MyFunctionReturningBool(); });
NOTE: This function can only be called when synchronous calls are allowed.
See ScopedDisallowBlockingCalls for details.
NOTE: Blocking calls are DISCOURAGED, consider if what you're doing can
be achieved with PostTask() and callbacks instead.
```

<a id="sym-2024381"></a>

## rtc::Thread::BlockingCall

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 327 · function

```
ReturnT rtc::Thread::BlockingCall(Functor && functor)
```

AST · строки 327–331

```
328 Объявляет — ReturnT result;
329 Вызывает BlockingCall([&] { result = std::forward<Functor>(functor)(); })
330 Возвращает result
```

<a id="sym-2024382"></a>

## rtc::Thread::BlockingCall::__anon762156450102

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 329 · function

```
rtc::Thread::BlockingCall::__anon762156450102
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [&]
329 Записывает в result значение std::forward<Functor>(functor)()
```

<a id="sym-2024383"></a>

## rtc::Thread::AllowInvokesToThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 337 · prototype

```
void rtc::Thread::AllowInvokesToThread(Thread * thread)
```

Комментарий исходника

```
Allows BlockingCall to specified `thread`. Thread never will be
dereferenced and will be used only for reference-based comparison, so
instance can be safely deleted. If NDEBUG is defined and RTC_DCHECK_IS_ON
is undefined do nothing.
```

<a id="sym-2024384"></a>

## rtc::Thread::DisallowAllInvokes

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 340 · prototype

```
void rtc::Thread::DisallowAllInvokes()
```

Комментарий исходника

```
If NDEBUG is defined and RTC_DCHECK_IS_ON is undefined do nothing.
```

<a id="sym-2024385"></a>

## rtc::Thread::IsInvokeToThreadAllowed

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 346 · prototype

```
bool rtc::Thread::IsInvokeToThreadAllowed(rtc::Thread * target)
```

Комментарий исходника

```
Returns true if `target` was allowed by AllowInvokesToThread() or if no
calls were made to AllowInvokesToThread and DisallowAllInvokes. Otherwise
returns false.
If NDEBUG is defined and RTC_DCHECK_IS_ON is undefined always returns
true.
```

<a id="sym-2024386"></a>

## rtc::Thread::Delete

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 349 · prototype

```
void rtc::Thread::Delete()
```

Комментарий исходника

```
From TaskQueueBase
```

<a id="sym-2024387"></a>

## rtc::Thread::PostTask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 350 · prototype

```
void rtc::Thread::PostTask(absl::AnyInvocable<void ()&&> task)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024388"></a>

## rtc::Thread::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 351 · prototype

```
void rtc::Thread::PostDelayedTask(absl::AnyInvocable<void ()&&> task,webrtc::TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024389"></a>

## rtc::Thread::PostDelayedHighPrecisionTask

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 353 · prototype

```
void rtc::Thread::PostDelayedHighPrecisionTask(absl::AnyInvocable<void ()&&> task,webrtc::TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024390"></a>

## rtc::Thread::ProcessMessages

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 359 · prototype

```
bool rtc::Thread::ProcessMessages(int cms)
```

Комментарий исходника

```
ProcessMessages will process I/O and dispatch messages until:
1) cms milliseconds have elapsed (returns true)
2) Stop() is called (returns false)
```

<a id="sym-2024391"></a>

## rtc::Thread::IsOwned

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 367 · prototype

```
bool rtc::Thread::IsOwned()
```

Комментарий исходника

```
Returns true if this is a thread that we created using the standard
constructor, false if it was created by a call to
ThreadManager::WrapCurrentThread().  The main thread of an application
is generally not owned, since the OS representation of the thread
obviously exists before we can get to it.
You cannot call Start on non-owned threads.
```

<a id="sym-2024392"></a>

## rtc::Thread::RunningForTest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 375 · function

```
bool rtc::Thread::RunningForTest()
```

Возвращает результат IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–375

```
375 Возвращает IsRunning()
```

<a id="sym-2024393"></a>

## rtc::Thread::WrapCurrent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 383 · prototype

```
bool rtc::Thread::WrapCurrent()
```

Комментарий исходника

```
These functions are public to avoid injecting test hooks. Don't call them
outside of tests.
This method should be called when thread is created using non standard
method, like derived implementation of rtc::Thread and it can not be
started by calling Start(). This will set started flag to true and
owned to false. This must be called from the current thread.
```

<a id="sym-2024394"></a>

## rtc::Thread::UnwrapCurrent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 384 · prototype

```
void rtc::Thread::UnwrapCurrent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024395"></a>

## rtc::Thread::DisallowBlockingCalls

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 388 · function

```
void rtc::Thread::DisallowBlockingCalls()
```

Передаёт управление SetAllowBlockingCalls с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 388–388

```
388 Вызывает SetAllowBlockingCalls(false)
```

<a id="sym-2024396"></a>

## rtc::Thread::CurrentThreadSetter::CurrentThreadSetter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 393 · function

```
rtc::Thread::CurrentThreadSetter::CurrentThreadSetter(Thread * thread)
```

AST · строки 393–398

```
394 Инициализирует — : CurrentTaskQueueSetter(thread), manager_(rtc::ThreadManager::Instance()), previous_(manager_->CurrentThread())
397 Вызывает manager_->ChangeCurrentThreadForTest(thread)
```

<a id="sym-2024397"></a>

## rtc::Thread::CurrentThreadSetter::~CurrentThreadSetter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 399 · function

```
rtc::Thread::CurrentThreadSetter::~CurrentThreadSetter()
```

Передаёт управление manager_->ChangeCurrentThreadForTest с аргументами previous_. Сам вызов записан как отдельная инструкция.

AST · строки 399–399

```
399 Вызывает manager_->ChangeCurrentThreadForTest(previous_)
```

<a id="sym-2024398"></a>

## rtc::Thread::DelayedMessage::operator <

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 409 · function

```
bool rtc::Thread::DelayedMessage::operator <(const DelayedMessage & dmsg) const
```

AST · строки 409–413

```
410 Возвращает (dmsg.run_time_ms < run_time_ms) || ((dmsg.run_time_ms == run_time_ms) && (dmsg.message_number < message_number))
```

<a id="sym-2024399"></a>

## rtc::Thread::DoInit

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 428 · prototype

```
void rtc::Thread::DoInit()
```

Комментарий исходника

```
Perform initialization, subclasses must call this from their constructor
if false was passed as init_queue to the Thread constructor.
```

<a id="sym-2024400"></a>

## rtc::Thread::DoDestroy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 432 · prototype

```
void rtc::Thread::DoDestroy()
```

Комментарий исходника

```
Perform cleanup; subclasses must call this from the destructor,
and are not expected to actually hold the lock.
```

<a id="sym-2024401"></a>

## rtc::Thread::WakeUpSocketServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 434 · prototype

```
void rtc::Thread::WakeUpSocketServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024402"></a>

## rtc::Thread::SafeWrapCurrent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 439 · prototype

```
void rtc::Thread::SafeWrapCurrent()
```

Комментарий исходника

```
Same as WrapCurrent except that it never fails as it does not try to
acquire the synchronization access of the thread. The caller should never
call Stop() or Join() on this thread.
```

<a id="sym-2024403"></a>

## rtc::Thread::Join

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 442 · prototype

```
void rtc::Thread::Join()
```

Комментарий исходника

```
Blocks the calling thread until this thread has terminated.
```

<a id="sym-2024404"></a>

## rtc::Thread::AssertBlockingIsAllowedOnCurrentThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 444 · prototype

```
void rtc::Thread::AssertBlockingIsAllowedOnCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024405"></a>

## rtc::Thread::Get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 455 · prototype

```
absl::AnyInvocable<void ()&&> rtc::Thread::Get(int cmsWait)
```

Комментарий исходника

```
Get() will process I/O until:
1) A task is available (returns it)
2) cmsWait seconds have elapsed (returns empty task)
3) Stop() is called (returns empty task)
```

<a id="sym-2024406"></a>

## rtc::Thread::Dispatch

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 456 · prototype

```
void rtc::Thread::Dispatch(absl::AnyInvocable<void ()&&> task)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024407"></a>

## rtc::Thread::SetAllowBlockingCalls

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 460 · prototype

```
bool rtc::Thread::SetAllowBlockingCalls(bool allow)
```

Комментарий исходника

```
Sets the per-thread allow-blocking-calls flag and returns the previous
value. Must be called on this thread.
```

<a id="sym-2024408"></a>

## rtc::Thread::SetPriority

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 462 · prototype

```
bool rtc::Thread::SetPriority(ThreadPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024409"></a>

## rtc::Thread::PreRun

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 464 · prototype

```
DWORD WINAPI rtc::Thread::PreRun(LPVOID context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024410"></a>

## rtc::Thread::PreRun

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 466 · prototype

```
void * rtc::Thread::PreRun(void * pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024411"></a>

## rtc::Thread::WrapCurrentWithThreadManager

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 474 · prototype

```
bool rtc::Thread::WrapCurrentWithThreadManager(ThreadManager * thread_manager,bool need_synchronize_access)
```

Комментарий исходника

```
ThreadManager calls this instead WrapCurrent() because
ThreadManager::Instance() cannot be used while ThreadManager is
being created.
The method tries to get synchronization rights of the thread on Windows if
`need_synchronize_access` is true.
```

<a id="sym-2024412"></a>

## rtc::Thread::IsRunning

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 478 · prototype

```
bool rtc::Thread::IsRunning()
```

Комментарий исходника

```
Return true if the thread is currently running.
```

<a id="sym-2024413"></a>

## rtc::Thread::EnsureIsCurrentTaskQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 481 · prototype

```
void rtc::Thread::EnsureIsCurrentTaskQueue()
```

Комментарий исходника

```
Called by the ThreadManager when being set as the current thread.
```

<a id="sym-2024414"></a>

## rtc::Thread::ClearCurrentTaskQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 484 · prototype

```
void rtc::Thread::ClearCurrentTaskQueue()
```

Комментарий исходника

```
Called by the ThreadManager when being unset as the current thread.
```

<a id="sym-2024415"></a>

## rtc::Thread::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 486 · prototype

```
std::queue<absl::AnyInvocable<void ()&&>> messages_ rtc::Thread::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024416"></a>

## rtc::Thread::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 487 · prototype

```
std::priority_queue<DelayedMessage> delayed_messages_ rtc::Thread::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024417"></a>

## rtc::Thread::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 488 · prototype

```
uint32_t delayed_next_num_ rtc::Thread::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024418"></a>

## rtc::Thread::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 490 · prototype

```
uint32_t blocking_call_count_ rtc::Thread::RTC_GUARDED_BY(this)
```

Явное объявление · строки 490–490

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024419"></a>

## rtc::Thread::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 491 · prototype

```
uint32_t could_be_blocking_call_count_ rtc::Thread::RTC_GUARDED_BY(this)
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024420"></a>

## rtc::Thread::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 492 · prototype

```
std::vector<Thread * > allowed_threads_ rtc::Thread::RTC_GUARDED_BY(this)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024421"></a>

## rtc::Thread::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 493 · prototype

```
bool invoke_policy_enabled_ rtc::Thread::RTC_GUARDED_BY(this)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024422"></a>

## rtc::Thread::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 539 · prototype

```
int dispatch_warning_ms_ rtc::Thread::RTC_GUARDED_BY(this)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024423"></a>

## rtc::AutoThread::AutoThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 550 · prototype

```
rtc::AutoThread::AutoThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024424"></a>

## rtc::AutoThread::AutoThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 553 · prototype

```
rtc::AutoThread::AutoThread(const AutoThread &)
```

Явное объявление · строки 553–553

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024425"></a>

## rtc::AutoThread::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 554 · prototype

```
AutoThread & rtc::AutoThread::operator =(const AutoThread &)
```

Явное объявление · строки 554–554

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024426"></a>

## rtc::AutoSocketServerThread::AutoSocketServerThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 564 · prototype

```
rtc::AutoSocketServerThread::AutoSocketServerThread(SocketServer * ss)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024427"></a>

## rtc::AutoSocketServerThread::AutoSocketServerThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 567 · prototype

```
rtc::AutoSocketServerThread::AutoSocketServerThread(const AutoSocketServerThread &)
```

Явное объявление · строки 567–567

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024428"></a>

## rtc::AutoSocketServerThread::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread.h, строка 568 · prototype

```
AutoSocketServerThread & rtc::AutoSocketServerThread::operator =(const AutoSocketServerThread &)
```

Явное объявление · строки 568–568

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024429"></a>

## rtc::ThreadObserver::OnAddThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 23 · prototype

```
void rtc::ThreadObserver::OnAddThread(const Thread * thread)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024430"></a>

## rtc::ThreadObserver::OnRemoveThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 24 · prototype

```
void rtc::ThreadObserver::OnRemoveThread(const Thread * thread)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024431"></a>

## rtc::ThreadObserver::OnAddThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 25 · prototype

```
void rtc::ThreadObserver::OnAddThread(const PlatformThread * platform_thread)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024432"></a>

## rtc::ThreadObserver::OnRemoveThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 26 · prototype

```
void rtc::ThreadObserver::OnRemoveThread(const PlatformThread * platform_thread)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024433"></a>

## rtc::ThreadObserver::~ThreadObserver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 29 · prototype

```
rtc::ThreadObserver::~ThreadObserver()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024434"></a>

## rtc::ThreadListener::Instance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 35 · prototype

```
ThreadListener & rtc::ThreadListener::Instance()
```

Комментарий исходника

```
Singleton, constructor and destructor are private.
```

<a id="sym-2024435"></a>

## rtc::ThreadListener::RegisterObserver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 42 · prototype

```
void rtc::ThreadListener::RegisterObserver(ThreadObserver * observer)
```

Комментарий исходника

```
Used to receive events from thread lifetime. Only one observer can be
registered at a time. UnregisterObserver should be called before the
observer object is destroyed.

Expects to be invoked in the same thread without any actual thread manipulations
(i.e. when the actual thread number == 0)
```

<a id="sym-2024436"></a>

## rtc::ThreadListener::UnregisterObserver

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 43 · prototype

```
void rtc::ThreadListener::UnregisterObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024437"></a>

## rtc::ThreadListener::NotifyAddThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 46 · prototype

```
void rtc::ThreadListener::NotifyAddThread(const Thread * thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024438"></a>

## rtc::ThreadListener::NotifyRemoveThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 47 · prototype

```
void rtc::ThreadListener::NotifyRemoveThread(const Thread * thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024439"></a>

## rtc::ThreadListener::NotifyAddThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 48 · prototype

```
void rtc::ThreadListener::NotifyAddThread(const PlatformThread * platform_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024440"></a>

## rtc::ThreadListener::NotifyRemoveThread

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 49 · prototype

```
void rtc::ThreadListener::NotifyRemoveThread(const PlatformThread * platform_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024441"></a>

## rtc::ThreadListener::ThreadListener

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 52 · prototype

```
rtc::ThreadListener::ThreadListener()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024442"></a>

## rtc::ThreadListener::ThreadListener

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 53 · prototype

```
rtc::ThreadListener::ThreadListener(const ThreadListener &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024443"></a>

## rtc::ThreadListener::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 54 · prototype

```
ThreadListener & rtc::ThreadListener::operator =(const ThreadListener &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024444"></a>

## rtc::ThreadListener::~ThreadListener

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 55 · prototype

```
rtc::ThreadListener::~ThreadListener()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024445"></a>

## rtc::ThreadListener::NotifyAddThreadInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 57 · prototype

```
void rtc::ThreadListener::NotifyAddThreadInternal(const Thread * thread) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024446"></a>

## rtc::ThreadListener::NotifyRemoveThreadInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 58 · prototype

```
void rtc::ThreadListener::NotifyRemoveThreadInternal(const Thread * thread) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024447"></a>

## rtc::ThreadListener::NotifyAddThreadInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 59 · prototype

```
void rtc::ThreadListener::NotifyAddThreadInternal(const PlatformThread * platform_thread) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024448"></a>

## rtc::ThreadListener::NotifyRemoveThreadInternal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/thread_observer.h, строка 60 · prototype

```
void rtc::ThreadListener::NotifyRemoveThreadInternal(const PlatformThread * platform_thread) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024449"></a>

## rtc::ClockInterface::~ClockInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 44 · function

```
rtc::ClockInterface::~ClockInterface()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-2024450"></a>

## rtc::ClockInterface::TimeNanos

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 45 · prototype

```
int64_t rtc::ClockInterface::TimeNanos() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024451"></a>

## rtc::SetClockForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 62 · prototype

```
RTC_EXPORT ClockInterface * rtc::SetClockForTesting(ClockInterface * clock)
```

Комментарий исходника

```
Sets the global source of time. This is useful mainly for unit tests.

Returns the previously set ClockInterface, or nullptr if none is set.

Does not transfer ownership of the clock. SetClockForTesting(nullptr)
should be called before the ClockInterface is deleted.

This method is not thread-safe; it should only be used when no other thread
is running (for example, at the start/end of a unit test, or start/end of
main()).

TODO(deadbeef): Instead of having functions that access this global
ClockInterface, we may want to pass the ClockInterface into everything
that uses it, eliminating the need for a global variable and this function.
```

<a id="sym-2024452"></a>

## rtc::GetClockForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 65 · prototype

```
RTC_EXPORT ClockInterface * rtc::GetClockForTesting()
```

Комментарий исходника

```
Returns previously set clock, or nullptr if no custom clock is being used.
```

<a id="sym-2024453"></a>

## rtc::SyncWithNtp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 70 · prototype

```
void rtc::SyncWithNtp(int64_t time_from_ntp_server_ms)
```

Комментарий исходника

```
Synchronizes the current clock based upon an NTP server's epoch in
milliseconds.
```

<a id="sym-2024454"></a>

## rtc::WinUwpSystemTimeNanos

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 76 · prototype

```
int64_t rtc::WinUwpSystemTimeNanos()
```

Комментарий исходника

```
Returns the current time in nanoseconds. The clock is synchonized with the
system wall clock time upon instatiation. It may also be synchronized using
the SyncWithNtp() function above. Please note that the clock will most likely
drift away from the system wall clock time as time goes by.
```

<a id="sym-2024455"></a>

## rtc::SystemTimeMillis

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 81 · prototype

```
int64_t rtc::SystemTimeMillis()
```

Комментарий исходника

```
Returns the actual system time, even if a clock is set for testing.
Useful for timeouts while using a test clock, or for logging.
```

<a id="sym-2024456"></a>

## rtc::Time32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 84 · prototype

```
uint32_t rtc::Time32()
```

Комментарий исходника

```
Returns the current time in milliseconds in 32 bits.
```

<a id="sym-2024457"></a>

## rtc::TimeMillis

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 87 · prototype

```
RTC_EXPORT int64_t rtc::TimeMillis()
```

Комментарий исходника

```
Returns the current time in milliseconds in 64 bits.
```

<a id="sym-2024458"></a>

## rtc::Time

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 89 · function

```
int64_t rtc::Time()
```

Возвращает результат TimeMillis без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–91

```
90 Возвращает TimeMillis()
```

<a id="sym-2024459"></a>

## rtc::TimeMicros

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 94 · prototype

```
RTC_EXPORT int64_t rtc::TimeMicros()
```

Комментарий исходника

```
Returns the current time in microseconds.
```

<a id="sym-2024460"></a>

## rtc::TimeNanos

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 97 · prototype

```
RTC_EXPORT int64_t rtc::TimeNanos()
```

Комментарий исходника

```
Returns the current time in nanoseconds.
```

<a id="sym-2024461"></a>

## rtc::TimeAfter

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 100 · prototype

```
int64_t rtc::TimeAfter(int64_t elapsed)
```

Комментарий исходника

```
Returns a future timestamp, 'elapsed' milliseconds from now.
```

<a id="sym-2024462"></a>

## rtc::TimeDiff

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 104 · prototype

```
int64_t rtc::TimeDiff(int64_t later,int64_t earlier)
```

Комментарий исходника

```
Number of milliseconds that would elapse between 'earlier' and 'later'
timestamps.  The value is negative if 'later' occurs before 'earlier'.
```

<a id="sym-2024463"></a>

## rtc::TimeDiff32

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 105 · prototype

```
int32_t rtc::TimeDiff32(uint32_t later,uint32_t earlier)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024464"></a>

## rtc::TimeSince

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 108 · function

```
int64_t rtc::TimeSince(int64_t earlier)
```

AST · строки 108–110

```
109 Возвращает TimeMillis() - earlier
```

<a id="sym-2024465"></a>

## rtc::TimeUntil

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 113 · function

```
int64_t rtc::TimeUntil(int64_t later)
```

AST · строки 113–115

```
114 Возвращает later - TimeMillis()
```

<a id="sym-2024466"></a>

## rtc::TimestampWrapAroundHandler::TimestampWrapAroundHandler

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 119 · prototype

```
rtc::TimestampWrapAroundHandler::TimestampWrapAroundHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024467"></a>

## rtc::TimestampWrapAroundHandler::Unwrap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 121 · prototype

```
int64_t rtc::TimestampWrapAroundHandler::Unwrap(uint32_t ts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024468"></a>

## rtc::TmToSeconds

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 131 · prototype

```
int64_t rtc::TmToSeconds(const tm & tm)
```

Комментарий исходника

```
Convert from tm, which is relative to 1900-01-01 00:00 to number of
seconds from 1970-01-01 00:00 ("epoch"). Don't return time_t since that
is still 32 bits on many systems.
```

<a id="sym-2024469"></a>

## rtc::TimeUTCMicros

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 143 · prototype

```
int64_t rtc::TimeUTCMicros()
```

Комментарий исходника

```
Return the number of microseconds since January 1, 1970, UTC.
Useful mainly when producing logs to be correlated with other
devices, and when the devices in question all have properly
synchronized clocks.

Note that this function obeys the system's idea about what the time
is. It is not guaranteed to be monotonic; it will jump in case the
system time is changed, e.g., by some other process calling
settimeofday. Always use rtc::TimeMicros(), not this function, for
measuring time intervals and timeouts.
```

<a id="sym-2024470"></a>

## rtc::TimeUTCMillis

Source/ThirdParty/WebRTC/5414/Include/rtc_base/time_utils.h, строка 147 · prototype

```
int64_t rtc::TimeUTCMillis()
```

Комментарий исходника

```
Return the number of milliseconds since January 1, 1970, UTC.
See above.
```

<a id="sym-2024471"></a>

## rtc::TimestampAligner::TimestampAligner

Source/ThirdParty/WebRTC/5414/Include/rtc_base/timestamp_aligner.h, строка 34 · prototype

```
rtc::TimestampAligner::TimestampAligner()
```

Вхождение вызова · строки 34–34

```
34 В теле другой функции вызывается TimestampAligner(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2024472"></a>

## rtc::TimestampAligner::~TimestampAligner

Source/ThirdParty/WebRTC/5414/Include/rtc_base/timestamp_aligner.h, строка 35 · prototype

```
rtc::TimestampAligner::~TimestampAligner()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024473"></a>

## rtc::TimestampAligner::TimestampAligner

Source/ThirdParty/WebRTC/5414/Include/rtc_base/timestamp_aligner.h, строка 37 · prototype

```
rtc::TimestampAligner::TimestampAligner(const TimestampAligner &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024474"></a>

## rtc::TimestampAligner::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/timestamp_aligner.h, строка 38 · prototype

```
TimestampAligner & rtc::TimestampAligner::operator =(const TimestampAligner &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024475"></a>

## rtc::TimestampAligner::TranslateTimestamp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/timestamp_aligner.h, строка 48 · prototype

```
int64_t rtc::TimestampAligner::TranslateTimestamp(int64_t capturer_time_us,int64_t system_time_us)
```

Комментарий исходника

```
Translates timestamps of a capture system to the same timescale as is used
by rtc::TimeMicros(). `capturer_time_us` is assumed to be accurate, but
with an unknown epoch and clock drift. `system_time_us` is
time according to rtc::TimeMicros(), preferably read as soon as
possible when the frame is captured. It may have poor accuracy
due to poor resolution or scheduling delays. Returns the
translated timestamp.
```

<a id="sym-2024476"></a>

## rtc::TimestampAligner::TranslateTimestamp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/timestamp_aligner.h, строка 53 · prototype

```
int64_t rtc::TimestampAligner::TranslateTimestamp(int64_t capturer_time_us) const
```

Комментарий исходника

```
Returns the translated timestamp without updating the states. This is to
allow TimestampAligner to translate capturer time into system clock based
on earlier observations. It won't guarantee monotonicity.
```

<a id="sym-2024477"></a>

## rtc::TimestampAligner::UpdateOffset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/timestamp_aligner.h, строка 58 · prototype

```
int64_t rtc::TimestampAligner::UpdateOffset(int64_t capturer_time_us,int64_t system_time_us)
```

Комментарий исходника

```
Update the estimated offset between capturer's time and system monotonic
time.
```

<a id="sym-2024478"></a>

## rtc::TimestampAligner::ClipTimestamp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/timestamp_aligner.h, строка 64 · prototype

```
int64_t rtc::TimestampAligner::ClipTimestamp(int64_t filtered_time_us,int64_t system_time_us)
```

Комментарий исходника

```
Clip timestamp, return value is always
<= `system_time_us`, and
>= min(`prev_translated_time_us_` + `kMinFrameIntervalUs`,
`system_time_us`).
```

<a id="sym-2024479"></a>

## webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 661 · function

```
webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle(unsigned long long id)
```

AST · строки 661–661

```
661 Инициализирует — : data_(id)
661 Пустое тело функции.
```

<a id="sym-2024480"></a>

## webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 662 · function

```
webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle(unsigned long id)
```

AST · строки 662–662

```
662 Инициализирует — : data_(id)
662 Пустое тело функции.
```

<a id="sym-2024481"></a>

## webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 663 · function

```
webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle(unsigned int id)
```

AST · строки 663–663

```
663 Инициализирует — : data_(id)
663 Пустое тело функции.
```

<a id="sym-2024482"></a>

## webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 664 · function

```
webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle(unsigned short id)
```

AST · строки 664–664

```
664 Инициализирует — : data_(id)
664 Пустое тело функции.
```

<a id="sym-2024483"></a>

## webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 665 · function

```
webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle(unsigned char id)
```

AST · строки 665–665

```
665 Инициализирует — : data_(id)
665 Пустое тело функции.
```

<a id="sym-2024484"></a>

## webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 666 · function

```
webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle(long long id)
```

AST · строки 666–667

```
667 Инициализирует — : data_(static_cast<unsigned long long>(id))
667 Пустое тело функции.
```

<a id="sym-2024485"></a>

## webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 668 · function

```
webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle(long id)
```

AST · строки 668–669

```
669 Инициализирует — : data_(static_cast<unsigned long long>(id))
669 Пустое тело функции.
```

<a id="sym-2024486"></a>

## webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 670 · function

```
webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle(int id)
```

AST · строки 670–671

```
671 Инициализирует — : data_(static_cast<unsigned long long>(id))
671 Пустое тело функции.
```

<a id="sym-2024487"></a>

## webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 672 · function

```
webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle(short id)
```

AST · строки 672–673

```
673 Инициализирует — : data_(static_cast<unsigned long long>(id))
673 Пустое тело функции.
```

<a id="sym-2024488"></a>

## webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 674 · function

```
webrtc::trace_event_internal::TraceID::ForceMangle::ForceMangle(signed char id)
```

AST · строки 674–675

```
675 Инициализирует — : data_(static_cast<unsigned long long>(id))
675 Пустое тело функции.
```

<a id="sym-2024489"></a>

## webrtc::trace_event_internal::TraceID::ForceMangle::data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 677 · function

```
unsigned long long webrtc::trace_event_internal::TraceID::ForceMangle::data() const
```

AST · строки 677–677

```
677 Возвращает data_
```

<a id="sym-2024490"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 683 · function

```
webrtc::trace_event_internal::TraceID::TraceID(const void * id,unsigned char * flags)
```

AST · строки 683–687

```
684 Инициализирует — : data_(static_cast<unsigned long long>( reinterpret_cast<uintptr_t>(id)))
686 Обновляет *flags операцией |= с TRACE_EVENT_FLAG_MANGLE_ID
```

<a id="sym-2024491"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 688 · function

```
webrtc::trace_event_internal::TraceID::TraceID(ForceMangle id,unsigned char * flags)
```

AST · строки 688–690

```
688 Инициализирует — : data_(id.data())
689 Обновляет *flags операцией |= с TRACE_EVENT_FLAG_MANGLE_ID
```

<a id="sym-2024492"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 691 · function

```
webrtc::trace_event_internal::TraceID::TraceID(unsigned long long id,unsigned char * flags)
```

AST · строки 691–692

```
692 Инициализирует — : data_(id)
692 Операция — (void)flags
```

<a id="sym-2024493"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 693 · function

```
webrtc::trace_event_internal::TraceID::TraceID(unsigned long id,unsigned char * flags)
```

AST · строки 693–694

```
694 Инициализирует — : data_(id)
694 Операция — (void)flags
```

<a id="sym-2024494"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 695 · function

```
webrtc::trace_event_internal::TraceID::TraceID(unsigned int id,unsigned char * flags)
```

AST · строки 695–696

```
696 Инициализирует — : data_(id)
696 Операция — (void)flags
```

<a id="sym-2024495"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 697 · function

```
webrtc::trace_event_internal::TraceID::TraceID(unsigned short id,unsigned char * flags)
```

AST · строки 697–698

```
698 Инициализирует — : data_(id)
698 Операция — (void)flags
```

<a id="sym-2024496"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 699 · function

```
webrtc::trace_event_internal::TraceID::TraceID(unsigned char id,unsigned char * flags)
```

AST · строки 699–700

```
700 Инициализирует — : data_(id)
700 Операция — (void)flags
```

<a id="sym-2024497"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 701 · function

```
webrtc::trace_event_internal::TraceID::TraceID(long long id,unsigned char * flags)
```

AST · строки 701–702

```
702 Инициализирует — : data_(static_cast<unsigned long long>(id))
702 Операция — (void)flags
```

<a id="sym-2024498"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 703 · function

```
webrtc::trace_event_internal::TraceID::TraceID(long id,unsigned char * flags)
```

AST · строки 703–704

```
704 Инициализирует — : data_(static_cast<unsigned long long>(id))
704 Операция — (void)flags
```

<a id="sym-2024499"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 705 · function

```
webrtc::trace_event_internal::TraceID::TraceID(int id,unsigned char * flags)
```

AST · строки 705–706

```
706 Инициализирует — : data_(static_cast<unsigned long long>(id))
706 Операция — (void)flags
```

<a id="sym-2024500"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 707 · function

```
webrtc::trace_event_internal::TraceID::TraceID(short id,unsigned char * flags)
```

AST · строки 707–708

```
708 Инициализирует — : data_(static_cast<unsigned long long>(id))
708 Операция — (void)flags
```

<a id="sym-2024501"></a>

## webrtc::trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 709 · function

```
webrtc::trace_event_internal::TraceID::TraceID(signed char id,unsigned char * flags)
```

AST · строки 709–710

```
710 Инициализирует — : data_(static_cast<unsigned long long>(id))
710 Операция — (void)flags
```

<a id="sym-2024502"></a>

## webrtc::trace_event_internal::TraceID::data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 712 · function

```
unsigned long long webrtc::trace_event_internal::TraceID::data() const
```

AST · строки 712–712

```
712 Возвращает data_
```

<a id="sym-2024503"></a>

## webrtc::trace_event_internal::TraceStringWithCopy::TraceStringWithCopy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 731 · function

```
webrtc::trace_event_internal::TraceStringWithCopy::TraceStringWithCopy(const char * str)
```

AST · строки 731–731

```
731 Инициализирует — : str_(str)
731 Пустое тело функции.
```

<a id="sym-2024504"></a>

## webrtc::trace_event_internal::TraceStringWithCopy::operator const char*

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 732 · function

```
webrtc::trace_event_internal::TraceStringWithCopy::operator const char*() const
```

Границы Ctags · строки 732–732

```
732 Возвращает str_
```

<a id="sym-2024505"></a>

## webrtc::trace_event_internal::INTERNAL_DECLARE_SET_TRACE_VALUE_INT

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 761 · function

```
webrtc::trace_event_internal::INTERNAL_DECLARE_SET_TRACE_VALUE_INT(unsigned long long,TRACE_VALUE_TYPE_UINT)
```

Границы Ctags · строки 761–791

```
787 Объявляет — TraceValueUnion type_value;
788 Записывает в type_value.as_string значение arg.c_str()
789 Записывает в *type значение TRACE_VALUE_TYPE_COPY_STRING
790 Записывает в *value значение type_value.as_uint
```

<a id="sym-2024506"></a>

## webrtc::trace_event_internal::AddTraceEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 799 · function

```
void webrtc::trace_event_internal::AddTraceEvent(char phase,const unsigned char * category_enabled,const char * name,unsigned long long id,unsigned char flags)
```

Передаёт управление TRACE_EVENT_API_ADD_TRACE_EVENT с аргументами phase, category_enabled, name, id, kZeroNumArgs, nullptr, nullptr, nullptr, flags. Сам вызов записан как отдельная инструкция.

AST · строки 799–807

```
804 Вызывает TRACE_EVENT_API_ADD_TRACE_EVENT(phase, category_enabled, name, id, kZeroNumArgs, nullptr, nullptr, nullptr, flags)
```

<a id="sym-2024507"></a>

## webrtc::trace_event_internal::AddTraceEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 810 · function

```
void webrtc::trace_event_internal::AddTraceEvent(char phase,const unsigned char * category_enabled,const char * name,unsigned long long id,unsigned char flags,const char * arg1_name,const ARG1_TYPE & arg1_val)
```

AST · строки 810–825

```
817 Объявляет — const int num_args = 1;
818 Объявляет — unsigned char arg_types[1];
819 Объявляет — unsigned long long arg_values[1];
820 Вызывает SetTraceValue(arg1_val, &arg_types[0], &arg_values[0])
821 Вызывает TRACE_EVENT_API_ADD_TRACE_EVENT( phase, category_enabled, name, id, num_args, &arg1_name, arg_types, arg_values, flags)
```

<a id="sym-2024508"></a>

## webrtc::trace_event_internal::AddTraceEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 828 · function

```
void webrtc::trace_event_internal::AddTraceEvent(char phase,const unsigned char * category_enabled,const char * name,unsigned long long id,unsigned char flags,const char * arg1_name,const ARG1_TYPE & arg1_val,const char * arg2_name,const ARG2_TYPE & arg2_val)
```

AST · строки 828–847

```
837 Объявляет — const int num_args = 2;
838 Объявляет — const char* arg_names[2] = { arg1_name, arg2_name };
839 Объявляет — unsigned char arg_types[2];
840 Объявляет — unsigned long long arg_values[2];
841 Вызывает SetTraceValue(arg1_val, &arg_types[0], &arg_values[0])
842 Вызывает SetTraceValue(arg2_val, &arg_types[1], &arg_values[1])
843 Вызывает TRACE_EVENT_API_ADD_TRACE_EVENT( phase, category_enabled, name, id, num_args, arg_names, arg_types, arg_values, flags)
```

<a id="sym-2024509"></a>

## webrtc::trace_event_internal::TraceEndOnScopeClose::TraceEndOnScopeClose

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 853 · function

```
webrtc::trace_event_internal::TraceEndOnScopeClose::TraceEndOnScopeClose()
```

AST · строки 853–853

```
853 Инициализирует — : p_data_(nullptr)
853 Пустое тело функции.
```

<a id="sym-2024510"></a>

## webrtc::trace_event_internal::TraceEndOnScopeClose::~TraceEndOnScopeClose

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 854 · function

```
webrtc::trace_event_internal::TraceEndOnScopeClose::~TraceEndOnScopeClose()
```

AST · строки 854–857

```
855 Если (p_data_)
856   Вызывает AddEventIfEnabled()
```

<a id="sym-2024511"></a>

## webrtc::trace_event_internal::TraceEndOnScopeClose::Initialize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 859 · function

```
void webrtc::trace_event_internal::TraceEndOnScopeClose::Initialize(const unsigned char * category_enabled,const char * name)
```

AST · строки 859–864

```
861 Записывает в data_.category_enabled значение category_enabled
862 Записывает в data_.name значение name
863 Записывает в p_data_ значение &data_
```

<a id="sym-2024512"></a>

## webrtc::trace_event_internal::TraceEndOnScopeClose::AddEventIfEnabled

Source/ThirdParty/WebRTC/5414/Include/rtc_base/trace_event.h, строка 868 · function

```
void webrtc::trace_event_internal::TraceEndOnScopeClose::AddEventIfEnabled()
```

AST · строки 868–876

```
870 Если (*p_data_->category_enabled)
871   Вызывает TRACE_EVENT_API_ADD_TRACE_EVENT(TRACE_EVENT_PHASE_END, p_data_->category_enabled, p_data_->name, kNoEventId, kZeroNumArgs, nullptr, nullptr, nullptr, TRACE_EVENT_FLAG_NONE)
```

<a id="sym-2024513"></a>

## rtc::HasDataAndSize::Test

Source/ThirdParty/WebRTC/5414/Include/rtc_base/type_traits.h, строка 30 · prototype

```
int rtc::HasDataAndSize::Test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024514"></a>

## rtc::HasDataAndSize::Test

Source/ThirdParty/WebRTC/5414/Include/rtc_base/type_traits.h, строка 33 · prototype

```
char rtc::HasDataAndSize::Test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024515"></a>

## rtc::test_has_data_and_size::Test1::data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/type_traits.h, строка 43 · prototype

```
DR rtc::test_has_data_and_size::Test1::data()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024516"></a>

## rtc::test_has_data_and_size::Test1::size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/type_traits.h, строка 44 · prototype

```
SR rtc::test_has_data_and_size::Test1::size()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024517"></a>

## rtc::test_has_data_and_size::Test3::data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/type_traits.h, строка 62 · prototype

```
int * rtc::test_has_data_and_size::Test3::data()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024518"></a>

## rtc::test_has_data_and_size::Test4::data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/type_traits.h, строка 67 · prototype

```
int * rtc::test_has_data_and_size::Test4::data()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024519"></a>

## rtc::test_has_data_and_size::Test4::size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/type_traits.h, строка 68 · prototype

```
size_t rtc::test_has_data_and_size::Test4::size()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024520"></a>

## rtc::type_traits_impl::IsIntEnum::Test

Source/ThirdParty/WebRTC/5414/Include/rtc_base/type_traits.h, строка 89 · prototype

```
int rtc::type_traits_impl::IsIntEnum::Test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024521"></a>

## rtc::type_traits_impl::IsIntEnum::Test

Source/ThirdParty/WebRTC/5414/Include/rtc_base/type_traits.h, строка 93 · prototype

```
char rtc::type_traits_impl::IsIntEnum::Test(...)
```

Комментарий исходника

```
Otherwise, this overload is used.
```

<a id="sym-2024522"></a>

## rtc::UniqueNumberGenerator::UniqueNumberGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 38 · prototype

```
rtc::UniqueNumberGenerator::UniqueNumberGenerator()
```

[Разбор связанной реализации](symbols-2025.md#sym-2024542)

<a id="sym-2024523"></a>

## rtc::UniqueNumberGenerator::UniqueNumberGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 40 · prototype

```
rtc::UniqueNumberGenerator::UniqueNumberGenerator(ArrayView<TIntegral> known_ids)
```

[Разбор связанной реализации](symbols-2025.md#sym-2024543)

Комментарий исходника

```
Creates a generator that will never return any value from the given list.
```

<a id="sym-2024524"></a>

## rtc::UniqueNumberGenerator::~UniqueNumberGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 41 · prototype

```
rtc::UniqueNumberGenerator::~UniqueNumberGenerator()
```

[Разбор связанной реализации](symbols-2025.md#sym-2024544)

<a id="sym-2024525"></a>

## rtc::UniqueNumberGenerator::GenerateNumber

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 46 · prototype

```
TIntegral rtc::UniqueNumberGenerator::GenerateNumber()
```

[Разбор связанной реализации](symbols-2025.md#sym-2024545)

Комментарий исходника

```
Generates a number that this generator has never produced before.
If there are no available numbers to generate, this method will fail
with an `RTC_CHECK`.
```

<a id="sym-2024526"></a>

## rtc::UniqueNumberGenerator::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 47 · function

```
TIntegral rtc::UniqueNumberGenerator::operator ()()
```

Возвращает результат GenerateNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает GenerateNumber()
```

<a id="sym-2024527"></a>

## rtc::UniqueNumberGenerator::AddKnownId

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 51 · prototype

```
bool rtc::UniqueNumberGenerator::AddKnownId(TIntegral value)
```

[Разбор связанной реализации](symbols-2025.md#sym-2024546)

Комментарий исходника

```
Adds an id that this generator should no longer generate.
Return value indicates whether the ID was hitherto unknown.
```

<a id="sym-2024528"></a>

## rtc::UniqueNumberGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 56 · prototype

```
TIntegral counter_ rtc::UniqueNumberGenerator::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024529"></a>

## rtc::UniqueNumberGenerator::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 57 · prototype

```
std::set<TIntegral> known_ids_ rtc::UniqueNumberGenerator::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024530"></a>

## rtc::UniqueRandomIdGenerator::UniqueRandomIdGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 68 · prototype

```
rtc::UniqueRandomIdGenerator::UniqueRandomIdGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024531"></a>

## rtc::UniqueRandomIdGenerator::UniqueRandomIdGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 70 · prototype

```
rtc::UniqueRandomIdGenerator::UniqueRandomIdGenerator(ArrayView<uint32_t> known_ids)
```

Комментарий исходника

```
Create a generator that will never return any value from the given list.
```

<a id="sym-2024532"></a>

## rtc::UniqueRandomIdGenerator::~UniqueRandomIdGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 71 · prototype

```
rtc::UniqueRandomIdGenerator::~UniqueRandomIdGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024533"></a>

## rtc::UniqueRandomIdGenerator::GenerateId

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 76 · prototype

```
uint32_t rtc::UniqueRandomIdGenerator::GenerateId()
```

Комментарий исходника

```
Generates a random id that this generator has never produced before.
This method becomes more expensive with each use, as the probability of
collision for the randomly generated numbers increases.
```

<a id="sym-2024534"></a>

## rtc::UniqueRandomIdGenerator::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 77 · function

```
uint32_t rtc::UniqueRandomIdGenerator::operator ()()
```

Возвращает результат GenerateId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает GenerateId()
```

<a id="sym-2024535"></a>

## rtc::UniqueRandomIdGenerator::AddKnownId

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 81 · prototype

```
bool rtc::UniqueRandomIdGenerator::AddKnownId(uint32_t value)
```

Комментарий исходника

```
Adds an id that this generator should no longer generate.
Return value indicates whether the ID was hitherto unknown.
```

<a id="sym-2024536"></a>

## rtc::UniqueStringGenerator::UniqueStringGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 98 · prototype

```
rtc::UniqueStringGenerator::UniqueStringGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024537"></a>

## rtc::UniqueStringGenerator::UniqueStringGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 99 · prototype

```
rtc::UniqueStringGenerator::UniqueStringGenerator(ArrayView<std::string> known_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024538"></a>

## rtc::UniqueStringGenerator::~UniqueStringGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 100 · prototype

```
rtc::UniqueStringGenerator::~UniqueStringGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024539"></a>

## rtc::UniqueStringGenerator::GenerateString

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 102 · prototype

```
std::string rtc::UniqueStringGenerator::GenerateString()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 103](symbols-2025.md#sym-2024540)

<a id="sym-2024540"></a>

## rtc::UniqueStringGenerator::operator ()

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 103 · function

```
std::string rtc::UniqueStringGenerator::operator ()()
```

Возвращает результат GenerateString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает GenerateString()
```

<a id="sym-2024541"></a>

## rtc::UniqueStringGenerator::AddKnownId

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 107 · prototype

```
bool rtc::UniqueStringGenerator::AddKnownId(absl::string_view value)
```

Комментарий исходника

```
Adds an id that this generator should no longer generate.
Return value indicates whether the ID was hitherto unknown.
```

<a id="sym-2024542"></a>

## rtc::UniqueNumberGenerator::UniqueNumberGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 115 · function

```
rtc::UniqueNumberGenerator::UniqueNumberGenerator()
```

AST · строки 115–117

```
115 Инициализирует — : counter_(0)
116 Вызывает sequence_checker_.Detach()
```

<a id="sym-2024543"></a>

## rtc::UniqueNumberGenerator::UniqueNumberGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 120 · function

```
rtc::UniqueNumberGenerator::UniqueNumberGenerator(ArrayView<TIntegral> known_ids)
```

AST · строки 120–124

```
122 Инициализирует — : counter_(0), known_ids_(known_ids.begin(), known_ids.end())
123 Вызывает sequence_checker_.Detach()
```

<a id="sym-2024544"></a>

## rtc::UniqueNumberGenerator::~UniqueNumberGenerator

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 127 · function

```
rtc::UniqueNumberGenerator::~UniqueNumberGenerator()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-2024545"></a>

## rtc::UniqueNumberGenerator::GenerateNumber

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 130 · function

```
TIntegral rtc::UniqueNumberGenerator::GenerateNumber()
```

AST · строки 130–139

```
131 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
132 Цикл с условием — while (true)
133   Вызывает RTC_CHECK_LT(counter_, std::numeric_limits<TIntegral>::max())
134   Объявляет — auto pair = known_ids_.insert(counter_++);
135   Если (pair.second)
136     Возвращает *pair.first
```

<a id="sym-2024546"></a>

## rtc::UniqueNumberGenerator::AddKnownId

Source/ThirdParty/WebRTC/5414/Include/rtc_base/unique_id_generator.h, строка 142 · function

```
bool rtc::UniqueNumberGenerator::AddKnownId(TIntegral value)
```

AST · строки 142–145

```
143 Вызывает RTC_DCHECK_RUN_ON(&sequence_checker_)
144 Возвращает known_ids_.insert(value).second
```

<a id="sym-2024547"></a>

## webrtc::rtc_units_impl::UnitBase::UnitBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 38 · prototype

```
webrtc::rtc_units_impl::UnitBase::UnitBase()
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024548"></a>

## webrtc::rtc_units_impl::UnitBase::Zero

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 39 · function

```
Unit_T webrtc::rtc_units_impl::UnitBase::Zero()
```

Возвращает результат Unit_T с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает Unit_T(0)
```

<a id="sym-2024549"></a>

## webrtc::rtc_units_impl::UnitBase::PlusInfinity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 40 · function

```
Unit_T webrtc::rtc_units_impl::UnitBase::PlusInfinity()
```

AST · строки 40–40

```
40 Возвращает Unit_T(PlusInfinityVal())
```

<a id="sym-2024550"></a>

## webrtc::rtc_units_impl::UnitBase::MinusInfinity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 41 · function

```
Unit_T webrtc::rtc_units_impl::UnitBase::MinusInfinity()
```

AST · строки 41–41

```
41 Возвращает Unit_T(MinusInfinityVal())
```

<a id="sym-2024551"></a>

## webrtc::rtc_units_impl::UnitBase::IsZero

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 43 · function

```
bool webrtc::rtc_units_impl::UnitBase::IsZero() const
```

Результат определяет оператор == для левого операнда value_ и правого операнда 0.

AST · строки 43–43

```
43 Возвращает value_ == 0
```

<a id="sym-2024552"></a>

## webrtc::rtc_units_impl::UnitBase::IsFinite

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 44 · function

```
bool webrtc::rtc_units_impl::UnitBase::IsFinite() const
```

AST · строки 44–44

```
44 Возвращает !IsInfinite()
```

<a id="sym-2024553"></a>

## webrtc::rtc_units_impl::UnitBase::IsInfinite

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 45 · function

```
bool webrtc::rtc_units_impl::UnitBase::IsInfinite() const
```

AST · строки 45–47

```
46 Возвращает value_ == PlusInfinityVal() || value_ == MinusInfinityVal()
```

<a id="sym-2024554"></a>

## webrtc::rtc_units_impl::UnitBase::IsPlusInfinity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 48 · function

```
bool webrtc::rtc_units_impl::UnitBase::IsPlusInfinity() const
```

AST · строки 48–48

```
48 Возвращает value_ == PlusInfinityVal()
```

<a id="sym-2024555"></a>

## webrtc::rtc_units_impl::UnitBase::IsMinusInfinity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 49 · function

```
bool webrtc::rtc_units_impl::UnitBase::IsMinusInfinity() const
```

AST · строки 49–51

```
50 Возвращает value_ == MinusInfinityVal()
```

<a id="sym-2024556"></a>

## webrtc::rtc_units_impl::UnitBase::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 53 · function

```
bool webrtc::rtc_units_impl::UnitBase::operator ==(const UnitBase<Unit_T> & other) const
```

Результат определяет оператор == для левого операнда value_ и правого операнда other.value_.

AST · строки 53–55

```
54 Возвращает value_ == other.value_
```

<a id="sym-2024557"></a>

## webrtc::rtc_units_impl::UnitBase::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 56 · function

```
bool webrtc::rtc_units_impl::UnitBase::operator !=(const UnitBase<Unit_T> & other) const
```

Результат определяет оператор != для левого операнда value_ и правого операнда other.value_.

AST · строки 56–58

```
57 Возвращает value_ != other.value_
```

<a id="sym-2024558"></a>

## webrtc::rtc_units_impl::UnitBase::operator <=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 59 · function

```
bool webrtc::rtc_units_impl::UnitBase::operator <=(const UnitBase<Unit_T> & other) const
```

Результат определяет оператор <= для левого операнда value_ и правого операнда other.value_.

AST · строки 59–61

```
60 Возвращает value_ <= other.value_
```

<a id="sym-2024559"></a>

## webrtc::rtc_units_impl::UnitBase::operator >=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 62 · function

```
bool webrtc::rtc_units_impl::UnitBase::operator >=(const UnitBase<Unit_T> & other) const
```

Результат определяет оператор >= для левого операнда value_ и правого операнда other.value_.

AST · строки 62–64

```
63 Возвращает value_ >= other.value_
```

<a id="sym-2024560"></a>

## webrtc::rtc_units_impl::UnitBase::operator >

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 65 · function

```
bool webrtc::rtc_units_impl::UnitBase::operator >(const UnitBase<Unit_T> & other) const
```

Результат определяет оператор > для левого операнда value_ и правого операнда other.value_.

AST · строки 65–67

```
66 Возвращает value_ > other.value_
```

<a id="sym-2024561"></a>

## webrtc::rtc_units_impl::UnitBase::operator <

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 68 · function

```
bool webrtc::rtc_units_impl::UnitBase::operator <(const UnitBase<Unit_T> & other) const
```

Результат определяет оператор < для левого операнда value_ и правого операнда other.value_.

AST · строки 68–70

```
69 Возвращает value_ < other.value_
```

<a id="sym-2024562"></a>

## webrtc::rtc_units_impl::UnitBase::RoundTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 71 · function

```
Unit_T webrtc::rtc_units_impl::UnitBase::RoundTo(const Unit_T & resolution) const
```

AST · строки 71–77

```
72 Вызывает RTC_DCHECK(IsFinite())
73 Вызывает RTC_DCHECK(resolution.IsFinite())
74 Вызывает RTC_DCHECK_GT(resolution.value_, 0)
75 Возвращает Unit_T((value_ + resolution.value_ / 2) / resolution.value_) * resolution.value_
```

<a id="sym-2024563"></a>

## webrtc::rtc_units_impl::UnitBase::RoundUpTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 78 · function

```
Unit_T webrtc::rtc_units_impl::UnitBase::RoundUpTo(const Unit_T & resolution) const
```

AST · строки 78–84

```
79 Вызывает RTC_DCHECK(IsFinite())
80 Вызывает RTC_DCHECK(resolution.IsFinite())
81 Вызывает RTC_DCHECK_GT(resolution.value_, 0)
82 Возвращает Unit_T((value_ + resolution.value_ - 1) / resolution.value_) * resolution.value_
```

<a id="sym-2024564"></a>

## webrtc::rtc_units_impl::UnitBase::RoundDownTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 85 · function

```
Unit_T webrtc::rtc_units_impl::UnitBase::RoundDownTo(const Unit_T & resolution) const
```

AST · строки 85–90

```
86 Вызывает RTC_DCHECK(IsFinite())
87 Вызывает RTC_DCHECK(resolution.IsFinite())
88 Вызывает RTC_DCHECK_GT(resolution.value_, 0)
89 Возвращает Unit_T(value_ / resolution.value_) * resolution.value_
```

<a id="sym-2024565"></a>

## webrtc::rtc_units_impl::UnitBase::FromValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 96 · function

```
Unit_T webrtc::rtc_units_impl::UnitBase::FromValue(T value)
```

AST · строки 96–102

```
97 Если (Unit_T::one_sided)
98   Вызывает RTC_DCHECK_GE(value, 0)
99 Вызывает RTC_DCHECK_GT(value, MinusInfinityVal())
100 Вызывает RTC_DCHECK_LT(value, PlusInfinityVal())
101 Возвращает Unit_T(rtc::dchecked_cast<int64_t>(value))
```

<a id="sym-2024566"></a>

## webrtc::rtc_units_impl::UnitBase::FromValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 106 · function

```
Unit_T webrtc::rtc_units_impl::UnitBase::FromValue(T value)
```

AST · строки 106–115

```
107 Если (value == std::numeric_limits<T>::infinity())
108   Возвращает PlusInfinity()
109 Иначе
109   Если (value == -std::numeric_limits<T>::infinity())
110     Возвращает MinusInfinity()
111   Иначе
112     Вызывает RTC_DCHECK(!std::isnan(value))
113     Возвращает FromValue(rtc::dchecked_cast<int64_t>(value))
```

<a id="sym-2024567"></a>

## webrtc::rtc_units_impl::UnitBase::FromFraction

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 120 · function

```
Unit_T webrtc::rtc_units_impl::UnitBase::FromFraction(int64_t denominator,T value)
```

AST · строки 120–126

```
121 Если (Unit_T::one_sided)
122   Вызывает RTC_DCHECK_GE(value, 0)
123 Вызывает RTC_DCHECK_GT(value, MinusInfinityVal() / denominator)
124 Вызывает RTC_DCHECK_LT(value, PlusInfinityVal() / denominator)
125 Возвращает Unit_T(rtc::dchecked_cast<int64_t>(value * denominator))
```

<a id="sym-2024568"></a>

## webrtc::rtc_units_impl::UnitBase::FromFraction

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 130 · function

```
Unit_T webrtc::rtc_units_impl::UnitBase::FromFraction(int64_t denominator,T value)
```

Возвращает результат FromValue с аргументами value * denominator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–132

```
131 Возвращает FromValue(value * denominator)
```

<a id="sym-2024569"></a>

## webrtc::rtc_units_impl::UnitBase::ToValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 136 · function

```
std::enable_if<std::is_integral<T>::value,T>::type webrtc::rtc_units_impl::UnitBase::ToValue() const
```

AST · строки 136–139

```
137 Вызывает RTC_DCHECK(IsFinite())
138 Возвращает rtc::dchecked_cast<T>(value_)
```

<a id="sym-2024570"></a>

## webrtc::rtc_units_impl::UnitBase::ToValue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 142 · function

```
std::enable_if<std::is_floating_point<T>::value,T>::type webrtc::rtc_units_impl::UnitBase::ToValue() const
```

AST · строки 142–147

```
143 Возвращает IsPlusInfinity() ? std::numeric_limits<T>::infinity() : IsMinusInfinity() ? -std::numeric_limits<T>::infinity() : value_
```

<a id="sym-2024571"></a>

## webrtc::rtc_units_impl::UnitBase::ToValueOr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 149 · function

```
T webrtc::rtc_units_impl::UnitBase::ToValueOr(T fallback_value) const
```

AST · строки 149–151

```
150 Возвращает IsFinite() ? value_ : fallback_value
```

<a id="sym-2024572"></a>

## webrtc::rtc_units_impl::UnitBase::ToFraction

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 155 · function

```
std::enable_if<std::is_integral<T>::value,T>::type webrtc::rtc_units_impl::UnitBase::ToFraction() const
```

AST · строки 155–163

```
156 Вызывает RTC_DCHECK(IsFinite())
157 Если (Unit_T::one_sided)
158   Возвращает rtc::dchecked_cast<T>( DivRoundPositiveToNearest(value_, Denominator))
160 Иначе
161   Возвращает rtc::dchecked_cast<T>(DivRoundToNearest(value_, Denominator))
```

<a id="sym-2024573"></a>

## webrtc::rtc_units_impl::UnitBase::ToFraction

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 166 · function

```
std::enable_if<std::is_floating_point<T>::value,T>::type webrtc::rtc_units_impl::UnitBase::ToFraction() const
```

AST · строки 166–168

```
167 Возвращает ToValue<T>() * (1 / static_cast<T>(Denominator))
```

<a id="sym-2024574"></a>

## webrtc::rtc_units_impl::UnitBase::ToFractionOr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 171 · function

```
int64_t webrtc::rtc_units_impl::UnitBase::ToFractionOr(int64_t fallback_value) const
```

AST · строки 171–176

```
172 Возвращает IsFinite() ? Unit_T::one_sided ? DivRoundPositiveToNearest(value_, Denominator) : DivRoundToNearest(value_, Denominator) : fallback_value
```

<a id="sym-2024575"></a>

## webrtc::rtc_units_impl::UnitBase::ToMultiple

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 180 · function

```
std::enable_if<std::is_integral<T>::value,T>::type webrtc::rtc_units_impl::UnitBase::ToMultiple() const
```

AST · строки 180–184

```
181 Вызывает RTC_DCHECK_GE(ToValue(), std::numeric_limits<T>::min() / Factor)
182 Вызывает RTC_DCHECK_LE(ToValue(), std::numeric_limits<T>::max() / Factor)
183 Возвращает rtc::dchecked_cast<T>(ToValue() * Factor)
```

<a id="sym-2024576"></a>

## webrtc::rtc_units_impl::UnitBase::ToMultiple

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 187 · function

```
std::enable_if<std::is_floating_point<T>::value,T>::type webrtc::rtc_units_impl::UnitBase::ToMultiple() const
```

AST · строки 187–189

```
188 Возвращает ToValue<T>() * Factor
```

<a id="sym-2024577"></a>

## webrtc::rtc_units_impl::UnitBase::UnitBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 191 · function

```
webrtc::rtc_units_impl::UnitBase::UnitBase(int64_t value)
```

AST · строки 191–191

```
191 Инициализирует — : value_(value)
191 Пустое тело функции.
```

<a id="sym-2024578"></a>

## webrtc::rtc_units_impl::UnitBase::PlusInfinityVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 197 · function

```
int64_t webrtc::rtc_units_impl::UnitBase::PlusInfinityVal()
```

AST · строки 197–199

```
198 Возвращает std::numeric_limits<int64_t>::max()
```

<a id="sym-2024579"></a>

## webrtc::rtc_units_impl::UnitBase::MinusInfinityVal

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 200 · function

```
int64_t webrtc::rtc_units_impl::UnitBase::MinusInfinityVal()
```

AST · строки 200–202

```
201 Возвращает std::numeric_limits<int64_t>::min()
```

<a id="sym-2024580"></a>

## webrtc::rtc_units_impl::UnitBase::AsSubClassRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 204 · function

```
Unit_T & webrtc::rtc_units_impl::UnitBase::AsSubClassRef()
```

Границы Ctags · строки 204–204

```
204 Возвращает static_cast<Unit_T&>(*this)
```

<a id="sym-2024581"></a>

## webrtc::rtc_units_impl::UnitBase::AsSubClassRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 205 · function

```
const Unit_T & webrtc::rtc_units_impl::UnitBase::AsSubClassRef() const
```

Границы Ctags · строки 205–207

```
206 Возвращает static_cast<const Unit_T&>(*this)
```

<a id="sym-2024582"></a>

## webrtc::rtc_units_impl::UnitBase::DivRoundPositiveToNearest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 209 · function

```
int64_t webrtc::rtc_units_impl::UnitBase::DivRoundPositiveToNearest(int64_t n,int64_t d)
```

AST · строки 209–211

```
210 Возвращает (n + d / 2) / d
```

<a id="sym-2024583"></a>

## webrtc::rtc_units_impl::UnitBase::DivRoundToNearest

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 213 · function

```
int64_t webrtc::rtc_units_impl::UnitBase::DivRoundToNearest(int64_t n,int64_t d)
```

AST · строки 213–215

```
214 Возвращает (n + (n >= 0 ? d / 2 : -d / 2)) / d
```

<a id="sym-2024584"></a>

## webrtc::rtc_units_impl::RelativeUnit::Clamped

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 226 · function

```
Unit_T webrtc::rtc_units_impl::RelativeUnit::Clamped(Unit_T min_value,Unit_T max_value) const
```

AST · строки 226–229

```
227 Возвращает std::max(min_value, std::min(UnitBase<Unit_T>::AsSubClassRef(), max_value))
```

<a id="sym-2024585"></a>

## webrtc::rtc_units_impl::RelativeUnit::Clamp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 230 · function

```
void webrtc::rtc_units_impl::RelativeUnit::Clamp(Unit_T min_value,Unit_T max_value)
```

AST · строки 230–232

```
231 Записывает в *this значение Clamped(min_value, max_value)
```

<a id="sym-2024586"></a>

## webrtc::rtc_units_impl::RelativeUnit::operator +

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 233 · function

```
Unit_T webrtc::rtc_units_impl::RelativeUnit::operator +(const Unit_T other) const
```

AST · строки 233–244

```
234 Если (this->IsPlusInfinity() || other.IsPlusInfinity())
235   Вызывает RTC_DCHECK(!this->IsMinusInfinity())
236   Вызывает RTC_DCHECK(!other.IsMinusInfinity())
237   Возвращает this->PlusInfinity()
238 Иначе
238   Если (this->IsMinusInfinity() || other.IsMinusInfinity())
239     Вызывает RTC_DCHECK(!this->IsPlusInfinity())
240     Вызывает RTC_DCHECK(!other.IsPlusInfinity())
241     Возвращает this->MinusInfinity()
243 Возвращает UnitBase<Unit_T>::FromValue(this->ToValue() + other.ToValue())
```

<a id="sym-2024587"></a>

## webrtc::rtc_units_impl::RelativeUnit::operator -

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 245 · function

```
Unit_T webrtc::rtc_units_impl::RelativeUnit::operator -(const Unit_T other) const
```

AST · строки 245–256

```
246 Если (this->IsPlusInfinity() || other.IsMinusInfinity())
247   Вызывает RTC_DCHECK(!this->IsMinusInfinity())
248   Вызывает RTC_DCHECK(!other.IsPlusInfinity())
249   Возвращает this->PlusInfinity()
250 Иначе
250   Если (this->IsMinusInfinity() || other.IsPlusInfinity())
251     Вызывает RTC_DCHECK(!this->IsPlusInfinity())
252     Вызывает RTC_DCHECK(!other.IsMinusInfinity())
253     Возвращает this->MinusInfinity()
255 Возвращает UnitBase<Unit_T>::FromValue(this->ToValue() - other.ToValue())
```

<a id="sym-2024588"></a>

## webrtc::rtc_units_impl::RelativeUnit::operator +=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 257 · function

```
Unit_T & webrtc::rtc_units_impl::RelativeUnit::operator +=(const Unit_T other)
```

Границы Ctags · строки 257–260

```
258 Записывает в *this значение *this + other
259 Возвращает this->AsSubClassRef()
```

<a id="sym-2024589"></a>

## webrtc::rtc_units_impl::RelativeUnit::operator -=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 261 · function

```
Unit_T & webrtc::rtc_units_impl::RelativeUnit::operator -=(const Unit_T other)
```

Границы Ctags · строки 261–264

```
262 Записывает в *this значение *this - other
263 Возвращает this->AsSubClassRef()
```

<a id="sym-2024590"></a>

## webrtc::rtc_units_impl::RelativeUnit::operator /

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 265 · function

```
double webrtc::rtc_units_impl::RelativeUnit::operator /(const Unit_T other) const
```

AST · строки 265–268

```
266 Возвращает UnitBase<Unit_T>::template ToValue<double>() / other.template ToValue<double>()
```

<a id="sym-2024591"></a>

## webrtc::rtc_units_impl::RelativeUnit::operator /

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 271 · function

```
Unit_T webrtc::rtc_units_impl::RelativeUnit::operator /(T scalar) const
```

AST · строки 271–273

```
272 Возвращает UnitBase<Unit_T>::FromValue(std::llround(this->ToValue() / scalar))
```

<a id="sym-2024592"></a>

## webrtc::rtc_units_impl::RelativeUnit::operator /

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 276 · function

```
Unit_T webrtc::rtc_units_impl::RelativeUnit::operator /(T scalar) const
```

AST · строки 276–278

```
277 Возвращает UnitBase<Unit_T>::FromValue(this->ToValue() / scalar)
```

<a id="sym-2024593"></a>

## webrtc::rtc_units_impl::RelativeUnit::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 279 · function

```
Unit_T webrtc::rtc_units_impl::RelativeUnit::operator *(double scalar) const
```

AST · строки 279–281

```
280 Возвращает UnitBase<Unit_T>::FromValue(std::llround(this->ToValue() * scalar))
```

<a id="sym-2024594"></a>

## webrtc::rtc_units_impl::RelativeUnit::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 282 · function

```
Unit_T webrtc::rtc_units_impl::RelativeUnit::operator *(int64_t scalar) const
```

AST · строки 282–284

```
283 Возвращает UnitBase<Unit_T>::FromValue(this->ToValue() * scalar)
```

<a id="sym-2024595"></a>

## webrtc::rtc_units_impl::RelativeUnit::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 285 · function

```
Unit_T webrtc::rtc_units_impl::RelativeUnit::operator *(int32_t scalar) const
```

AST · строки 285–287

```
286 Возвращает UnitBase<Unit_T>::FromValue(this->ToValue() * scalar)
```

<a id="sym-2024596"></a>

## webrtc::rtc_units_impl::RelativeUnit::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 288 · function

```
Unit_T webrtc::rtc_units_impl::RelativeUnit::operator *(size_t scalar) const
```

AST · строки 288–290

```
289 Возвращает UnitBase<Unit_T>::FromValue(this->ToValue() * scalar)
```

<a id="sym-2024597"></a>

## webrtc::rtc_units_impl::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 297 · function

```
Unit_T webrtc::rtc_units_impl::operator *(double scalar,RelativeUnit<Unit_T> other)
```

AST · строки 297–299

```
298 Возвращает other * scalar
```

<a id="sym-2024598"></a>

## webrtc::rtc_units_impl::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 301 · function

```
Unit_T webrtc::rtc_units_impl::operator *(int64_t scalar,RelativeUnit<Unit_T> other)
```

AST · строки 301–303

```
302 Возвращает other * scalar
```

<a id="sym-2024599"></a>

## webrtc::rtc_units_impl::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 305 · function

```
Unit_T webrtc::rtc_units_impl::operator *(int32_t scalar,RelativeUnit<Unit_T> other)
```

AST · строки 305–307

```
306 Возвращает other * scalar
```

<a id="sym-2024600"></a>

## webrtc::rtc_units_impl::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 309 · function

```
Unit_T webrtc::rtc_units_impl::operator *(size_t scalar,RelativeUnit<Unit_T> other)
```

AST · строки 309–311

```
310 Возвращает other * scalar
```

<a id="sym-2024601"></a>

## webrtc::rtc_units_impl::operator -

Source/ThirdParty/WebRTC/5414/Include/rtc_base/units/unit_base.h, строка 314 · function

```
Unit_T webrtc::rtc_units_impl::operator -(RelativeUnit<Unit_T> other)
```

AST · строки 314–320

```
315 Если (other.IsPlusInfinity())
316   Возвращает UnitBase<Unit_T>::MinusInfinity()
317 Если (other.IsMinusInfinity())
318   Возвращает UnitBase<Unit_T>::PlusInfinity()
319 Возвращает -1 * other
```

<a id="sym-2024602"></a>

## webrtc::webrtc_function_impl::InlineStorageSize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 40 · function

```
size_t webrtc::webrtc_function_impl::InlineStorageSize()
```

AST · строки 40–43

```
42 Возвращает (sizeof(T) + sizeof(uintptr_t) - 1) / sizeof(uintptr_t)
```

<a id="sym-2024603"></a>

## webrtc::webrtc_function_impl::CallHelpers::CallVoidPtr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 55 · function

```
RetT webrtc::webrtc_function_impl::CallHelpers::CallVoidPtr(VoidUnion * vu,ArgT...args)
```

AST · строки 55–57

```
56 Возвращает (*static_cast<F*>(vu->void_ptr))(std::forward<ArgT>(args)...)
```

<a id="sym-2024604"></a>

## webrtc::webrtc_function_impl::CallHelpers::CallFunPtr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 59 · function

```
RetT webrtc::webrtc_function_impl::CallHelpers::CallFunPtr(VoidUnion * vu,ArgT...args)
```

AST · строки 59–62

```
60 Возвращает (reinterpret_cast<RetT (*)(ArgT...)>(vu->fun_ptr))( std::forward<ArgT>(args)...)
```

<a id="sym-2024605"></a>

## webrtc::webrtc_function_impl::CallHelpers::CallInlineStorage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 65 · function

```
RetT webrtc::webrtc_function_impl::CallHelpers::CallInlineStorage(VoidUnion * vu,ArgT...args)
```

AST · строки 65–68

```
66 Возвращает (*reinterpret_cast<F*>(&vu->inline_storage))( std::forward<ArgT>(args)...)
```

<a id="sym-2024606"></a>

## webrtc::UntypedFunction::PrepareArgs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 149 · function

```
TrivialUntypedFunctionArgs<InlineSize> webrtc::UntypedFunction::PrepareArgs(F && f)
```

AST · строки 149–158

```
152 Объявляет — TrivialUntypedFunctionArgs<InlineSize> args;
153 Операция — new (&args.inline_storage) F_deref(std::forward<F>(f))
154 Записывает в args.call значение reinterpret_cast<webrtc_function_impl::FunVoid*>( webrtc_function_impl::CallHelpers< Signature>::template CallInlineStorage<F_deref>)
157 Возвращает args
```

<a id="sym-2024607"></a>

## webrtc::UntypedFunction::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 160 · function

```
UntypedFunction webrtc::UntypedFunction::Create(TrivialUntypedFunctionArgs<InlineSize> args)
```

AST · строки 160–165

```
161 Объявляет — webrtc_function_impl::VoidUnion vu;
162 Вызывает std::memcpy(&vu.inline_storage, args.inline_storage, sizeof(args.inline_storage))
164 Возвращает UntypedFunction(vu, args.call, nullptr)
```

<a id="sym-2024608"></a>

## webrtc::UntypedFunction::PrepareArgs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 193 · function

```
NontrivialUntypedFunctionArgs webrtc::UntypedFunction::PrepareArgs(F && f)
```

AST · строки 193–210

```
196 Объявляет — NontrivialUntypedFunctionArgs args;
197 Записывает в args.void_ptr значение new F_deref(std::forward<F>(f))
198 Записывает в args.call значение reinterpret_cast<webrtc_function_impl::FunVoid*>( webrtc_function_impl::CallHelpers<Signature>::template CallVoidPtr< F_deref>)
201 Записывает в args.del значение static_cast<void (*)(webrtc_function_impl::VoidUnion*)>( [](webrtc_function_impl::VoidUnion* vu) { // Assuming that this pointer isn't null allows the // compiler to eliminate a null check in the (inlined) // delete operation. RTC_ASSUME(vu->void_ptr != nullptr); delete reinterpret_cast<F_deref*>(vu->void_ptr); })
209 Возвращает args
```

<a id="sym-2024609"></a>

## webrtc::UntypedFunction::PrepareArgs::__anon470d58bb0302

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 202 · function

```
webrtc::UntypedFunction::PrepareArgs::__anon470d58bb0302(webrtc_function_impl::VoidUnion* vu)
```

Лямбда AST · строки 202–208

```
202 Захват лямбды — []
206 Вызывает RTC_ASSUME(vu->void_ptr != nullptr)
207 Операция — delete reinterpret_cast<F_deref*>(vu->void_ptr)
```

<a id="sym-2024610"></a>

## webrtc::UntypedFunction::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 211 · function

```
UntypedFunction webrtc::UntypedFunction::Create(NontrivialUntypedFunctionArgs args)
```

AST · строки 211–215

```
212 Объявляет — webrtc_function_impl::VoidUnion vu;
213 Записывает в vu.void_ptr значение args.void_ptr
214 Возвращает UntypedFunction(vu, args.call, args.del)
```

<a id="sym-2024611"></a>

## webrtc::UntypedFunction::PrepareArgs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 220 · function

```
FunctionPointerUntypedFunctionArgs webrtc::UntypedFunction::PrepareArgs(Signature * f)
```

AST · строки 220–226

```
221 Объявляет — FunctionPointerUntypedFunctionArgs args;
222 Записывает в args.fun_ptr значение reinterpret_cast<webrtc_function_impl::FunVoid*>(f)
223 Записывает в args.call значение reinterpret_cast<webrtc_function_impl::FunVoid*>( webrtc_function_impl::CallHelpers<Signature>::CallFunPtr)
225 Возвращает args
```

<a id="sym-2024612"></a>

## webrtc::UntypedFunction::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 227 · function

```
UntypedFunction webrtc::UntypedFunction::Create(FunctionPointerUntypedFunctionArgs args)
```

AST · строки 227–232

```
228 Объявляет — webrtc_function_impl::VoidUnion vu;
229 Записывает в vu.fun_ptr значение args.fun_ptr
230 Возвращает UntypedFunction(vu, args.fun_ptr == nullptr ? nullptr : args.call, nullptr)
```

<a id="sym-2024613"></a>

## webrtc::UntypedFunction::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 236 · function

```
UntypedFunction webrtc::UntypedFunction::Create(F && f)
```

AST · строки 236–238

```
237 Возвращает Create(PrepareArgs<Signature>(std::forward<F>(f)))
```

<a id="sym-2024614"></a>

## webrtc::UntypedFunction::UntypedFunction

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 241 · function

```
webrtc::UntypedFunction::UntypedFunction()
```

AST · строки 241–241

```
241 Инициализирует — : call_(nullptr), delete_(nullptr)
241 Пустое тело функции.
```

<a id="sym-2024615"></a>

## webrtc::UntypedFunction::UntypedFunction

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 244 · function

```
webrtc::UntypedFunction::UntypedFunction(std::nullptr_t)
```

AST · строки 244–245

```
245 Инициализирует — : call_(nullptr), delete_(nullptr)
245 Пустое тело функции.
```

<a id="sym-2024616"></a>

## webrtc::UntypedFunction::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 246 · function

```
UntypedFunction & webrtc::UntypedFunction::operator =(std::nullptr_t)
```

Границы Ctags · строки 246–253

```
247 Записывает в call_ значение nullptr
248 Если (delete_)
249   Вызывает delete_(&f_)
250   Записывает в delete_ значение nullptr
252 Возвращает *this
```

<a id="sym-2024617"></a>

## webrtc::UntypedFunction::UntypedFunction

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 256 · prototype

```
webrtc::UntypedFunction::UntypedFunction(const UntypedFunction &)
```

Явное объявление · строки 256–256

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024618"></a>

## webrtc::UntypedFunction::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 257 · prototype

```
UntypedFunction & webrtc::UntypedFunction::operator =(const UntypedFunction &)
```

Явное объявление · строки 257–257

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024619"></a>

## webrtc::UntypedFunction::UntypedFunction

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 260 · function

```
webrtc::UntypedFunction::UntypedFunction(UntypedFunction && other)
```

AST · строки 260–263

```
261 Инициализирует — : f_(other.f_), call_(other.call_), delete_(other.delete_)
262 Записывает в other.delete_ значение nullptr
```

<a id="sym-2024620"></a>

## webrtc::UntypedFunction::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 264 · function

```
UntypedFunction & webrtc::UntypedFunction::operator =(UntypedFunction && other)
```

Границы Ctags · строки 264–273

```
265 Если (delete_)
266   Вызывает delete_(&f_)
268 Записывает в f_ значение other.f_
269 Записывает в call_ значение other.call_
270 Записывает в delete_ значение other.delete_
271 Записывает в other.delete_ значение nullptr
272 Возвращает *this
```

<a id="sym-2024621"></a>

## webrtc::UntypedFunction::~UntypedFunction

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 275 · function

```
webrtc::UntypedFunction::~UntypedFunction()
```

AST · строки 275–279

```
276 Если (delete_)
277   Вызывает delete_(&f_)
```

<a id="sym-2024622"></a>

## webrtc::swap

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 281 · function

```
void webrtc::swap(UntypedFunction & a,UntypedFunction & b)
```

AST · строки 281–286

```
282 Объявляет — using std::swap;
283 Вызывает swap(a.f_, b.f_)
284 Вызывает swap(a.call_, b.call_)
285 Вызывает swap(a.delete_, b.delete_)
```

<a id="sym-2024623"></a>

## webrtc::UntypedFunction::operator bool

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 289 · function

```
webrtc::UntypedFunction::operator bool() const
```

Результат определяет оператор != для левого операнда call_ и правого операнда nullptr.

Границы Ctags · строки 289–289

```
289 Возвращает call_ != nullptr
```

<a id="sym-2024624"></a>

## webrtc::UntypedFunction::Call

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 292 · function

```
webrtc_function_impl::CallHelpers<Signature>::return_type webrtc::UntypedFunction::Call(ArgT &&...args)
```

AST · строки 292–297

```
294 Возвращает reinterpret_cast< typename webrtc_function_impl::CallHelpers<Signature>::function_type*>( call_)(&f_, std::forward<ArgT>(args)...)
```

<a id="sym-2024625"></a>

## webrtc::UntypedFunction::IsTriviallyDestructible

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 301 · function

```
bool webrtc::UntypedFunction::IsTriviallyDestructible()
```

Результат определяет оператор == для левого операнда delete_ и правого операнда nullptr.

AST · строки 301–301

```
301 Возвращает delete_ == nullptr
```

<a id="sym-2024626"></a>

## webrtc::UntypedFunction::UntypedFunction

Source/ThirdParty/WebRTC/5414/Include/rtc_base/untyped_function.h, строка 304 · function

```
webrtc::UntypedFunction::UntypedFunction(webrtc_function_impl::VoidUnion f,webrtc_function_impl::FunVoid * call,void (* del)(webrtc_function_impl::VoidUnion *))
```

AST · строки 304–307

```
307 Инициализирует — : f_(f), call_(call), delete_(del)
307 Пустое тело функции.
```

<a id="sym-2024627"></a>

## rtc::VirtualSocket::VirtualSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 39 · prototype

```
rtc::VirtualSocket::VirtualSocket(VirtualSocketServer * server,int family,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024628"></a>

## rtc::VirtualSocket::GetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 42 · prototype

```
SocketAddress rtc::VirtualSocket::GetLocalAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024629"></a>

## rtc::VirtualSocket::GetRemoteAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 43 · prototype

```
SocketAddress rtc::VirtualSocket::GetRemoteAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024630"></a>

## rtc::VirtualSocket::Bind

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 45 · prototype

```
int rtc::VirtualSocket::Bind(const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024631"></a>

## rtc::VirtualSocket::Connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 46 · prototype

```
int rtc::VirtualSocket::Connect(const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024632"></a>

## rtc::VirtualSocket::Close

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 47 · prototype

```
int rtc::VirtualSocket::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024633"></a>

## rtc::VirtualSocket::Send

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 48 · prototype

```
int rtc::VirtualSocket::Send(const void * pv,size_t cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024634"></a>

## rtc::VirtualSocket::SendTo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 49 · prototype

```
int rtc::VirtualSocket::SendTo(const void * pv,size_t cb,const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024635"></a>

## rtc::VirtualSocket::Recv

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 50 · prototype

```
int rtc::VirtualSocket::Recv(void * pv,size_t cb,int64_t * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024636"></a>

## rtc::VirtualSocket::RecvFrom

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 51 · prototype

```
int rtc::VirtualSocket::RecvFrom(void * pv,size_t cb,SocketAddress * paddr,int64_t * timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024637"></a>

## rtc::VirtualSocket::Listen

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 55 · prototype

```
int rtc::VirtualSocket::Listen(int backlog)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024638"></a>

## rtc::VirtualSocket::Accept

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 56 · prototype

```
VirtualSocket * rtc::VirtualSocket::Accept(SocketAddress * paddr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024639"></a>

## rtc::VirtualSocket::GetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 58 · prototype

```
int rtc::VirtualSocket::GetError() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024640"></a>

## rtc::VirtualSocket::SetError

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 59 · prototype

```
void rtc::VirtualSocket::SetError(int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024641"></a>

## rtc::VirtualSocket::GetState

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 60 · prototype

```
ConnState rtc::VirtualSocket::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024642"></a>

## rtc::VirtualSocket::GetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 61 · prototype

```
int rtc::VirtualSocket::GetOption(Option opt,int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024643"></a>

## rtc::VirtualSocket::SetOption

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 62 · prototype

```
int rtc::VirtualSocket::SetOption(Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024644"></a>

## rtc::VirtualSocket::recv_buffer_size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 64 · function

```
size_t rtc::VirtualSocket::recv_buffer_size() const
```

AST · строки 64–64

```
64 Возвращает recv_buffer_size_
```

<a id="sym-2024645"></a>

## rtc::VirtualSocket::send_buffer_size

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 65 · function

```
size_t rtc::VirtualSocket::send_buffer_size() const
```

Возвращает результат send_buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает send_buffer_.size()
```

<a id="sym-2024646"></a>

## rtc::VirtualSocket::send_buffer_data

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 66 · function

```
const char * rtc::VirtualSocket::send_buffer_data() const
```

Возвращает результат send_buffer_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает send_buffer_.data()
```

<a id="sym-2024647"></a>

## rtc::VirtualSocket::SetLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 69 · prototype

```
void rtc::VirtualSocket::SetLocalAddress(const SocketAddress & addr)
```

Комментарий исходника

```
Used by server sockets to set the local address without binding.
```

<a id="sym-2024648"></a>

## rtc::VirtualSocket::was_any

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 71 · function

```
bool rtc::VirtualSocket::was_any()
```

AST · строки 71–71

```
71 Возвращает was_any_
```

<a id="sym-2024649"></a>

## rtc::VirtualSocket::set_was_any

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 72 · function

```
void rtc::VirtualSocket::set_was_any(bool was_any)
```

Выполняет присваивание was_any_ из was_any. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в was_any_ значение was_any
```

<a id="sym-2024650"></a>

## rtc::VirtualSocket::SetToBlocked

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 74 · prototype

```
void rtc::VirtualSocket::SetToBlocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024651"></a>

## rtc::VirtualSocket::UpdateRecv

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 76 · prototype

```
void rtc::VirtualSocket::UpdateRecv(size_t data_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024652"></a>

## rtc::VirtualSocket::UpdateSend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 77 · prototype

```
void rtc::VirtualSocket::UpdateSend(size_t data_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024653"></a>

## rtc::VirtualSocket::MaybeSignalWriteEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 79 · prototype

```
void rtc::VirtualSocket::MaybeSignalWriteEvent(size_t capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024654"></a>

## rtc::VirtualSocket::AddPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 82 · prototype

```
uint32_t rtc::VirtualSocket::AddPacket(int64_t cur_time,size_t packet_size)
```

Комментарий исходника

```
Adds a packet to be sent. Returns delay, based on network_size_.
```

<a id="sym-2024655"></a>

## rtc::VirtualSocket::UpdateOrderedDelivery

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 84 · prototype

```
int64_t rtc::VirtualSocket::UpdateOrderedDelivery(int64_t ts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024656"></a>

## rtc::VirtualSocket::PurgeNetworkPackets

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 87 · prototype

```
size_t rtc::VirtualSocket::PurgeNetworkPackets(int64_t cur_time)
```

Комментарий исходника

```
Removes stale packets from the network. Returns current size.
```

<a id="sym-2024657"></a>

## rtc::VirtualSocket::PostPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 89 · prototype

```
void rtc::VirtualSocket::PostPacket(webrtc::TimeDelta delay,std::unique_ptr<Packet> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024658"></a>

## rtc::VirtualSocket::PostConnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 90 · prototype

```
void rtc::VirtualSocket::PostConnect(webrtc::TimeDelta delay,const SocketAddress & remote_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024659"></a>

## rtc::VirtualSocket::PostDisconnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 91 · prototype

```
void rtc::VirtualSocket::PostDisconnect(webrtc::TimeDelta delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024660"></a>

## rtc::VirtualSocket::SafetyBlock::SafetyBlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 97 · prototype

```
rtc::VirtualSocket::SafetyBlock::SafetyBlock(VirtualSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024661"></a>

## rtc::VirtualSocket::SafetyBlock::SafetyBlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 98 · prototype

```
rtc::VirtualSocket::SafetyBlock::SafetyBlock(const SafetyBlock &)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024662"></a>

## rtc::VirtualSocket::SafetyBlock::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 99 · prototype

```
SafetyBlock & rtc::VirtualSocket::SafetyBlock::operator =(const SafetyBlock &)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024663"></a>

## rtc::VirtualSocket::SafetyBlock::~SafetyBlock

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 100 · prototype

```
rtc::VirtualSocket::SafetyBlock::~SafetyBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024664"></a>

## rtc::VirtualSocket::SafetyBlock::SetNotAlive

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 104 · prototype

```
void rtc::VirtualSocket::SafetyBlock::SetNotAlive()
```

Комментарий исходника

```
Prohibits posted delayed task to access owning VirtualSocket and
cleanups members protected by the `mutex`.
```

<a id="sym-2024665"></a>

## rtc::VirtualSocket::SafetyBlock::IsAlive

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 105 · prototype

```
bool rtc::VirtualSocket::SafetyBlock::IsAlive()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024666"></a>

## rtc::VirtualSocket::SafetyBlock::RecvFrom

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 110 · prototype

```
int rtc::VirtualSocket::SafetyBlock::RecvFrom(void * buffer,size_t size,SocketAddress & addr)
```

Комментарий исходника

```
Copies up to `size` bytes into buffer from the next received packet
and fills `addr` with remote address of that received packet.
Returns number of bytes copied or negative value on failure.
```

<a id="sym-2024667"></a>

## rtc::VirtualSocket::SafetyBlock::Listen

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 112 · prototype

```
void rtc::VirtualSocket::SafetyBlock::Listen()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024668"></a>

## rtc::VirtualSocket::SafetyBlock::Accept

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 119 · prototype

```
AcceptResult rtc::VirtualSocket::SafetyBlock::Accept()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024669"></a>

## rtc::VirtualSocket::SafetyBlock::AddPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 121 · prototype

```
bool rtc::VirtualSocket::SafetyBlock::AddPacket(std::unique_ptr<Packet> packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024670"></a>

## rtc::VirtualSocket::SafetyBlock::PostConnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 122 · prototype

```
void rtc::VirtualSocket::SafetyBlock::PostConnect(webrtc::TimeDelta delay,const SocketAddress & remote_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024671"></a>

## rtc::VirtualSocket::SafetyBlock::PostSignalReadEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 130 · prototype

```
void rtc::VirtualSocket::SafetyBlock::PostSignalReadEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024672"></a>

## rtc::VirtualSocket::SafetyBlock::MaybeSignalReadEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 131 · prototype

```
void rtc::VirtualSocket::SafetyBlock::MaybeSignalReadEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024673"></a>

## rtc::VirtualSocket::SafetyBlock::Connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 132 · prototype

```
Signal rtc::VirtualSocket::SafetyBlock::Connect(PostedConnects::iterator remote_addr_it)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024674"></a>

## rtc::VirtualSocket::SafetyBlock::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 136 · prototype

```
bool alive_ rtc::VirtualSocket::SafetyBlock::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024675"></a>

## rtc::VirtualSocket::SafetyBlock::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 139 · prototype

```
bool pending_read_signal_event_ rtc::VirtualSocket::SafetyBlock::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Flag indicating if async Task to signal SignalReadEvent is posted.
To avoid posting multiple such tasks.
```

<a id="sym-2024676"></a>

## rtc::VirtualSocket::SafetyBlock::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 148 · prototype

```
PostedConnects posted_connects_ rtc::VirtualSocket::SafetyBlock::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Addresses of the sockets for potential connect. For each address there
is a posted task that should finilze the connect.
```

<a id="sym-2024677"></a>

## rtc::VirtualSocket::SafetyBlock::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 151 · prototype

```
std::list<std::unique_ptr<Packet>> recv_buffer_ rtc::VirtualSocket::SafetyBlock::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Data which has been received from the network
```

<a id="sym-2024678"></a>

## rtc::VirtualSocket::SafetyBlock::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 155 · prototype

```
absl::optional<std::deque<SocketAddress>> listen_queue_ rtc::VirtualSocket::SafetyBlock::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024679"></a>

## rtc::VirtualSocket::InitiateConnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 167 · prototype

```
int rtc::VirtualSocket::InitiateConnect(const SocketAddress & addr,bool use_delay)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024680"></a>

## rtc::VirtualSocket::CompleteConnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 168 · prototype

```
void rtc::VirtualSocket::CompleteConnect(const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024681"></a>

## rtc::VirtualSocket::SendUdp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 169 · prototype

```
int rtc::VirtualSocket::SendUdp(const void * pv,size_t cb,const SocketAddress & addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024682"></a>

## rtc::VirtualSocket::SendTcp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 170 · prototype

```
int rtc::VirtualSocket::SendTcp(const void * pv,size_t cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024683"></a>

## rtc::VirtualSocket::OnSocketServerReadyToSend

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 172 · prototype

```
void rtc::VirtualSocket::OnSocketServerReadyToSend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024684"></a>

## rtc::VirtualSocketServer::VirtualSocketServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 219 · prototype

```
rtc::VirtualSocketServer::VirtualSocketServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024685"></a>

## rtc::VirtualSocketServer::VirtualSocketServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 223 · prototype

```
rtc::VirtualSocketServer::VirtualSocketServer(ThreadProcessingFakeClock * fake_clock)
```

Комментарий исходника

```
This constructor needs to be used if the test uses a fake clock and
ProcessMessagesUntilIdle, since ProcessMessagesUntilIdle needs a way of
advancing time.
```

<a id="sym-2024686"></a>

## rtc::VirtualSocketServer::VirtualSocketServer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 226 · prototype

```
rtc::VirtualSocketServer::VirtualSocketServer(const VirtualSocketServer &)
```

Явное объявление · строки 226–226

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024687"></a>

## rtc::VirtualSocketServer::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 227 · prototype

```
VirtualSocketServer & rtc::VirtualSocketServer::operator =(const VirtualSocketServer &)
```

Явное объявление · строки 227–227

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024688"></a>

## rtc::VirtualSocketServer::GetDefaultSourceAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 233 · prototype

```
IPAddress rtc::VirtualSocketServer::GetDefaultSourceAddress(int family)
```

Комментарий исходника

```
The default source address specifies which local address to use when a
socket is bound to the 'any' address, e.g. 0.0.0.0. (If not set, the 'any'
address is used as the source address on outgoing virtual packets, exposed
to recipient's RecvFrom).
```

<a id="sym-2024689"></a>

## rtc::VirtualSocketServer::SetDefaultSourceAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 234 · prototype

```
void rtc::VirtualSocketServer::SetDefaultSourceAddress(const IPAddress & from_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024690"></a>

## rtc::VirtualSocketServer::set_bandwidth

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 238 · prototype

```
void rtc::VirtualSocketServer::set_bandwidth(uint32_t bandwidth)
```

Комментарий исходника

```
Limits the network bandwidth (maximum bytes per second).  Zero means that
all sends occur instantly.  Defaults to 0.
```

<a id="sym-2024691"></a>

## rtc::VirtualSocketServer::set_network_capacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 242 · prototype

```
void rtc::VirtualSocketServer::set_network_capacity(uint32_t capacity)
```

Комментарий исходника

```
Limits the amount of data which can be in flight on the network without
packet loss (on a per sender basis).  Defaults to 64 KB.
```

<a id="sym-2024692"></a>

## rtc::VirtualSocketServer::send_buffer_capacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 245 · prototype

```
uint32_t rtc::VirtualSocketServer::send_buffer_capacity() const
```

Комментарий исходника

```
The amount of data which can be buffered by tcp on the sender's side
```

<a id="sym-2024693"></a>

## rtc::VirtualSocketServer::set_send_buffer_capacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 246 · prototype

```
void rtc::VirtualSocketServer::set_send_buffer_capacity(uint32_t capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024694"></a>

## rtc::VirtualSocketServer::recv_buffer_capacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 249 · prototype

```
uint32_t rtc::VirtualSocketServer::recv_buffer_capacity() const
```

Комментарий исходника

```
The amount of data which can be buffered by tcp on the receiver's side
```

<a id="sym-2024695"></a>

## rtc::VirtualSocketServer::set_recv_buffer_capacity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 250 · prototype

```
void rtc::VirtualSocketServer::set_recv_buffer_capacity(uint32_t capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024696"></a>

## rtc::VirtualSocketServer::set_delay_mean

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 255 · prototype

```
void rtc::VirtualSocketServer::set_delay_mean(uint32_t delay_mean)
```

Комментарий исходника

```
Controls the (transit) delay for packets sent in the network.  This does
not inclue the time required to sit in the send queue.  Both of these
values are measured in milliseconds.  Defaults to no delay.
```

<a id="sym-2024697"></a>

## rtc::VirtualSocketServer::set_delay_stddev

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 256 · prototype

```
void rtc::VirtualSocketServer::set_delay_stddev(uint32_t delay_stddev)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024698"></a>

## rtc::VirtualSocketServer::set_delay_samples

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 257 · prototype

```
void rtc::VirtualSocketServer::set_delay_samples(uint32_t delay_samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024699"></a>

## rtc::VirtualSocketServer::UpdateDelayDistribution

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 261 · prototype

```
void rtc::VirtualSocketServer::UpdateDelayDistribution()
```

Комментарий исходника

```
If the (transit) delay parameters are modified, this method should be
called to recompute the new distribution.
```

<a id="sym-2024700"></a>

## rtc::VirtualSocketServer::set_drop_probability

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 265 · prototype

```
void rtc::VirtualSocketServer::set_drop_probability(double drop_prob)
```

Комментарий исходника

```
Controls the (uniform) probability that any sent packet is dropped.  This
is separate from calculations to drop based on queue size.
```

<a id="sym-2024701"></a>

## rtc::VirtualSocketServer::set_max_udp_payload

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 270 · prototype

```
void rtc::VirtualSocketServer::set_max_udp_payload(size_t payload_size)
```

Комментарий исходника

```
Controls the maximum UDP payload for the networks simulated
by this server. Any UDP payload sent that is larger than this will
be dropped.
```

<a id="sym-2024702"></a>

## rtc::VirtualSocketServer::SetSendingBlocked

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 280 · prototype

```
void rtc::VirtualSocketServer::SetSendingBlocked(bool blocked)
```

Комментарий исходника

```
If `blocked` is true, subsequent attempts to send will result in -1 being
returned, with the socket error set to EWOULDBLOCK.

If this method is later called with `blocked` set to false, any sockets
that previously failed to send with EWOULDBLOCK will emit SignalWriteEvent.

This can be used to simulate the send buffer on a network interface being
full, and test functionality related to EWOULDBLOCK/SignalWriteEvent.
```

<a id="sym-2024703"></a>

## rtc::VirtualSocketServer::CreateSocket

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 283 · prototype

```
VirtualSocket * rtc::VirtualSocketServer::CreateSocket(int family,int type)
```

Комментарий исходника

```
SocketFactory:
```

<a id="sym-2024704"></a>

## rtc::VirtualSocketServer::SetMessageQueue

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 286 · prototype

```
void rtc::VirtualSocketServer::SetMessageQueue(Thread * queue)
```

Комментарий исходника

```
SocketServer:
```

<a id="sym-2024705"></a>

## rtc::VirtualSocketServer::Wait

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 287 · prototype

```
bool rtc::VirtualSocketServer::Wait(webrtc::TimeDelta max_wait_duration,bool process_io)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024706"></a>

## rtc::VirtualSocketServer::WakeUp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 288 · prototype

```
void rtc::VirtualSocketServer::WakeUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024707"></a>

## rtc::VirtualSocketServer::SetDelayOnAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 290 · function

```
void rtc::VirtualSocketServer::SetDelayOnAddress(const rtc::SocketAddress & address,int delay_ms)
```

AST · строки 290–292

```
291 Записывает в delay_by_ip_[address.ipaddr()] значение delay_ms
```

<a id="sym-2024708"></a>

## rtc::VirtualSocketServer::SetAlternativeLocalAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 301 · prototype

```
void rtc::VirtualSocketServer::SetAlternativeLocalAddress(const rtc::IPAddress & address,const rtc::IPAddress & alternative)
```

Комментарий исходника

```
Used by TurnPortTest and TcpPortTest (for example), to mimic a case where
a proxy returns the local host address instead of the original one the
port was bound against. Please see WebRTC issue 3927 for more detail.

If SetAlternativeLocalAddress(A, B) is called, then when something
attempts to bind a socket to address A, it will get a socket bound to
address B instead.
```

<a id="sym-2024709"></a>

## rtc::VirtualSocketServer::CreateDistribution

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 307 · prototype

```
std::unique_ptr<Function> rtc::VirtualSocketServer::CreateDistribution(uint32_t mean,uint32_t stddev,uint32_t samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024710"></a>

## rtc::VirtualSocketServer::ProcessMessagesUntilIdle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 314 · prototype

```
bool rtc::VirtualSocketServer::ProcessMessagesUntilIdle()
```

Комментарий исходника

```
Similar to Thread::ProcessMessages, but it only processes messages until
there are no immediate messages or pending network traffic.  Returns false
if Thread::Stop() was called.
```

<a id="sym-2024711"></a>

## rtc::VirtualSocketServer::SetNextPortForTesting

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 317 · prototype

```
void rtc::VirtualSocketServer::SetNextPortForTesting(uint16_t port)
```

Комментарий исходника

```
Sets the next port number to use for testing.
```

<a id="sym-2024712"></a>

## rtc::VirtualSocketServer::CloseTcpConnections

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 321 · prototype

```
bool rtc::VirtualSocketServer::CloseTcpConnections(const SocketAddress & addr_local,const SocketAddress & addr_remote)
```

Комментарий исходника

```
Close a pair of Tcp connections by addresses. Both connections will have
its own OnClose invoked.
```

<a id="sym-2024713"></a>

## rtc::VirtualSocketServer::sent_packets

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 326 · prototype

```
uint32_t rtc::VirtualSocketServer::sent_packets() const
```

Комментарий исходника

```
Number of packets that clients have attempted to send through this virtual
socket server. Intended to be used for test assertions.
```

<a id="sym-2024714"></a>

## rtc::VirtualSocketServer::AssignBindAddress

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 330 · prototype

```
SocketAddress rtc::VirtualSocketServer::AssignBindAddress(const SocketAddress & app_addr)
```

Комментарий исходника

```
Assign IP and Port if application's address is unspecified. Also apply
`alternative_address_mapping_`.
```

<a id="sym-2024715"></a>

## rtc::VirtualSocketServer::Bind

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 333 · prototype

```
int rtc::VirtualSocketServer::Bind(VirtualSocket * socket,const SocketAddress & addr)
```

Комментарий исходника

```
Binds the given socket to the given (fully-defined) address.
```

<a id="sym-2024716"></a>

## rtc::VirtualSocketServer::Unbind

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 335 · prototype

```
int rtc::VirtualSocketServer::Unbind(const SocketAddress & addr,VirtualSocket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024717"></a>

## rtc::VirtualSocketServer::AddConnection

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 338 · prototype

```
void rtc::VirtualSocketServer::AddConnection(const SocketAddress & client,const SocketAddress & server,VirtualSocket * socket)
```

Комментарий исходника

```
Adds a mapping between this socket pair and the socket.
```

<a id="sym-2024718"></a>

## rtc::VirtualSocketServer::Connect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 343 · prototype

```
int rtc::VirtualSocketServer::Connect(VirtualSocket * socket,const SocketAddress & remote_addr,bool use_delay)
```

Комментарий исходника

```
Connects the given socket to the socket at the given address
```

<a id="sym-2024719"></a>

## rtc::VirtualSocketServer::Disconnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 348 · prototype

```
bool rtc::VirtualSocketServer::Disconnect(VirtualSocket * socket)
```

Комментарий исходника

```
Sends a disconnect message to the socket at the given address
```

<a id="sym-2024720"></a>

## rtc::VirtualSocketServer::Disconnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 351 · prototype

```
bool rtc::VirtualSocketServer::Disconnect(const SocketAddress & addr)
```

Комментарий исходника

```
Lookup address, and disconnect corresponding socket.
```

<a id="sym-2024721"></a>

## rtc::VirtualSocketServer::Disconnect

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 354 · prototype

```
bool rtc::VirtualSocketServer::Disconnect(const SocketAddress & local_addr,const SocketAddress & remote_addr)
```

Комментарий исходника

```
Lookup connection, close corresponding socket.
```

<a id="sym-2024722"></a>

## rtc::VirtualSocketServer::SendUdp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 358 · prototype

```
int rtc::VirtualSocketServer::SendUdp(VirtualSocket * socket,const char * data,size_t data_size,const SocketAddress & remote_addr)
```

Комментарий исходника

```
Sends the given packet to the socket at the given address (if one exists).
```

<a id="sym-2024723"></a>

## rtc::VirtualSocketServer::SendTcp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 364 · prototype

```
void rtc::VirtualSocketServer::SendTcp(VirtualSocket * socket)
```

Комментарий исходника

```
Moves as much data as possible from the sender's buffer to the network
```

<a id="sym-2024724"></a>

## rtc::VirtualSocketServer::SendTcp

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 367 · prototype

```
void rtc::VirtualSocketServer::SendTcp(const SocketAddress & addr)
```

Комментарий исходника

```
Like above, but lookup sender by address.
```

<a id="sym-2024725"></a>

## rtc::VirtualSocketServer::SendDelay

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 370 · prototype

```
uint32_t rtc::VirtualSocketServer::SendDelay(uint32_t size)
```

Комментарий исходника

```
Computes the number of milliseconds required to send a packet of this size.
```

<a id="sym-2024726"></a>

## rtc::VirtualSocketServer::GetNextIP

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 377 · prototype

```
IPAddress rtc::VirtualSocketServer::GetNextIP(int family)
```

Комментарий исходника

```
Returns a new IP not used before in this network.
```

<a id="sym-2024727"></a>

## rtc::VirtualSocketServer::LookupBinding

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 380 · prototype

```
VirtualSocket * rtc::VirtualSocketServer::LookupBinding(const SocketAddress & addr)
```

Комментарий исходника

```
Find the socket bound to the given address
```

<a id="sym-2024728"></a>

## rtc::VirtualSocketServer::GetNextPort

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 384 · prototype

```
uint16_t rtc::VirtualSocketServer::GetNextPort()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024729"></a>

## rtc::VirtualSocketServer::LookupConnection

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 387 · prototype

```
VirtualSocket * rtc::VirtualSocketServer::LookupConnection(const SocketAddress & client,const SocketAddress & server)
```

Комментарий исходника

```
Find the socket pair corresponding to this server address.
```

<a id="sym-2024730"></a>

## rtc::VirtualSocketServer::RemoveConnection

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 390 · prototype

```
void rtc::VirtualSocketServer::RemoveConnection(const SocketAddress & client,const SocketAddress & server)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024731"></a>

## rtc::VirtualSocketServer::AddPacketToNetwork

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 394 · prototype

```
void rtc::VirtualSocketServer::AddPacketToNetwork(VirtualSocket * socket,VirtualSocket * recipient,int64_t cur_time,const char * data,size_t data_size,size_t header_size,bool ordered)
```

Комментарий исходника

```
Places a packet on the network.
```

<a id="sym-2024732"></a>

## rtc::VirtualSocketServer::GetTransitDelay

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 405 · prototype

```
uint32_t rtc::VirtualSocketServer::GetTransitDelay(Socket * socket)
```

Комментарий исходника

```
If the delay has been set for the address of the socket, returns the set
delay. Otherwise, returns a random transit delay chosen from the
appropriate distribution.
```

<a id="sym-2024733"></a>

## rtc::VirtualSocketServer::Accumulate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 408 · prototype

```
std::unique_ptr<Function> rtc::VirtualSocketServer::Accumulate(std::unique_ptr<Function> f)
```

Комментарий исходника

```
Basic operations on functions.
```

<a id="sym-2024734"></a>

## rtc::VirtualSocketServer::Invert

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 409 · prototype

```
std::unique_ptr<Function> rtc::VirtualSocketServer::Invert(std::unique_ptr<Function> f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024735"></a>

## rtc::VirtualSocketServer::Resample

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 410 · prototype

```
std::unique_ptr<Function> rtc::VirtualSocketServer::Resample(std::unique_ptr<Function> f,double x1,double x2,uint32_t samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024736"></a>

## rtc::VirtualSocketServer::Evaluate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 414 · prototype

```
double rtc::VirtualSocketServer::Evaluate(const Function * f,double x)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024737"></a>

## rtc::VirtualSocketServer::CanInteractWith

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 432 · prototype

```
bool rtc::VirtualSocketServer::CanInteractWith(VirtualSocket * local,VirtualSocket * remote)
```

Комментарий исходника

```
Determine if two sockets should be able to communicate.
We don't (currently) specify an address family for sockets; instead,
the currently bound address is used to infer the address family.
Any socket that is not explicitly bound to an IPv4 address is assumed to be
dual-stack capable.
This function tests if two addresses can communicate, as well as the
sockets to which they may be bound (the addresses may or may not yet be
bound to the sockets).
First the addresses are tested (after normalization):
If both have the same family, then communication is OK.
If only one is IPv4 then false, unless the other is bound to ::.
This applies even if the IPv4 address is 0.0.0.0.
The socket arguments are optional; the sockets are checked to see if they
were explicitly bound to IPv6-any ('::'), and if so communication is
permitted.
NB: This scheme doesn't permit non-dualstack IPv6 sockets.
```

<a id="sym-2024738"></a>

## rtc::VirtualSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 456 · prototype

```
uint32_t bandwidth_ rtc::VirtualSocketServer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024739"></a>

## rtc::VirtualSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 457 · prototype

```
uint32_t network_capacity_ rtc::VirtualSocketServer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024740"></a>

## rtc::VirtualSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 458 · prototype

```
uint32_t send_buffer_capacity_ rtc::VirtualSocketServer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024741"></a>

## rtc::VirtualSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 459 · prototype

```
uint32_t recv_buffer_capacity_ rtc::VirtualSocketServer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024742"></a>

## rtc::VirtualSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 460 · prototype

```
uint32_t delay_mean_ rtc::VirtualSocketServer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024743"></a>

## rtc::VirtualSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 461 · prototype

```
uint32_t delay_stddev_ rtc::VirtualSocketServer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024744"></a>

## rtc::VirtualSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 462 · prototype

```
uint32_t delay_samples_ rtc::VirtualSocketServer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024745"></a>

## rtc::VirtualSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 465 · prototype

```
uint32_t sent_packets_ rtc::VirtualSocketServer::RTC_GUARDED_BY(mutex_)
```

Явное объявление · строки 465–465

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024746"></a>

## rtc::VirtualSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 471 · prototype

```
double drop_prob_ rtc::VirtualSocketServer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024747"></a>

## rtc::VirtualSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 475 · prototype

```
size_t max_udp_payload_ rtc::VirtualSocketServer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
The largest UDP payload permitted on this virtual socket server.
The default is the max size of IPv4 fragmented UDP packet payload:
65535 bytes - 8 bytes UDP header - 20 bytes IP header.
```

<a id="sym-2024748"></a>

## rtc::VirtualSocketServer::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_base/virtual_socket_server.h, строка 477 · prototype

```
bool sending_blocked_ rtc::VirtualSocketServer::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024749"></a>

## rtc::internal::WeakReference::Flag::Flag

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 97 · prototype

```
rtc::internal::WeakReference::Flag::Flag()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024750"></a>

## rtc::internal::WeakReference::Flag::Invalidate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 99 · prototype

```
void rtc::internal::WeakReference::Flag::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024751"></a>

## rtc::internal::WeakReference::Flag::IsValid

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 100 · prototype

```
bool rtc::internal::WeakReference::Flag::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024752"></a>

## rtc::internal::WeakReference::WeakReference

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 111 · prototype

```
rtc::internal::WeakReference::WeakReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024753"></a>

## rtc::internal::WeakReference::WeakReference

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 112 · prototype

```
rtc::internal::WeakReference::WeakReference(const Flag * flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024754"></a>

## rtc::internal::WeakReference::~WeakReference

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 113 · prototype

```
rtc::internal::WeakReference::~WeakReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024755"></a>

## rtc::internal::WeakReference::WeakReference

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 115 · prototype

```
rtc::internal::WeakReference::WeakReference(WeakReference && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024756"></a>

## rtc::internal::WeakReference::WeakReference

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 116 · prototype

```
rtc::internal::WeakReference::WeakReference(const WeakReference & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024757"></a>

## rtc::internal::WeakReference::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 117 · prototype

```
WeakReference & rtc::internal::WeakReference::operator =(WeakReference && other)
```

Явное объявление · строки 117–117

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2024758"></a>

## rtc::internal::WeakReference::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 118 · prototype

```
WeakReference & rtc::internal::WeakReference::operator =(const WeakReference & other)
```

Явное объявление · строки 118–118

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2024759"></a>

## rtc::internal::WeakReference::is_valid

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 120 · prototype

```
bool rtc::internal::WeakReference::is_valid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024760"></a>

## rtc::internal::WeakReferenceOwner::WeakReferenceOwner

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 128 · prototype

```
rtc::internal::WeakReferenceOwner::WeakReferenceOwner()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024761"></a>

## rtc::internal::WeakReferenceOwner::~WeakReferenceOwner

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 129 · prototype

```
rtc::internal::WeakReferenceOwner::~WeakReferenceOwner()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024762"></a>

## rtc::internal::WeakReferenceOwner::GetRef

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 131 · prototype

```
WeakReference rtc::internal::WeakReferenceOwner::GetRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024763"></a>

## rtc::internal::WeakReferenceOwner::HasRefs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 133 · function

```
bool rtc::internal::WeakReferenceOwner::HasRefs() const
```

AST · строки 133–133

```
133 Возвращает flag_.get() && !flag_->HasOneRef()
```

<a id="sym-2024764"></a>

## rtc::internal::WeakReferenceOwner::Invalidate

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 135 · prototype

```
void rtc::internal::WeakReferenceOwner::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024765"></a>

## rtc::internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 147 · prototype

```
rtc::internal::WeakPtrBase::WeakPtrBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024766"></a>

## rtc::internal::WeakPtrBase::~WeakPtrBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 148 · prototype

```
rtc::internal::WeakPtrBase::~WeakPtrBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024767"></a>

## rtc::internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 150 · prototype

```
rtc::internal::WeakPtrBase::WeakPtrBase(const WeakPtrBase & other)
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024768"></a>

## rtc::internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 151 · prototype

```
rtc::internal::WeakPtrBase::WeakPtrBase(WeakPtrBase && other)
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024769"></a>

## rtc::internal::WeakPtrBase::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 152 · prototype

```
WeakPtrBase & rtc::internal::WeakPtrBase::operator =(const WeakPtrBase & other)
```

Явное объявление · строки 152–152

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2024770"></a>

## rtc::internal::WeakPtrBase::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 153 · prototype

```
WeakPtrBase & rtc::internal::WeakPtrBase::operator =(WeakPtrBase && other)
```

Явное объявление · строки 153–153

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2024771"></a>

## rtc::internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 156 · prototype

```
rtc::internal::WeakPtrBase::WeakPtrBase(const WeakReference & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024772"></a>

## rtc::WeakPtr::WeakPtr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 169 · function

```
rtc::WeakPtr::WeakPtr()
```

AST · строки 169–169

```
169 Инициализирует — : ptr_(nullptr)
169 Пустое тело функции.
```

<a id="sym-2024773"></a>

## rtc::WeakPtr::WeakPtr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 174 · function

```
rtc::WeakPtr::WeakPtr(const WeakPtr<U> & other)
```

AST · строки 174–175

```
175 Инициализирует — : internal::WeakPtrBase(other), ptr_(other.ptr_)
175 Пустое тело функции.
```

<a id="sym-2024774"></a>

## rtc::WeakPtr::WeakPtr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 177 · function

```
rtc::WeakPtr::WeakPtr(WeakPtr<U> && other)
```

AST · строки 177–178

```
178 Инициализирует — : internal::WeakPtrBase(std::move(other)), ptr_(other.ptr_)
178 Пустое тело функции.
```

<a id="sym-2024775"></a>

## rtc::WeakPtr::get

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 180 · function

```
T * rtc::WeakPtr::get() const
```

AST · строки 180–180

```
180 Возвращает ref_.is_valid() ? ptr_ : nullptr
```

<a id="sym-2024776"></a>

## rtc::WeakPtr::operator *

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 182 · function

```
T & rtc::WeakPtr::operator *() const
```

Границы Ctags · строки 182–185

```
183 Вызывает RTC_DCHECK(get() != nullptr)
184 Возвращает *get()
```

<a id="sym-2024777"></a>

## rtc::WeakPtr::operator ->

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 186 · function

```
T * rtc::WeakPtr::operator ->() const
```

AST · строки 186–189

```
187 Вызывает RTC_DCHECK(get() != nullptr)
188 Возвращает get()
```

<a id="sym-2024778"></a>

## rtc::WeakPtr::reset

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 191 · function

```
void rtc::WeakPtr::reset()
```

AST · строки 191–194

```
192 Записывает в ref_ значение internal::WeakReference()
193 Записывает в ptr_ значение nullptr
```

<a id="sym-2024779"></a>

## rtc::WeakPtr::operator bool

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 197 · function

```
rtc::WeakPtr::operator bool() const
```

Границы Ctags · строки 197–197

```
197 Возвращает get() != nullptr
```

<a id="sym-2024780"></a>

## rtc::WeakPtr::WeakPtr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 204 · function

```
rtc::WeakPtr::WeakPtr(const internal::WeakReference & ref,T * ptr)
```

AST · строки 204–205

```
205 Инициализирует — : internal::WeakPtrBase(ref), ptr_(ptr)
205 Пустое тело функции.
```

<a id="sym-2024781"></a>

## rtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 214 · function

```
bool rtc::operator !=(const WeakPtr<T> & weak_ptr,std::nullptr_t)
```

AST · строки 214–216

```
215 Возвращает !(weak_ptr == nullptr)
```

<a id="sym-2024782"></a>

## rtc::operator !=

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 218 · function

```
bool rtc::operator !=(std::nullptr_t,const WeakPtr<T> & weak_ptr)
```

Результат определяет оператор != для левого операнда weak_ptr и правого операнда nullptr.

AST · строки 218–220

```
219 Возвращает weak_ptr != nullptr
```

<a id="sym-2024783"></a>

## rtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 222 · function

```
bool rtc::operator ==(const WeakPtr<T> & weak_ptr,std::nullptr_t)
```

AST · строки 222–224

```
223 Возвращает weak_ptr.get() == nullptr
```

<a id="sym-2024784"></a>

## rtc::operator ==

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 226 · function

```
bool rtc::operator ==(std::nullptr_t,const WeakPtr<T> & weak_ptr)
```

Результат определяет оператор == для левого операнда weak_ptr и правого операнда nullptr.

AST · строки 226–228

```
227 Возвращает weak_ptr == nullptr
```

<a id="sym-2024785"></a>

## rtc::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 243 · function

```
rtc::WeakPtrFactory::WeakPtrFactory(T * ptr)
```

AST · строки 243–243

```
243 Инициализирует — : ptr_(ptr)
243 Пустое тело функции.
```

<a id="sym-2024786"></a>

## rtc::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 245 · prototype

```
rtc::WeakPtrFactory::WeakPtrFactory()
```

Явное объявление · строки 245–245

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024787"></a>

## rtc::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 246 · prototype

```
rtc::WeakPtrFactory::WeakPtrFactory(const WeakPtrFactory &)
```

Явное объявление · строки 246–246

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024788"></a>

## rtc::WeakPtrFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 247 · prototype

```
WeakPtrFactory & rtc::WeakPtrFactory::operator =(const WeakPtrFactory &)
```

Явное объявление · строки 247–247

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024789"></a>

## rtc::WeakPtrFactory::~WeakPtrFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 249 · function

```
rtc::WeakPtrFactory::~WeakPtrFactory()
```

Выполняет присваивание ptr_ из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–249

```
249 Записывает в ptr_ значение nullptr
```

<a id="sym-2024790"></a>

## rtc::WeakPtrFactory::GetWeakPtr

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 251 · function

```
WeakPtr<T> rtc::WeakPtrFactory::GetWeakPtr()
```

AST · строки 251–254

```
252 Вызывает RTC_DCHECK(ptr_)
253 Возвращает WeakPtr<T>(weak_reference_owner_.GetRef(), ptr_)
```

<a id="sym-2024791"></a>

## rtc::WeakPtrFactory::InvalidateWeakPtrs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 257 · function

```
void rtc::WeakPtrFactory::InvalidateWeakPtrs()
```

AST · строки 257–260

```
258 Вызывает RTC_DCHECK(ptr_)
259 Вызывает weak_reference_owner_.Invalidate()
```

<a id="sym-2024792"></a>

## rtc::WeakPtrFactory::HasWeakPtrs

Source/ThirdParty/WebRTC/5414/Include/rtc_base/weak_ptr.h, строка 263 · function

```
bool rtc::WeakPtrFactory::HasWeakPtrs() const
```

AST · строки 263–266

```
264 Вызывает RTC_DCHECK(ptr_)
265 Возвращает weak_reference_owner_.HasRefs()
```

<a id="sym-2024793"></a>

## webrtc::ResolveCoreWinRTDirect3DDelayload

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/create_direct3d_device.h, строка 23 · prototype

```
bool webrtc::ResolveCoreWinRTDirect3DDelayload()
```

Комментарий исходника

```
Callers must check the return value of ResolveCoreWinRTDirect3DDelayload()
before using CreateDirect3DDeviceFromDXGIDevice().
```

<a id="sym-2024794"></a>

## webrtc::CreateDirect3DDeviceFromDXGIDevice

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/create_direct3d_device.h, строка 27 · prototype

```
HRESULT webrtc::CreateDirect3DDeviceFromDXGIDevice(IDXGIDevice * dxgi_device,ABI::Windows::Graphics::DirectX::Direct3D11::IDirect3DDevice ** out_d3d11_device)
```

Комментарий исходника

```
Allows for the creating of Direct3D Devices from a DXGI device on versions
of Windows greater than Win7.
```

<a id="sym-2024795"></a>

## webrtc::ResolveCoreWinRTDelayload

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/get_activation_factory.h, строка 27 · prototype

```
bool webrtc::ResolveCoreWinRTDelayload()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024796"></a>

## webrtc::RoGetActivationFactoryProxy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/get_activation_factory.h, строка 29 · prototype

```
HRESULT webrtc::RoGetActivationFactoryProxy(HSTRING class_id,const IID & iid,void ** out_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024797"></a>

## webrtc::GetActivationFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/get_activation_factory.h, строка 35 · function

```
HRESULT webrtc::GetActivationFactory(InterfaceType ** factory)
```

AST · строки 35–49

```
36 Объявляет — HSTRING class_id_hstring;
37 Объявляет — HRESULT hr = CreateHstring(runtime_class_id, wcslen(runtime_class_id), &class_id_hstring);
39 Если (FAILED(hr))
40   Возвращает hr
42 Записывает в hr значение RoGetActivationFactoryProxy(class_id_hstring, IID_PPV_ARGS(factory))
43 Если (FAILED(hr))
44   Вызывает DeleteHstring(class_id_hstring)
45   Возвращает hr
48 Возвращает DeleteHstring(class_id_hstring)
```

<a id="sym-2024798"></a>

## webrtc::ResolveCoreWinRTStringDelayload

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/hstring.h, строка 22 · prototype

```
bool webrtc::ResolveCoreWinRTStringDelayload()
```

Комментарий исходника

```
Callers must check the return value of ResolveCoreWinRTStringDelayLoad()
before using these functions.
```

<a id="sym-2024799"></a>

## webrtc::CreateHstring

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/hstring.h, строка 24 · prototype

```
HRESULT webrtc::CreateHstring(const wchar_t * src,uint32_t len,HSTRING * out_hstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024800"></a>

## webrtc::DeleteHstring

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/hstring.h, строка 26 · prototype

```
HRESULT webrtc::DeleteHstring(HSTRING hstr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 44](symbols-2025.md#sym-2024797)

<a id="sym-2024801"></a>

## webrtc::ScopedCOMInitializer::ScopedCOMInitializer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/scoped_com_initializer.h, строка 36 · prototype

```
webrtc::ScopedCOMInitializer::ScopedCOMInitializer()
```

Комментарий исходника

```
Constructor for STA initialization.
```

<a id="sym-2024802"></a>

## webrtc::ScopedCOMInitializer::ScopedCOMInitializer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/scoped_com_initializer.h, строка 39 · prototype

```
webrtc::ScopedCOMInitializer::ScopedCOMInitializer(SelectMTA mta)
```

Комментарий исходника

```
Constructor for MTA initialization.
```

<a id="sym-2024803"></a>

## webrtc::ScopedCOMInitializer::~ScopedCOMInitializer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/scoped_com_initializer.h, строка 41 · prototype

```
webrtc::ScopedCOMInitializer::~ScopedCOMInitializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024804"></a>

## webrtc::ScopedCOMInitializer::ScopedCOMInitializer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/scoped_com_initializer.h, строка 43 · prototype

```
webrtc::ScopedCOMInitializer::ScopedCOMInitializer(const ScopedCOMInitializer &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024805"></a>

## webrtc::ScopedCOMInitializer::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/scoped_com_initializer.h, строка 44 · prototype

```
ScopedCOMInitializer & webrtc::ScopedCOMInitializer::operator =(const ScopedCOMInitializer &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024806"></a>

## webrtc::ScopedCOMInitializer::Succeeded

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/scoped_com_initializer.h, строка 46 · function

```
bool webrtc::ScopedCOMInitializer::Succeeded()
```

Возвращает результат SUCCEEDED с аргументами hr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает SUCCEEDED(hr_)
```

<a id="sym-2024807"></a>

## webrtc::ScopedCOMInitializer::Initialize

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/scoped_com_initializer.h, строка 49 · prototype

```
void webrtc::ScopedCOMInitializer::Initialize(COINIT init)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024808"></a>

## rtc::rtc_win::OSInfo::OSInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 109 · prototype

```
rtc::rtc_win::OSInfo::OSInfo(const OSInfo &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024809"></a>

## rtc::rtc_win::OSInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 110 · prototype

```
OSInfo & rtc::rtc_win::OSInfo::operator =(const OSInfo &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024810"></a>

## rtc::rtc_win::OSInfo::GetInstance

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 112 · prototype

```
OSInfo * rtc::rtc_win::OSInfo::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024811"></a>

## rtc::rtc_win::OSInfo::version

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 114 · function

```
Version rtc::rtc_win::OSInfo::version() const
```

AST · строки 114–114

```
114 Возвращает version_
```

<a id="sym-2024812"></a>

## rtc::rtc_win::OSInfo::version_number

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 115 · function

```
VersionNumber rtc::rtc_win::OSInfo::version_number() const
```

AST · строки 115–115

```
115 Возвращает version_number_
```

<a id="sym-2024813"></a>

## rtc::rtc_win::OSInfo::version_type

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 116 · function

```
VersionType rtc::rtc_win::OSInfo::version_type() const
```

AST · строки 116–116

```
116 Возвращает version_type_
```

<a id="sym-2024814"></a>

## rtc::rtc_win::OSInfo::service_pack

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 117 · function

```
ServicePack rtc::rtc_win::OSInfo::service_pack() const
```

AST · строки 117–117

```
117 Возвращает service_pack_
```

<a id="sym-2024815"></a>

## rtc::rtc_win::OSInfo::service_pack_str

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 118 · function

```
std::string rtc::rtc_win::OSInfo::service_pack_str() const
```

AST · строки 118–118

```
118 Возвращает service_pack_str_
```

<a id="sym-2024816"></a>

## rtc::rtc_win::OSInfo::architecture

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 119 · function

```
WindowsArchitecture rtc::rtc_win::OSInfo::architecture() const
```

AST · строки 119–119

```
119 Возвращает architecture_
```

<a id="sym-2024817"></a>

## rtc::rtc_win::OSInfo::processors

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 120 · function

```
int rtc::rtc_win::OSInfo::processors() const
```

AST · строки 120–120

```
120 Возвращает processors_
```

<a id="sym-2024818"></a>

## rtc::rtc_win::OSInfo::allocation_granularity

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 121 · function

```
size_t rtc::rtc_win::OSInfo::allocation_granularity() const
```

AST · строки 121–121

```
121 Возвращает allocation_granularity_
```

<a id="sym-2024819"></a>

## rtc::rtc_win::OSInfo::wow64_status

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 122 · function

```
WOW64Status rtc::rtc_win::OSInfo::wow64_status() const
```

AST · строки 122–122

```
122 Возвращает wow64_status_
```

<a id="sym-2024820"></a>

## rtc::rtc_win::OSInfo::processor_model_name

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 123 · prototype

```
std::string rtc::rtc_win::OSInfo::processor_model_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024821"></a>

## rtc::rtc_win::OSInfo::GetWOW64StatusForProcess

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 127 · prototype

```
WOW64Status rtc::rtc_win::OSInfo::GetWOW64StatusForProcess(HANDLE process_handle)
```

Комментарий исходника

```
Like wow64_status(), but for the supplied handle instead of the current
process.  This doesn't touch member state, so you can bypass the singleton.
```

<a id="sym-2024822"></a>

## rtc::rtc_win::OSInfo::OSInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 130 · prototype

```
rtc::rtc_win::OSInfo::OSInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024823"></a>

## rtc::rtc_win::OSInfo::~OSInfo

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 131 · prototype

```
rtc::rtc_win::OSInfo::~OSInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024824"></a>

## rtc::rtc_win::GetVersion

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win/windows_version.h, строка 151 · prototype

```
Version rtc::rtc_win::GetVersion()
```

Комментарий исходника

```
Because this is by far the most commonly-requested value from the above
singleton, we add a global-scope accessor here as syntactic sugar.
```

<a id="sym-2024825"></a>

## rtc::win32_inet_ntop

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32.h, строка 43 · prototype

```
const char * rtc::win32_inet_ntop(int af,const void * src,char * dst,socklen_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024826"></a>

## rtc::win32_inet_pton

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32.h, строка 44 · prototype

```
int rtc::win32_inet_pton(int af,const char * src,void * dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024827"></a>

## rtc::WinsockInitializer::WinsockInitializer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_socket_init.h, строка 24 · function

```
rtc::WinsockInitializer::WinsockInitializer()
```

AST · строки 24–28

```
25 Объявляет — WSADATA wsaData;
26 Объявляет — WORD wVersionRequested = MAKEWORD(1, 0);
27 Записывает в err_ значение WSAStartup(wVersionRequested, &wsaData)
```

<a id="sym-2024828"></a>

## rtc::WinsockInitializer::~WinsockInitializer

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_socket_init.h, строка 29 · function

```
rtc::WinsockInitializer::~WinsockInitializer()
```

AST · строки 29–32

```
30 Если (!err_)
31   Вызывает WSACleanup()
```

<a id="sym-2024829"></a>

## rtc::WinsockInitializer::error

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_socket_init.h, строка 33 · function

```
int rtc::WinsockInitializer::error()
```

AST · строки 33–33

```
33 Возвращает err_
```

<a id="sym-2024830"></a>

## rtc::Win32Window::Win32Window

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_window.h, строка 26 · prototype

```
rtc::Win32Window::Win32Window()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024831"></a>

## rtc::Win32Window::~Win32Window

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_window.h, строка 27 · prototype

```
rtc::Win32Window::~Win32Window()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024832"></a>

## rtc::Win32Window::handle

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_window.h, строка 29 · function

```
HWND rtc::Win32Window::handle() const
```

AST · строки 29–29

```
29 Возвращает wnd_
```

<a id="sym-2024833"></a>

## rtc::Win32Window::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_window.h, строка 31 · prototype

```
bool rtc::Win32Window::Create(HWND parent,const wchar_t * title,DWORD style,DWORD exstyle,int x,int y,int cx,int cy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024834"></a>

## rtc::Win32Window::Destroy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_window.h, строка 39 · prototype

```
void rtc::Win32Window::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024835"></a>

## rtc::Win32Window::Shutdown

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_window.h, строка 42 · prototype

```
void rtc::Win32Window::Shutdown()
```

Комментарий исходника

```
Call this when your DLL unloads.
```

<a id="sym-2024836"></a>

## rtc::Win32Window::OnMessage

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_window.h, строка 45 · prototype

```
bool rtc::Win32Window::OnMessage(UINT uMsg,WPARAM wParam,LPARAM lParam,LRESULT & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024837"></a>

## rtc::Win32Window::OnClose

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_window.h, строка 50 · prototype

```
bool rtc::Win32Window::OnClose()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024838"></a>

## rtc::Win32Window::OnNcDestroy

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_window.h, строка 51 · prototype

```
void rtc::Win32Window::OnNcDestroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024839"></a>

## rtc::Win32Window::WndProc

Source/ThirdParty/WebRTC/5414/Include/rtc_base/win32_window.h, строка 54 · prototype

```
LRESULT CALLBACK rtc::Win32Window::WndProc(HWND hwnd,UINT uMsg,WPARAM wParam,LPARAM lParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024840"></a>

## rtc::ExplicitZeroMemory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/zero_memory.h, строка 24 · prototype

```
void rtc::ExplicitZeroMemory(void * ptr,size_t len)
```

Комментарий исходника

```
Fill memory with zeros in a way that the compiler doesn't optimize it away
even if the pointer is not used afterwards.
```

<a id="sym-2024841"></a>

## rtc::ExplicitZeroMemory

Source/ThirdParty/WebRTC/5414/Include/rtc_base/zero_memory.h, строка 29 · function

```
void rtc::ExplicitZeroMemory(rtc::ArrayView<T> a)
```

AST · строки 29–31

```
30 Вызывает ExplicitZeroMemory(a.data(), a.size())
```

<a id="sym-2024842"></a>

## webrtc::test::Converter::Converter

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 24 · prototype

```
webrtc::test::Converter::Converter(int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024843"></a>

## webrtc::test::Converter::ConvertRGBAToI420Video

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 28 · prototype

```
bool webrtc::test::Converter::ConvertRGBAToI420Video(std::string frames_dir,std::string output_file_name,bool delete_frames)
```

Комментарий исходника

```
Converts RGBA to YUV video. If the delete_frames argument is true, the
method will delete the input frames after conversion.
```

<a id="sym-2024844"></a>

## webrtc::test::Converter::YPlaneSize

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 37 · function

```
int webrtc::test::Converter::YPlaneSize() const
```

AST · строки 37–37

```
37 Возвращает width_ * height_
```

<a id="sym-2024845"></a>

## webrtc::test::Converter::UPlaneSize

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 40 · function

```
int webrtc::test::Converter::UPlaneSize() const
```

AST · строки 40–40

```
40 Возвращает ((width_ + 1) / 2) * ((height_) / 2)
```

<a id="sym-2024846"></a>

## webrtc::test::Converter::VPlaneSize

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 43 · function

```
int webrtc::test::Converter::VPlaneSize() const
```

AST · строки 43–43

```
43 Возвращает ((width_ + 1) / 2) * ((height_) / 2)
```

<a id="sym-2024847"></a>

## webrtc::test::Converter::SrcStrideFrame

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 46 · function

```
int webrtc::test::Converter::SrcStrideFrame() const
```

AST · строки 46–46

```
46 Возвращает width_ * 4
```

<a id="sym-2024848"></a>

## webrtc::test::Converter::DstStrideY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 49 · function

```
int webrtc::test::Converter::DstStrideY() const
```

AST · строки 49–49

```
49 Возвращает width_
```

<a id="sym-2024849"></a>

## webrtc::test::Converter::DstStrideU

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 52 · function

```
int webrtc::test::Converter::DstStrideU() const
```

AST · строки 52–52

```
52 Возвращает (width_ + 1) / 2
```

<a id="sym-2024850"></a>

## webrtc::test::Converter::DstStrideV

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 55 · function

```
int webrtc::test::Converter::DstStrideV() const
```

AST · строки 55–55

```
55 Возвращает (width_ + 1) / 2
```

<a id="sym-2024851"></a>

## webrtc::test::Converter::InputFrameSize

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 58 · function

```
int webrtc::test::Converter::InputFrameSize() const
```

AST · строки 58–58

```
58 Возвращает width_ * height_ * 4
```

<a id="sym-2024852"></a>

## webrtc::test::Converter::AddYUVToFile

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 62 · prototype

```
bool webrtc::test::Converter::AddYUVToFile(uint8_t * y_plane,int y_plane_size,uint8_t * u_plane,int u_plane_size,uint8_t * v_plane,int v_plane_size,FILE * output_file)
```

Комментарий исходника

```
Writes the Y, U and V (in this order) planes to the file, thus adding a
raw YUV frame to the file.
```

<a id="sym-2024853"></a>

## webrtc::test::Converter::AddYUVPlaneToFile

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 71 · prototype

```
bool webrtc::test::Converter::AddYUVPlaneToFile(uint8_t * yuv_plane,int yuv_plane_size,FILE * file)
```

Комментарий исходника

```
Adds the Y, U or V plane to the file.
```

<a id="sym-2024854"></a>

## webrtc::test::Converter::ReadRGBAFrame

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 75 · prototype

```
bool webrtc::test::Converter::ReadRGBAFrame(const char * input_file_name,int input_frame_size,unsigned char * buffer)
```

Комментарий исходника

```
Reads a RGBA frame from input_file_name with input_frame_size size in bytes
into the buffer.
```

<a id="sym-2024855"></a>

## webrtc::test::Converter::FindFullFileName

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 81 · prototype

```
std::string webrtc::test::Converter::FindFullFileName(std::string dir_name,std::string file_name)
```

Комментарий исходника

```
Finds the full path name of the file - concatenates the directory and file
names.
```

<a id="sym-2024856"></a>

## webrtc::test::Converter::FileExists

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 84 · prototype

```
bool webrtc::test::Converter::FileExists(std::string file_name_to_check)
```

Комментарий исходника

```
Checks if a file exists.
```

<a id="sym-2024857"></a>

## webrtc::test::Converter::FormFrameName

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/converter/converter.h, строка 88 · prototype

```
std::string webrtc::test::Converter::FormFrameName(int width,int number)
```

Комментарий исходника

```
Returns the name of the file in the form frame_<number>, where <number> is
4 zero padded (i.e. frame_0000, frame_0001, etc.).
```

<a id="sym-2024858"></a>

## webrtc::GrpcSignalingServerInterface::~GrpcSignalingServerInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/grpc_signaling.h, строка 26 · prototype

```
webrtc::GrpcSignalingServerInterface::~GrpcSignalingServerInterface()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024859"></a>

## webrtc::GrpcSignalingServerInterface::Start

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/grpc_signaling.h, строка 29 · prototype

```
void webrtc::GrpcSignalingServerInterface::Start()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024860"></a>

## webrtc::GrpcSignalingServerInterface::Wait

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/grpc_signaling.h, строка 32 · prototype

```
void webrtc::GrpcSignalingServerInterface::Wait()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024861"></a>

## webrtc::GrpcSignalingServerInterface::Stop

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/grpc_signaling.h, строка 35 · prototype

```
void webrtc::GrpcSignalingServerInterface::Stop()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024862"></a>

## webrtc::GrpcSignalingServerInterface::SelectedPort

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/grpc_signaling.h, строка 38 · prototype

```
int webrtc::GrpcSignalingServerInterface::SelectedPort()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024863"></a>

## webrtc::GrpcSignalingServerInterface::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/grpc_signaling.h, строка 42 · prototype

```
std::unique_ptr<GrpcSignalingServerInterface> webrtc::GrpcSignalingServerInterface::Create(std::function<void (webrtc::SignalingInterface *)> callback,int port,bool oneshot)
```

Комментарий исходника

```
Create a gRPC server listening on |port| that will run |callback| on each
request. If |oneshot| is true, it will terminate after serving one request.
```

<a id="sym-2024864"></a>

## webrtc::GrpcSignalingClientInterface::~GrpcSignalingClientInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/grpc_signaling.h, строка 52 · prototype

```
webrtc::GrpcSignalingClientInterface::~GrpcSignalingClientInterface()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024865"></a>

## webrtc::GrpcSignalingClientInterface::Start

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/grpc_signaling.h, строка 55 · prototype

```
bool webrtc::GrpcSignalingClientInterface::Start()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024866"></a>

## webrtc::GrpcSignalingClientInterface::signaling_client

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/grpc_signaling.h, строка 56 · prototype

```
webrtc::SignalingInterface * webrtc::GrpcSignalingClientInterface::signaling_client()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024867"></a>

## webrtc::GrpcSignalingClientInterface::Create

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/grpc_signaling.h, строка 59 · prototype

```
std::unique_ptr<GrpcSignalingClientInterface> webrtc::GrpcSignalingClientInterface::Create(const std::string & server_address)
```

Комментарий исходника

```
Create a client to connnect to a server at |server_address|.
```

<a id="sym-2024868"></a>

## webrtc::PeerConnectionClient::PeerConnectionClient

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 34 · prototype

```
webrtc::PeerConnectionClient::PeerConnectionClient(webrtc::PeerConnectionFactoryInterface * factory,webrtc::SignalingInterface * signaling)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024869"></a>

## webrtc::PeerConnectionClient::PeerConnectionClient

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 39 · prototype

```
webrtc::PeerConnectionClient::PeerConnectionClient(const PeerConnectionClient &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024870"></a>

## webrtc::PeerConnectionClient::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 40 · prototype

```
PeerConnectionClient & webrtc::PeerConnectionClient::operator =(const PeerConnectionClient &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024871"></a>

## webrtc::PeerConnectionClient::StartPeerConnection

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 44 · prototype

```
bool webrtc::PeerConnectionClient::StartPeerConnection()
```

Комментарий исходника

```
Set the local description and send offer using the SignalingInterface,
initiating the negotiation process.
```

<a id="sym-2024872"></a>

## webrtc::PeerConnectionClient::IsConnected

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 47 · prototype

```
bool webrtc::PeerConnectionClient::IsConnected()
```

Комментарий исходника

```
Whether the peer connection is connected to the remote peer.
```

<a id="sym-2024873"></a>

## webrtc::PeerConnectionClient::Disconnect

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 50 · prototype

```
void webrtc::PeerConnectionClient::Disconnect()
```

Комментарий исходника

```
Disconnect from the call.
```

<a id="sym-2024874"></a>

## webrtc::PeerConnectionClient::peerConnection

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 52 · function

```
rtc::scoped_refptr<webrtc::PeerConnectionInterface> webrtc::PeerConnectionClient::peerConnection()
```

AST · строки 52–54

```
53 Возвращает peer_connection_
```

<a id="sym-2024875"></a>

## webrtc::PeerConnectionClient::SetOnDataChannel

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 57 · prototype

```
void webrtc::PeerConnectionClient::SetOnDataChannel(std::function<void (rtc::scoped_refptr<webrtc::DataChannelInterface>)> callback)
```

Комментарий исходника

```
Set a callback to run when a DataChannel is created by the remote peer.
```

<a id="sym-2024876"></a>

## webrtc::PeerConnectionClient::dataChannels

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 62 · function

```
std::vector<rtc::scoped_refptr<webrtc::DataChannelInterface>> & webrtc::PeerConnectionClient::dataChannels()
```

AST · строки 62–64

```
63 Возвращает data_channels_
```

<a id="sym-2024877"></a>

## webrtc::PeerConnectionClient::CreateDefaultFactory

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 68 · prototype

```
rtc::scoped_refptr<webrtc::PeerConnectionFactoryInterface> webrtc::PeerConnectionClient::CreateDefaultFactory(rtc::Thread * signaling_thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024878"></a>

## webrtc::PeerConnectionClient::AddIceCandidate

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 71 · prototype

```
void webrtc::PeerConnectionClient::AddIceCandidate(std::unique_ptr<webrtc::IceCandidateInterface> candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024879"></a>

## webrtc::PeerConnectionClient::SetRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 73 · prototype

```
bool webrtc::PeerConnectionClient::SetRemoteDescription(std::unique_ptr<webrtc::SessionDescriptionInterface> desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024880"></a>

## webrtc::PeerConnectionClient::InitializePeerConnection

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 77 · prototype

```
bool webrtc::PeerConnectionClient::InitializePeerConnection(webrtc::PeerConnectionFactoryInterface * factory)
```

Комментарий исходника

```
Initialize the PeerConnection with a given PeerConnectionFactory.
```

<a id="sym-2024881"></a>

## webrtc::PeerConnectionClient::DeletePeerConnection

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 79 · prototype

```
void webrtc::PeerConnectionClient::DeletePeerConnection()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024882"></a>

## webrtc::PeerConnectionClient::OnSignalingChange

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 82 · function

```
void webrtc::PeerConnectionClient::OnSignalingChange(webrtc::PeerConnectionInterface::SignalingState new_state)
```

AST · строки 82–85

```
84 Операция — RTC_LOG(LS_INFO) << __FUNCTION__ << " new state: " << new_state
```

<a id="sym-2024883"></a>

## webrtc::PeerConnectionClient::OnDataChannel

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 86 · prototype

```
void webrtc::PeerConnectionClient::OnDataChannel(rtc::scoped_refptr<webrtc::DataChannelInterface> channel)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024884"></a>

## webrtc::PeerConnectionClient::OnNegotiationNeededEvent

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 88 · prototype

```
void webrtc::PeerConnectionClient::OnNegotiationNeededEvent(uint32_t event_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024885"></a>

## webrtc::PeerConnectionClient::OnIceConnectionChange

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 89 · prototype

```
void webrtc::PeerConnectionClient::OnIceConnectionChange(webrtc::PeerConnectionInterface::IceConnectionState new_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024886"></a>

## webrtc::PeerConnectionClient::OnIceGatheringChange

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 91 · prototype

```
void webrtc::PeerConnectionClient::OnIceGatheringChange(webrtc::PeerConnectionInterface::IceGatheringState new_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024887"></a>

## webrtc::PeerConnectionClient::OnIceCandidate

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 93 · prototype

```
void webrtc::PeerConnectionClient::OnIceCandidate(const webrtc::IceCandidateInterface * candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024888"></a>

## webrtc::PeerConnectionClient::OnIceConnectionReceivingChange

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/peer_connection_client.h, строка 94 · function

```
void webrtc::PeerConnectionClient::OnIceConnectionReceivingChange(bool receiving)
```

AST · строки 94–96

```
95 Операция — RTC_LOG(LS_INFO) << __FUNCTION__ << " receiving? " << receiving
```

<a id="sym-2024889"></a>

## webrtc::SignalingInterface::~SignalingInterface

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/signaling_interface.h, строка 20 · prototype

```
webrtc::SignalingInterface::~SignalingInterface()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2024890"></a>

## webrtc::SignalingInterface::SendIceCandidate

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/signaling_interface.h, строка 23 · prototype

```
void webrtc::SignalingInterface::SendIceCandidate(const webrtc::IceCandidateInterface * candidate)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024891"></a>

## webrtc::SignalingInterface::SendDescription

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/signaling_interface.h, строка 27 · prototype

```
void webrtc::SignalingInterface::SendDescription(const webrtc::SessionDescriptionInterface * sdp)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024892"></a>

## webrtc::SignalingInterface::OnRemoteDescription

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/signaling_interface.h, строка 31 · prototype

```
void webrtc::SignalingInterface::OnRemoteDescription(std::function<void (std::unique_ptr<webrtc::SessionDescriptionInterface> sdp)> callback)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024893"></a>

## webrtc::SignalingInterface::OnIceCandidate

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/data_channel_benchmark/signaling_interface.h, строка 36 · prototype

```
void webrtc::SignalingInterface::OnIceCandidate(std::function<void (std::unique_ptr<webrtc::IceCandidateInterface> candidate)> callback)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2024894"></a>

## webrtc::test::IncrementalLinearLeastSquares::IncrementalLinearLeastSquares

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/linear_least_squares.h, строка 34 · prototype

```
webrtc::test::IncrementalLinearLeastSquares::IncrementalLinearLeastSquares()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024895"></a>

## webrtc::test::IncrementalLinearLeastSquares::~IncrementalLinearLeastSquares

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/linear_least_squares.h, строка 35 · prototype

```
webrtc::test::IncrementalLinearLeastSquares::~IncrementalLinearLeastSquares()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024896"></a>

## webrtc::test::IncrementalLinearLeastSquares::AddObservations

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/linear_least_squares.h, строка 39 · prototype

```
void webrtc::test::IncrementalLinearLeastSquares::AddObservations(const std::vector<std::vector<uint8_t>> & x,const std::vector<std::vector<uint8_t>> & y)
```

Комментарий исходника

```
Add a number of observations. The subvectors of x and y must have the same
length.
```

<a id="sym-2024897"></a>

## webrtc::test::IncrementalLinearLeastSquares::GetBestSolution

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/linear_least_squares.h, строка 44 · prototype

```
std::vector<std::vector<double>> webrtc::test::IncrementalLinearLeastSquares::GetBestSolution() const
```

Комментарий исходника

```
Calculate and return the best linear solution, given the observations so
far.
```

<a id="sym-2024898"></a>

## frozen_frame

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/reference_less_video_analysis_lib.h, строка 24 · prototype

```
bool frozen_frame(std::vector<double> psnr_per_frame,std::vector<double> ssim_per_frame,size_t frame)
```

Комментарий исходника

```
Returns true if the frame is frozen based on psnr and ssim freezing
threshold values.
```

<a id="sym-2024899"></a>

## find_frame_clusters

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/reference_less_video_analysis_lib.h, строка 30 · prototype

```
std::vector<int> find_frame_clusters(const std::vector<double> & psnr_per_frame,const std::vector<double> & ssim_per_frame)
```

Комментарий исходника

```
Returns the vector of identical cluster of frames that are frozen
and appears continuously.
```

<a id="sym-2024900"></a>

## print_freezing_metrics

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/reference_less_video_analysis_lib.h, строка 35 · prototype

```
void print_freezing_metrics(const std::vector<double> & psnr_per_frame,const std::vector<double> & ssim_per_frame)
```

Комментарий исходника

```
Prints various freezing metrics like identical frames,
total unique frames etc.
```

<a id="sym-2024901"></a>

## compute_metrics

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/reference_less_video_analysis_lib.h, строка 40 · prototype

```
void compute_metrics(const rtc::scoped_refptr<webrtc::test::Video> & video,std::vector<double> * psnr_per_frame,std::vector<double> * ssim_per_frame)
```

Комментарий исходника

```
Compute the metrics like freezing score based on PSNR and SSIM values for a
given video file.
```

<a id="sym-2024902"></a>

## run_analysis

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/reference_less_video_analysis_lib.h, строка 46 · prototype

```
int run_analysis(const std::string & video_file)
```

Комментарий исходника

```
Compute freezing score metrics and prints the metrics
for a list of video files.
```

<a id="sym-2024903"></a>

## webrtc::test::CalculateColorTransformationMatrix

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_color_aligner.h, строка 29 · prototype

```
ColorTransformationMatrix webrtc::test::CalculateColorTransformationMatrix(const rtc::scoped_refptr<Video> & reference_video,const rtc::scoped_refptr<Video> & test_video)
```

Комментарий исходника

```
Calculate the optimal color transformation that should be applied to the test
video to match as closely as possible to the reference video.
```

<a id="sym-2024904"></a>

## webrtc::test::CalculateColorTransformationMatrix

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_color_aligner.h, строка 34 · prototype

```
ColorTransformationMatrix webrtc::test::CalculateColorTransformationMatrix(const rtc::scoped_refptr<I420BufferInterface> & reference_frame,const rtc::scoped_refptr<I420BufferInterface> & test_frame)
```

Комментарий исходника

```
Calculate color transformation for a single I420 frame.
```

<a id="sym-2024905"></a>

## webrtc::test::AdjustColors

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_color_aligner.h, строка 39 · prototype

```
rtc::scoped_refptr<Video> webrtc::test::AdjustColors(const ColorTransformationMatrix & color_matrix,const rtc::scoped_refptr<Video> & video)
```

Комментарий исходника

```
Apply a color transformation to a video.
```

<a id="sym-2024906"></a>

## webrtc::test::AdjustColors

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_color_aligner.h, строка 44 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::test::AdjustColors(const ColorTransformationMatrix & color_matrix,const rtc::scoped_refptr<I420BufferInterface> & frame)
```

Комментарий исходника

```
Apply a color transformation to a single I420 frame.
```

<a id="sym-2024907"></a>

## webrtc::test::CropAndZoom

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_geometry_aligner.h, строка 31 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::test::CropAndZoom(const CropRegion & crop_region,const rtc::scoped_refptr<I420BufferInterface> & frame)
```

Комментарий исходника

```
Crops and zooms in on the cropped region so that the returned frame has the
same resolution as the input frame.
```

<a id="sym-2024908"></a>

## webrtc::test::CalculateCropRegion

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_geometry_aligner.h, строка 37 · prototype

```
CropRegion webrtc::test::CalculateCropRegion(const rtc::scoped_refptr<I420BufferInterface> & reference_frame,const rtc::scoped_refptr<I420BufferInterface> & test_frame)
```

Комментарий исходника

```
Calculate the optimal cropping region on the reference frame to maximize SSIM
to the test frame.
```

<a id="sym-2024909"></a>

## webrtc::test::AdjustCropping

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_geometry_aligner.h, строка 44 · prototype

```
rtc::scoped_refptr<I420BufferInterface> webrtc::test::AdjustCropping(const rtc::scoped_refptr<I420BufferInterface> & reference_frame,const rtc::scoped_refptr<I420BufferInterface> & test_frame)
```

Комментарий исходника

```
Returns a cropped and zoomed version of the reference frame that matches up
to the test frame. This is a simple helper function on top of
CalculateCropRegion() and CropAndZoom().
```

<a id="sym-2024910"></a>

## webrtc::test::AdjustCropping

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_geometry_aligner.h, строка 50 · prototype

```
rtc::scoped_refptr<Video> webrtc::test::AdjustCropping(const rtc::scoped_refptr<Video> & reference_video,const rtc::scoped_refptr<Video> & test_video)
```

Комментарий исходника

```
Returns a cropped and zoomed version of the reference video that matches up
to the test video. Frames are individually adjusted for cropping.
```

<a id="sym-2024911"></a>

## webrtc::test::AnalysisResult::AnalysisResult

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 28 · function

```
webrtc::test::AnalysisResult::AnalysisResult()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-2024912"></a>

## webrtc::test::AnalysisResult::AnalysisResult

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 29 · function

```
webrtc::test::AnalysisResult::AnalysisResult(int frame_number,double psnr_value,double ssim_value)
```

AST · строки 29–32

```
30 Инициализирует — : frame_number(frame_number), psnr_value(psnr_value), ssim_value(ssim_value)
32 Пустое тело функции.
```

<a id="sym-2024913"></a>

## webrtc::test::ResultsContainer::ResultsContainer

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 39 · prototype

```
webrtc::test::ResultsContainer::ResultsContainer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024914"></a>

## webrtc::test::ResultsContainer::~ResultsContainer

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 40 · prototype

```
webrtc::test::ResultsContainer::~ResultsContainer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024915"></a>

## webrtc::test::RunAnalysis

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 55 · prototype

```
std::vector<AnalysisResult> webrtc::test::RunAnalysis(const rtc::scoped_refptr<webrtc::test::Video> & reference_video,const rtc::scoped_refptr<webrtc::test::Video> & test_video,const std::vector<size_t> & test_frame_indices)
```

Комментарий исходника

```
A function to run the PSNR and SSIM analysis on the test file. The test file
comprises the frames that were captured during the quality measurement test.
There may be missing or duplicate frames. Also the frames start at a random
position in the original video. We also need to provide a map from test frame
indices to reference frame indices.
```

<a id="sym-2024916"></a>

## webrtc::test::Psnr

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 62 · prototype

```
double webrtc::test::Psnr(const rtc::scoped_refptr<I420BufferInterface> & ref_buffer,const rtc::scoped_refptr<I420BufferInterface> & test_buffer)
```

Комментарий исходника

```
Compute PSNR for an I420 buffer (all planes). The max return value (in the
case where the test and reference frames are exactly the same) will be 48.
```

<a id="sym-2024917"></a>

## webrtc::test::Ssim

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 67 · prototype

```
double webrtc::test::Ssim(const rtc::scoped_refptr<I420BufferInterface> & ref_buffer,const rtc::scoped_refptr<I420BufferInterface> & test_buffer)
```

Комментарий исходника

```
Compute SSIM for an I420 buffer (all planes). The max return value (in the
case where the test and reference frames are exactly the same) will be 1.
```

<a id="sym-2024918"></a>

## webrtc::test::PrintAnalysisResults

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 73 · prototype

```
void webrtc::test::PrintAnalysisResults(const std::string & label,ResultsContainer & results,MetricsLogger & logger)
```

Комментарий исходника

```
Prints the result from the analysis in Chromium performance
numbers compatible format to stdout. If the results object contains no frames
no output will be written.
```

<a id="sym-2024919"></a>

## webrtc::test::CalculateFrameClusters

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 87 · prototype

```
std::vector<Cluster> webrtc::test::CalculateFrameClusters(const std::vector<size_t> & indices)
```

Комментарий исходника

```
Clusters sequentially repeated frames. For example, the sequence {100, 102,
102, 103} will be mapped to {{100, 1}, {102, 2}, {103, 1}}.
```

<a id="sym-2024920"></a>

## webrtc::test::GetMaxRepeatedFrames

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 91 · prototype

```
int webrtc::test::GetMaxRepeatedFrames(const std::vector<Cluster> & clusters)
```

Комментарий исходника

```
Get number of max sequentially repeated frames in the test video. This number
will be one if we only store unique frames in the test video.
```

<a id="sym-2024921"></a>

## webrtc::test::GetMaxSkippedFrames

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 95 · prototype

```
int webrtc::test::GetMaxSkippedFrames(const std::vector<Cluster> & clusters)
```

Комментарий исходника

```
Get the longest sequence of skipped reference frames. This corresponds to the
longest freeze in the test video.
```

<a id="sym-2024922"></a>

## webrtc::test::GetTotalNumberOfSkippedFrames

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_quality_analysis.h, строка 98 · prototype

```
int webrtc::test::GetTotalNumberOfSkippedFrames(const std::vector<Cluster> & clusters)
```

Комментарий исходника

```
Get total number of skipped frames in the test video.
```

<a id="sym-2024923"></a>

## webrtc::test::FindMatchingFrameIndices

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_temporal_aligner.h, строка 30 · prototype

```
std::vector<size_t> webrtc::test::FindMatchingFrameIndices(const rtc::scoped_refptr<Video> & reference_video,const rtc::scoped_refptr<Video> & test_video)
```

Комментарий исходника

```
Returns a vector with the same size as the given test video. Each index
corresponds to what reference frame that test frame matches to. These
indices are strictly increasing and might loop around the reference video,
e.g. their values can be bigger than the number of frames in the reference
video and they should be interpreted modulo that size. The matching frames
will be determined by maximizing SSIM.
```

<a id="sym-2024924"></a>

## webrtc::test::ReorderVideo

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_temporal_aligner.h, строка 38 · prototype

```
rtc::scoped_refptr<Video> webrtc::test::ReorderVideo(const rtc::scoped_refptr<Video> & video,const std::vector<size_t> & indices)
```

Комментарий исходника

```
Generate a new video using the frames from the original video. The returned
video will have the same number of frames as the size of `indices`, and
frame nr i in the returned video will point to frame nr indices[i] in the
original video.
```

<a id="sym-2024925"></a>

## webrtc::test::GenerateAlignedReferenceVideo

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_temporal_aligner.h, строка 49 · prototype

```
rtc::scoped_refptr<Video> webrtc::test::GenerateAlignedReferenceVideo(const rtc::scoped_refptr<Video> & reference_video,const rtc::scoped_refptr<Video> & test_video)
```

Комментарий исходника

```
Returns a modified version of the reference video where the frames have
been aligned to the test video. The test video is assumed to be captured
during a quality measurement test where the reference video is the source.
The test video may start at an arbitrary position in the reference video
and there might be missing frames. The reference video is assumed to loop
over when it reaches the end. The returned result is a version of the
reference video where the missing frames are left out so it aligns to the
test video.
```

<a id="sym-2024926"></a>

## webrtc::test::GenerateAlignedReferenceVideo

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/frame_analyzer/video_temporal_aligner.h, строка 54 · prototype

```
rtc::scoped_refptr<Video> webrtc::test::GenerateAlignedReferenceVideo(const rtc::scoped_refptr<Video> & reference_video,const std::vector<size_t> & indices)
```

Комментарий исходника

```
As above, but using precalculated indices.
```

<a id="sym-2024927"></a>

## webrtc::ConfigReader::ConfigReader

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/config_reader.h, строка 38 · prototype

```
webrtc::ConfigReader::ConfigReader(const std::string & config_file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024928"></a>

## webrtc::ConfigReader::~ConfigReader

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/config_reader.h, строка 39 · prototype

```
webrtc::ConfigReader::~ConfigReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024929"></a>

## webrtc::ConfigReader::ConfigReader

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/config_reader.h, строка 41 · prototype

```
webrtc::ConfigReader::ConfigReader(const ConfigReader &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024930"></a>

## webrtc::ConfigReader::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/config_reader.h, строка 42 · prototype

```
ConfigReader & webrtc::ConfigReader::operator =(const ConfigReader &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024931"></a>

## webrtc::ConfigReader::GetNextConfig

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/config_reader.h, строка 44 · prototype

```
absl::optional<Config> webrtc::ConfigReader::GetNextConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024932"></a>

## webrtc::PacketLogger::PacketLogger

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_logger.h, строка 32 · prototype

```
webrtc::PacketLogger::PacketLogger(const std::string & log_file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024933"></a>

## webrtc::PacketLogger::~PacketLogger

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_logger.h, строка 33 · prototype

```
webrtc::PacketLogger::~PacketLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024934"></a>

## webrtc::PacketLogger::PacketLogger

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_logger.h, строка 35 · prototype

```
webrtc::PacketLogger::PacketLogger(const PacketLogger &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024935"></a>

## webrtc::PacketLogger::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_logger.h, строка 36 · prototype

```
PacketLogger & webrtc::PacketLogger::operator =(const PacketLogger &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024936"></a>

## webrtc::PacketLogger::LogPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_logger.h, строка 38 · prototype

```
void webrtc::PacketLogger::LogPacket(const NetworkTesterPacket & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024937"></a>

## webrtc::PacketSender::PacketSender

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 38 · prototype

```
webrtc::PacketSender::PacketSender(TestController * test_controller,webrtc::TaskQueueBase * worker_queue,rtc::scoped_refptr<webrtc::PendingTaskSafetyFlag> task_safety_flag,const std::string & config_file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024938"></a>

## webrtc::PacketSender::~PacketSender

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 43 · prototype

```
webrtc::PacketSender::~PacketSender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024939"></a>

## webrtc::PacketSender::PacketSender

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 45 · prototype

```
webrtc::PacketSender::PacketSender(const PacketSender &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024940"></a>

## webrtc::PacketSender::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 46 · prototype

```
PacketSender & webrtc::PacketSender::operator =(const PacketSender &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024941"></a>

## webrtc::PacketSender::StartSending

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 48 · prototype

```
void webrtc::PacketSender::StartSending()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024942"></a>

## webrtc::PacketSender::StopSending

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 49 · prototype

```
void webrtc::PacketSender::StopSending()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024943"></a>

## webrtc::PacketSender::IsSending

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 50 · prototype

```
bool webrtc::PacketSender::IsSending() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024944"></a>

## webrtc::PacketSender::SendPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 52 · prototype

```
void webrtc::PacketSender::SendPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024945"></a>

## webrtc::PacketSender::GetSendIntervalMs

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 54 · prototype

```
int64_t webrtc::PacketSender::GetSendIntervalMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2024946"></a>

## webrtc::PacketSender::UpdateTestSetting

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 55 · prototype

```
void webrtc::PacketSender::UpdateTestSetting(size_t packet_size,int64_t send_interval_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024947"></a>

## webrtc::PacketSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 59 · prototype

```
size_t packet_size_ webrtc::PacketSender::RTC_GUARDED_BY(worker_queue_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024948"></a>

## webrtc::PacketSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 60 · prototype

```
int64_t send_interval_ms_ webrtc::PacketSender::RTC_GUARDED_BY(worker_queue_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024949"></a>

## webrtc::PacketSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 61 · prototype

```
int64_t sequence_number_ webrtc::PacketSender::RTC_GUARDED_BY(worker_queue_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024950"></a>

## webrtc::PacketSender::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/packet_sender.h, строка 62 · prototype

```
bool sending_ webrtc::PacketSender::RTC_GUARDED_BY(worker_queue_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024951"></a>

## webrtc::TestController::TestController

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 49 · prototype

```
webrtc::TestController::TestController(int min_port,int max_port,const std::string & config_file_path,const std::string & log_file_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024952"></a>

## webrtc::TestController::TestController

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 55 · prototype

```
webrtc::TestController::TestController(const TestController &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024953"></a>

## webrtc::TestController::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 56 · prototype

```
TestController & webrtc::TestController::operator =(const TestController &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024954"></a>

## webrtc::TestController::SendConnectTo

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 58 · prototype

```
void webrtc::TestController::SendConnectTo(const std::string & hostname,int port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024955"></a>

## webrtc::TestController::SendData

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 60 · prototype

```
void webrtc::TestController::SendData(const NetworkTesterPacket & packet,absl::optional<size_t> data_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024956"></a>

## webrtc::TestController::OnTestDone

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 63 · prototype

```
void webrtc::TestController::OnTestDone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024957"></a>

## webrtc::TestController::IsTestDone

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 65 · prototype

```
bool webrtc::TestController::IsTestDone()
```

Реализация для этой записи пока не установлена.

<a id="sym-2024958"></a>

## webrtc::TestController::OnReadPacket

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 68 · prototype

```
void webrtc::TestController::OnReadPacket(rtc::AsyncPacketSocket * socket,const char * data,size_t len,const rtc::SocketAddress & remote_addr,const int64_t & packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024959"></a>

## webrtc::TestController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 77 · prototype

```
rtc::BasicPacketSocketFactory socket_factory_ webrtc::TestController::RTC_GUARDED_BY(packet_sender_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024960"></a>

## webrtc::TestController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 79 · prototype

```
PacketLogger packet_logger_ webrtc::TestController::RTC_GUARDED_BY(packet_sender_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024961"></a>

## webrtc::TestController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 80 · prototype

```
Mutex test_done_lock_ webrtc::TestController::RTC_GUARDED_BY(test_controller_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024962"></a>

## webrtc::TestController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 81 · prototype

```
bool local_test_done_ webrtc::TestController::RTC_GUARDED_BY(test_done_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024963"></a>

## webrtc::TestController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 82 · prototype

```
bool remote_test_done_ webrtc::TestController::RTC_GUARDED_BY(test_done_lock_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024964"></a>

## webrtc::TestController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 84 · prototype

```
std::array<char,kEthernetMtu> send_data_ webrtc::TestController::RTC_GUARDED_BY(packet_sender_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024965"></a>

## webrtc::TestController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 86 · prototype

```
std::unique_ptr<rtc::AsyncPacketSocket> udp_socket_ webrtc::TestController::RTC_GUARDED_BY(packet_sender_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024966"></a>

## webrtc::TestController::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/network_tester/test_controller.h, строка 89 · prototype

```
std::unique_ptr<PacketSender> packet_sender_ webrtc::TestController::RTC_GUARDED_BY(packet_sender_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2024967"></a>

## webrtc::Convert

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_to_text/converter.h, строка 28 · prototype

```
ABSL_MUST_USE_RESULT bool webrtc::Convert(std::string inputfile,FILE * output,ParsedRtcEventLog::UnconfiguredHeaderExtensions handle_unconfigured_extensions)
```

Комментарий исходника

```
Parses events from file `inputfile` and prints human readable text
representations to `output`. The output is sorted by log time.
`handle_unconfigured_extensions` controls the policy for parsing RTP
header extensions if the log doesn't contain a mapping between the
header extensions and numerical IDs.
```

<a id="sym-2024968"></a>

## webrtc::TriageHelper::TriageHelper

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/alerts.h, строка 49 · function

```
webrtc::TriageHelper::TriageHelper(const AnalyzerConfig & config)
```

AST · строки 49–49

```
49 Инициализирует — : config_(config)
49 Пустое тело функции.
```

<a id="sym-2024969"></a>

## webrtc::TriageHelper::TriageHelper

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/alerts.h, строка 51 · prototype

```
webrtc::TriageHelper::TriageHelper(const TriageHelper &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2024970"></a>

## webrtc::TriageHelper::operator =

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/alerts.h, строка 52 · prototype

```
TriageHelper & webrtc::TriageHelper::operator =(const TriageHelper &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2024971"></a>

## webrtc::TriageHelper::AnalyzeLog

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/alerts.h, строка 54 · prototype

```
void webrtc::TriageHelper::AnalyzeLog(const ParsedRtcEventLog & parsed_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024972"></a>

## webrtc::TriageHelper::AnalyzeStreamGaps

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/alerts.h, строка 56 · prototype

```
void webrtc::TriageHelper::AnalyzeStreamGaps(const ParsedRtcEventLog & parsed_log,PacketDirection direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024973"></a>

## webrtc::TriageHelper::AnalyzeTransmissionGaps

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/alerts.h, строка 58 · prototype

```
void webrtc::TriageHelper::AnalyzeTransmissionGaps(const ParsedRtcEventLog & parsed_log,PacketDirection direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024974"></a>

## webrtc::TriageHelper::Print

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/alerts.h, строка 60 · prototype

```
void webrtc::TriageHelper::Print(FILE * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024975"></a>

## webrtc::TriageHelper::ProcessAlerts

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/alerts.h, строка 62 · prototype

```
void webrtc::TriageHelper::ProcessAlerts(std::function<void (int,float,std::string)> f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024976"></a>

## webrtc::TriageHelper::Alert

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/alerts.h, строка 68 · function

```
void webrtc::TriageHelper::Alert(TriageAlertType type,float time_seconds,absl::string_view explanation)
```

AST · строки 68–84

```
71 Объявляет — std::map<TriageAlertType, TriageAlert>::iterator it = triage_alerts_.find(type);
74 Если (it == triage_alerts_.end())
75   Объявляет — TriageAlert alert;
76   Записывает в alert.type значение type
77   Записывает в alert.first_occurrence значение time_seconds
78   Записывает в alert.count значение 1
79   Записывает в alert.explanation значение std::string(explanation)
80   Вызывает triage_alerts_.insert(std::make_pair(type, alert))
81 Иначе
82   Обновляет it->second.count операцией += с 1
```

<a id="sym-2024977"></a>

## webrtc::CreateAudioEncoderTargetBitrateGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyze_audio.h, строка 27 · prototype

```
void webrtc::CreateAudioEncoderTargetBitrateGraph(const ParsedRtcEventLog & parsed_log,const AnalyzerConfig & config,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024978"></a>

## webrtc::CreateAudioEncoderFrameLengthGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyze_audio.h, строка 30 · prototype

```
void webrtc::CreateAudioEncoderFrameLengthGraph(const ParsedRtcEventLog & parsed_log,const AnalyzerConfig & config,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024979"></a>

## webrtc::CreateAudioEncoderPacketLossGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyze_audio.h, строка 33 · prototype

```
void webrtc::CreateAudioEncoderPacketLossGraph(const ParsedRtcEventLog & parsed_log,const AnalyzerConfig & config,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024980"></a>

## webrtc::CreateAudioEncoderEnableFecGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyze_audio.h, строка 36 · prototype

```
void webrtc::CreateAudioEncoderEnableFecGraph(const ParsedRtcEventLog & parsed_log,const AnalyzerConfig & config,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024981"></a>

## webrtc::CreateAudioEncoderEnableDtxGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyze_audio.h, строка 39 · prototype

```
void webrtc::CreateAudioEncoderEnableDtxGraph(const ParsedRtcEventLog & parsed_log,const AnalyzerConfig & config,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024982"></a>

## webrtc::CreateAudioEncoderNumChannelsGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyze_audio.h, строка 42 · prototype

```
void webrtc::CreateAudioEncoderNumChannelsGraph(const ParsedRtcEventLog & parsed_log,const AnalyzerConfig & config,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024983"></a>

## webrtc::SimulateNetEq

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyze_audio.h, строка 48 · prototype

```
NetEqStatsGetterMap webrtc::SimulateNetEq(const ParsedRtcEventLog & parsed_log,const AnalyzerConfig & config,const std::string & replacement_file_name,int file_sample_rate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024984"></a>

## webrtc::CreateAudioJitterBufferGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyze_audio.h, строка 53 · prototype

```
void webrtc::CreateAudioJitterBufferGraph(const ParsedRtcEventLog & parsed_log,const AnalyzerConfig & config,uint32_t ssrc,const test::NetEqStatsGetter * stats_getter,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024985"></a>

## webrtc::CreateNetEqNetworkStatsGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyze_audio.h, строка 58 · prototype

```
void webrtc::CreateNetEqNetworkStatsGraph(const ParsedRtcEventLog & parsed_log,const AnalyzerConfig & config,const NetEqStatsGetterMap & neteq_stats_getters,rtc::FunctionView<float (const NetEqNetworkStatistics &)> stats_extractor,const std::string & plot_name,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024986"></a>

## webrtc::CreateNetEqLifetimeStatsGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyze_audio.h, строка 65 · prototype

```
void webrtc::CreateNetEqLifetimeStatsGraph(const ParsedRtcEventLog & parsed_log,const AnalyzerConfig & config,const NetEqStatsGetterMap & neteq_stats_getters,rtc::FunctionView<float (const NetEqLifetimeStatistics &)> stats_extractor,const std::string & plot_name,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024987"></a>

## webrtc::EventLogAnalyzer::EventLogAnalyzer

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 34 · prototype

```
webrtc::EventLogAnalyzer::EventLogAnalyzer(const ParsedRtcEventLog & log,bool normalize_time)
```

Комментарий исходника

```
The EventLogAnalyzer keeps a reference to the ParsedRtcEventLogNew for the
duration of its lifetime. The ParsedRtcEventLogNew must not be destroyed or
modified while the EventLogAnalyzer is being used.
```

<a id="sym-2024988"></a>

## webrtc::EventLogAnalyzer::EventLogAnalyzer

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 35 · prototype

```
webrtc::EventLogAnalyzer::EventLogAnalyzer(const ParsedRtcEventLog & log,const AnalyzerConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024989"></a>

## webrtc::EventLogAnalyzer::CreatePacketGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 37 · prototype

```
void webrtc::EventLogAnalyzer::CreatePacketGraph(PacketDirection direction,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024990"></a>

## webrtc::EventLogAnalyzer::CreateRtcpTypeGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 39 · prototype

```
void webrtc::EventLogAnalyzer::CreateRtcpTypeGraph(PacketDirection direction,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024991"></a>

## webrtc::EventLogAnalyzer::CreateAccumulatedPacketsGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 41 · prototype

```
void webrtc::EventLogAnalyzer::CreateAccumulatedPacketsGraph(PacketDirection direction,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024992"></a>

## webrtc::EventLogAnalyzer::CreatePacketRateGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 43 · prototype

```
void webrtc::EventLogAnalyzer::CreatePacketRateGraph(PacketDirection direction,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024993"></a>

## webrtc::EventLogAnalyzer::CreateTotalPacketRateGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 45 · prototype

```
void webrtc::EventLogAnalyzer::CreateTotalPacketRateGraph(PacketDirection direction,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024994"></a>

## webrtc::EventLogAnalyzer::CreatePlayoutGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 47 · prototype

```
void webrtc::EventLogAnalyzer::CreatePlayoutGraph(Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024995"></a>

## webrtc::EventLogAnalyzer::CreateAudioLevelGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 49 · prototype

```
void webrtc::EventLogAnalyzer::CreateAudioLevelGraph(PacketDirection direction,Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024996"></a>

## webrtc::EventLogAnalyzer::CreateSequenceNumberGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 51 · prototype

```
void webrtc::EventLogAnalyzer::CreateSequenceNumberGraph(Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024997"></a>

## webrtc::EventLogAnalyzer::CreateIncomingPacketLossGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 53 · prototype

```
void webrtc::EventLogAnalyzer::CreateIncomingPacketLossGraph(Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024998"></a>

## webrtc::EventLogAnalyzer::CreateIncomingDelayGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 55 · prototype

```
void webrtc::EventLogAnalyzer::CreateIncomingDelayGraph(Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2024999"></a>

## webrtc::EventLogAnalyzer::CreateFractionLossGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 57 · prototype

```
void webrtc::EventLogAnalyzer::CreateFractionLossGraph(Plot * plot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2025000"></a>

## webrtc::EventLogAnalyzer::CreateTotalIncomingBitrateGraph

Source/ThirdParty/WebRTC/5414/Include/rtc_tools/rtc_event_log_visualizer/analyzer.h, строка 59 · prototype

```
void webrtc::EventLogAnalyzer::CreateTotalIncomingBitrateGraph(Plot * plot)
```

Реализация для этой записи пока не установлена.

