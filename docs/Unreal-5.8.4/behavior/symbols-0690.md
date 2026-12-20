# Записи 689001–690000

[По модулям](README.md) · [Предыдущий том](symbols-0689.md) · [Следующий том](symbols-0691.md)

<a id="sym-689001"></a>

## Metasound::SendNodePrivate::TSendOperator::GetSendAddressWithDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 133 · function

```
FSendAddress Metasound::SendNodePrivate::TSendOperator::GetSendAddressWithDataType(const FSendAddress & InAddress) const
```

AST · строки 133–139

```
138 Возвращает FSendAddress{ InAddress.GetChannelName(), GetMetasoundDataTypeName<TDataType>(), InAddress.GetInstanceID() }
```

<a id="sym-689002"></a>

## Metasound::SendNodePrivate::TSendOperator::CreateNewSender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 141 · function

```
TSenderPtr<TDataType> Metasound::SendNodePrivate::TSendOperator::CreateNewSender() const
```

AST · строки 141–148

```
143 Если (ensure(SendAddress->GetDataType().IsNone() || (GetMetasoundDataTypeName<TDataType>() == SendAddress->GetDataType())))
145   Возвращает FDataTransmissionCenter::Get().RegisterNewSender<TDataType>(GetSendAddressWithDataType(*SendAddress), CachedSenderParams)
147 Возвращает TSenderPtr<TDataType>(nullptr)
```

<a id="sym-689003"></a>

## Metasound::SendNodePrivate::TSendOperator::ResetSenderAndCleanupChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 150 · function

```
void Metasound::SendNodePrivate::TSendOperator::ResetSenderAndCleanupChannel()
```

AST · строки 150–154

```
152 Вызывает Sender.Reset()
153 Вызывает FDataTransmissionCenter::Get().UnregisterDataChannelIfUnconnected(GetSendAddressWithDataType(CachedSendAddress))
```

<a id="sym-689004"></a>

## Metasound::TSendNode::GetSendInputName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 176 · function

```
const FVertexName & Metasound::TSendNode::GetSendInputName()
```

Границы Ctags · строки 176–179

```
178 Возвращает SendNodePrivate::GetSendInputName(GetMetasoundDataTypeName<TDataType>())
```

<a id="sym-689005"></a>

## Metasound::TSendNode::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 182 · function

```
FVertexInterface Metasound::TSendNode::DeclareVertexInterface()
```

Возвращает результат FOperator::DeclareVertexInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает FOperator::DeclareVertexInterface()
```

<a id="sym-689006"></a>

## Metasound::TSendNode::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundSendNode.h, строка 187 · function

```
const FNodeClassMetadata & Metasound::TSendNode::GetNodeInfo()
```

Возвращает результат FOperator::GetNodeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 187–190

```
189 Возвращает FOperator::GetNodeInfo()
```

<a id="sym-689007"></a>

## Metasound::FTime::FTime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 20 · function

```
Metasound::FTime::FTime()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-689008"></a>

## Metasound::FTime::FTime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 24 · function

```
Metasound::FTime::FTime(TimeType InTime)
```

AST · строки 24–27

```
25 Инициализирует — : Time(InTime)
26 Пустое тело функции.
```

<a id="sym-689009"></a>

## Metasound::FTime::FTime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 29 · function

```
Metasound::FTime::FTime(float InTime)
```

AST · строки 29–32

```
30 Инициализирует — : Time(static_cast<TimeType>(InTime))
31 Пустое тело функции.
```

<a id="sym-689010"></a>

## Metasound::FTime::FTime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 34 · function

```
Metasound::FTime::FTime(const FTime & InOtherTime)
```

AST · строки 34–37

```
35 Инициализирует — : Time(InOtherTime.Time)
36 Пустое тело функции.
```

<a id="sym-689011"></a>

## Metasound::FTime::Zero

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 39 · function

```
const FTime & Metasound::FTime::Zero()
```

Границы Ctags · строки 39–43

```
41 Объявляет — static const FTime ZeroTime;
42 Возвращает ZeroTime
```

<a id="sym-689012"></a>

## Metasound::FTime::GetSeconds

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 46 · function

```
TimeType Metasound::FTime::GetSeconds() const
```

AST · строки 46–49

```
48 Возвращает Time
```

<a id="sym-689013"></a>

## Metasound::FTime::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 51 · function

```
FTime & Metasound::FTime::operator =(const FTime & InRHS)
```

Границы Ctags · строки 51–55

```
53 Записывает в Time значение InRHS.Time
54 Возвращает *this
```

<a id="sym-689014"></a>

## Metasound::operator *=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 58 · function

```
ArithmeticType & Metasound::operator *=(ArithmeticType & InLHS,const FTime & InRHS)
```

Границы Ctags · строки 58–63

```
60 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
61 Обновляет InLHS.Time операцией *= с InRHS.Time
62 Возвращает InLHS
```

<a id="sym-689015"></a>

## Metasound::operator *=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 66 · function

```
FTime & Metasound::operator *=(FTime & InLHS,const ArithmeticType & InRHS)
```

Границы Ctags · строки 66–71

```
68 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
69 Обновляет InLHS.Time операцией *= с InRHS
70 Возвращает InLHS
```

<a id="sym-689016"></a>

## Metasound::operator /=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 74 · function

```
ArithmeticType & Metasound::operator /=(ArithmeticType & InLHS,const FTime & InRHS)
```

Границы Ctags · строки 74–79

```
76 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
77 Обновляет InLHS.Time операцией /= с InRHS.Time
78 Возвращает InLHS
```

<a id="sym-689017"></a>

## Metasound::operator /=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 82 · function

```
FTime & Metasound::operator /=(FTime & InLHS,const ArithmeticType & InRHS)
```

Границы Ctags · строки 82–87

```
84 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
85 Обновляет InLHS.Time операцией /= с InRHS
86 Возвращает InLHS
```

<a id="sym-689018"></a>

## Metasound::FTime::operator -=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 89 · function

```
FTime & Metasound::FTime::operator -=(const FTime & InRHS)
```

Границы Ctags · строки 89–93

```
91 Обновляет Time операцией -= с InRHS.Time
92 Возвращает *this
```

<a id="sym-689019"></a>

## Metasound::operator -=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 96 · function

```
ArithmeticType & Metasound::operator -=(ArithmeticType & InLHS,const FTime & InRHS)
```

Границы Ctags · строки 96–101

```
98 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
99 Обновляет InLHS операцией -= с InRHS.Time
100 Возвращает InLHS
```

<a id="sym-689020"></a>

## Metasound::operator -=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 104 · function

```
FTime & Metasound::operator -=(FTime & InLHS,const ArithmeticType & InRHS)
```

Границы Ctags · строки 104–109

```
106 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
107 Обновляет InLHS.Time операцией -= с InRHS
108 Возвращает InLHS
```

<a id="sym-689021"></a>

## Metasound::FTime::operator +=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 111 · function

```
FTime & Metasound::FTime::operator +=(const FTime & InRHS)
```

Границы Ctags · строки 111–115

```
113 Обновляет Time операцией += с InRHS.Time
114 Возвращает *this
```

<a id="sym-689022"></a>

## Metasound::operator +=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 118 · function

```
ArithmeticType & Metasound::operator +=(ArithmeticType & InLHS,const FTime & InRHS)
```

Границы Ctags · строки 118–123

```
120 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
121 Обновляет InLHS операцией += с InRHS.Time
122 Возвращает InLHS
```

<a id="sym-689023"></a>

## Metasound::operator +=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 126 · function

```
FTime & Metasound::operator +=(FTime & InLHS,const ArithmeticType & InRHS)
```

Границы Ctags · строки 126–131

```
128 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
129 Обновляет InLHS.Time операцией += с InRHS
130 Возвращает InLHS
```

<a id="sym-689024"></a>

## Metasound::FTime::operator -

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 133 · function

```
FTime Metasound::FTime::operator -(const FTime & InRHS) const
```

Возвращает результат FTime с аргументами Time - InRHS.Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает FTime(Time - InRHS.Time)
```

<a id="sym-689025"></a>

## Metasound::operator -

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 139 · function

```
ArithmeticType Metasound::operator -(const ArithmeticType & InLHS,const FTime & InRHS)
```

AST · строки 139–143

```
141 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
142 Возвращает InLHS - InRHS.Time
```

<a id="sym-689026"></a>

## Metasound::operator -

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 146 · function

```
FTime Metasound::operator -(const FTime & InLHS,const ArithmeticType & InRHS)
```

AST · строки 146–150

```
148 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
149 Возвращает FTime(InLHS.Time - InRHS)
```

<a id="sym-689027"></a>

## Metasound::FTime::operator +

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 152 · function

```
FTime Metasound::FTime::operator +(const FTime & InRHS) const
```

Возвращает результат FTime с аргументами Time + InRHS.Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FTime(Time + InRHS.Time)
```

<a id="sym-689028"></a>

## Metasound::operator +

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 158 · function

```
ArithmeticType Metasound::operator +(const ArithmeticType & InLHS,const FTime & InRHS)
```

AST · строки 158–162

```
160 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
161 Возвращает InLHS + InRHS.Time
```

<a id="sym-689029"></a>

## Metasound::operator +

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 165 · function

```
FTime Metasound::operator +(const FTime & InLHS,const ArithmeticType & InRHS)
```

AST · строки 165–169

```
167 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
168 Возвращает FTime(InLHS.Time + InRHS)
```

<a id="sym-689030"></a>

## Metasound::FTime::operator *

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 172 · function

```
ArithmeticType Metasound::FTime::operator *(const FTime & InRHS) const
```

AST · строки 172–176

```
174 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
175 Возвращает static_cast<ArithmeticType>(Time * InRHS.Time)
```

<a id="sym-689031"></a>

## Metasound::operator *

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 179 · function

```
ArithmeticType Metasound::operator *(const ArithmeticType & InLHS,const FTime & InRHS)
```

AST · строки 179–183

```
181 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
182 Возвращает InLHS * InRHS.Time
```

<a id="sym-689032"></a>

## Metasound::operator *

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 186 · function

```
FTime Metasound::operator *(const FTime & InLHS,const ArithmeticType & InRHS)
```

AST · строки 186–190

```
188 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
189 Возвращает FTime(InLHS.Time * InRHS)
```

<a id="sym-689033"></a>

## Metasound::FTime::operator /

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 193 · function

```
ArithmeticType Metasound::FTime::operator /(const FTime & InRHS) const
```

AST · строки 193–197

```
195 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
196 Возвращает static_cast<ArithmeticType>(Time / InRHS.Time)
```

<a id="sym-689034"></a>

## Metasound::operator /

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 200 · function

```
ArithmeticType & Metasound::operator /(const ArithmeticType & InLHS,const FTime & InRHS)
```

Границы Ctags · строки 200–204

```
202 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
203 Возвращает InLHS / InRHS.Time
```

<a id="sym-689035"></a>

## Metasound::operator /

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 207 · function

```
FTime Metasound::operator /(const FTime & InLHS,const ArithmeticType & InRHS)
```

AST · строки 207–211

```
209 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
210 Возвращает FTime(InLHS.Time / InRHS)
```

<a id="sym-689036"></a>

## Metasound::FTime::operator <

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 213 · function

```
bool Metasound::FTime::operator <(const FTime & InRHS) const
```

Результат определяет оператор < для левого операнда Time и правого операнда InRHS.Time.

AST · строки 213–216

```
215 Возвращает Time < InRHS.Time
```

<a id="sym-689037"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 219 · function

```
bool Metasound::operator <(const ArithmeticType & InLHS,const FTime & InRHS)
```

AST · строки 219–223

```
221 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
222 Возвращает InLHS < InRHS.Time
```

<a id="sym-689038"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 226 · function

```
bool Metasound::operator <(const FTime & InLHS,const ArithmeticType & InRHS)
```

AST · строки 226–230

```
228 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
229 Возвращает InLHS.Time < InRHS
```

<a id="sym-689039"></a>

## Metasound::FTime::operator <=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 232 · function

```
bool Metasound::FTime::operator <=(const FTime & InRHS) const
```

Результат определяет оператор <= для левого операнда Time и правого операнда InRHS.Time.

AST · строки 232–235

```
234 Возвращает Time <= InRHS.Time
```

<a id="sym-689040"></a>

## Metasound::operator <=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 238 · function

```
bool Metasound::operator <=(const ArithmeticType & InLHS,const FTime & InRHS)
```

AST · строки 238–242

```
240 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
241 Возвращает InLHS <= InRHS.Time
```

<a id="sym-689041"></a>

## Metasound::operator <=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 245 · function

```
bool Metasound::operator <=(const FTime & InLHS,const ArithmeticType & InRHS)
```

AST · строки 245–249

```
247 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
248 Возвращает InLHS.Time <= InRHS
```

<a id="sym-689042"></a>

## Metasound::FTime::operator >

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 251 · function

```
bool Metasound::FTime::operator >(const FTime & InRHS) const
```

Результат определяет оператор > для левого операнда Time и правого операнда InRHS.Time.

AST · строки 251–254

```
253 Возвращает Time > InRHS.Time
```

<a id="sym-689043"></a>

## Metasound::operator >

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 257 · function

```
bool Metasound::operator >(const FTime & InLHS,const ArithmeticType & InRHS)
```

AST · строки 257–261

```
259 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
260 Возвращает InLHS.Time > InRHS
```

<a id="sym-689044"></a>

## Metasound::operator >

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 264 · function

```
bool Metasound::operator >(const ArithmeticType & InLHS,const FTime & InRHS)
```

AST · строки 264–268

```
266 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
267 Возвращает InLHS > InRHS.Time
```

<a id="sym-689045"></a>

## Metasound::FTime::operator >=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 270 · function

```
bool Metasound::FTime::operator >=(const FTime & InRHS) const
```

Результат определяет оператор >= для левого операнда Time и правого операнда InRHS.Time.

AST · строки 270–273

```
272 Возвращает Time >= InRHS.Time
```

<a id="sym-689046"></a>

## Metasound::operator >=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 276 · function

```
bool Metasound::operator >=(const ArithmeticType & InLHS,const FTime & InRHS)
```

AST · строки 276–280

```
278 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
279 Возвращает InLHS >= InRHS.Time
```

<a id="sym-689047"></a>

## Metasound::operator >=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 283 · function

```
bool Metasound::operator >=(const FTime & InLHS,const ArithmeticType & InRHS)
```

AST · строки 283–287

```
285 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
286 Возвращает InLHS.Time >= InRHS
```

<a id="sym-689048"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 290 · function

```
bool Metasound::operator !=(const ArithmeticType & InLHS,const FTime & InRHS)
```

AST · строки 290–294

```
292 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
293 Возвращает InLHS != InRHS.Time
```

<a id="sym-689049"></a>

## Metasound::FTime::operator !=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 296 · function

```
bool Metasound::FTime::operator !=(const FTime & InRHS) const
```

Результат определяет оператор != для левого операнда Time и правого операнда InRHS.Time.

AST · строки 296–299

```
298 Возвращает Time != InRHS.Time
```

<a id="sym-689050"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 302 · function

```
bool Metasound::operator !=(const FTime & InLHS,const ArithmeticType & InRHS)
```

AST · строки 302–306

```
304 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
305 Возвращает InLHS.Time != InRHS
```

<a id="sym-689051"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 308 · function

```
bool Metasound::operator ==(const FTime & InLHS,const FTime & InRHS)
```

Результат определяет оператор == для левого операнда InLHS.Time и правого операнда InRHS.Time.

AST · строки 308–311

```
310 Возвращает InLHS.Time == InRHS.Time
```

<a id="sym-689052"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 314 · function

```
bool Metasound::operator ==(const ArithmeticType & InLHS,const FTime & InRHS)
```

AST · строки 314–318

```
316 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
317 Возвращает InLHS == InRHS.Time
```

<a id="sym-689053"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 321 · function

```
bool Metasound::operator ==(const FTime & InLHS,const ArithmeticType & InRHS)
```

AST · строки 321–325

```
323 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
324 Возвращает InLHS.Time == InRHS
```

<a id="sym-689054"></a>

## Metasound::FTime::ToMilliseconds

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 328 · function

```
ArithmeticType Metasound::FTime::ToMilliseconds(const FTime & InTime)
```

AST · строки 328–332

```
330 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
331 Возвращает static_cast<ArithmeticType>(InTime.GetSeconds() * 1e3)
```

<a id="sym-689055"></a>

## Metasound::FTime::ToMicroseconds

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 335 · function

```
ArithmeticType Metasound::FTime::ToMicroseconds(const FTime & InTime)
```

AST · строки 335–339

```
337 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
338 Возвращает static_cast<ArithmeticType>(InTime.GetSeconds() * 1e6)
```

<a id="sym-689056"></a>

## Metasound::FTime::FromSeconds

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 342 · function

```
FTime Metasound::FTime::FromSeconds(const ArithmeticType & InSeconds)
```

AST · строки 342–346

```
344 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
345 Возвращает FTime(static_cast<TimeType>(InSeconds))
```

<a id="sym-689057"></a>

## Metasound::FTime::FromMilliseconds

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 349 · function

```
FTime Metasound::FTime::FromMilliseconds(const ArithmeticType & InMilliseconds)
```

AST · строки 349–353

```
351 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
352 Возвращает FTime(static_cast<TimeType>(InMilliseconds * 1e-3))
```

<a id="sym-689058"></a>

## Metasound::FTime::FromMicroseconds

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 356 · function

```
FTime Metasound::FTime::FromMicroseconds(const ArithmeticType & InMicroseconds)
```

AST · строки 356–360

```
358 Операция — static_assert(TIsArithmetic<ArithmeticType>::Value, "Must be arithmetic type.");
359 Возвращает FTime(static_cast<TimeType>(InMicroseconds * 1e-6))
```

<a id="sym-689059"></a>

## Metasound::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTime.h, строка 362 · function

```
uint32 Metasound::GetTypeHash(const FTime & InTime)
```

AST · строки 362–365

```
364 Возвращает ::GetTypeHash(InTime.Time)
```

<a id="sym-689060"></a>

## Metasound::FTransmissionDataChannelFactory::CreateDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTransmissionRegistration.h, строка 75 · function

```
TSharedPtr<IDataChannel,ESPMode::ThreadSafe> Metasound::FTransmissionDataChannelFactory::CreateDataChannel(const FOperatorSettings & InOperatorSettings)
```

AST · строки 75–78

```
77 Возвращает MakeDataChannel<DataType>(InOperatorSettings)
```

<a id="sym-689061"></a>

## Metasound::FTransmissionDataChannelFactory::CreateDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTransmissionRegistration.h, строка 92 · function

```
TSharedPtr<IDataChannel,ESPMode::ThreadSafe> Metasound::FTransmissionDataChannelFactory::CreateDataChannel(const FOperatorSettings & InOperatorSettings)
```

AST · строки 92–95

```
94 Возвращает TSharedPtr<IDataChannel, ESPMode::ThreadSafe>(nullptr)
```

<a id="sym-689062"></a>

## Metasound::FTrigger::FTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 31 · prototype

```
UE_API Metasound::FTrigger::FTrigger(const FOperatorSettings & InSettings,bool bShouldTrigger)
```

[Разбор связанной реализации](symbols-0687.md#sym-686299)

Комментарий исходника

```
FTrigger constructor. 

@param InSettings - Operator settings.
@param bShouldTrigger - If true, triggers first sample.
```

<a id="sym-689063"></a>

## Metasound::FTrigger::FTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 38 · prototype

```
UE_API Metasound::FTrigger::FTrigger(const FOperatorSettings & InSettings,int32 InFrameToTrigger)
```

[Разбор связанной реализации](symbols-0687.md#sym-686300)

Комментарий исходника

```
FTrigger constructor. 

@param InFrameToTrigger - Set specific frame to trigger.
@param InSettings - Operator settings.
```

<a id="sym-689064"></a>

## Metasound::FTrigger::FTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 44 · prototype

```
UE_API Metasound::FTrigger::FTrigger(const FOperatorSettings & InSettings)
```

[Разбор связанной реализации](symbols-0687.md#sym-686301)

Комментарий исходника

```
FTrigger constructor. By default it is not triggered.

@param InSettings - Operator settings.
```

<a id="sym-689065"></a>

## Metasound::FTrigger::AssignRawParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 50 · prototype

```
UE_API void Metasound::FTrigger::AssignRawParameter(const void * ParamPackPayload)
```

[Разбор связанной реализации](symbols-0687.md#sym-686302)

Комментарий исходника

```
For use when a Trigger request is found in a Parameter Pack

@param ParamPackPayload - A pointer to a bool which should always be 'true'.
```

<a id="sym-689066"></a>

## Metasound::FTrigger::TriggerFrame

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 56 · prototype

```
UE_API void Metasound::FTrigger::TriggerFrame(int32 InFrameToTrigger)
```

[Разбор связанной реализации](symbols-0687.md#sym-686303)

Комментарий исходника

```
Trigger a specific frame in the future.

@param InFrameToTrigger - Index of frame to trigger.
```

<a id="sym-689067"></a>

## Metasound::FTrigger::AdvanceBlock

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 59 · prototype

```
UE_API void Metasound::FTrigger::AdvanceBlock()
```

[Разбор связанной реализации](symbols-0687.md#sym-686304)

Комментарий исходника

```
Advance internal frame counters by block size.
```

<a id="sym-689068"></a>

## Metasound::FTrigger::Advance

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 62 · prototype

```
UE_API void Metasound::FTrigger::Advance(int32 InNumFrames)
```

[Разбор связанной реализации](symbols-0687.md#sym-686305)

Комментарий исходника

```
Advance internal frame counters by specific frame count.
```

<a id="sym-689069"></a>

## Metasound::FTrigger::Num

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 65 · prototype

```
UE_API int32 Metasound::FTrigger::Num() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686306)

Комментарий исходника

```
Number of triggered frames.
```

<a id="sym-689070"></a>

## Metasound::FTrigger::NumTriggeredInBlock

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 68 · prototype

```
UE_API int32 Metasound::FTrigger::NumTriggeredInBlock() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686307)

Комментарий исходника

```
Returns true if there is a trigger in the current block of audio
```

<a id="sym-689071"></a>

## Metasound::FTrigger::operator []

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 76 · prototype

```
UE_API int32 Metasound::FTrigger::operator [](int32 InTriggerIndex) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686308)

Комментарий исходника

```
Returns frame index for a given trigger index. 

@param InIndex - Index of trigger. Must be a value between 0 and Num().

@return The frame of the trigger.
```

<a id="sym-689072"></a>

## Metasound::FTrigger::First

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 82 · prototype

```
UE_API int32 Metasound::FTrigger::First() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686309)

Комментарий исходника

```
Returns frame index for the first trigger in the block.

@return The frame of the first trigger in the block or -1 if there is no trigger in the block.
```

<a id="sym-689073"></a>

## Metasound::FTrigger::Last

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 88 · prototype

```
UE_API int32 Metasound::FTrigger::Last() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686310)

Комментарий исходника

```
Returns frame index for the last trigger in the block.

@return The frame of the last trigger in the block or -1 if there is no trigger in the block.
```

<a id="sym-689074"></a>

## Metasound::FTrigger::IsTriggered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 91 · prototype

```
UE_API bool Metasound::FTrigger::IsTriggered() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686311)

Комментарий исходника

```
Returns true if there are any triggered frames.
```

<a id="sym-689075"></a>

## Metasound::FTrigger::IsTriggeredInBlock

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 94 · prototype

```
UE_API bool Metasound::FTrigger::IsTriggeredInBlock() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686312)

Комментарий исходника

```
Returns true there is a trigger in the current block of audio.
```

<a id="sym-689076"></a>

## Metasound::FTrigger::operator bool

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 100 · prototype

```
UE_API Metasound::FTrigger::operator bool() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686313)

Комментарий исходника

```
Implicit conversion of FTrigger into bool by calling IsTriggeredInBlock()

@return Returns true if frame is triggered in current block.
```

<a id="sym-689077"></a>

## Metasound::FTrigger::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 103 · prototype

```
UE_API void Metasound::FTrigger::Reset()
```

[Разбор связанной реализации](symbols-0687.md#sym-686314)

Комментарий исходника

```
Removes all triggered frames.
```

<a id="sym-689078"></a>

## Metasound::FTrigger::RemoveAfter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 106 · prototype

```
UE_API void Metasound::FTrigger::RemoveAfter(int32 InFrameIndex)
```

[Разбор связанной реализации](symbols-0687.md#sym-686315)

Комментарий исходника

```
Removes all triggers which occur after the frame index.
```

<a id="sym-689079"></a>

## Metasound::FTrigger::ExecuteBlock

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 120 · function

```
void Metasound::FTrigger::ExecuteBlock(PreTriggerType InPreTrigger,OnTriggerType InOnTrigger) const
```

Передаёт управление ExecuteFrames с аргументами NumFramesPerBlock, LastTriggerIndexInBlock, InPreTrigger, InOnTrigger. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает ExecuteFrames(NumFramesPerBlock, LastTriggerIndexInBlock, InPreTrigger, InOnTrigger)
```

<a id="sym-689080"></a>

## Metasound::FTrigger::LookAhead

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 138 · function

```
void Metasound::FTrigger::LookAhead(int32 InNumFrames,PreTriggerType InPreTrigger,OnTriggerType InOnTrigger) const
```

AST · строки 138–146

```
140 Если (InNumFrames > 0)
142   Объявляет — int32 LastTriggerIndexInLookAhead= Algo::LowerBound(TriggeredFrames, InNumFrames);
144   Вызывает ExecuteFrames(InNumFrames, LastTriggerIndexInLookAhead, InPreTrigger, InOnTrigger)
```

<a id="sym-689081"></a>

## Metasound::FTrigger::GetTriggeredFrames

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 148 · function

```
const TArray<int32> & Metasound::FTrigger::GetTriggeredFrames() const
```

Границы Ctags · строки 148–151

```
150 Возвращает TriggeredFrames
```

<a id="sym-689082"></a>

## Metasound::FTrigger::UpdateLastTriggerIndexInBlock

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 154 · prototype

```
UE_API void Metasound::FTrigger::UpdateLastTriggerIndexInBlock()
```

[Разбор связанной реализации](symbols-0687.md#sym-686316)

<a id="sym-689083"></a>

## Metasound::FTrigger::ExecuteFrames

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 157 · function

```
void Metasound::FTrigger::ExecuteFrames(int32 InNumFrames,int32 InLastTriggerIndex,PreTriggerType InPreTrigger,OnTriggerType InOnTrigger) const
```

AST · строки 157–180

```
159 Если (InLastTriggerIndex <= 0)
161   Вызывает InPreTrigger(0, InNumFrames)
162   Завершает вызов без значения
165 Объявляет — const int32* TriggeredFramesData = TriggeredFrames.GetData();
167 Если (TriggeredFramesData[0] > 0)
169   Вызывает InPreTrigger(0, TriggeredFramesData[0])
172 Объявляет — const int32 NextToLastTriggerIndex = InLastTriggerIndex - 1;
174 Цикл — for (int32 i = 0; i < NextToLastTriggerIndex; i++)
176   Вызывает InOnTrigger(TriggeredFramesData[i], TriggeredFramesData[i + 1])
179 Вызывает InOnTrigger(TriggeredFramesData[NextToLastTriggerIndex], InNumFrames)
```

<a id="sym-689084"></a>

## Metasound::TPostExecutableDataType::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 198 · function

```
void Metasound::TPostExecutableDataType::PostExecute(FTrigger & InOutData)
```

Передаёт управление InOutData.AdvanceBlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает InOutData.AdvanceBlock()
```

<a id="sym-689085"></a>

## LexToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundTrigger.h, строка 207 · prototype

```
UE_API const TCHAR * LexToString(const Metasound::FTrigger & Trigger)
```

[Разбор связанной реализации](symbols-0687.md#sym-686317)

<a id="sym-689086"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GenerateNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 16 · prototype

```
UE_API FMetasoundFrontendNodeInterface Metasound::Frontend::FAudioAnalyzerNodeTemplate::GenerateNodeInterface(FNodeTemplateGenerateInterfaceParams InParams) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686322)

<a id="sym-689087"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 17 · prototype

```
UE_API const FMetasoundFrontendClassName & Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetClassName() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686323)

<a id="sym-689088"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GenerateNodeTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 18 · prototype

```
UE_API TUniquePtr<INodeTemplateTransform> Metasound::Frontend::FAudioAnalyzerNodeTemplate::GenerateNodeTransform() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686324)

<a id="sym-689089"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 19 · prototype

```
UE_API const FMetasoundFrontendClass & Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetFrontendClass() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686325)

<a id="sym-689090"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetNodeInputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 20 · prototype

```
UE_API EMetasoundFrontendVertexAccessType Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetNodeInputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686327)

<a id="sym-689091"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetNodeOutputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 21 · prototype

```
UE_API EMetasoundFrontendVertexAccessType Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetNodeOutputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686328)

<a id="sym-689092"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetVersionNumber

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 22 · prototype

```
UE_API const FMetasoundFrontendVersionNumber & Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetVersionNumber() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686329)

<a id="sym-689093"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsInputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 23 · prototype

```
UE_API bool Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsInputAccessTypeDynamic() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686330)

<a id="sym-689094"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsInputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 24 · prototype

```
UE_API bool Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsInputConnectionUserModifiable() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686331)

<a id="sym-689095"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsOutputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 25 · prototype

```
UE_API bool Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsOutputAccessTypeDynamic() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686332)

<a id="sym-689096"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsOutputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 26 · prototype

```
UE_API bool Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsOutputConnectionUserModifiable() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686333)

<a id="sym-689097"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsValidNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.h, строка 27 · prototype

```
UE_API bool Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsValidNodeInterface(const FMetasoundFrontendNodeInterface & InNodeInterface) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686334)

<a id="sym-689098"></a>

## Metasound::Frontend::FInputNodeTemplate::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 31 · prototype

```
UE_API const FInputNodeTemplate & Metasound::Frontend::FInputNodeTemplate::GetChecked()
```

[Разбор связанной реализации](symbols-0687.md#sym-686343)

<a id="sym-689099"></a>

## Metasound::Frontend::FInputNodeTemplate::GetRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 32 · prototype

```
UE_API const FNodeRegistryKey & Metasound::Frontend::FInputNodeTemplate::GetRegistryKey()
```

[Разбор связанной реализации](symbols-0687.md#sym-686344)

<a id="sym-689100"></a>

## Metasound::Frontend::FInputNodeTemplate::~FInputNodeTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 34 · prototype

```
Metasound::Frontend::FInputNodeTemplate::~FInputNodeTemplate()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-689101"></a>

## Metasound::Frontend::FInputNodeTemplate::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 39 · prototype

```
UE_API const FMetasoundFrontendNode * Metasound::Frontend::FInputNodeTemplate::CreateNode(FMetaSoundFrontendDocumentBuilder & InOutBuilder,FName InputName,const FGuid * InPageID=nullptr)
```

[Разбор связанной реализации](symbols-0687.md#sym-686337)

Комментарий исходника

```
Adds template node and connects with the input of the provided name on the page with
the provided id (defaults to builder's build page ID if not provided)
```

<a id="sym-689102"></a>

## Metasound::Frontend::FInputNodeTemplate::FindNodeClassInputDefaults

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 42 · prototype

```
UE_API const TArray<FMetasoundFrontendClassInputDefault> * Metasound::Frontend::FInputNodeTemplate::FindNodeClassInputDefaults(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName VertexName) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686338)

<a id="sym-689103"></a>

## Metasound::Frontend::FInputNodeTemplate::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 43 · prototype

```
UE_API const FMetasoundFrontendClassName & Metasound::Frontend::FInputNodeTemplate::GetClassName() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686339)

<a id="sym-689104"></a>

## Metasound::Frontend::FInputNodeTemplate::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 46 · prototype

```
UE_API FText Metasound::Frontend::FInputNodeTemplate::GetNodeDisplayName(const IMetaSoundDocumentInterface & Interface,const FGuid & InPageID,const FGuid & InNodeID) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686340)

<a id="sym-689105"></a>

## Metasound::Frontend::FInputNodeTemplate::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 49 · prototype

```
UE_API const FMetasoundFrontendClass & Metasound::Frontend::FInputNodeTemplate::GetFrontendClass() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686341)

<a id="sym-689106"></a>

## Metasound::Frontend::FInputNodeTemplate::GetNodeInputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 50 · prototype

```
UE_API EMetasoundFrontendVertexAccessType Metasound::Frontend::FInputNodeTemplate::GetNodeInputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686345)

<a id="sym-689107"></a>

## Metasound::Frontend::FInputNodeTemplate::GetNodeOutputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 51 · prototype

```
UE_API EMetasoundFrontendVertexAccessType Metasound::Frontend::FInputNodeTemplate::GetNodeOutputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686346)

<a id="sym-689108"></a>

## Metasound::Frontend::FInputNodeTemplate::GetOutputVertexDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 54 · prototype

```
UE_API FText Metasound::Frontend::FInputNodeTemplate::GetOutputVertexDisplayName(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName OutputName) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686347)

<a id="sym-689109"></a>

## Metasound::Frontend::FInputNodeTemplate::HasRequiredConnections

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 55 · prototype

```
UE_API bool Metasound::Frontend::FInputNodeTemplate::HasRequiredConnections(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FString * OutMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686348)

<a id="sym-689110"></a>

## Metasound::Frontend::FInputNodeTemplate::Inject

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 62 · prototype

```
UE_API bool Metasound::Frontend::FInputNodeTemplate::Inject(FMetaSoundFrontendDocumentBuilder & InOutBuilder,bool bForceNodeCreation=false) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686352)

Комментарий исходника

```
Injects template nodes between builder's document inputs not connected
to existing template inputs, copying locational data from the represented
input metadata. If bForceNodeCreation is false, only generates a template
input node if a connection between the input and other nodes exists. If true,
will inject template node irrespective of whether or not the input has connections.
```

<a id="sym-689111"></a>

## Metasound::Frontend::FInputNodeTemplate::IsInputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 65 · prototype

```
UE_API bool Metasound::Frontend::FInputNodeTemplate::IsInputAccessTypeDynamic() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686349)

<a id="sym-689112"></a>

## Metasound::Frontend::FInputNodeTemplate::IsInputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 66 · prototype

```
UE_API bool Metasound::Frontend::FInputNodeTemplate::IsInputConnectionUserModifiable() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686350)

<a id="sym-689113"></a>

## Metasound::Frontend::FInputNodeTemplate::IsOutputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateInput.h, строка 67 · prototype

```
UE_API bool Metasound::Frontend::FInputNodeTemplate::IsOutputAccessTypeDynamic() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686351)

<a id="sym-689114"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 24 · prototype

```
UE_API const FNodeRegistryKey & Metasound::Frontend::FRerouteNodeTemplate::GetRegistryKey()
```

[Разбор связанной реализации](symbols-0687.md#sym-686370)

<a id="sym-689115"></a>

## Metasound::Frontend::FRerouteNodeTemplate::CreateNodeInterfaceFromDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 27 · function

```
FMetasoundFrontendNodeInterface Metasound::Frontend::FRerouteNodeTemplate::CreateNodeInterfaceFromDataType(FName InDataType)
```

AST · строки 27–27

```
27 Возвращает { }
```

<a id="sym-689116"></a>

## Metasound::Frontend::FRerouteNodeTemplate::~FRerouteNodeTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 29 · prototype

```
Metasound::Frontend::FRerouteNodeTemplate::~FRerouteNodeTemplate()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-689117"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 31 · prototype

```
UE_API const FMetasoundFrontendClassName & Metasound::Frontend::FRerouteNodeTemplate::GetClassName() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686361)

<a id="sym-689118"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 34 · prototype

```
UE_API FText Metasound::Frontend::FRerouteNodeTemplate::GetNodeDisplayName(const IMetaSoundDocumentInterface & DocumentInterface,const FGuid & InPageID,const FGuid & InNodeID) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686362)

<a id="sym-689119"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GenerateNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 37 · prototype

```
UE_API FMetasoundFrontendNodeInterface Metasound::Frontend::FRerouteNodeTemplate::GenerateNodeInterface(FNodeTemplateGenerateInterfaceParams InParams) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686363)

<a id="sym-689120"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GenerateNodeTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 38 · prototype

```
UE_API TUniquePtr<INodeTemplateTransform> Metasound::Frontend::FRerouteNodeTemplate::GenerateNodeTransform() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686364)

<a id="sym-689121"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 39 · prototype

```
UE_API const FMetasoundFrontendClass & Metasound::Frontend::FRerouteNodeTemplate::GetFrontendClass() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686365)

<a id="sym-689122"></a>

## Metasound::Frontend::FRerouteNodeTemplate::FindNodeClassInputDefaults

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 40 · prototype

```
UE_API const TArray<FMetasoundFrontendClassInputDefault> * Metasound::Frontend::FRerouteNodeTemplate::FindNodeClassInputDefaults(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName VertexName) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686367)

<a id="sym-689123"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetNodeInputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 41 · prototype

```
UE_API EMetasoundFrontendVertexAccessType Metasound::Frontend::FRerouteNodeTemplate::GetNodeInputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686368)

<a id="sym-689124"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetNodeOutputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 42 · prototype

```
UE_API EMetasoundFrontendVertexAccessType Metasound::Frontend::FRerouteNodeTemplate::GetNodeOutputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686369)

<a id="sym-689125"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetVersionNumber

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 43 · prototype

```
UE_API const FMetasoundFrontendVersionNumber & Metasound::Frontend::FRerouteNodeTemplate::GetVersionNumber() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686371)

<a id="sym-689126"></a>

## Metasound::Frontend::FRerouteNodeTemplate::IsInputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 44 · prototype

```
UE_API bool Metasound::Frontend::FRerouteNodeTemplate::IsInputAccessTypeDynamic() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686379)

<a id="sym-689127"></a>

## Metasound::Frontend::FRerouteNodeTemplate::IsInputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 45 · prototype

```
UE_API bool Metasound::Frontend::FRerouteNodeTemplate::IsInputConnectionUserModifiable() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686380)

<a id="sym-689128"></a>

## Metasound::Frontend::FRerouteNodeTemplate::IsOutputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 46 · prototype

```
UE_API bool Metasound::Frontend::FRerouteNodeTemplate::IsOutputConnectionUserModifiable() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686381)

<a id="sym-689129"></a>

## Metasound::Frontend::FRerouteNodeTemplate::IsOutputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 47 · prototype

```
UE_API bool Metasound::Frontend::FRerouteNodeTemplate::IsOutputAccessTypeDynamic() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686382)

<a id="sym-689130"></a>

## Metasound::Frontend::FRerouteNodeTemplate::IsValidNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 48 · prototype

```
UE_API bool Metasound::Frontend::FRerouteNodeTemplate::IsValidNodeInterface(const FMetasoundFrontendNodeInterface & InNodeInterface) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686383)

<a id="sym-689131"></a>

## Metasound::Frontend::FRerouteNodeTemplate::HasRequiredConnections

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 51 · prototype

```
UE_API bool Metasound::Frontend::FRerouteNodeTemplate::HasRequiredConnections(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FString * OutMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686372)

<a id="sym-689132"></a>

## Metasound::Frontend::FRerouteNodeTemplate::OnEdgeAdded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 53 · prototype

```
UE_API bool Metasound::Frontend::FRerouteNodeTemplate::OnEdgeAdded(const FTemplateNodeEdgeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686375)

<a id="sym-689133"></a>

## Metasound::Frontend::FRerouteNodeTemplate::OnNodeAdded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 54 · prototype

```
UE_API bool Metasound::Frontend::FRerouteNodeTemplate::OnNodeAdded(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686376)

<a id="sym-689134"></a>

## Metasound::Frontend::FRerouteNodeTemplate::OnRemoveSwappingEdge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 55 · prototype

```
UE_API bool Metasound::Frontend::FRerouteNodeTemplate::OnRemoveSwappingEdge(const FTemplateNodeEdgeRemoveTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686377)

<a id="sym-689135"></a>

## Metasound::Frontend::FRerouteNodeTemplate::OnRemoveSwappingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/NodeTemplates/MetasoundFrontendNodeTemplateReroute.h, строка 56 · prototype

```
UE_API bool Metasound::Frontend::FRerouteNodeTemplate::OnRemoveSwappingNode(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686378)

<a id="sym-689136"></a>

## Metasound::TIsCreateNodeClassMetadataDeclared::Check

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Traits/MetasoundNodeStaticMemberTraits.h, строка 17 · prototype

```
uint8 Metasound::TIsCreateNodeClassMetadataDeclared::Check(Helper<FNodeClassMetadata (*)(),& T::CreateNodeClassMetadata> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-689137"></a>

## Metasound::TIsCreateNodeClassMetadataDeclared::Check

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Traits/MetasoundNodeStaticMemberTraits.h, строка 19 · prototype

```
uint16 Metasound::TIsCreateNodeClassMetadataDeclared::Check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-689138"></a>

## LLM_DEFINE_TAG

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 36 · prototype

```
LLM_DEFINE_TAG(Audio_MetaSound_Generator_Execute)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-689139"></a>

## Metasound::MetasoundGeneratorPrivate::LogInvalidAudioSampleValues

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 55 · function

```
void Metasound::MetasoundGeneratorPrivate::LogInvalidAudioSampleValues(const FTopLevelAssetPath & InAssetPath,const TArray<FAudioBufferReadRef> & InAudioBuffers)
```

AST · строки 55–89

```
57 Если (ConsoleVariables::bEnableMetaSoundGeneratorNonFiniteLogging || ConsoleVariables::bEnableMetaSoundGeneratorInvalidSampleValueLogging)
59   Объявляет — const int32 NumChannels = InAudioBuffers.Num();
62   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
64     Объявляет — const FAudioBuffer& Buffer = *InAudioBuffers[ChannelIndex];
65     Объявляет — const float* Data = Buffer.GetData();
66     Объявляет — const int32 Num = Buffer.Num();
68     Цикл — for (int32 i = 0; i < Num; i++)
70       Если (!FMath::IsFinite(Data[i]))
72         Вызывает UE_LOGF(LogMetaSound, Error, "Found non-finite sample (%f) in channel %d of MetaSound %ls", Data[i], ChannelIndex, *InAssetPath.ToString())
73         Выходит из ближайшего цикла или switch — break;
78     Если (ConsoleVariables::bEnableMetaSoundGeneratorInvalidSampleValueLogging)
80       Объявляет — const float Threshold = FMath::Abs(ConsoleVariables::MetasoundGeneratorSampleValueThreshold);
81       Объявляет — const float MaxAbsValue = Audio::ArrayMaxAbsValue(Buffer);
82       Если (MaxAbsValue > Threshold)
84         Вызывает UE_LOGF(LogMetaSound, Warning, "Found sample (absolute value: %f) exceeding threshold (%f) in channel %d of MetaSound %ls", MaxAbsValue, Threshold, ChannelIndex, *InAssetPath.ToString())
```

<a id="sym-689140"></a>

## Metasound::MetasoundGeneratorPrivate::FRenderTimer::FRenderTimer

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 94 · function

```
Metasound::MetasoundGeneratorPrivate::FRenderTimer::FRenderTimer(const FOperatorSettings & InSettings,double InAnalysisDuration)
```

AST · строки 94–105

```
98 Объявляет — const double AnalysisAudioFrameCount = FMath::Max(1.0, InAnalysisDuration * InSettings.GetSampleRate());
99 Объявляет — const double AnalysisRenderBlockCount = FMath::Max(1.0, AnalysisAudioFrameCount / FMath::Max(1, InSettings.GetNumFramesPerBlock()));
100 Объявляет — const double DigitalCutoff = 1. / AnalysisRenderBlockCount;
102 Записывает в SmoothingAlpha значение 1. - FMath::Exp(-UE_PI * DigitalCutoff)
103 Записывает в SmoothingAlpha значение FMath::Clamp(SmoothingAlpha, 0.0, 1.0 - UE_DOUBLE_SMALL_NUMBER)
104 Записывает в SecondsOfAudioProducedPerBlock значение static_cast<double>(InSettings.GetNumFramesPerBlock()) / FMath::Max(1., static_cast<double>(InSettings.GetSampleRate()))
```

<a id="sym-689141"></a>

## Metasound::MetasoundGeneratorPrivate::FRenderTimer::UpdateCPUCoreUtilization

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 107 · function

```
double Metasound::MetasoundGeneratorPrivate::FRenderTimer::UpdateCPUCoreUtilization()
```

AST · строки 107–124

```
109 Объявляет — double CPUSecondsToRenderBlock = FPlatformTime::ToSeconds64(AccumulatedCycles);
110 Если (CPUSecondsToRenderBlock > 0.0)
112   Объявляет — double NewCPUUtil = CPUSecondsToRenderBlock / SecondsOfAudioProducedPerBlock;
113   Если (CPUCoreUtilization >= 0.0)
115     Записывает в CPUCoreUtilization значение SmoothingAlpha * NewCPUUtil + (1. - SmoothingAlpha) * CPUCoreUtilization
117   Иначе
119     Записывает в CPUCoreUtilization значение NewCPUUtil
122 Записывает в AccumulatedCycles значение 0
123 Возвращает CPUCoreUtilization
```

<a id="sym-689142"></a>

## Metasound::MetasoundGeneratorPrivate::FRenderTimer::AccumulateCycles

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 126 · function

```
void Metasound::MetasoundGeneratorPrivate::FRenderTimer::AccumulateCycles(uint64 Cycles)
```

AST · строки 126–129

```
128 Обновляет AccumulatedCycles операцией += с Cycles
```

<a id="sym-689143"></a>

## Metasound::MetasoundGeneratorPrivate::FBlockRenderScope::FBlockRenderScope

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 140 · function

```
Metasound::MetasoundGeneratorPrivate::FBlockRenderScope::FBlockRenderScope(FRenderTimer * InTimer)
```

AST · строки 140–144

```
141 Инициализирует — : Timer(InTimer)
143 Записывает в StartCycle значение FPlatformTime::Cycles64()
```

<a id="sym-689144"></a>

## Metasound::MetasoundGeneratorPrivate::FBlockRenderScope::~FBlockRenderScope

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 146 · function

```
Metasound::MetasoundGeneratorPrivate::FBlockRenderScope::~FBlockRenderScope()
```

AST · строки 146–153

```
148 Объявляет — uint64 EndCycle = FPlatformTime::Cycles64();
149 Если (Timer)
151   Вызывает Timer->AccumulateCycles(EndCycle - StartCycle)
```

<a id="sym-689145"></a>

## Metasound::MetasoundGeneratorPrivate::IsAudioOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 170 · function

```
bool Metasound::MetasoundGeneratorPrivate::IsAudioOutputVertex(const FVertexName & InVertexName)
```

AST · строки 170–183

```
172 Объявляет — FName Namespace;
173 Объявляет — FName Remaining;
174 Вызывает Audio::FParameterPath::SplitName(InVertexName, Namespace, Remaining)
175 Если (ParameterNameComponentUE == Namespace)
177   Объявляет — FName Group;
178   Объявляет — FName Name;
179   Вызывает Audio::FParameterPath::SplitName(Remaining, Group, Name)
180   Возвращает (ParameterNameComponentOutputFormat == Name)
182 Возвращает false
```

<a id="sym-689146"></a>

## Metasound::MetasoundGeneratorPrivate::LogErrorIfIsAudioVertex

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 185 · function

```
void Metasound::MetasoundGeneratorPrivate::LogErrorIfIsAudioVertex(const FVertexName & InVertexName,const TCHAR * Message)
```

AST · строки 185–191

```
187 Если (IsAudioOutputVertex(InVertexName))
189   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot modify vertex %ls. %ls", *InVertexName.ToString(), Message)
```

<a id="sym-689147"></a>

## Metasound::MetasoundGeneratorPrivate::LogErrorIfIsAudioVertex

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 193 · function

```
void Metasound::MetasoundGeneratorPrivate::LogErrorIfIsAudioVertex(const FVertexName & InVertexName,const TCHAR * Message)
```

AST · строки 193–195

```
194 Пустое тело функции.
```

<a id="sym-689148"></a>

## Metasound::MetasoundGeneratorPrivate::HasOneShotInterface

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 252 · function

```
bool Metasound::MetasoundGeneratorPrivate::HasOneShotInterface(const FVertexInterface & Interface)
```

AST · строки 252–255

```
254 Возвращает Interface.GetOutputInterface().Contains(Frontend::SourceOneShotInterface::Outputs::OnFinished)
```

<a id="sym-689149"></a>

## Metasound::FGeneratorInitParams::Reset

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 258 · function

```
void Metasound::FGeneratorInitParams::Reset(FGeneratorInitParams & InParams)
```

AST · строки 258–267

```
260 Записывает в InParams.Environment значение {}
261 Записывает в InParams.AssetPath значение {}
262 Записывает в InParams.AudioOutputNames значение {}
263 Записывает в InParams.DefaultParameters значение {}
264 Вызывает InParams.DataChannel.Reset()
265 Вызывает InParams.GraphRenderCost.Reset()
266 Записывает в InParams.SourceFormatName значение NAME_None
```

<a id="sym-689150"></a>

## Metasound::FMetasoundDynamicGraphGeneratorInitParams::Reset

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 269 · function

```
void Metasound::FMetasoundDynamicGraphGeneratorInitParams::Reset(FMetasoundDynamicGraphGeneratorInitParams & InParams)
```

AST · строки 269–273

```
271 Вызывает FGeneratorInitParams::Reset(InParams)
272 Вызывает InParams.TransformQueue.Reset()
```

<a id="sym-689151"></a>

## Metasound::FMetasoundGenerator::FMetasoundGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 275 · function

```
Metasound::FMetasoundGenerator::FMetasoundGenerator(const FOperatorSettings & InOperatorSettings)
```

AST · строки 275–286

```
276 Инициализирует — : OperatorSettings(InOperatorSettings) #if ENABLE_METASOUND_GENERATOR_INSTANCE_COUNTING , InstanceCounter(FModuleManager::GetModuleChecked<FMetasoundGeneratorModule>("MetasoundGenerator").GetOperatorInstanceCounterManager()) #endif // if ENABLE_METASOUND_GENERATOR_INSTANCE_COUNTING , OnFinishedTriggerRef(FTriggerWriteRef::CreateNew(InOperatorSettings)) #if ENABLE_METASOUND_GENERATOR_RENDER_TIMING , bDoRuntimeRenderTiming(1) #endif // ENABLE_METASOUND_GENERATOR_RENDER_TIMING , NumFramesPerExecute(InOperatorSettings.GetNumFramesPerBlock())
285 Пустое тело функции.
```

<a id="sym-689152"></a>

## Metasound::FMetasoundGenerator::~FMetasoundGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 288 · function

```
Metasound::FMetasoundGenerator::~FMetasoundGenerator()
```

AST · строки 288–293

```
291 Вызывает ParameterPackReceiver.Reset()
292 Вызывает FDataTransmissionCenter::Get().UnregisterDataChannelIfUnconnected(ParameterPackSendAddress)
```

<a id="sym-689153"></a>

## Metasound::FMetasoundGenerator::AddGraphSetCallback

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 295 · function

```
FDelegateHandle Metasound::FMetasoundGenerator::AddGraphSetCallback(FOnSetGraph::FDelegate && Delegate)
```

AST · строки 295–304

```
297 Объявляет — FScopeLock SetPendingGraphLock(&PendingGraphMutex);
299 Если (!bIsNewGraphPending && !bIsWaitingForFirstGraph)
301   Вызывает Delegate.ExecuteIfBound()
303 Возвращает OnSetGraph.Add(Delegate)
```

<a id="sym-689154"></a>

## Metasound::ClampToMixerChannelCount

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 307 · function

```
int32 Metasound::ClampToMixerChannelCount(int32 InChannels)
```

AST · строки 307–314

```
309 Если (InChannels <= 1)
309   Возвращает 1
310 Если (InChannels <= 2)
310   Возвращает 2
311 Если (InChannels <= 4)
311   Возвращает 4
312 Если (InChannels <= 6)
312   Возвращает 6
313 Возвращает 8
```

<a id="sym-689155"></a>

## Metasound::ResolveNumChannelsFromFormat

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 317 · function

```
int32 Metasound::ResolveNumChannelsFromFormat(FName InSourceFormatName)
```

AST · строки 317–327

```
319 Вложенное определение — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS
324 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS UE_LOGF(LogMetaSound, Warning, "CAT format '%ls' not found in channel registry; defaulting to stereo.", *InSourceFormatName.ToString());
326 Возвращает 2
```

<a id="sym-689156"></a>

## Metasound::FMetasoundGenerator::InitBase

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 329 · function

```
void Metasound::FMetasoundGenerator::InitBase(FGeneratorInitParams & InInitParams)
```

AST · строки 329–358

```
331 Записывает в AssetPath значение InInitParams.AssetPath
332 Записывает в SourceFormatName значение InInitParams.SourceFormatName
334 Если (!SourceFormatName.IsNone())
337   Записывает в NumChannels значение ResolveNumChannelsFromFormat(SourceFormatName)
339 Иначе
342   Записывает в NumChannels значение InInitParams.AudioOutputNames.Num()
344 Записывает в NumSamplesPerExecute значение NumChannels * NumFramesPerExecute
346 Ветка препроцессора — #if ENABLE_METASOUND_GENERATOR_INSTANCE_COUNTING
347   Вызывает InstanceCounter.Init(AssetPath)
351 Записывает в ParameterQueue значение InInitParams.DataChannel
354 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ParameterPackSendAddress = UMetasoundParameterPack::CreateSendAddressFromEnvironment(InInitParams.Environment);
356 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ParameterPackReceiver = FDataTransmissionCenter::Get().RegisterNewReceiver<FMetasoundParameterStorageWrapper>(ParameterPackSendAddress, FReceiverInitParams{ OperatorSettings });
```

<a id="sym-689157"></a>

## Metasound::FMetasoundGenerator::RemoveGraphSetCallback

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 360 · function

```
bool Metasound::FMetasoundGenerator::RemoveGraphSetCallback(const FDelegateHandle & Handle)
```

Возвращает результат OnSetGraph.Remove с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает OnSetGraph.Remove(Handle)
```

<a id="sym-689158"></a>

## Metasound::FMetasoundGenerator::SetPendingGraph

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 365 · function

```
void Metasound::FMetasoundGenerator::SetPendingGraph(MetasoundGeneratorPrivate::FMetasoundGeneratorData && InData,bool bTriggerGraph)
```

AST · строки 365–375

```
367 Объявляет — using namespace MetasoundGeneratorPrivate;
369 Объявляет — FScopeLock SetPendingGraphLock(&PendingGraphMutex);
371 Записывает в PendingGraphData значение MakeUnique<FMetasoundGeneratorData>(MoveTemp(InData))
372 Записывает в bPendingGraphTrigger значение bTriggerGraph
373 Записывает в bIsNewGraphPending значение true
```

<a id="sym-689159"></a>

## Metasound::FMetasoundGenerator::SetPendingGraphBuildFailed

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 377 · function

```
void Metasound::FMetasoundGenerator::SetPendingGraphBuildFailed()
```

AST · строки 377–385

```
379 Объявляет — FScopeLock SetPendingGraphLock(&PendingGraphMutex);
381 Вызывает PendingGraphData.Reset()
382 Записывает в bPendingGraphTrigger значение false
383 Записывает в bIsNewGraphPending значение true
```

<a id="sym-689160"></a>

## Metasound::FMetasoundGenerator::UpdateGraphIfPending

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 387 · function

```
bool Metasound::FMetasoundGenerator::UpdateGraphIfPending()
```

AST · строки 387–398

```
389 Объявляет — FScopeLock GraphLock(&PendingGraphMutex);
390 Если (bIsNewGraphPending)
392   Вызывает SetGraph(MoveTemp(PendingGraphData), bPendingGraphTrigger)
393   Записывает в bIsNewGraphPending значение false
394   Возвращает true
397 Возвращает false
```

<a id="sym-689161"></a>

## Metasound::FMetasoundGenerator::SetGraph

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 400 · function

```
void Metasound::FMetasoundGenerator::SetGraph(TUniquePtr<MetasoundGeneratorPrivate::FMetasoundGeneratorData> && InData,bool bTriggerGraph)
```

AST с фрагментами · строки 400–555

```
402 Если (!InData.IsValid())
404   Завершает вызов без значения
407 Вызывает InterleavedAudioBuffer.Reset()
410 Записывает в VertexInterfaceData значение MoveTemp(InData->VertexInterfaceData)
412 Вызывает GraphOutputAudio.Reset()
413 Вызывает GraphCatOutput.Reset()
415 Если (InData->OutputChannelAgnosticRef.IsSet())
427   Объявляет — const TSharedPtr<const Audio::FDiscreteChannelTypeFamily> MixerFormat = Audio::FChannelAgnosticUtils::FindDiscreteFormatFromNumChannels(NumChannels);
429   Объявляет — const Audio::FChannelTypeFamily* MixerChannel = nullptr;
430   Если (MixerFormat.IsValid())
432     Записывает в MixerChannel значение Audio::GetChannelRegistry().FindConcreteChannel(MixerFormat->GetName())
435   Если (ensureMsgf(MixerChannel, TEXT("Failed to resolve mixer channel format for %d channels. CAT output will be silent."), NumChannels))
442     Объявляет — const Audio::FChannelTypeFamily& GraphOutputType = InData->OutputChannelAgnosticRef->Get()->GetType();
443     Объявляет — const bool bIdentity = (&GraphOutputType == MixerChannel) || (GraphOutputType.GetName() == MixerChannel->GetName());
445     Если (bIdentity)
448       Вызывает GraphCatOutput.Emplace(FChannelAgnosticState{ *InData->OutputChannelAgnosticRef, // GraphOutput {}, // MixerOutput — not allocated {}, // Transcoder — not needed true // bIdentityTranscode })
455     Иначе
458       Объявляет — Audio::FChannelAgnosticType MixOut(*MixerChannel, NumFramesPerExecute);
459       Объявляет — Audio::ChannelAgnosticTranscoder::FTranscoder Transcoder = Audio::FTranscoderResolver::Resolve( GraphOutputType, { .ToType = MixOut.GetType(), .TranscodeMethod = Audio::EChannelTranscodeMethod::MixUpOrDown, .MixMethod = Audio::EChannelMapMonoUpmixMethod::EqualPower, });
466       Если (ensureMsgf(Transcoder.IsSet(), TEXT("Failed to resolve CAT transcoder from '%s' to '%s'. CAT output will be silent."), *GraphOutputType.GetName().ToString(), *MixerChannel->GetName().ToString()))
469         Вызывает GraphCatOutput.Emplace(FChannelAgnosticState{ *InData->OutputChannelAgnosticRef, // GraphOutput MoveTemp(MixOut), // MixerOutput MoveTemp(Transcoder), // Transcoder false // bIdentityTranscode })
482 Иначе
482   Если (InData->OutputBuffers.Num() == NumChannels)
484     Если (InData->OutputBuffers.Num() > 0)
486       Вызывает GraphOutputAudio.Append(InData->OutputBuffers.GetData(), InData->OutputBuffers.Num())
489   Иначе
491     Объявляет — int32 FoundNumChannels = InData->OutputBuffers.Num();
493     Вызывает UE_LOGF(LogMetaSound, Warning, "Metasound generator expected %d number of channels, found %d", NumChannels, FoundNumChannels)
495     Объявляет — int32 NumChannelsToCopy = FMath::Min(FoundNumChannels, NumChannels);
496     Объявляет — int32 NumChannelsToCreate = NumChannels - NumChannelsToCopy;
498     Если (NumChannelsToCopy > 0)
500       Вызывает GraphOutputAudio.Append(InData->OutputBuffers.GetData(), NumChannelsToCopy)
502     Цикл — for (int32 i = 0; i < NumChannelsToCreate; i++)
504       Вызывает GraphOutputAudio.Add(TDataReadReference<FAudioBuffer>::CreateNew(InData->OperatorSettings))
508 Записывает в OnFinishedTriggerRef значение InData->TriggerOnFinishRef
512 Вызывает RootExecuter.SetOperator(MoveTemp(InData->GraphOperator))
519 Вызывает ensureMsgf(NumChannels == GraphOutputAudio.Num() || GraphCatOutput.IsSet() || NumChannels == 0, TEXT("MetaSound generator has %d expected channels but no audio output configured (GraphOutputAudio=%d, CatOutput=%s)"), NumChannels, GraphOutputAudio.Num(), GraphCatOutput.IsSet() ? TEXT("set") : TEXT("unset"))
523 Если (NumSamplesPerExecute > 0)
526   Вызывает InterleavedAudioBuffer.AddUninitialized(NumSamplesPerExecute)
529 Записывает в GraphAnalyzer значение MoveTemp(InData->GraphAnalyzer)
531 Записывает в ParameterSetters значение MoveTemp(InData->ParameterSetters)
532 Записывает в ParameterPackSetters значение MoveTemp(InData->ParameterPackSetters)
534 Если (bTriggerGraph)
536   Вызывает InData->TriggerOnPlayRef->TriggerFrame(0)
539 Записывает в bIsWaitingForFirstGraph значение false
540 Вызывает OnSetGraph.Broadcast()
542 Перебор — for (const auto& Binding : VertexInterfaceData.GetInputs())
544   Вызывает VertexInterfaceChangesSinceLastBroadcast.Add({ Binding.GetVertex().VertexName, EMetasoundFrontendClassType::Input, EVertexInterfaceChangeType::Added })
547 Перебор — for (const auto& Binding : VertexInterfaceData.GetOutputs())
549   Вызывает VertexInterfaceChangesSinceLastBroadcast.Add({ Binding.GetVertex().VertexName, EMetasoundFrontendClassType::Output, EVertexInterfaceChangeType::Added })
552 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bVertexInterfaceHasChanged.store(true);
554 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-689162"></a>

## Metasound::FMetasoundGenerator::ReleaseGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 557 · function

```
TUniquePtr<IOperator> Metasound::FMetasoundGenerator::ReleaseGraphOperator()
```

Возвращает результат RootExecuter.ReleaseOperator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает RootExecuter.ReleaseOperator()
```

<a id="sym-689163"></a>

## Metasound::FMetasoundGenerator::ReleaseInputVertexData

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 562 · function

```
FInputVertexInterfaceData Metasound::FMetasoundGenerator::ReleaseInputVertexData()
```

AST · строки 562–565

```
564 Возвращает MoveTemp(VertexInterfaceData.GetInputs())
```

<a id="sym-689164"></a>

## Metasound::FMetasoundGenerator::ClearGraph

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 567 · function

```
void Metasound::FMetasoundGenerator::ClearGraph()
```

AST с фрагментами · строки 567–592

```
569 Перебор — for (const auto& Binding : VertexInterfaceData.GetInputs())
571   Вызывает VertexInterfaceChangesSinceLastBroadcast.Add({ Binding.GetVertex().VertexName, EMetasoundFrontendClassType::Input, EVertexInterfaceChangeType::Removed })
574 Перебор — for (const auto& Binding : VertexInterfaceData.GetOutputs())
576   Вызывает VertexInterfaceChangesSinceLastBroadcast.Add({ Binding.GetVertex().VertexName, EMetasoundFrontendClassType::Output, EVertexInterfaceChangeType::Removed })
579 Вызывает RootExecuter.ReleaseOperator()
580 Записывает в VertexInterfaceData значение FVertexInterfaceData()
581 Вызывает GraphOutputAudio.Reset()
582 Вызывает GraphCatOutput.Reset()
583 Записывает в OnFinishedTriggerRef значение TDataWriteReference<FTrigger>::CreateNew(OperatorSettings)
584 Вызывает GraphAnalyzer.Reset()
585 Вызывает OutputAnalyzers.Reset()
586 Вызывает ParameterSetters.Reset()
587 Вызывает ParameterPackSetters.Reset()
589 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bVertexInterfaceHasChanged.store(true);
591 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-689165"></a>

## Metasound::FMetasoundGenerator::QueueParameterPack

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 594 · function

```
void Metasound::FMetasoundGenerator::QueueParameterPack(TSharedPtr<FMetasoundParameterPackStorage> ParameterPack)
```

AST · строки 594–601

```
597 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this, ParameterPack)
600 Операция — ;
```

<a id="sym-689166"></a>

## Metasound::FMetasoundGenerator::GetNumChannels

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 603 · function

```
int32 Metasound::FMetasoundGenerator::GetNumChannels() const
```

AST · строки 603–606

```
605 Возвращает NumChannels
```

<a id="sym-689167"></a>

## Metasound::AnalyzerAddressesReferToSameGeneratorOutput

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 608 · function

```
bool Metasound::AnalyzerAddressesReferToSameGeneratorOutput(const Frontend::FAnalyzerAddress & Lhs,const Frontend::FAnalyzerAddress & Rhs)
```

AST · строки 608–611

```
610 Возвращает Lhs.OutputName == Rhs.OutputName && Lhs.AnalyzerName == Rhs.AnalyzerName
```

<a id="sym-689168"></a>

## Metasound::FMetasoundGenerator::AddOutputVertexAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 613 · function

```
void Metasound::FMetasoundGenerator::AddOutputVertexAnalyzer(const Frontend::FAnalyzerAddress & AnalyzerAddress)
```

AST · строки 613–668

```
615 Вызывает OutputAnalyzerModificationQueue.Enqueue([this, AnalyzerAddress] { const FAnyDataReference* OutputReference = VertexInterfaceData.GetOutputs().FindDataReference(AnalyzerAddress.OutputName); if (nullptr == OutputReference) { return; } TUniquePtr<Frontend::IVertexAnalyzer>* ExistingAnalyzer = OutputAnalyzers.FindByPredicate([AnalyzerAddress](const TUniquePtr<Frontend::IVertexAnalyzer>& Analyzer) { return AnalyzerAddressesReferToSameGeneratorOutput(AnalyzerAddress, Analyzer->GetAnalyzerAddress()); }); if (ExistingAnalyzer && ExistingAnalyzer->IsValid()) { if (ExistingAnalyzer->Get()->GetDataReferenceId() != GetDataReferenceID(*OutputReference)) { ExistingAnalyzer->Get()->SetDataReference(*OutputReference); } return; } const Frontend::IVertexAnalyzerFactory* Factory = Frontend::IVertexAnalyzerRegistry::Get().FindAnalyzerFactory(AnalyzerAddress.AnalyzerName); if (nullptr == Factory) { return; } TUniquePtr<Frontend::IVertexAnalyzer> Analyzer = Factory->CreateAnalyzer({ AnalyzerAddress, OperatorSettings, *OutputReference}); if (nullptr == Analyzer) { return; } if (!Analyzer->OnOutputDataChanged.IsBound()) { Analyzer->OnOutputDataChanged.BindLambda( [this, AnalyzerAddress](const FName AnalyzerOutputName, TSharedPtr<IOutputStorage> OutputData) { OnOutputChanged.Broadcast( AnalyzerAddress.AnalyzerName, AnalyzerAddress.OutputName, AnalyzerOutputName, OutputData); }); } OutputAnalyzers.Emplace(MoveTemp(Analyzer)); })
```

<a id="sym-689169"></a>

## Metasound::FMetasoundGenerator::AddOutputVertexAnalyzer::__anon923a60400102

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 616 · function

```
Metasound::FMetasoundGenerator::AddOutputVertexAnalyzer::__anon923a60400102
```

Лямбда AST · строки 616–667

```
615 Захват лямбды — [this, AnalyzerAddress]
617 Объявляет — const FAnyDataReference* OutputReference = VertexInterfaceData.GetOutputs().FindDataReference(AnalyzerAddress.OutputName);
619 Если (nullptr == OutputReference)
621   Завершает вызов без значения
624 Объявляет — TUniquePtr<Frontend::IVertexAnalyzer>* ExistingAnalyzer = OutputAnalyzers.FindByPredicate([AnalyzerAddress](const TUniquePtr<Frontend::IVertexAnalyzer>& Analyzer) { return AnalyzerAddressesReferToSameGeneratorOutput(AnalyzerAddress, Analyzer->GetAnalyzerAddress()); });
629 Если (ExistingAnalyzer && ExistingAnalyzer->IsValid())
631   Если (ExistingAnalyzer->Get()->GetDataReferenceId() != GetDataReferenceID(*OutputReference))
633     Вызывает ExistingAnalyzer->Get()->SetDataReference(*OutputReference)
636   Завершает вызов без значения
639 Объявляет — const Frontend::IVertexAnalyzerFactory* Factory = Frontend::IVertexAnalyzerRegistry::Get().FindAnalyzerFactory(AnalyzerAddress.AnalyzerName);
641 Если (nullptr == Factory)
643   Завершает вызов без значения
646 Объявляет — TUniquePtr<Frontend::IVertexAnalyzer> Analyzer = Factory->CreateAnalyzer({ AnalyzerAddress, OperatorSettings, *OutputReference});
648 Если (nullptr == Analyzer)
650   Завершает вызов без значения
653 Если (!Analyzer->OnOutputDataChanged.IsBound())
655   Вызывает Analyzer->OnOutputDataChanged.BindLambda( [this, AnalyzerAddress](const FName AnalyzerOutputName, TSharedPtr<IOutputStorage> OutputData) { OnOutputChanged.Broadcast( AnalyzerAddress.AnalyzerName, AnalyzerAddress.OutputName, AnalyzerOutputName, OutputData); })
666 Вызывает OutputAnalyzers.Emplace(MoveTemp(Analyzer))
```

<a id="sym-689170"></a>

## Metasound::FMetasoundGenerator::AddOutputVertexAnalyzer::__anon923a60400102::__anon923a60400202

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 625 · function

```
Metasound::FMetasoundGenerator::AddOutputVertexAnalyzer::__anon923a60400102::__anon923a60400202(const TUniquePtr<Frontend::IVertexAnalyzer>& Analyzer)
```

Лямбда AST · строки 625–627

```
624 Захват лямбды — [AnalyzerAddress]
626 Возвращает AnalyzerAddressesReferToSameGeneratorOutput(AnalyzerAddress, Analyzer->GetAnalyzerAddress())
```

<a id="sym-689171"></a>

## Metasound::FMetasoundGenerator::AddOutputVertexAnalyzer::__anon923a60400102::__anon923a60400302

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 657 · function

```
Metasound::FMetasoundGenerator::AddOutputVertexAnalyzer::__anon923a60400102::__anon923a60400302(const FName AnalyzerOutputName, TSharedPtr<IOutputStorage> OutputData)
```

Лямбда AST · строки 657–663

```
656 Захват лямбды — [this, AnalyzerAddress]
658 Вызывает OnOutputChanged.Broadcast( AnalyzerAddress.AnalyzerName, AnalyzerAddress.OutputName, AnalyzerOutputName, OutputData)
```

<a id="sym-689172"></a>

## Metasound::FMetasoundGenerator::RemoveOutputVertexAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 670 · function

```
void Metasound::FMetasoundGenerator::RemoveOutputVertexAnalyzer(const Frontend::FAnalyzerAddress & AnalyzerAddress)
```

AST · строки 670–679

```
672 Вызывает OutputAnalyzerModificationQueue.Enqueue([this, AnalyzerAddress] { OutputAnalyzers.RemoveAll([AnalyzerAddress](const TUniquePtr<Frontend::IVertexAnalyzer>& Analyzer) { return AnalyzerAddressesReferToSameGeneratorOutput(AnalyzerAddress, Analyzer->GetAnalyzerAddress()); }); })
```

<a id="sym-689173"></a>

## Metasound::FMetasoundGenerator::RemoveOutputVertexAnalyzer::__anon923a60400402

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 673 · function

```
Metasound::FMetasoundGenerator::RemoveOutputVertexAnalyzer::__anon923a60400402
```

Лямбда AST · строки 673–678

```
672 Захват лямбды — [this, AnalyzerAddress]
674 Вызывает OutputAnalyzers.RemoveAll([AnalyzerAddress](const TUniquePtr<Frontend::IVertexAnalyzer>& Analyzer) { return AnalyzerAddressesReferToSameGeneratorOutput(AnalyzerAddress, Analyzer->GetAnalyzerAddress()); })
```

<a id="sym-689174"></a>

## Metasound::FMetasoundGenerator::RemoveOutputVertexAnalyzer::__anon923a60400402::__anon923a60400502

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 675 · function

```
Metasound::FMetasoundGenerator::RemoveOutputVertexAnalyzer::__anon923a60400402::__anon923a60400502(const TUniquePtr<Frontend::IVertexAnalyzer>& Analyzer)
```

Лямбда AST · строки 675–677

```
674 Захват лямбды — [AnalyzerAddress]
676 Возвращает AnalyzerAddressesReferToSameGeneratorOutput(AnalyzerAddress, Analyzer->GetAnalyzerAddress())
```

<a id="sym-689175"></a>

## Metasound::FMetasoundGenerator::OnGenerateAudio

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 681 · function

```
int32 Metasound::FMetasoundGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamplesRemaining)
```

AST с фрагментами · строки 681–837

```
683 Операция — METASOUND_LLM_SCOPE
684 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MetasoundGenerator::OnGenerateAudio %s"), *AssetPath.GetAssetName().ToString()))
685 Вызывает CSV_SCOPED_TIMING_STAT(Audio_Metasound, OnGenerateAudio)
688 Если (bIsFinishTriggered)
690   Записывает в bIsFinished значение true
693 Если (NumSamplesRemaining <= 0)
695   Возвращает 0
698 Вызывает UpdateGraphIfPending()
700 Вызывает HandleRenderTimingEnableDisable()
703 Если (bIsWaitingForFirstGraph)
705   Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MetasoundGenerator::OnGenerateAudio::MissedRenderDeadline %s"), *AssetPath.GetAssetName().ToString()))
706   Вызывает CSV_CUSTOM_STAT(Audio_Metasound, WaitingForGraphBuildOnPlaybackCount, 1, ECsvCustomStatOp::Accumulate)
707   Вызывает FMemory::Memset(OutAudio, 0, sizeof(float)* NumSamplesRemaining)
708   Возвращает NumSamplesRemaining
714 Иначе
714   Если (RootExecuter.IsNoOp() || NumSamplesPerExecute < 1)
716     Записывает в bIsFinished значение true
717     Вызывает FMemory::Memset(OutAudio, 0, sizeof(float) * NumSamplesRemaining)
718     Возвращает NumSamplesRemaining
723 Цикл с условием — while (TOptional<TUniqueFunction<void()>> ModFn = OutputAnalyzerModificationQueue.Dequeue())
725   Вызывает (*ModFn)()
731 Объявляет — int32 NumSamplesWritten = FillWithBuffer(OverflowBuffer, OutAudio, NumSamplesRemaining);
733 Если (NumSamplesWritten > 0)
735   Обновляет NumSamplesRemaining операцией -= с NumSamplesWritten
736   Вызывает OverflowBuffer.RemoveAtSwap(0 /* Index */, NumSamplesWritten /* Count */, EAllowShrinking::No)
739 Цикл с условием — while (NumSamplesRemaining > 0 && bIsFinishTriggered == 0)
741   Если (GraphRenderCost)
744     Вызывает GraphRenderCost->ResetNodeRenderCosts()
748   Объявляет — MetasoundGeneratorPrivate::FBlockRenderScope RuntimelBlockRenderScope(RenderTimer.Get());
750   Вызывает LLM_SCOPE_BYTAG(Audio_MetaSound_Generator_Execute)
752   Вызывает ApplyPendingUpdatesToInputs()
755   Вызывает RootExecuter.Execute()
758   Если (*OnFinishedTriggerRef)
760     Записывает в FinishSample значение FMath::Max(0, ((*OnFinishedTriggerRef)[0] * NumChannels))
764   Вызывает InterleaveGeneratedAudio()
768   Объявляет — const int32 ThisLoopNumSamplesWritten = FillWithBuffer(InterleavedAudioBuffer, &OutAudio[NumSamplesWritten], NumSamplesRemaining);
770   Обновляет NumSamplesRemaining операцией -= с ThisLoopNumSamplesWritten
771   Обновляет NumSamplesWritten операцией += с ThisLoopNumSamplesWritten
775   Если (ThisLoopNumSamplesWritten < InterleavedAudioBuffer.Num())
777     Объявляет — int32 OverflowCount = InterleavedAudioBuffer.Num() - ThisLoopNumSamplesWritten;
779     Вызывает OverflowBuffer.Reset()
780     Вызывает OverflowBuffer.AddUninitialized(OverflowCount)
782     Вызывает FMemory::Memcpy(OverflowBuffer.GetData(), &InterleavedAudioBuffer.GetData()[ThisLoopNumSamplesWritten], OverflowCount * sizeof(float))
786   Перебор — for (const TUniquePtr<Frontend::IVertexAnalyzer>& Analyzer : OutputAnalyzers)
788     Вызывает Analyzer->Execute()
791   Если (ThisLoopNumSamplesWritten <= 0)
793     Вызывает UE_LOGF(LogMetasoundGenerator, Warning, "Terminating OnGenerateAudio() loop for MetaSound %ls -- FillWithBuffer() returned %i", *AssetPath.ToString(), ThisLoopNumSamplesWritten)
794     Выходит из ближайшего цикла или switch — break;
800   Если (GraphAnalyzer.IsValid())
802     Вызывает GraphAnalyzer->Execute()
807   Объявляет — MetasoundGeneratorPrivate::FBlockRenderScope RuntimelBlockRenderScope(RenderTimer.Get());
808   Вызывает RootExecuter.PostExecute()
812   Если (RenderTimer)
814     Записывает в RenderTime значение RenderTimer->UpdateCPUCoreUtilization()
817   Если (GraphRenderCost)
820     Записывает в RelativeRenderCost значение FMath::Max(1.f, GraphRenderCost->ComputeGraphRenderCost())
826 Если (!VertexInterfaceChangesSinceLastBroadcast.IsEmpty())
828   Вызывает OnVertexInterfaceDataUpdated.Broadcast(VertexInterfaceData)
829   Вызывает OnVertexInterfaceDataUpdatedWithChanges.Broadcast(VertexInterfaceChangesSinceLastBroadcast)
830   Вызывает VertexInterfaceChangesSinceLastBroadcast.Empty()
831   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bVertexInterfaceHasChanged.store(false);
833   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
836 Возвращает NumSamplesWritten
```

<a id="sym-689176"></a>

## Metasound::FMetasoundGenerator::GetDesiredNumSamplesToRenderPerCallback

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 839 · function

```
int32 Metasound::FMetasoundGenerator::GetDesiredNumSamplesToRenderPerCallback() const
```

AST · строки 839–842

```
841 Возвращает NumFramesPerExecute * NumChannels
```

<a id="sym-689177"></a>

## Metasound::FMetasoundGenerator::IsFinished

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 844 · function

```
bool Metasound::FMetasoundGenerator::IsFinished() const
```

AST · строки 844–847

```
846 Возвращает bIsFinished
```

<a id="sym-689178"></a>

## Metasound::FMetasoundGenerator::GetCPUCoreUtilization

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 849 · function

```
double Metasound::FMetasoundGenerator::GetCPUCoreUtilization() const
```

AST · строки 849–852

```
851 Возвращает RenderTime
```

<a id="sym-689179"></a>

## Metasound::FMetasoundGenerator::GetRelativeRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 854 · function

```
float Metasound::FMetasoundGenerator::GetRelativeRenderCost() const
```

AST · строки 854–857

```
856 Возвращает RelativeRenderCost
```

<a id="sym-689180"></a>

## Metasound::FMetasoundGenerator::FillWithBuffer

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 859 · function

```
int32 Metasound::FMetasoundGenerator::FillWithBuffer(const Audio::FAlignedFloatBuffer & InBuffer,float * OutAudio,int32 MaxNumOutputSamples)
```

AST · строки 859–896

```
861 Объявляет — const int32 InNum = InBuffer.Num();
862 Если (!InNum)
864   Возвращает 0
867 Объявляет — const int32 NumSamplesToCopy = FMath::Min(InNum, MaxNumOutputSamples);
869 Если (bIsFinishTriggered)
871   Вызывает FMemory::Memcpy(OutAudio, InBuffer.GetData(), MaxNumOutputSamples * sizeof(float))
872   Возвращает NumSamplesToCopy
876 Если (FinishSample != INDEX_NONE)
878   Если (FinishSample > NumSamplesToCopy)
880     Обновляет FinishSample операцией -= с NumSamplesToCopy
882   Иначе
884     Записывает в bIsFinishTriggered значение 1
888 Объявляет — const int32 NumFramesToWrite = bIsFinishTriggered ? FinishSample : NumSamplesToCopy;
889 Объявляет — const int32 NumFramesToZero = MaxNumOutputSamples - NumFramesToWrite;
890 Записывает в FinishSample значение bIsFinishTriggered ? INDEX_NONE : FinishSample
892 Вызывает FMemory::Memcpy(OutAudio, InBuffer.GetData(), NumFramesToWrite * sizeof(float))
893 Вызывает FMemory::Memzero(OutAudio + NumFramesToWrite, NumFramesToZero * sizeof(float))
895 Возвращает NumSamplesToCopy
```

<a id="sym-689181"></a>

## Metasound::FMetasoundGenerator::InterleaveGeneratedAudio

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 898 · function

```
void Metasound::FMetasoundGenerator::InterleaveGeneratedAudio()
```

AST с фрагментами · строки 898–969

```
901 Вызывает InterleavedAudioBuffer.Reset()
903 Если (NumSamplesPerExecute > 0)
905   Вызывает InterleavedAudioBuffer.AddUninitialized(NumSamplesPerExecute)
908 Ветка препроцессора — #if ENABLE_METASOUNDGENERATOR_INVALID_SAMPLE_VALUE_LOGGING
909   Вызывает MetasoundGeneratorPrivate::LogInvalidAudioSampleValues(AssetPath, GraphOutputAudio)
912 Если (GraphCatOutput.IsSet())
915   Объявляет — const Audio::FChannelAgnosticType* SourceData = nullptr;
917   Если (GraphCatOutput->bIdentityTranscode)
921     Записывает в SourceData значение GraphCatOutput->GraphOutput.operator->()
923   Иначе
927     Вызывает check(GraphCatOutput->MixerOutput.IsSet())
928     Объявляет — Audio::TStackArrayOfPointers<const float> Src = Audio::MakeMultiMonoPointersFromView(GraphCatOutput->GraphOutput->GetRawMultiMono(), NumFramesPerExecute, GraphCatOutput->GraphOutput->NumChannels());
929     Объявляет — Audio::TStackArrayOfPointers<float> Dst = Audio::MakeMultiMonoPointersFromView(GraphCatOutput->MixerOutput->GetRawMultiMono(), NumFramesPerExecute, GraphCatOutput->MixerOutput->NumChannels());
930     Вызывает GraphCatOutput->Transcoder(Src, Dst, NumFramesPerExecute)
931     Записывает в SourceData значение &GraphCatOutput->MixerOutput.GetValue()
935   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
937     Объявляет — const TArrayView<const float> InputBuffer = SourceData->GetChannel(ChannelIndex);
939     Объявляет — const float* InputPtr = InputBuffer.GetData();
940     Объявляет — float* OutputPtr = &InterleavedAudioBuffer.GetData()[ChannelIndex];
943     Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFramesPerExecute; FrameIndex++)
945       Записывает в *OutputPtr значение InputPtr[FrameIndex]
946       Обновляет OutputPtr операцией += с NumChannels
950 Иначе
953   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
955     Объявляет — const FAudioBuffer& InputBuffer = *GraphOutputAudio[ChannelIndex];
957     Объявляет — const float* InputPtr = InputBuffer.GetData();
958     Объявляет — float* OutputPtr = &InterleavedAudioBuffer.GetData()[ChannelIndex];
961     Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFramesPerExecute; FrameIndex++)
963       Записывает в *OutputPtr значение InputPtr[FrameIndex]
964       Обновляет OutputPtr операцией += с NumChannels
```

<a id="sym-689182"></a>

## Metasound::FMetasoundGenerator::ApplyPendingUpdatesToInputs

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 971 · function

```
void Metasound::FMetasoundGenerator::ApplyPendingUpdatesToInputs()
```

AST · строки 971–1020

```
973 Объявляет — using namespace Frontend;
974 Объявляет — using namespace MetasoundGeneratorPrivate;
976 Объявляет — auto ProcessPack = [&](FMetasoundParameterPackStorage* Pack) { for (auto Walker = Pack->begin(); Walker != Pack->end(); ++Walker) { if (const FParameterPackSetter* ParameterPackSetter = ParameterPackSetters.Find(Walker->Name)) { if (ParameterPackSetter->DataType == Walker->TypeName) { ParameterPackSetter->SetParameterWithPayload(Walker->GetPayload()); } } } };
991 Если (ParameterQueue.IsValid())
993   Объявляет — TOptional<FMetaSoundParameterTransmitter::FParameter> Parameter;
994   Цикл с условием — while ((Parameter = ParameterQueue->Dequeue()))
996     Если (FParameterSetter* Setter = ParameterSetters.Find(Parameter->Name))
998       Вызывает Setter->Assign(OperatorSettings, Parameter->Value, Setter->DataReference)
1004 Если (ParameterPackReceiver.IsValid())
1006   Объявляет — FMetasoundParameterStorageWrapper Pack;
1007   Цикл с условием — while (ParameterPackReceiver->CanPop())
1009     Вызывает ParameterPackReceiver->Pop(Pack)
1010     Вызывает ProcessPack(Pack.Get().Get())
1015 Объявляет — TSharedPtr<FMetasoundParameterPackStorage> QueuedParameterPack;
1016 Цикл с условием — while (ParameterPackQueue.Dequeue(QueuedParameterPack))
1018   Вызывает ProcessPack(QueuedParameterPack.Get())
```

<a id="sym-689183"></a>

## Metasound::FMetasoundGenerator::ApplyPendingUpdatesToInputs::__anon923a60400602

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 977 · function

```
Metasound::FMetasoundGenerator::ApplyPendingUpdatesToInputs::__anon923a60400602(FMetasoundParameterPackStorage* Pack)
```

Лямбда AST · строки 977–988

```
976 Захват лямбды — [&]
978 Цикл — for (auto Walker = Pack->begin(); Walker != Pack->end(); ++Walker)
980   Если (const FParameterPackSetter* ParameterPackSetter = ParameterPackSetters.Find(Walker->Name))
982     Если (ParameterPackSetter->DataType == Walker->TypeName)
984       Вызывает ParameterPackSetter->SetParameterWithPayload(Walker->GetPayload())
```

<a id="sym-689184"></a>

## Metasound::FMetasoundGenerator::HandleRenderTimingEnableDisable

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1022 · function

```
void Metasound::FMetasoundGenerator::HandleRenderTimingEnableDisable()
```

AST · строки 1022–1033

```
1024 Если (bDoRuntimeRenderTiming && !RenderTimer)
1026   Записывает в RenderTimer значение MakeUnique<MetasoundGeneratorPrivate::FRenderTimer>(OperatorSettings, 1. /* AnalysisPeriod */)
1028 Иначе
1028   Если (!bDoRuntimeRenderTiming && RenderTimer)
1030     Записывает в RenderTimer значение nullptr
1031     Записывает в RenderTime значение 0.0
```

<a id="sym-689185"></a>

## Metasound::FMetasoundConstGraphGenerator::FMetasoundConstGraphGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1035 · function

```
Metasound::FMetasoundConstGraphGenerator::FMetasoundConstGraphGenerator(FGeneratorInitParams && InInitParams)
```

AST · строки 1035–1039

```
1036 Инициализирует — : FMetasoundGenerator(InInitParams.OperatorSettings)
1038 Вызывает Init(MoveTemp(InInitParams))
```

<a id="sym-689186"></a>

## Metasound::FMetasoundConstGraphGenerator::FMetasoundConstGraphGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1041 · function

```
Metasound::FMetasoundConstGraphGenerator::FMetasoundConstGraphGenerator(const FOperatorSettings & InOperatorSettings)
```

AST · строки 1041–1044

```
1042 Инициализирует — : FMetasoundGenerator(InOperatorSettings)
1043 Пустое тело функции.
```

<a id="sym-689187"></a>

## Metasound::FMetasoundConstGraphGenerator::Init

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1047 · function

```
void Metasound::FMetasoundConstGraphGenerator::Init(FGeneratorInitParams && InParams)
```

AST · строки 1047–1073

```
1049 Вызывает NumActiveConstGraphs.Increment()
1050 Вызывает CSV_CUSTOM_STAT(Audio_Metasound, NumActiveConstGraphs, NumActiveConstGraphs.GetValue(), ECsvCustomStatOp::Set)
1052 Вызывает InitBase(InParams)
1054 Объявляет — bool bDidUseCachedOperator = false;
1055 Объявляет — const bool bIsOperatorPoolEnabled = ConsoleVariables::bEnableExperimentalAutoCachingForOneShotOperators || ConsoleVariables::bEnableExperimentalAutoCachingForAllOperators;
1058 Если (bIsOperatorPoolEnabled)
1060   Записывает в bUseOperatorPool значение ConsoleVariables::bEnableExperimentalAutoCachingForAllOperators || MetasoundGeneratorPrivate::HasOneShotInterface(InParams.Graph->GetVertexInterface())
1065 Записывает в bDidUseCachedOperator значение TryUseCachedOperator(InParams, true /* bTriggerGenerator */)
1067 Если (!bDidUseCachedOperator)
1069   Записывает в GraphRenderCost значение FGraphRenderCost::MakeGraphRenderCost()
1070   Записывает в InParams.GraphRenderCost значение GraphRenderCost
1071   Вызывает BuildGraph(MoveTemp(InParams))
```

<a id="sym-689188"></a>

## Metasound::FMetasoundConstGraphGenerator::~FMetasoundConstGraphGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1075 · function

```
Metasound::FMetasoundConstGraphGenerator::~FMetasoundConstGraphGenerator()
```

AST · строки 1075–1091

```
1077 Вызывает NumActiveConstGraphs.Decrement()
1078 Вызывает CSV_CUSTOM_STAT(Audio_Metasound, NumActiveConstGraphs, NumActiveConstGraphs.GetValue(), ECsvCustomStatOp::Set)
1080 Если (BuilderTask.IsValid())
1082   Вызывает BuilderTask->EnsureCompletion()
1083   Записывает в BuilderTask значение nullptr
1086 Если (bUseOperatorPool)
1088   Вызывает UpdateGraphIfPending()
1089   Вызывает ReleaseOperatorToCache()
```

<a id="sym-689189"></a>

## Metasound::FMetasoundConstGraphGenerator::TryUseCachedOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1093 · function

```
bool Metasound::FMetasoundConstGraphGenerator::TryUseCachedOperator(FGeneratorInitParams & InInitParams,bool bInTriggerGraph)
```

AST · строки 1093–1139

```
1095 Объявляет — using namespace MetasoundGeneratorPrivate;
1096 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundConstGraphGenerator::TryUseCachedOperator)
1098 Объявляет — FMetasoundGeneratorModule& Module = FModuleManager::GetModuleChecked<FMetasoundGeneratorModule>("MetasoundGenerator");
1099 Объявляет — TSharedPtr<FOperatorPool> OperatorPool = Module.GetOperatorPool();
1100 Если (OperatorPool.IsValid())
1103   Записывает в OperatorPoolID значение FOperatorPoolEntryID{InInitParams.Graph->GetInstanceID(), InInitParams.OperatorSettings}
1104   Объявляет — FOperatorAndInputs GraphOperatorAndInputs = OperatorPool->ClaimOperator(*OperatorPoolID, FOperatorContext::FromInitParams(InInitParams));
1105   Если (GraphOperatorAndInputs.Operator.IsValid())
1107     Вызывает UE_LOGF(LogMetasoundGenerator, VeryVerbose, "Using cached operator %ls for MetaSound %ls", *OperatorPoolID->ToString(), *InInitParams.AssetPath.ToString())
1108     Записывает в bUseOperatorPool значение true
1111     Вызывает GeneratorBuilder::ResetGraphOperatorInputs(OperatorSettings, MoveTemp(InInitParams.DefaultParameters), GraphOperatorAndInputs.Inputs)
1113     Записывает в GraphRenderCost значение GraphOperatorAndInputs.RenderCost
1114     Если (!GraphRenderCost)
1116       Записывает в GraphRenderCost значение FGraphRenderCost::MakeGraphRenderCost()
1119     Записывает в InInitParams.GraphRenderCost значение GraphRenderCost
1122     Если (IOperator::FResetFunction Reset = GraphOperatorAndInputs.Operator->GetResetFunction())
1124       Записывает в EnvironmentPtr значение MakeUnique<FMetasoundEnvironment>(InInitParams.Environment)
1125       Объявляет — IOperator::FResetParams ResetParams {OperatorSettings, *EnvironmentPtr, GraphRenderCost.Get()};
1126       Вызывает Reset(GraphOperatorAndInputs.Operator.Get(), ResetParams)
1130     Объявляет — FMetasoundGeneratorData Data = GeneratorBuilder::BuildGeneratorData(OperatorSettings, InInitParams, MoveTemp(GraphOperatorAndInputs), nullptr);
1132     Вызывает SetGraph(MakeUnique<FMetasoundGeneratorData>(MoveTemp(Data)), bInTriggerGraph)
1134     Возвращает true
1138 Возвращает false
```

<a id="sym-689190"></a>

## Metasound::FMetasoundConstGraphGenerator::ReleaseOperatorToCache

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1141 · function

```
void Metasound::FMetasoundConstGraphGenerator::ReleaseOperatorToCache()
```

AST · строки 1141–1180

```
1143 Объявляет — using namespace MetasoundGeneratorPrivate;
1144 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundConstGraphGenerator::ReleaseOperatorToCache)
1146 Если (OperatorPoolID.IsSet())
1148   Объявляет — FMetasoundGeneratorModule& Module = FModuleManager::GetModuleChecked<FMetasoundGeneratorModule>("MetasoundGenerator");
1149   Объявляет — TSharedPtr<FOperatorPool> OperatorPool = Module.GetOperatorPool();
1150   Объявляет — TUniquePtr<IOperator> GraphOperator = ReleaseGraphOperator();
1151   Объявляет — FInputVertexInterfaceData InputData = ReleaseInputVertexData();
1153   Если (OperatorPool.IsValid() && GraphOperator.IsValid())
1156     Вызывает UE_LOGF(LogMetasoundGenerator, VeryVerbose, "Caching operator %ls", *OperatorPoolID->ToString())
1160     Если (EnvironmentPtr.IsValid())
1162       Если (IOperator::FResetFunction Reset = GraphOperator->GetResetFunction())
1164         Объявляет — IOperator::FResetParams ResetParams {OperatorSettings, *EnvironmentPtr.Get()};
1165         Вызывает Reset(GraphOperator.Get(), ResetParams)
1175     Вызывает ClearGraph()
1177     Вызывает OperatorPool->AddOperator(*OperatorPoolID, MoveTemp(GraphOperator), MoveTemp(InputData), MoveTemp(GraphRenderCost))
```

<a id="sym-689191"></a>

## Metasound::FMetasoundConstGraphGenerator::BuildGraph

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1182 · function

```
void Metasound::FMetasoundConstGraphGenerator::BuildGraph(FGeneratorInitParams && InInitParams)
```

AST · строки 1182–1200

```
1184 Объявляет — const bool bBuildAsync = !InInitParams.bBuildSynchronous && Metasound::ConsoleVariables::bEnableAsyncMetaSoundGeneratorBuilder;
1186 Записывает в BuilderTask значение MakeUnique<FAsyncTask<FAsyncMetaSoundBuilder>>(this, MoveTemp(InInitParams), true /* bTriggerGenerator */)
1188 Если (bBuildAsync)
1191   Вызывает BuilderTask->StartBackgroundTask(GBackgroundPriorityThreadPool)
1193 Иначе
1196   Вызывает BuilderTask->StartSynchronousTask()
1197   Записывает в BuilderTask значение nullptr
1198   Вызывает UpdateGraphIfPending()
```

<a id="sym-689192"></a>

## Metasound::FMetasoundDynamicGraphGenerator::FMetasoundDynamicGraphGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1202 · function

```
Metasound::FMetasoundDynamicGraphGenerator::FMetasoundDynamicGraphGenerator(const FOperatorSettings & InOperatorSettings)
```

AST · строки 1202–1205

```
1203 Инициализирует — : FMetasoundGenerator(InOperatorSettings)
1204 Пустое тело функции.
```

<a id="sym-689193"></a>

## Metasound::FMetasoundDynamicGraphGenerator::~FMetasoundDynamicGraphGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1208 · function

```
Metasound::FMetasoundDynamicGraphGenerator::~FMetasoundDynamicGraphGenerator()
```

AST · строки 1208–1218

```
1210 Вызывает NumActiveDynamicGraphs.Decrement()
1211 Вызывает CSV_CUSTOM_STAT(Audio_Metasound, NumActiveDynamicGraphs, NumActiveDynamicGraphs.GetValue(), ECsvCustomStatOp::Set)
1213 Если (BuilderTask.IsValid())
1215   Вызывает BuilderTask->EnsureCompletion()
1216   Записывает в BuilderTask значение nullptr
```

<a id="sym-689194"></a>

## Metasound::FMetasoundDynamicGraphGenerator::Init

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1220 · function

```
void Metasound::FMetasoundDynamicGraphGenerator::Init(FMetasoundDynamicGraphGeneratorInitParams && InParams)
```

AST · строки 1220–1228

```
1222 Вызывает NumActiveDynamicGraphs.Increment()
1223 Вызывает CSV_CUSTOM_STAT(Audio_Metasound, NumActiveDynamicGraphs, NumActiveDynamicGraphs.GetValue(), ECsvCustomStatOp::Set)
1225 Вызывает InitBase(InParams)
1226 Записывает в AudioOutputNames значение InParams.AudioOutputNames
1227 Вызывает BuildGraph(MoveTemp(InParams))
```

<a id="sym-689195"></a>

## Metasound::FMetasoundDynamicGraphGenerator::BuildGraph

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1230 · function

```
void Metasound::FMetasoundDynamicGraphGenerator::BuildGraph(FMetasoundDynamicGraphGeneratorInitParams && InParams)
```

AST · строки 1230–1248

```
1232 Объявляет — const bool bBuildAsync = !InParams.bBuildSynchronous && Metasound::ConsoleVariables::bEnableAsyncMetaSoundGeneratorBuilder;
1234 Записывает в BuilderTask значение MakeUnique<FAsyncTask<FAsyncDynamicMetaSoundBuilder>>(this, MoveTemp(InParams), true /* bTriggerGenerator */)
1236 Если (bBuildAsync)
1239   Вызывает BuilderTask->StartBackgroundTask(GBackgroundPriorityThreadPool)
1241 Иначе
1244   Вызывает BuilderTask->StartSynchronousTask()
1245   Записывает в BuilderTask значение nullptr
1246   Вызывает UpdateGraphIfPending()
```

<a id="sym-689196"></a>

## Metasound::FMetasoundDynamicGraphGenerator::OnInputAdded

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1250 · function

```
void Metasound::FMetasoundDynamicGraphGenerator::OnInputAdded(const FVertexName & InVertexName,const FInputVertexInterfaceData & InGraphInputs)
```

AST с фрагментами · строки 1250–1260

```
1253 Записывает в VertexInterfaceData.GetInputs() значение InGraphInputs
1254 Вызывает GeneratorBuilder::AddParameterSetterIfWritable(InVertexName, VertexInterfaceData.GetInputs(), ParameterSetters, ParameterPackSetters)
1256 Вызывает VertexInterfaceChangesSinceLastBroadcast.Add({ InVertexName, EMetasoundFrontendClassType::Input, EVertexInterfaceChangeType::Added })
1257 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bVertexInterfaceHasChanged.store(true);
1259 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-689197"></a>

## Metasound::FMetasoundDynamicGraphGenerator::OnInputRemoved

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1262 · function

```
void Metasound::FMetasoundDynamicGraphGenerator::OnInputRemoved(const FVertexName & InVertexName,const FInputVertexInterfaceData & InGraphInputs)
```

AST с фрагментами · строки 1262–1271

```
1264 Записывает в VertexInterfaceData.GetInputs() значение InGraphInputs
1265 Вызывает ParameterSetters.Remove(InVertexName)
1266 Вызывает ParameterPackSetters.Remove(InVertexName)
1267 Вызывает VertexInterfaceChangesSinceLastBroadcast.Add({ InVertexName, EMetasoundFrontendClassType::Input, EVertexInterfaceChangeType::Removed })
1268 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bVertexInterfaceHasChanged.store(true);
1270 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-689198"></a>

## Metasound::FMetasoundDynamicGraphGenerator::OnOutputAdded

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1273 · function

```
void Metasound::FMetasoundDynamicGraphGenerator::OnOutputAdded(const FVertexName & InVertexName,const FOutputVertexInterfaceData & InGraphOutputs)
```

AST с фрагментами · строки 1273–1287

```
1275 Вызывает MetasoundGeneratorPrivate::LogErrorIfIsAudioVertex(InVertexName, TEXT("The MetaSound Generator cannot dynamically add audio outputs"))
1276 Записывает в VertexInterfaceData.GetOutputs() значение InGraphOutputs
1278 Если (Frontend::SourceOneShotInterface::Outputs::OnFinished == InVertexName)
1280   Записывает в OnFinishedTriggerRef значение InGraphOutputs.GetDataReadReference<FTrigger>(InVertexName)
1283 Вызывает VertexInterfaceChangesSinceLastBroadcast.Add({ InVertexName, EMetasoundFrontendClassType::Output, EVertexInterfaceChangeType::Added })
1284 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bVertexInterfaceHasChanged.store(true);
1286 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-689199"></a>

## Metasound::FMetasoundDynamicGraphGenerator::OnOutputUpdated

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1289 · function

```
void Metasound::FMetasoundDynamicGraphGenerator::OnOutputUpdated(const FVertexName & InVertexName,const FOutputVertexInterfaceData & InGraphOutputs)
```

AST с фрагментами · строки 1289–1320

```
1291 Записывает в VertexInterfaceData.GetOutputs() значение InGraphOutputs
1294 Объявляет — int32 AudioOutputIndex = AudioOutputNames.IndexOfByKey(InVertexName);
1295 Если (INDEX_NONE != AudioOutputIndex)
1301   Если (GraphCatOutput.IsSet())
1303     Записывает в GraphCatOutput->GraphOutput значение InGraphOutputs.GetDataReadReference<FChannelAgnosticType>(InVertexName)
1305   Иначе
1307     Записывает в GraphOutputAudio[AudioOutputIndex] значение InGraphOutputs.GetDataReadReference<FAudioBuffer>(InVertexName)
1311 Иначе
1311   Если (Frontend::SourceOneShotInterface::Outputs::OnFinished == InVertexName)
1313     Записывает в OnFinishedTriggerRef значение InGraphOutputs.GetDataReadReference<FTrigger>(InVertexName)
1316 Вызывает VertexInterfaceChangesSinceLastBroadcast.Add({ InVertexName, EMetasoundFrontendClassType::Output, EVertexInterfaceChangeType::Updated })
1317 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bVertexInterfaceHasChanged.store(true);
1319 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-689200"></a>

## Metasound::FMetasoundDynamicGraphGenerator::OnOutputRemoved

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1322 · function

```
void Metasound::FMetasoundDynamicGraphGenerator::OnOutputRemoved(const FVertexName & InVertexName,const FOutputVertexInterfaceData & InGraphOutputs)
```

AST с фрагментами · строки 1322–1331

```
1324 Вызывает MetasoundGeneratorPrivate::LogErrorIfIsAudioVertex(InVertexName, TEXT("The MetaSound Generator cannot dynamically remove audio outputs"))
1326 Записывает в VertexInterfaceData.GetOutputs() значение InGraphOutputs
1327 Вызывает VertexInterfaceChangesSinceLastBroadcast.Add({ InVertexName, EMetasoundFrontendClassType::Output, EVertexInterfaceChangeType::Removed })
1328 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bVertexInterfaceHasChanged.store(true);
1330 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-689201"></a>

## Metasound::FMetasoundDynamicGraphGenerator::ReleaseGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGenerator.cpp, строка 1333 · function

```
TUniquePtr<IOperator> Metasound::FMetasoundDynamicGraphGenerator::ReleaseGraphOperator()
```

AST · строки 1333–1342

```
1335 Вызывает FMetasoundGenerator::ReleaseGraphOperator()
1341 Возвращает nullptr
```

<a id="sym-689202"></a>

## Metasound::LLM_DEFINE_TAG

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 26 · prototype

```
Metasound::LLM_DEFINE_TAG(Audio_MetaSound_Generator_Build)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-689203"></a>

## Metasound::FAsyncMetaSoundBuilderBase::FAsyncMetaSoundBuilderBase

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 28 · function

```
Metasound::FAsyncMetaSoundBuilderBase::FAsyncMetaSoundBuilderBase(FMetasoundGenerator * InGenerator,bool bInTriggerGenerator)
```

AST · строки 28–32

```
29 Инициализирует — : Generator(InGenerator) , bTriggerGenerator(bInTriggerGenerator)
31 Пустое тело функции.
```

<a id="sym-689204"></a>

## Metasound::FAsyncMetaSoundBuilderBase::SetGraphOnGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 34 · function

```
void Metasound::FAsyncMetaSoundBuilderBase::SetGraphOnGenerator(FOperatorAndInputs && InOpAndInputs,FBuildResults && InBuildResults)
```

AST · строки 34–63

```
36 Объявляет — using namespace Audio;
37 Объявляет — using namespace Frontend;
38 Объявляет — using namespace MetasoundGeneratorPrivate;
40 Объявляет — const FGeneratorInitParams& InitParams = GetGeneratorParams();
42 Если (InOpAndInputs.Operator.IsValid())
45   Объявляет — TUniquePtr<FGraphAnalyzer> GraphAnalyzer;
46   Если (InitParams.BuilderSettings.bPopulateInternalDataReferences)
48     Записывает в GraphAnalyzer значение GeneratorBuilder::BuildGraphAnalyzer(MoveTemp(InBuildResults.InternalDataReferences), InitParams.Environment, Generator->OperatorSettings)
52   Объявляет — FMetasoundGeneratorData GeneratorData = GeneratorBuilder::BuildGeneratorData(Generator->OperatorSettings, InitParams, MoveTemp(InOpAndInputs), MoveTemp(GraphAnalyzer));
54   Вызывает Generator->SetPendingGraph(MoveTemp(GeneratorData), bTriggerGenerator)
56 Иначе
58   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to build Metasound operator from graph in MetasoundSource [%ls]", *InitParams.AssetPath.ToString())
61   Вызывает Generator->SetPendingGraphBuildFailed()
```

<a id="sym-689205"></a>

## Metasound::FAsyncMetaSoundBuilder::FAsyncMetaSoundBuilder

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 65 · function

```
Metasound::FAsyncMetaSoundBuilder::FAsyncMetaSoundBuilder(FMetasoundConstGraphGenerator * InGenerator,FGeneratorInitParams && InInitParams,bool bInTriggerGenerator)
```

AST · строки 65–69

```
66 Инициализирует — : FAsyncMetaSoundBuilderBase(InGenerator, bInTriggerGenerator) , InitParams(MoveTemp(InInitParams))
68 Пустое тело функции.
```

<a id="sym-689206"></a>

## Metasound::FAsyncMetaSoundBuilder::DoWork

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 71 · function

```
void Metasound::FAsyncMetaSoundBuilder::DoWork()
```

AST · строки 71–87

```
73 Объявляет — using namespace Audio;
74 Объявляет — using namespace Frontend;
75 Объявляет — using namespace MetasoundGeneratorPrivate;
77 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("AsyncMetaSoundBuilder::DoWork %s"), *InitParams.AssetPath.GetAssetName().ToString()))
80 Объявляет — FBuildResults BuildResults;
81 Объявляет — FOperatorAndInputs GraphOperatorAndInputs = GeneratorBuilder::BuildGraphOperator(Generator->OperatorSettings, InitParams, BuildResults);
82 Вызывает GeneratorBuilder::LogBuildErrors(InitParams.AssetPath, BuildResults)
84 Вызывает SetGraphOnGenerator(MoveTemp(GraphOperatorAndInputs), MoveTemp(BuildResults))
86 Вызывает FGeneratorInitParams::Reset(InitParams)
```

<a id="sym-689207"></a>

## Metasound::FAsyncMetaSoundBuilder::GetGeneratorParams

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 89 · function

```
const FGeneratorInitParams & Metasound::FAsyncMetaSoundBuilder::GetGeneratorParams() const
```

Границы Ctags · строки 89–92

```
91 Возвращает InitParams
```

<a id="sym-689208"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::FAsyncDynamicMetaSoundBuilder

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 94 · function

```
Metasound::FAsyncDynamicMetaSoundBuilder::FAsyncDynamicMetaSoundBuilder(FMetasoundDynamicGraphGenerator * InGenerator,FMetasoundDynamicGraphGeneratorInitParams && InInitParams,bool bInTriggerGenerator)
```

AST · строки 94–99

```
95 Инициализирует — : FAsyncMetaSoundBuilderBase(InGenerator, bInTriggerGenerator) , DynamicGenerator(InGenerator) , InitParams(MoveTemp(InInitParams))
98 Пустое тело функции.
```

<a id="sym-689209"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::DoWork

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 101 · function

```
void Metasound::FAsyncDynamicMetaSoundBuilder::DoWork()
```

AST · строки 101–133

```
103 Объявляет — using namespace Audio;
104 Объявляет — using namespace Frontend;
105 Объявляет — using namespace MetasoundGeneratorPrivate;
106 Объявляет — using namespace DynamicGraph;
108 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("AsyncMetaSoundBuilder::DoWork %s"), *InitParams.AssetPath.GetAssetName().ToString()))
110 Объявляет — FDynamicOperatorUpdateCallbacks UpdateCallbacks;
119 Записывает в UpdateCallbacks.OnInputAdded значение [DynamicGenerator = DynamicGenerator](const FVertexName& InVertexName, const FInputVertexInterfaceData& InData) { DynamicGenerator->OnInputAdded(InVertexName, InData); }
120 Записывает в UpdateCallbacks.OnInputRemoved значение [DynamicGenerator = DynamicGenerator](const FVertexName& InVertexName, const FInputVertexInterfaceData& InData) { DynamicGenerator->OnInputRemoved(InVertexName, InData); }
121 Записывает в UpdateCallbacks.OnOutputAdded значение [DynamicGenerator = DynamicGenerator](const FVertexName& InVertexName, const FOutputVertexInterfaceData& InData) { DynamicGenerator->OnOutputAdded(InVertexName, InData); }
122 Записывает в UpdateCallbacks.OnOutputUpdated значение [DynamicGenerator = DynamicGenerator](const FVertexName& InVertexName, const FOutputVertexInterfaceData& InData) { DynamicGenerator->OnOutputUpdated(InVertexName, InData); }
123 Записывает в UpdateCallbacks.OnOutputRemoved значение [DynamicGenerator = DynamicGenerator](const FVertexName& InVertexName, const FOutputVertexInterfaceData& InData) { DynamicGenerator->OnOutputRemoved(InVertexName, InData); }
126 Объявляет — FBuildResults BuildResults;
127 Объявляет — FOperatorAndInputs GraphOperatorAndInputs = GeneratorBuilder::BuildDynamicGraphOperator(Generator->OperatorSettings, InitParams, UpdateCallbacks, BuildResults);
128 Вызывает GeneratorBuilder::LogBuildErrors(InitParams.AssetPath, BuildResults)
130 Вызывает SetGraphOnGenerator(MoveTemp(GraphOperatorAndInputs), MoveTemp(BuildResults))
132 Вызывает FMetasoundDynamicGraphGeneratorInitParams::Reset(InitParams)
```

<a id="sym-689210"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::DoWork::__anon265424e70102

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 119 · function

```
Metasound::FAsyncDynamicMetaSoundBuilder::DoWork::__anon265424e70102(const FVertexName& InVertexName, const FInputVertexInterfaceData& InData)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [DynamicGenerator = DynamicGenerator]
119 Вызывает DynamicGenerator->OnInputAdded(InVertexName, InData)
```

<a id="sym-689211"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::DoWork::__anon265424e70202

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 120 · function

```
Metasound::FAsyncDynamicMetaSoundBuilder::DoWork::__anon265424e70202(const FVertexName& InVertexName, const FInputVertexInterfaceData& InData)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [DynamicGenerator = DynamicGenerator]
120 Вызывает DynamicGenerator->OnInputRemoved(InVertexName, InData)
```

<a id="sym-689212"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::DoWork::__anon265424e70302

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 121 · function

```
Metasound::FAsyncDynamicMetaSoundBuilder::DoWork::__anon265424e70302(const FVertexName& InVertexName, const FOutputVertexInterfaceData& InData)
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [DynamicGenerator = DynamicGenerator]
121 Вызывает DynamicGenerator->OnOutputAdded(InVertexName, InData)
```

<a id="sym-689213"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::DoWork::__anon265424e70402

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 122 · function

```
Metasound::FAsyncDynamicMetaSoundBuilder::DoWork::__anon265424e70402(const FVertexName& InVertexName, const FOutputVertexInterfaceData& InData)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [DynamicGenerator = DynamicGenerator]
122 Вызывает DynamicGenerator->OnOutputUpdated(InVertexName, InData)
```

<a id="sym-689214"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::DoWork::__anon265424e70502

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 123 · function

```
Metasound::FAsyncDynamicMetaSoundBuilder::DoWork::__anon265424e70502(const FVertexName& InVertexName, const FOutputVertexInterfaceData& InData)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [DynamicGenerator = DynamicGenerator]
123 Вызывает DynamicGenerator->OnOutputRemoved(InVertexName, InData)
```

<a id="sym-689215"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::GetGeneratorParams

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 135 · function

```
const FGeneratorInitParams & Metasound::FAsyncDynamicMetaSoundBuilder::GetGeneratorParams() const
```

Границы Ctags · строки 135–138

```
137 Возвращает InitParams
```

<a id="sym-689216"></a>

## Metasound::GeneratorBuilder::FindOutputChannelAgnostic

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 142 · function

```
TOptional<FChannelAgnosticTypeReadRef> Metasound::GeneratorBuilder::FindOutputChannelAgnostic(const TArray<FVertexName> & InAudioVertexNames,const FVertexInterfaceData & InVertexData,const FOperatorSettings & InOperatorSettings,const FTopLevelAssetPath & InAssetPath)
```

AST · строки 142–160

```
144 Объявляет — const FOutputVertexInterfaceData& OutputVertexData = InVertexData.GetOutputs();
146 Перебор — for (const FVertexName& AudioOutputName : InAudioVertexNames)
148   Если (OutputVertexData.IsVertexBound(AudioOutputName))
150     Если (const FAnyDataReference* Ref = OutputVertexData.FindDataReference(AudioOutputName))
152       Если (IsCastable(Ref->GetDataTypeName(), GetMetasoundDataTypeName<FChannelAgnosticType>()))
154         Возвращает Ref->GetDataReadReference<FChannelAgnosticType>()
159 Возвращает {}
```

<a id="sym-689217"></a>

## Metasound::GeneratorBuilder::FindOutputAudioBuffers

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 162 · function

```
TArray<FAudioBufferReadRef> Metasound::GeneratorBuilder::FindOutputAudioBuffers(const TArray<FVertexName> & InAudioVertexNames,const FVertexInterfaceData & InVertexData,const FOperatorSettings & InOperatorSettings,const FTopLevelAssetPath & InAssetPath)
```

AST · строки 162–181

```
164 Объявляет — TArray<FAudioBufferReadRef> OutputBuffers;
166 Объявляет — const FOutputVertexInterfaceData& OutputVertexData = InVertexData.GetOutputs();
169 Перебор — for (const FVertexName& AudioOutputName : InAudioVertexNames)
171   Если (const FAnyDataReference* Ref = OutputVertexData.FindDataReference(AudioOutputName))
173     Если (Ref->GetDataTypeName() == Metasound::GetMetasoundDataTypeName<FAudioBuffer>())
175       Вызывает OutputBuffers.Add(OutputVertexData.GetOrConstructDataReadReference<FAudioBuffer>(AudioOutputName, InOperatorSettings))
180 Возвращает OutputBuffers
```

<a id="sym-689218"></a>

## Metasound::GeneratorBuilder::LogBuildErrors

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 183 · function

```
void Metasound::GeneratorBuilder::LogBuildErrors(const FTopLevelAssetPath & InAssetPath,const FBuildResults & InBuildResults)
```

AST · строки 183–193

```
186 Перебор — for (const IOperatorBuilder::FBuildErrorPtr& Error : InBuildResults.Errors)
188   Если (Error.IsValid())
190     Вызывает UE_LOGF(LogMetaSound, Warning, "MetasoundSource [%ls] build error [%ls] \"%ls\"", *InAssetPath.ToString(), *(Error->GetErrorType().ToString()), *(Error->GetErrorDescription().ToString()))
```

<a id="sym-689219"></a>

## Metasound::GeneratorBuilder::BuildGraphAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 195 · function

```
TUniquePtr<Frontend::FGraphAnalyzer> Metasound::GeneratorBuilder::BuildGraphAnalyzer(TMap<FGuid,FDataReferenceCollection> && InInternalDataReferences,const FMetasoundEnvironment & InEnvironment,const FOperatorSettings & InOperatorSettings)
```

AST · строки 195–202

```
197 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(GeneratorBuilder::BuildGraphAnalyzer)
198 Объявляет — using namespace Frontend;
200 Объявляет — const uint64 InstanceID = InEnvironment.GetValue<uint64>(CoreInterface::Environment::InstanceID);
201 Возвращает MakeUnique<FGraphAnalyzer>(InOperatorSettings, InstanceID, MoveTemp(InInternalDataReferences))
```

<a id="sym-689220"></a>

## Metasound::GeneratorBuilder::BuildGraphOperatorInputs

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 204 · function

```
FInputVertexInterfaceData Metasound::GeneratorBuilder::BuildGraphOperatorInputs(const FOperatorSettings & InOperatorSettings,FGeneratorInitParams & InInitParams)
```

AST · строки 204–280

```
206 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(GeneratorBuilder::BuildGraphOperatorInputs)
208 Объявляет — using namespace Frontend;
211 Объявляет — auto VertexAccessTypeToDataReferenceAccessType = [](EVertexAccessType InVertexAccessType) -> EDataReferenceAccessType { switch(InVertexAccessType) { case EVertexAccessType::Value: return EDataReferenceAccessType::Value; case EVertexAccessType::Reference: default: return EDataReferenceAccessType::Write; } };
224 Если (!InInitParams.Graph)
226   Вызывает UE_LOGF(LogMetaSound, Error, "Unable to build graph operator inputs for null graph in MetaSoundSource [%ls]", *InInitParams.AssetPath.ToString())
227   Возвращает FInputVertexInterfaceData()
230 Объявляет — const FInputVertexInterface& InputInterface = InInitParams.Graph->GetVertexInterface().GetInputInterface();
231 Объявляет — FInputVertexInterfaceData InputData(InputInterface);
234 Объявляет — IDataTypeRegistry& DataRegistry = IDataTypeRegistry::Get();
235 Перебор — for (FAudioParameter& Parameter : InInitParams.DefaultParameters)
237   Объявляет — const FName ParamName = Parameter.ParamName;
238   Если (const FInputDataVertex* InputVertex = InputInterface.Find(ParamName))
240     Объявляет — FLiteral Literal = Frontend::ConvertParameterToLiteral(MoveTemp(Parameter));
242     Объявляет — TOptional<FAnyDataReference> DataReference = DataRegistry.CreateDataReference(InputVertex->DataTypeName, VertexAccessTypeToDataReferenceAccessType(InputVertex->AccessType), Literal, InOperatorSettings);
244     Если (DataReference)
246       Вызывает InputData.BindVertex(ParamName, *DataReference)
248     Иначе
248       Если (MetaSoundParameterEnableWarningOnIgnoredParameterCVar)
250         Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to create initial input data reference from parameter %ls of type %ls on graph in MetaSoundSource [%ls]", *ParamName.ToString(), *InputVertex->DataTypeName.ToString(), *InInitParams.AssetPath.ToString())
253   Иначе
253     Если (MetaSoundParameterEnableWarningOnIgnoredParameterCVar)
255       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to set initial input parameter %ls on graph in MetaSoundSource [%ls]", *ParamName.ToString(), *InInitParams.AssetPath.ToString())
260 Перебор — for (const VertexDataPrivate::FInputBinding& Binding : InputData)
263   Если (!Binding.IsBound())
265     Объявляет — const FInputDataVertex& InputVertex = Binding.GetVertex();
266     Объявляет — EDataReferenceAccessType AccessType = VertexAccessTypeToDataReferenceAccessType(InputVertex.AccessType);
267     Объявляет — TOptional<FAnyDataReference> DataReference = DataRegistry.CreateDataReference(InputVertex.DataTypeName, VertexAccessTypeToDataReferenceAccessType(InputVertex.AccessType), InputVertex.GetDefaultLiteral(), InOperatorSettings);
269     Если (DataReference)
271       Вызывает InputData.BindVertex(InputVertex.VertexName, *DataReference)
277 Вызывает InInitParams.DefaultParameters.Reset()
279 Возвращает MoveTemp(InputData)
```

<a id="sym-689221"></a>

## Metasound::GeneratorBuilder::BuildGraphOperatorInputs::__anon265424e70602

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 212 · function

```
EDataReferenceAccessType Metasound::GeneratorBuilder::BuildGraphOperatorInputs::__anon265424e70602(EVertexAccessType InVertexAccessType)
```

Лямбда AST · строки 212–222

```
211 Захват лямбды — []
213 Выбор ветви — switch(InVertexAccessType)
215   Ветка EVertexAccessType::Value
216     Возвращает EDataReferenceAccessType::Value
218   Ветка EVertexAccessType::Reference
219   Ветка default
220     Возвращает EDataReferenceAccessType::Write
```

<a id="sym-689222"></a>

## Metasound::GeneratorBuilder::BuildGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 282 · function

```
FOperatorAndInputs Metasound::GeneratorBuilder::BuildGraphOperator(const FOperatorSettings & InOperatorSettings,FGeneratorInitParams & InInitParams,FBuildResults & OutBuildResults)
```

AST · строки 282–308

```
284 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(GeneratorBuilder::BuildGraphOperator)
287 Объявляет — FOperatorAndInputs OpAndInputs;
288 Записывает в OpAndInputs.Inputs значение BuildGraphOperatorInputs(InOperatorSettings, InInitParams)
290 Если (!InInitParams.Graph)
292   Вызывает UE_LOGF(LogMetaSound, Error, "Unable to build graph operator for null graph in MetaSoundSource [%ls]", *InInitParams.AssetPath.ToString())
293   Возвращает OpAndInputs
296 Объявляет — FBuildGraphOperatorParams BuildParams { *InInitParams.Graph, InOperatorSettings, OpAndInputs.Inputs, InInitParams.Environment, InInitParams.GraphRenderCost.Get()};
297 Объявляет — FOperatorBuilder Builder(InInitParams.BuilderSettings);
299 Вызывает LLM_SCOPE_BYTAG(Audio_MetaSound_Generator_Build)
302 Операция — METASOUND_DEBUG_DECLARE_SCOPE
303 Вызывает METASOUND_DEBUG_SET_ACTIVE_ASSET_SCOPE(InInitParams.AssetPath.GetAssetName(), InInitParams.ClassName, InInitParams.AssetPath.GetPackageName())
305 Записывает в OpAndInputs.Operator значение Builder.BuildGraphOperator(BuildParams, OutBuildResults)
306 Записывает в OpAndInputs.RenderCost значение InInitParams.GraphRenderCost
307 Возвращает OpAndInputs
```

<a id="sym-689223"></a>

## Metasound::GeneratorBuilder::BuildDynamicGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 310 · function

```
FOperatorAndInputs Metasound::GeneratorBuilder::BuildDynamicGraphOperator(const FOperatorSettings & InOperatorSettings,FMetasoundDynamicGraphGeneratorInitParams & InInitParams,const DynamicGraph::FDynamicOperatorUpdateCallbacks & InCallbacks,FBuildResults & OutBuildResults)
```

AST · строки 310–335

```
312 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(GeneratorBuilder::BuildDynamicGraphOperator)
314 Объявляет — FOperatorAndInputs OpAndInputs;
315 Записывает в OpAndInputs.Inputs значение BuildGraphOperatorInputs(InOperatorSettings, InInitParams)
318 Объявляет — FBuildDynamicGraphOperatorParams BuildParams { { *InInitParams.Graph, InOperatorSettings, OpAndInputs.Inputs, InInitParams.Environment, InInitParams.GraphRenderCost.Get() }, MoveTemp(InInitParams.TransformQueue), InCallbacks };
330 Объявляет — FOperatorBuilder Builder(InInitParams.BuilderSettings);
332 Записывает в OpAndInputs.Operator значение Builder.BuildDynamicGraphOperator(BuildParams, OutBuildResults)
334 Возвращает OpAndInputs
```

<a id="sym-689224"></a>

## Metasound::GeneratorBuilder::BuildGeneratorData

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 337 · function

```
MetasoundGeneratorPrivate::FMetasoundGeneratorData Metasound::GeneratorBuilder::BuildGeneratorData(const FOperatorSettings & InOperatorSettings,const FGeneratorInitParams & InInitParams,FOperatorAndInputs && InGraphOperatorAndInputs,TUniquePtr<Frontend::FGraphAnalyzer> InAnalyzer)
```

AST с фрагментами · строки 337–390

```
339 Объявляет — using namespace Audio;
340 Объявляет — using namespace Frontend;
341 Объявляет — using namespace MetasoundGeneratorPrivate;
343 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(GeneratorBuilder::BuildGeneratorData)
345 Вызывает checkf(InGraphOperatorAndInputs.Operator.IsValid(), TEXT("Graph operator must be a valid object"))
348 Объявляет — FVertexInterfaceData VertexData(InInitParams.Graph->GetVertexInterface());
349 Вызывает InGraphOperatorAndInputs.Operator->BindInputs(VertexData.GetInputs())
350 Вызывает InGraphOperatorAndInputs.Operator->BindOutputs(VertexData.GetOutputs())
353 Записывает в VertexData.GetInputs() значение InGraphOperatorAndInputs.Inputs
356 Объявляет — FTriggerWriteRef PlayTrigger = VertexData.GetInputs().GetOrCreateDefaultDataWriteReference<FTrigger>(SourceInterface::Inputs::OnPlay, InOperatorSettings);
359 Объявляет — TArray<FAudioBufferReadRef> OutputAudioBuffers = FindOutputAudioBuffers(InInitParams.AudioOutputNames, VertexData, InOperatorSettings, InInitParams.AssetPath);
360 Объявляет — TOptional<FChannelAgnosticTypeReadRef> OutputCat = FindOutputChannelAgnostic(InInitParams.AudioOutputNames, VertexData, InOperatorSettings, InInitParams.AssetPath);
362 Объявляет — FTriggerReadRef FinishTrigger = TDataReadReferenceFactory<FTrigger>::CreateExplicitArgs(InOperatorSettings, false);
364 Если (const FAnyDataReference* FinishTriggerRef = VertexData.GetOutputs().FindDataReference(SourceOneShotInterface::Outputs::OnFinished))
367   Записывает в FinishTrigger значение FinishTriggerRef->GetDataReadReference<FTrigger>()
372 Объявляет — FParameterSetterSortedMap ParameterSetters;
373 Объявляет — TMap<FName, FParameterPackSetter> ParameterPackSetters;
374 Вызывает InitializeParameterSetters(VertexData.GetInputs(), ParameterSetters, ParameterPackSetters)
377 Возвращает FMetasoundGeneratorData { InOperatorSettings, MoveTemp(InGraphOperatorAndInputs.Operator), MoveTemp(VertexData), MoveTemp(ParameterSetters), MoveTemp(ParameterPackSetters), MoveTemp(InAnalyzer), MoveTemp(OutputAudioBuffers), MoveTemp(PlayTrigger), MoveTemp(FinishTrigger), MoveTemp(OutputCat) }
```

<a id="sym-689225"></a>

## Metasound::GeneratorBuilder::ResetGraphOperatorInputs

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 392 · function

```
void Metasound::GeneratorBuilder::ResetGraphOperatorInputs(const FOperatorSettings & InOperatorSettings,TArray<FAudioParameter> InParameterOverrides,FInputVertexInterfaceData & InOutInterface)
```

AST · строки 392–425

```
394 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(GeneratorBuilder::ResetGraphOperatorInputs)
396 Объявляет — Frontend::IDataTypeRegistry& DataTypeRegistry = Frontend::IDataTypeRegistry::Get();
398 Перебор — for (VertexDataPrivate::FInputBinding& Binding : InOutInterface)
400   Если (const FAnyDataReference* Ref = Binding.GetDataReference())
402     Если (EDataReferenceAccessType::Write == Ref->GetAccessType())
404       Объявляет — Frontend::FLiteralAssignmentFunction LiteralSetter = DataTypeRegistry.GetLiteralAssignmentFunction(Ref->GetDataTypeName());
405       Если (LiteralSetter)
407         Объявляет — auto IsParameterNameEqualToVertexName = [&Name=Binding.GetVertex().VertexName](const FAudioParameter& InParam) -> bool { return Name == InParam.ParamName; };
412         Если (FAudioParameter* Parameter = InParameterOverrides.FindByPredicate(IsParameterNameEqualToVertexName))
414           Объявляет — FLiteral Literal = Frontend::ConvertParameterToLiteral(MoveTemp(*Parameter));
415           Вызывает LiteralSetter(InOperatorSettings, Literal, *Ref)
417         Иначе
419           Вызывает LiteralSetter(InOperatorSettings, Binding.GetVertex().GetDefaultLiteral(), *Ref)
```

<a id="sym-689226"></a>

## Metasound::GeneratorBuilder::ResetGraphOperatorInputs::__anon265424e70702

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 408 · function

```
bool Metasound::GeneratorBuilder::ResetGraphOperatorInputs::__anon265424e70702(const FAudioParameter& InParam)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [&Name=Binding.GetVertex().VertexName]
409 Возвращает Name == InParam.ParamName
```

<a id="sym-689227"></a>

## Metasound::GeneratorBuilder::InitializeParameterSetters

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 427 · function

```
void Metasound::GeneratorBuilder::InitializeParameterSetters(FInputVertexInterfaceData & InputData,MetasoundGeneratorPrivate::FParameterSetterSortedMap & OutParamSetters,TMap<FName,MetasoundGeneratorPrivate::FParameterPackSetter> & OutParamPackSetters)
```

AST · строки 427–447

```
429 Объявляет — using namespace Frontend;
433 Объявляет — const IDataTypeRegistry& DataTypeRegistry = IDataTypeRegistry::Get();
435 Перебор — for (const VertexDataPrivate::FInputBinding& Binding : InputData)
438   Если (EDataReferenceAccessType::Write == Binding.GetAccessType())
440     Если (const FAnyDataReference* DataRef = Binding.GetDataReference())
442       Объявляет — const FInputDataVertex& InputVertex = Binding.GetVertex();
443       Вызывает AddParameterSetter(DataTypeRegistry, InputVertex, *DataRef, OutParamSetters, OutParamPackSetters)
```

<a id="sym-689228"></a>

## Metasound::GeneratorBuilder::AddParameterSetterIfWritable

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 449 · function

```
void Metasound::GeneratorBuilder::AddParameterSetterIfWritable(const FVertexName & InVertexName,FInputVertexInterfaceData & InputData,MetasoundGeneratorPrivate::FParameterSetterSortedMap & OutParamSetters,TMap<FName,MetasoundGeneratorPrivate::FParameterPackSetter> & OutParamPackSetters)
```

AST · строки 449–466

```
451 Объявляет — using namespace Frontend;
455 Объявляет — const IDataTypeRegistry& DataTypeRegistry = IDataTypeRegistry::Get();
457 Если (const FAnyDataReference* DataRef = InputData.FindDataReference(InVertexName))
460   Если (EDataReferenceAccessType::Write == DataRef->GetAccessType())
462     Объявляет — const FInputDataVertex& InputVertex = InputData.GetVertex(InVertexName);
463     Вызывает AddParameterSetter(DataTypeRegistry, InputVertex, *DataRef, OutParamSetters, OutParamPackSetters)
```

<a id="sym-689229"></a>

## Metasound::GeneratorBuilder::AddParameterSetter

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.cpp, строка 468 · function

```
void Metasound::GeneratorBuilder::AddParameterSetter(const Frontend::IDataTypeRegistry & InDataTypeRegistry,const FInputDataVertex & InVertex,const FAnyDataReference & InDataRef,MetasoundGeneratorPrivate::FParameterSetterSortedMap & OutParamSetters,TMap<FName,MetasoundGeneratorPrivate::FParameterPackSetter> & OutParamPackSetters)
```

AST · строки 468–486

```
470 Объявляет — using namespace MetasoundGeneratorPrivate;
472 Вызывает checkf(EDataReferenceAccessType::Write == InDataRef.GetAccessType(), TEXT("Only writable inputs can have parameter setters."))
474 Объявляет — const Frontend::IParameterAssignmentFunction& PackSetter = InDataTypeRegistry.GetRawAssignmentFunction(InVertex.DataTypeName);
475 Если (PackSetter)
477   Объявляет — FParameterPackSetter ParameterPackSetter(InVertex.DataTypeName, InDataRef.GetRaw(), PackSetter);
478   Вызывает OutParamPackSetters.Add(InVertex.VertexName, ParameterPackSetter)
481 Объявляет — Frontend::FLiteralAssignmentFunction LiteralSetter = InDataTypeRegistry.GetLiteralAssignmentFunction(InVertex.DataTypeName);
482 Если (LiteralSetter)
484   Вызывает OutParamSetters.Add(InVertex.VertexName, FParameterSetter{LiteralSetter, InDataRef})
```

<a id="sym-689230"></a>

## Metasound::FAsyncMetaSoundBuilderBase::FAsyncMetaSoundBuilderBase

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 39 · prototype

```
Metasound::FAsyncMetaSoundBuilderBase::FAsyncMetaSoundBuilderBase(FMetasoundGenerator * InGenerator,bool bInTriggerGenerator)
```

[Разбор связанной реализации](symbols-0690.md#sym-689203)

<a id="sym-689231"></a>

## Metasound::FAsyncMetaSoundBuilderBase::~FAsyncMetaSoundBuilderBase

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 41 · prototype

```
Metasound::FAsyncMetaSoundBuilderBase::~FAsyncMetaSoundBuilderBase()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-689232"></a>

## Metasound::FAsyncMetaSoundBuilderBase::GetStatId

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 43 · function

```
TStatId Metasound::FAsyncMetaSoundBuilderBase::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncMetaSoundBuilder, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncMetaSoundBuilder, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-689233"></a>

## Metasound::FAsyncMetaSoundBuilderBase::SetGraphOnGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 52 · prototype

```
void Metasound::FAsyncMetaSoundBuilderBase::SetGraphOnGenerator(FOperatorAndInputs && InOpAndInputs,FBuildResults && InBuildResults)
```

[Разбор связанной реализации](symbols-0690.md#sym-689204)

<a id="sym-689234"></a>

## Metasound::FAsyncMetaSoundBuilderBase::GetGeneratorParams

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 55 · prototype

```
const FGeneratorInitParams & Metasound::FAsyncMetaSoundBuilderBase::GetGeneratorParams() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-689235"></a>

## Metasound::FAsyncMetaSoundBuilder::FAsyncMetaSoundBuilder

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 63 · prototype

```
Metasound::FAsyncMetaSoundBuilder::FAsyncMetaSoundBuilder(FMetasoundConstGraphGenerator * InGenerator,FGeneratorInitParams && InInitParams,bool bInTriggerGenerator)
```

[Разбор связанной реализации](symbols-0690.md#sym-689205)

<a id="sym-689236"></a>

## Metasound::FAsyncMetaSoundBuilder::~FAsyncMetaSoundBuilder

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 65 · prototype

```
Metasound::FAsyncMetaSoundBuilder::~FAsyncMetaSoundBuilder()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-689237"></a>

## Metasound::FAsyncMetaSoundBuilder::DoWork

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 67 · prototype

```
void Metasound::FAsyncMetaSoundBuilder::DoWork()
```

[Разбор связанной реализации](symbols-0690.md#sym-689206)

<a id="sym-689238"></a>

## Metasound::FAsyncMetaSoundBuilder::GetGeneratorParams

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 70 · prototype

```
const FGeneratorInitParams & Metasound::FAsyncMetaSoundBuilder::GetGeneratorParams() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689207)

<a id="sym-689239"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::FAsyncDynamicMetaSoundBuilder

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 78 · prototype

```
Metasound::FAsyncDynamicMetaSoundBuilder::FAsyncDynamicMetaSoundBuilder(FMetasoundDynamicGraphGenerator * InGenerator,FMetasoundDynamicGraphGeneratorInitParams && InInitParams,bool bInTriggerGenerator)
```

[Разбор связанной реализации](symbols-0690.md#sym-689208)

<a id="sym-689240"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::~FAsyncDynamicMetaSoundBuilder

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 80 · prototype

```
Metasound::FAsyncDynamicMetaSoundBuilder::~FAsyncDynamicMetaSoundBuilder()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-689241"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::DoWork

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 82 · prototype

```
void Metasound::FAsyncDynamicMetaSoundBuilder::DoWork()
```

[Разбор связанной реализации](symbols-0690.md#sym-689209)

<a id="sym-689242"></a>

## Metasound::FAsyncDynamicMetaSoundBuilder::GetGeneratorParams

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 85 · prototype

```
const FGeneratorInitParams & Metasound::FAsyncDynamicMetaSoundBuilder::GetGeneratorParams() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689215)

<a id="sym-689243"></a>

## Metasound::GeneratorBuilder::FindOutputAudioBuffers

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 93 · prototype

```
TArray<FAudioBufferReadRef> Metasound::GeneratorBuilder::FindOutputAudioBuffers(const TArray<FVertexName> & InAudioVertexNames,const FVertexInterfaceData & InVertexData,const FOperatorSettings & InOperatorSettings,const FTopLevelAssetPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0690.md#sym-689217)

Комментарий исходника

```
Finds an array of audio buffer read references from the VertexData
```

<a id="sym-689244"></a>

## Metasound::GeneratorBuilder::LogBuildErrors

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 96 · prototype

```
void Metasound::GeneratorBuilder::LogBuildErrors(const FTopLevelAssetPath & InAssetPath,const FBuildResults & InBuildResults)
```

[Разбор связанной реализации](symbols-0690.md#sym-689218)

Комментарий исходника

```
Log any errors in the build results
```

<a id="sym-689245"></a>

## Metasound::GeneratorBuilder::BuildGraphAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 99 · prototype

```
TUniquePtr<Frontend::FGraphAnalyzer> Metasound::GeneratorBuilder::BuildGraphAnalyzer(TMap<FGuid,FDataReferenceCollection> && InInternalDataReferences,const FMetasoundEnvironment & InEnvironment,const FOperatorSettings & InOperatorSettings)
```

[Разбор связанной реализации](symbols-0690.md#sym-689219)

Комментарий исходника

```
Build an analyzer for a graph
```

<a id="sym-689246"></a>

## Metasound::GeneratorBuilder::BuildGraphOperatorInputs

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 102 · prototype

```
FInputVertexInterfaceData Metasound::GeneratorBuilder::BuildGraphOperatorInputs(const FOperatorSettings & InOperatorSettings,FGeneratorInitParams & InInitParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689220)

Комментарий исходника

```
Instantiate the input data references for a generator.
```

<a id="sym-689247"></a>

## Metasound::GeneratorBuilder::BuildGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 105 · prototype

```
FOperatorAndInputs Metasound::GeneratorBuilder::BuildGraphOperator(const FOperatorSettings & InOperatorSettings,FGeneratorInitParams & InInitParams,FBuildResults & OutBuildResults)
```

[Разбор связанной реализации](symbols-0690.md#sym-689222)

Комментарий исходника

```
Build a standard graph operatpr
```

<a id="sym-689248"></a>

## Metasound::GeneratorBuilder::BuildDynamicGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 108 · prototype

```
FOperatorAndInputs Metasound::GeneratorBuilder::BuildDynamicGraphOperator(const FOperatorSettings & InOperatorSettings,FMetasoundDynamicGraphGeneratorInitParams & InInitParams,const DynamicGraph::FDynamicOperatorUpdateCallbacks & InCallbacks,FBuildResults & OutBuildResults)
```

[Разбор связанной реализации](symbols-0690.md#sym-689223)

Комментарий исходника

```
Build a dynamic graph operator
```

<a id="sym-689249"></a>

## Metasound::GeneratorBuilder::BuildGeneratorData

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 111 · prototype

```
MetasoundGeneratorPrivate::FMetasoundGeneratorData Metasound::GeneratorBuilder::BuildGeneratorData(const FOperatorSettings & InOperatorSettings,const FGeneratorInitParams & InInitParams,FOperatorAndInputs && InGraphOperatorAndInputs,TUniquePtr<Frontend::FGraphAnalyzer> InAnalyzer)
```

[Разбор связанной реализации](symbols-0690.md#sym-689224)

Комментарий исходника

```
Create all the data required to run a FMetasoundGenerator
```

<a id="sym-689250"></a>

## Metasound::GeneratorBuilder::ResetGraphOperatorInputs

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 114 · prototype

```
void Metasound::GeneratorBuilder::ResetGraphOperatorInputs(const FOperatorSettings & InOperatorSettings,TArray<FAudioParameter> InParameterOverrides,FInputVertexInterfaceData & InOutInterface)
```

[Разбор связанной реализации](symbols-0690.md#sym-689225)

Комментарий исходника

```
Resets FInputVertexInterfaceData to it's initial default state using the default literals stored ther-in. If a parameter exists in InParmaeterOverrides, that value is used instead.
```

<a id="sym-689251"></a>

## Metasound::GeneratorBuilder::InitializeParameterSetters

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 117 · prototype

```
void Metasound::GeneratorBuilder::InitializeParameterSetters(FInputVertexInterfaceData & InputData,MetasoundGeneratorPrivate::FParameterSetterSortedMap & OutParamSetters,TMap<FName,MetasoundGeneratorPrivate::FParameterPackSetter> & OutParamPackSetters)
```

[Разбор связанной реализации](symbols-0690.md#sym-689227)

Комментарий исходника

```
Initialize the maps of parameter setters for applying async input data to metasound inputs.
```

<a id="sym-689252"></a>

## Metasound::GeneratorBuilder::AddParameterSetterIfWritable

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 120 · prototype

```
void Metasound::GeneratorBuilder::AddParameterSetterIfWritable(const FVertexName & InVertexName,FInputVertexInterfaceData & InputData,MetasoundGeneratorPrivate::FParameterSetterSortedMap & OutParamSetters,TMap<FName,MetasoundGeneratorPrivate::FParameterPackSetter> & OutParamPackSetters)
```

[Разбор связанной реализации](symbols-0690.md#sym-689228)

Комментарий исходника

```
Add a parameter setter to the parameter map if the data bound to the input vertex is writable.
```

<a id="sym-689253"></a>

## Metasound::GeneratorBuilder::AddParameterSetter

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorBuilder.h, строка 123 · prototype

```
void Metasound::GeneratorBuilder::AddParameterSetter(const Frontend::IDataTypeRegistry & InDataTypeRegistry,const FInputDataVertex & InVertex,const FAnyDataReference & InDataRef,MetasoundGeneratorPrivate::FParameterSetterSortedMap & OutParamSetters,TMap<FName,MetasoundGeneratorPrivate::FParameterPackSetter> & OutParamPackSetters)
```

[Разбор связанной реализации](symbols-0690.md#sym-689229)

Комментарий исходника

```
Add a parameter setter to the parameter map for the given vertex.
```

<a id="sym-689254"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogMetasoundGenerator)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-689255"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 19 · prototype

```
CSV_DEFINE_CATEGORY(MetaSound_ActiveOperators,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-689256"></a>

## Metasound::Private::ApplyOperatorPoolMaxNumOperators

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 30 · function

```
void Metasound::Private::ApplyOperatorPoolMaxNumOperators(int32 MaxNumOperators)
```

AST · строки 30–50

```
32 Если (MaxNumOperators < 0)
34   Завершает вызов без значения
37 Объявляет — FMetasoundGeneratorModule* Module = FModuleManager::GetModulePtr<FMetasoundGeneratorModule>("MetasoundGenerator");
38 Если (!Module)
41   Завершает вызов без значения
44 Объявляет — TSharedPtr<FOperatorPool> OperatorPool = Module->GetOperatorPool();
45 Если (OperatorPool.IsValid())
47   Вызывает OperatorPool->SetMaxNumOperators(static_cast<uint32>(MaxNumOperators))
48   Вызывает UE_LOGF(LogMetasoundGenerator, Display, "Operator cache size set to %d operators.", MaxNumOperators)
```

<a id="sym-689257"></a>

## __anon4f2760c60102

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 58 · function

```
__anon4f2760c60102(IConsoleVariable* Var)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — []
59 Вызывает Metasound::Private::ApplyOperatorPoolMaxNumOperators(Var->GetInt())
```

<a id="sym-689258"></a>

## Metasound::FMetasoundGeneratorModule::StartupModule

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 66 · function

```
void Metasound::FMetasoundGeneratorModule::StartupModule()
```

AST · строки 66–101

```
68 Записывает в OperatorPool значение MakeShared<FOperatorPool>()
69 Записывает в OperatorInstanceCounterManager значение MakeShared<FConcurrentInstanceCounterManager>(TEXT("MetaSound/Active_Generators"))
73 Вызывает Private::ApplyOperatorPoolMaxNumOperators(CVarMetaSoundExperimentalOperatorPoolSetMaxNumOperators.GetValueOnAnyThread())
75 Записывает в PreAudioDeviceDestroyedHandle значение FAudioDeviceManagerDelegates::OnPreAudioDeviceDestroyed.AddLambda( [WeakPool = OperatorPool.ToWeakPtr()](Audio::FDeviceId /* DeviceId */) { if (TSharedPtr<FOperatorPool> Pool = WeakPool.Pin()) { Pool->StopAsyncTasks(); } })
84 Ветка препроцессора — #if CSV_PROFILER && !UE_BUILD_SHIPPING && METASOUND_OPERATORCACHEPROFILER_ENABLED
85   Записывает в CsvEndFrameDelegateHandle значение FCsvProfiler::Get()->OnCSVProfileEndFrame().AddLambda([WeakCounterManager = OperatorInstanceCounterManager.ToWeakPtr()] { if (!CVarRecordActiveOperatorsToCsv->GetBool()) { return; } if (TSharedPtr<FConcurrentInstanceCounterManager> CounterManager = WeakCounterManager.Pin()) { CounterManager->VisitStats([](const FTopLevelAssetPath& InAssetPath, int64 Value) { Metasound::Engine::RecordOperatorStat(InAssetPath, CSV_CATEGORY_INDEX(MetaSound_ActiveOperators), (int32)Value, ECsvCustomStatOp::Set); }); } })
```

<a id="sym-689259"></a>

## Metasound::FMetasoundGeneratorModule::StartupModule::__anon4f2760c60202

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 77 · function

```
Metasound::FMetasoundGeneratorModule::StartupModule::__anon4f2760c60202(Audio::FDeviceId )
```

Лямбда AST · строки 77–82

```
76 Захват лямбды — [WeakPool = OperatorPool.ToWeakPtr()]
78 Если (TSharedPtr<FOperatorPool> Pool = WeakPool.Pin())
80   Вызывает Pool->StopAsyncTasks()
```

<a id="sym-689260"></a>

## Metasound::FMetasoundGeneratorModule::StartupModule::__anon4f2760c60302

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 86 · function

```
Metasound::FMetasoundGeneratorModule::StartupModule::__anon4f2760c60302
```

Лямбда AST · строки 86–99

```
85 Захват лямбды — [WeakCounterManager = OperatorInstanceCounterManager.ToWeakPtr()]
87 Если (!CVarRecordActiveOperatorsToCsv->GetBool())
89   Завершает вызов без значения
92 Если (TSharedPtr<FConcurrentInstanceCounterManager> CounterManager = WeakCounterManager.Pin())
94   Вызывает CounterManager->VisitStats([](const FTopLevelAssetPath& InAssetPath, int64 Value) { Metasound::Engine::RecordOperatorStat(InAssetPath, CSV_CATEGORY_INDEX(MetaSound_ActiveOperators), (int32)Value, ECsvCustomStatOp::Set); })
```

<a id="sym-689261"></a>

## Metasound::FMetasoundGeneratorModule::StartupModule::__anon4f2760c60302::__anon4f2760c60402

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 95 · function

```
Metasound::FMetasoundGeneratorModule::StartupModule::__anon4f2760c60302::__anon4f2760c60402(const FTopLevelAssetPath& InAssetPath, int64 Value)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — []
96 Вызывает Metasound::Engine::RecordOperatorStat(InAssetPath, CSV_CATEGORY_INDEX(MetaSound_ActiveOperators), (int32)Value, ECsvCustomStatOp::Set)
```

<a id="sym-689262"></a>

## Metasound::FMetasoundGeneratorModule::ShutdownModule

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 103 · function

```
void Metasound::FMetasoundGeneratorModule::ShutdownModule()
```

AST · строки 103–125

```
105 Вызывает FAudioDeviceManagerDelegates::OnPreAudioDeviceDestroyed.Remove(PreAudioDeviceDestroyedHandle)
106 Вызывает PreAudioDeviceDestroyedHandle.Reset()
108 Ветка препроцессора — #if CSV_PROFILER && !UE_BUILD_SHIPPING
109   Вызывает FCsvProfiler::Get()->OnCSVProfileEndFrame().Remove(CsvEndFrameDelegateHandle)
110   Вызывает CsvEndFrameDelegateHandle.Reset()
113 Если (OperatorPool.IsValid())
115   Объявляет — TSharedPtr<FOperatorPool> PoolShuttingDown = OperatorPool;
116   Вызывает OperatorPool.Reset()
121   Вызывает PoolShuttingDown->StopAsyncTasks()
124 Вызывает OperatorInstanceCounterManager.Reset()
```

<a id="sym-689263"></a>

## Metasound::FMetasoundGeneratorModule::GetOperatorPool

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 127 · function

```
TSharedPtr<FOperatorPool> Metasound::FMetasoundGeneratorModule::GetOperatorPool()
```

AST · строки 127–130

```
129 Возвращает OperatorPool
```

<a id="sym-689264"></a>

## Metasound::FMetasoundGeneratorModule::GetOperatorInstanceCounterManager

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 132 · function

```
TSharedPtr<FConcurrentInstanceCounterManager> Metasound::FMetasoundGeneratorModule::GetOperatorInstanceCounterManager()
```

AST · строки 132–135

```
134 Возвращает OperatorInstanceCounterManager
```

<a id="sym-689265"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModule.cpp, строка 138 · prototype

```
IMPLEMENT_MODULE(Metasound::FMetasoundGeneratorModule,MetasoundGenerator)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-689266"></a>

## Metasound::FMetasoundGeneratorModule::StartupModule

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModuleImpl.h, строка 16 · prototype

```
void Metasound::FMetasoundGeneratorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0690.md#sym-689258)

<a id="sym-689267"></a>

## Metasound::FMetasoundGeneratorModule::ShutdownModule

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModuleImpl.h, строка 17 · prototype

```
void Metasound::FMetasoundGeneratorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0690.md#sym-689262)

<a id="sym-689268"></a>

## Metasound::FMetasoundGeneratorModule::GetOperatorPool

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModuleImpl.h, строка 19 · prototype

```
TSharedPtr<FOperatorPool> Metasound::FMetasoundGeneratorModule::GetOperatorPool()
```

[Разбор связанной реализации](symbols-0690.md#sym-689263)

<a id="sym-689269"></a>

## Metasound::FMetasoundGeneratorModule::GetOperatorInstanceCounterManager

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundGeneratorModuleImpl.h, строка 20 · prototype

```
TSharedPtr<FConcurrentInstanceCounterManager> Metasound::FMetasoundGeneratorModule::GetOperatorInstanceCounterManager()
```

[Разбор связанной реализации](symbols-0690.md#sym-689264)

<a id="sym-689270"></a>

## Metasound::FConcurrentInstanceCounterManager::FConcurrentInstanceCounterManager

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 7 · function

```
Metasound::FConcurrentInstanceCounterManager::FConcurrentInstanceCounterManager(const FString InCategoryName)
```

AST · строки 7–10

```
8 Инициализирует — : CategoryName(InCategoryName)
9 Пустое тело функции.
```

<a id="sym-689271"></a>

## Metasound::FConcurrentInstanceCounterManager::Increment

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 12 · function

```
void Metasound::FConcurrentInstanceCounterManager::Increment(const FTopLevelAssetPath & InstancePath)
```

AST · строки 12–16

```
14 Объявляет — FScopeLock Lock(&MapCritSec);
15 Вызывает GetOrAddStats(InstancePath).Increment()
```

<a id="sym-689272"></a>

## Metasound::FConcurrentInstanceCounterManager::Decrement

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 18 · function

```
void Metasound::FConcurrentInstanceCounterManager::Decrement(const FTopLevelAssetPath & InstancePath)
```

AST · строки 18–22

```
20 Объявляет — FScopeLock Lock(&MapCritSec);
21 Вызывает GetOrAddStats(InstancePath).Decrement()
```

<a id="sym-689273"></a>

## Metasound::FConcurrentInstanceCounterManager::GetCountForPath

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 24 · function

```
int64 Metasound::FConcurrentInstanceCounterManager::GetCountForPath(const FTopLevelAssetPath & InPath)
```

AST · строки 24–33

```
26 Объявляет — FScopeLock Lock(&MapCritSec);
27 Если (FStats* Stats = StatsMap.Find(InPath))
29   Возвращает Stats->GetCount()
32 Возвращает 0
```

<a id="sym-689274"></a>

## Metasound::FConcurrentInstanceCounterManager::GetPeakCountForPath

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 35 · function

```
int64 Metasound::FConcurrentInstanceCounterManager::GetPeakCountForPath(const FTopLevelAssetPath & InPath)
```

AST · строки 35–44

```
37 Объявляет — FScopeLock Lock(&MapCritSec);
38 Если (FStats* Stats = StatsMap.Find(InPath))
40   Возвращает Stats->GetPeakCount()
43 Возвращает 0
```

<a id="sym-689275"></a>

## Metasound::FConcurrentInstanceCounterManager::VisitStats

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 46 · function

```
void Metasound::FConcurrentInstanceCounterManager::VisitStats(TFunctionRef<void (const FTopLevelAssetPath &,int64)> Visitor)
```

AST · строки 46–54

```
48 Объявляет — FScopeLock Lock(&MapCritSec);
50 Перебор — for (const TPair<FTopLevelAssetPath, FStats>& Pair : StatsMap)
52   Вызывает Visitor(Pair.Key, Pair.Value.GetCount())
```

<a id="sym-689276"></a>

## Metasound::FConcurrentInstanceCounterManager::FStats::FStats

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 57 · function

```
Metasound::FConcurrentInstanceCounterManager::FStats::FStats(const FString & InCategoryName,const FTopLevelAssetPath & InPath)
```

Границы Ctags · строки 57–63

```
62 Пустое тело функции.
```

<a id="sym-689277"></a>

## Metasound::FConcurrentInstanceCounterManager::FStats::Increment

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 66 · function

```
void Metasound::FConcurrentInstanceCounterManager::FStats::Increment()
```

Границы Ctags · строки 66–71

```
68 Вызывает ensure(TraceCounter)
69 Вызывает TraceCounter->Increment()
70 Записывает в PeakCount значение FMath::Max(PeakCount, GetCount())
```

<a id="sym-689278"></a>

## Metasound::FConcurrentInstanceCounterManager::FStats::Decrement

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 74 · function

```
void Metasound::FConcurrentInstanceCounterManager::FStats::Decrement()
```

Границы Ctags · строки 74–78

```
76 Вызывает ensure(TraceCounter)
77 Вызывает TraceCounter->Decrement()
```

<a id="sym-689279"></a>

## Metasound::FConcurrentInstanceCounterManager::FStats::GetCount

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 80 · function

```
int64 Metasound::FConcurrentInstanceCounterManager::FStats::GetCount() const
```

Границы Ctags · строки 80–88

```
82 Вызывает ensure(TraceCounter)
83 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
84   Возвращает TraceCounter->Get()
85   Ветка препроцессора — #else
86     Возвращает TraceCounter->GetValue()
```

<a id="sym-689280"></a>

## Metasound::FConcurrentInstanceCounterManager::FStats::GetPeakCount

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 90 · function

```
int64 Metasound::FConcurrentInstanceCounterManager::FStats::GetPeakCount() const
```

Границы Ctags · строки 90–93

```
92 Возвращает PeakCount
```

<a id="sym-689281"></a>

## Metasound::FConcurrentInstanceCounterManager::GetOrAddStats

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 95 · function

```
FConcurrentInstanceCounterManager::FStats & Metasound::FConcurrentInstanceCounterManager::GetOrAddStats(const FTopLevelAssetPath & InstancePath)
```

Границы Ctags · строки 95–110

```
97 Объявляет — FScopeLock Lock(&MapCritSec);
100 Если (StatsMap.Contains(InstancePath))
102   Возвращает StatsMap[InstancePath]
105 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
106   Возвращает StatsMap.Emplace(InstancePath, FStats(CategoryName, InstancePath))
107   Ветка препроцессора — #else
108     Возвращает StatsMap.Add(InstancePath)
```

<a id="sym-689282"></a>

## Metasound::FConcurrentInstanceCounter::FConcurrentInstanceCounter

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 112 · function

```
Metasound::FConcurrentInstanceCounter::FConcurrentInstanceCounter(TSharedPtr<FConcurrentInstanceCounterManager> InCounterManager)
```

AST · строки 112–116

```
113 Инициализирует — : ManagerPtr(InCounterManager)
115 Вызывает check(ManagerPtr)
```

<a id="sym-689283"></a>

## Metasound::FConcurrentInstanceCounter::FConcurrentInstanceCounter

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 118 · function

```
Metasound::FConcurrentInstanceCounter::FConcurrentInstanceCounter(const FTopLevelAssetPath & InPath,TSharedPtr<FConcurrentInstanceCounterManager> InCounterManager)
```

AST · строки 118–124

```
119 Инициализирует — : InstancePath(InPath) , ManagerPtr(InCounterManager)
122 Вызывает check(ManagerPtr)
123 Вызывает GetManagerChecked().Increment(InstancePath)
```

<a id="sym-689284"></a>

## Metasound::FConcurrentInstanceCounter::~FConcurrentInstanceCounter

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 127 · function

```
Metasound::FConcurrentInstanceCounter::~FConcurrentInstanceCounter()
```

AST · строки 127–130

```
129 Вызывает GetManagerChecked().Decrement(InstancePath)
```

<a id="sym-689285"></a>

## Metasound::FConcurrentInstanceCounter::Init

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 132 · function

```
void Metasound::FConcurrentInstanceCounter::Init(const FTopLevelAssetPath & InPath)
```

AST · строки 132–136

```
134 Записывает в InstancePath значение InPath
135 Вызывает GetManagerChecked().Increment(InstancePath)
```

<a id="sym-689286"></a>

## Metasound::FConcurrentInstanceCounter::GetManagerChecked

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundInstanceCounter.cpp, строка 138 · function

```
FConcurrentInstanceCounterManager & Metasound::FConcurrentInstanceCounter::GetManagerChecked()
```

Границы Ctags · строки 138–142

```
140 Вызывает check(ManagerPtr)
141 Возвращает *ManagerPtr
```

<a id="sym-689287"></a>

## Metasound::LLM_DEFINE_TAG

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 25 · prototype

```
Metasound::LLM_DEFINE_TAG(Audio_Metasound_OperatorPool)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-689288"></a>

## Metasound::CSV_DEFINE_CATEGORY

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 32 · prototype

```
Metasound::CSV_DEFINE_CATEGORY(MetaSound_OperatorPool,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-689289"></a>

## Metasound::OperatorPoolPrivate::GetHitRatio

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 59 · function

```
double Metasound::OperatorPoolPrivate::GetHitRatio()
```

AST · строки 59–71

```
61 Объявляет — uint32 NumHits = CacheHitCount;
62 Объявляет — uint32 Total = CacheAttemptCount;
63 Если (Total > 0)
65   Возвращает static_cast<double>(NumHits) / static_cast<double>(Total)
67 Иначе
69   Возвращает 0.f
```

<a id="sym-689290"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::FWindowedHitRate

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 73 · function

```
Metasound::OperatorPoolPrivate::FWindowedHitRate::FWindowedHitRate()
```

AST · строки 73–76

```
74 Инициализирует — : CurrTTLSeconds(MetasoundPoolHitRateWindowSecondsCVar)
75 Пустое тело функции.
```

<a id="sym-689291"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::Update

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 78 · function

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::Update()
```

AST · строки 78–118

```
80 Если (bIsFirstUpdate)
82   Записывает в bIsFirstUpdate значение false
83   Вызывает FirstUpdate()
86 Если (CurrTTLSeconds != MetasoundPoolHitRateWindowSecondsCVar)
88   Вызывает SetWindowLength(MetasoundPoolHitRateWindowSecondsCVar)
95 Объявляет — IntermediateResult Result( { CurrHitCount, CurrTotal });
96 Записывает в CurrHitCount значение 0
97 Записывает в CurrTotal значение 0
98 Обновляет RunningHitCount операцией += с Result.NumHits
99 Обновляет RunningTotal операцией += с Result.Total
100 Записывает в Result.TTLSeconds значение CurrTTLSeconds
101 Вызывает History.Emplace(MoveTemp(Result))
104 Объявляет — const uint64 CurrentTimeCycles = FPlatformTime::Cycles64();
105 Объявляет — const float DeltaTimeSeconds = FPlatformTime::ToSeconds64(CurrentTimeCycles - PreviousTimeCycles);
106 Записывает в PreviousTimeCycles значение CurrentTimeCycles
109 Вызывает TickResults(DeltaTimeSeconds)
111 Если (RunningTotal > 0)
113   Объявляет — const float HitRatio = RunningHitCount / static_cast<float>(RunningTotal);
114   Вызывает TRACE_COUNTER_SET(MetaSound_OperatorPool_WindowedHitRatio, HitRatio)
116   Вызывает CSV_CUSTOM_STAT(MetaSound_OperatorPool, WindowedCacheHitRatio, HitRatio, ECsvCustomStatOp::Set)
```

<a id="sym-689292"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::AddHit

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 120 · function

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::AddHit()
```

AST · строки 120–124

```
122 Операция — ++CurrHitCount
123 Операция — ++CurrTotal
```

<a id="sym-689293"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::AddMiss

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 126 · function

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::AddMiss()
```

AST · строки 126–129

```
128 Операция — ++CurrTotal
```

<a id="sym-689294"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::SetWindowLength

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 131 · function

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::SetWindowLength(const float InNewLengthSeconds)
```

AST · строки 131–144

```
133 Если (!ensure(InNewLengthSeconds))
135   Завершает вызов без значения
138 Объявляет — const float Delta = InNewLengthSeconds - CurrTTLSeconds;
139 Записывает в CurrTTLSeconds значение InNewLengthSeconds
143 Вызывает TickResults(-Delta)
```

<a id="sym-689295"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::FirstUpdate

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 146 · function

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::FirstUpdate()
```

AST · строки 146–149

```
148 Записывает в PreviousTimeCycles значение FPlatformTime::Cycles64()
```

<a id="sym-689296"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::ExpireResult

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 151 · function

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::ExpireResult(const IntermediateResult & InResultToExpire)
```

AST · строки 151–155

```
153 Обновляет RunningHitCount операцией -= с InResultToExpire.NumHits
154 Обновляет RunningTotal операцией -= с InResultToExpire.Total
```

<a id="sym-689297"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::TickResults

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 157 · function

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::TickResults(const float DeltaTimeSeconds)
```

AST · строки 157–171

```
160 Объявляет — const int32 NumEntries = History.Num();
161 Цикл — for (int i = NumEntries - 1; i >= 0; --i)
163   Объявляет — IntermediateResult& Result = History[i];
164   Обновляет Result.TTLSeconds операцией -= с DeltaTimeSeconds
165   Если (Result.TTLSeconds < 0.f)
167     Вызывает ExpireResult(Result)
168     Вызывает History.RemoveAtSwap(i)
```

<a id="sym-689298"></a>

## Metasound::OperatorPoolPrivate::RecordOperatorStat

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 176 · function

```
void Metasound::OperatorPoolPrivate::RecordOperatorStat(const FTopLevelAssetPath & InAssetPath,int32 CategoryIndex,const TValue & Value,ECsvCustomStatOp StatOp)
```

AST · строки 176–190

```
180 Если (const UPackage* TransientPackage = GetTransientPackage())
182   Если (InAssetPath.GetPackageName() == TransientPackage->GetFName())
184     Вызывает FCsvProfiler::Get()->RecordCustomStat(InAssetPath.GetAssetName(), CategoryIndex, Value, StatOp)
185     Завершает вызов без значения
189 Вызывает FCsvProfiler::Get()->RecordCustomStat(InAssetPath.GetPackageName(), CategoryIndex, Value, StatOp)
```

<a id="sym-689299"></a>

## Metasound::Engine::RecordOperatorStat

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 197 · function

```
void Metasound::Engine::RecordOperatorStat(const FTopLevelAssetPath & InAssetPath,int32 CategoryIndex,int32 Value,ECsvCustomStatOp StatOp)
```

Передаёт управление OperatorPoolPrivate::RecordOperatorStat с аргументами InAssetPath, CategoryIndex, Value, StatOp. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает OperatorPoolPrivate::RecordOperatorStat(InAssetPath, CategoryIndex, Value, StatOp)
```

<a id="sym-689300"></a>

## Metasound::Engine::RecordOperatorStat

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 202 · function

```
void Metasound::Engine::RecordOperatorStat(const FTopLevelAssetPath & InAssetPath,int32 CategoryIndex,float Value,ECsvCustomStatOp StatOp)
```

Передаёт управление OperatorPoolPrivate::RecordOperatorStat с аргументами InAssetPath, CategoryIndex, Value, StatOp. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает OperatorPoolPrivate::RecordOperatorStat(InAssetPath, CategoryIndex, Value, StatOp)
```

<a id="sym-689301"></a>

## Metasound::Engine::RecordOperatorStat

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 207 · function

```
void Metasound::Engine::RecordOperatorStat(const FTopLevelAssetPath & InAssetPath,int32 CategoryIndex,double Value,ECsvCustomStatOp StatOp)
```

Передаёт управление OperatorPoolPrivate::RecordOperatorStat с аргументами InAssetPath, CategoryIndex, Value, StatOp. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает OperatorPoolPrivate::RecordOperatorStat(InAssetPath, CategoryIndex, Value, StatOp)
```

<a id="sym-689302"></a>

## Metasound::FOperatorBuildData::FOperatorBuildData

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 214 · function

```
Metasound::FOperatorBuildData::FOperatorBuildData(FGeneratorInitParams && InInitParams,Frontend::FGraphRegistryKey InRegistryKey,FGuid InAssetClassID,int32 InNumInstances,bool bInTouchExisting)
```

AST · строки 214–227

```
221 Инициализирует — : InitParams(InInitParams) , RegistryKey(InRegistryKey) , AssetClassID(InAssetClassID) , NumInstances(InNumInstances) , bTouchExisting(bInTouchExisting)
226 Пустое тело функции.
```

<a id="sym-689303"></a>

## Metasound::FOperatorContext::FromInitParams

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 229 · function

```
FOperatorContext Metasound::FOperatorContext::FromInitParams(const FGeneratorInitParams & InParams)
```

AST · строки 229–236

```
231 Возвращает FOperatorContext { .GraphAssetPath = InParams.Graph ? InParams.Graph->GetAssetPath() : InParams.AssetPath, .AssetPath = InParams.AssetPath }
```

<a id="sym-689304"></a>

## Metasound::FOperatorPoolEntryID::FOperatorPoolEntryID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 238 · function

```
Metasound::FOperatorPoolEntryID::FOperatorPoolEntryID(FGuid InOperatorID,FOperatorSettings InSettings)
```

AST · строки 238–242

```
239 Инициализирует — : OperatorID(MoveTemp(InOperatorID)) , OperatorSettings(MoveTemp(InSettings))
241 Пустое тело функции.
```

<a id="sym-689305"></a>

## Metasound::FOperatorPoolEntryID::ToString

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 244 · function

```
FString Metasound::FOperatorPoolEntryID::ToString() const
```

AST · строки 244–247

```
246 Возвращает FString::Printf(TEXT("%s %s"), *OperatorID.ToString(), *OperatorSettings.ToString())
```

<a id="sym-689306"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 249 · function

```
bool Metasound::operator <(const FOperatorPoolEntryID & InLHS,const FOperatorPoolEntryID & InRHS)
```

AST · строки 249–263

```
251 Если (InLHS.OperatorID < InRHS.OperatorID)
253   Возвращает true
255 Иначе
255   Если (InRHS.OperatorID < InLHS.OperatorID)
257     Возвращает false
259   Иначе
261     Возвращает InLHS.OperatorSettings < InRHS.OperatorSettings
```

<a id="sym-689307"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 265 · function

```
bool Metasound::operator ==(const FOperatorPoolEntryID & InLHS,const FOperatorPoolEntryID & InRHS)
```

AST · строки 265–268

```
267 Возвращает (InLHS.OperatorID == InRHS.OperatorID) && (InLHS.OperatorSettings == InRHS.OperatorSettings)
```

<a id="sym-689308"></a>

## Metasound::FOperatorPool::FOperatorPool

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 271 · function

```
Metasound::FOperatorPool::FOperatorPool(FOperatorPoolSettings InSettings)
```

AST · строки 271–278

```
272 Инициализирует — : Settings(MoveTemp(InSettings)) , AsyncBuildPipe(UE_SOURCE_LOCATION)
275 Ветка препроцессора — #if METASOUND_OPERATORCACHEPROFILER_ENABLED
276   Записывает в CacheStatTracker значение MakeUnique<Engine::FOperatorCacheStatTracker>()
```

<a id="sym-689309"></a>

## Metasound::FOperatorPool::~FOperatorPool

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 280 · function

```
Metasound::FOperatorPool::~FOperatorPool()
```

Передаёт управление StopAsyncTasks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает StopAsyncTasks()
```

<a id="sym-689310"></a>

## Metasound::FOperatorPool::ClaimOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 285 · function

```
FOperatorAndInputs Metasound::FOperatorPool::ClaimOperator(const FOperatorPoolEntryID & InOperatorID,const FOperatorContext & InContext)
```

AST · строки 285–318

```
287 Объявляет — FOperatorAndInputs OpAndInputs;
289 Если (!IsStopping())
291   Объявляет — FScopeLock Lock(&CriticalSection);
293   Объявляет — bool bCacheHit = false;
294   Если (TArray<FOperatorAndInputs>* OperatorsWithID = Operators.Find(InOperatorID))
296     Если (OperatorsWithID->Num() > 0)
298       Записывает в OpAndInputs значение OperatorsWithID->Pop()
299       Вызывает Stack.RemoveAt(Stack.FindLast(InOperatorID))
300       Ветка препроцессора — #if METASOUND_OPERATORCACHEPROFILER_ENABLED
301         Операция — OperatorPoolPrivate::CacheHitCount++
302         Записывает в bCacheHit значение true
303         Вызывает TRACE_COUNTER_DECREMENT(MetaSound_OperatorPool_NumOperators)
308   Ветка препроцессора — #if METASOUND_OPERATORCACHEPROFILER_ENABLED
309     Операция — bCacheHit ? HitRateTracker.AddHit() : HitRateTracker.AddMiss()
310     Операция — OperatorPoolPrivate::CacheAttemptCount++
311     Вызывает TRACE_COUNTER_SET(MetaSound_OperatorPool_HitRatio, OperatorPoolPrivate::GetHitRatio())
312     Вызывает CacheStatTracker->RecordCacheEvent(InOperatorID, bCacheHit, InContext)
314   Вызывает UE_LOGF(LogMetasoundGenerator, VeryVerbose, "Attempt to claim operator with ID %ls from operator pool resulted in %ls", *InOperatorID.ToString(), *::LexToString(bCacheHit))
317 Возвращает OpAndInputs
```

<a id="sym-689311"></a>

## Metasound::FOperatorPool::AddOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 320 · function

```
void Metasound::FOperatorPool::AddOperator(const FOperatorPoolEntryID & InOperatorID,TUniquePtr<IOperator> && InOperator,FInputVertexInterfaceData && InInputData,TSharedPtr<FGraphRenderCost> && InRenderCost)
```

AST · строки 320–323

```
322 Вызывает AddOperator(InOperatorID, { MoveTemp(InOperator), MoveTemp(InInputData), MoveTemp(InRenderCost) })
```

<a id="sym-689312"></a>

## Metasound::FOperatorPool::ExecuteTaskAsync

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 325 · function

```
bool Metasound::FOperatorPool::ExecuteTaskAsync(FOperatorPool::FTaskFunction && InFunction)
```

AST · строки 325–353

```
327 Объявляет — using namespace UE::Tasks;
329 Если (IsStopping())
331   Возвращает false
334 Объявляет — TWeakPtr<FOperatorPool> WeakOpPool = AsShared();
335 Объявляет — const int32 TaskId = ++LastTaskId;
336 Объявляет — FTask NewTask = AsyncBuildPipe.Launch(UE_SOURCE_LOCATION, [WeakOpPool, TaskId, PoolFunction = MoveTemp(InFunction)]() mutable { PoolFunction(TaskId, WeakOpPool); if (TSharedPtr<FOperatorPool> ThisPool = WeakOpPool.Pin()) { FScopeLock Lock(&ThisPool->CriticalSection); ThisPool->ActiveBuildTasks.Remove(TaskId); } });
348 Объявляет — FScopeLock Lock(&CriticalSection);
349 Вызывает ActiveBuildTasks.Add(TaskId, MoveTemp(NewTask))
352 Возвращает true
```

<a id="sym-689313"></a>

## Metasound::FOperatorPool::ExecuteTaskAsync::__anonb7c7fc990102

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 337 · function

```
Metasound::FOperatorPool::ExecuteTaskAsync::__anonb7c7fc990102()
```

Лямбда AST · строки 337–345

```
336 Захват лямбды — [WeakOpPool, TaskId, PoolFunction = MoveTemp(InFunction)]
338 Вызывает PoolFunction(TaskId, WeakOpPool)
340 Если (TSharedPtr<FOperatorPool> ThisPool = WeakOpPool.Pin())
342   Объявляет — FScopeLock Lock(&ThisPool->CriticalSection);
343   Вызывает ThisPool->ActiveBuildTasks.Remove(TaskId)
```

<a id="sym-689314"></a>

## Metasound::FOperatorPool::AddOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 355 · function

```
void Metasound::FOperatorPool::AddOperator(const FOperatorPoolEntryID & InOperatorID,FOperatorAndInputs && OperatorAndInputs)
```

AST · строки 355–368

```
357 Объявляет — using namespace UE::Tasks;
359 Вызывает check(OperatorAndInputs.Operator.IsValid())
361 Вызывает ExecuteTaskAsync([OperatorID = InOperatorID, OpAndInputs = MoveTemp(OperatorAndInputs)](FTaskId, TWeakPtr<FOperatorPool> WeakPoolPtr) mutable { if (TSharedPtr<FOperatorPool> Pool = WeakPoolPtr.Pin()) { Pool->AddOperatorInternal(OperatorID, MoveTemp(OpAndInputs)); } })
```

<a id="sym-689315"></a>

## Metasound::FOperatorPool::AddOperator::__anonb7c7fc990202

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 362 · function

```
Metasound::FOperatorPool::AddOperator::__anonb7c7fc990202(FTaskId, TWeakPtr<FOperatorPool> WeakPoolPtr)
```

Лямбда AST · строки 362–367

```
361 Захват лямбды — [OperatorID = InOperatorID, OpAndInputs = MoveTemp(OperatorAndInputs)]
363 Если (TSharedPtr<FOperatorPool> Pool = WeakPoolPtr.Pin())
365   Вызывает Pool->AddOperatorInternal(OperatorID, MoveTemp(OpAndInputs))
```

<a id="sym-689316"></a>

## Metasound::FOperatorPool::AddOperatorInternal

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 370 · function

```
void Metasound::FOperatorPool::AddOperatorInternal(const FOperatorPoolEntryID & InOperatorID,FOperatorAndInputs && OperatorAndInputs)
```

AST · строки 370–407

```
372 Если (!OperatorAndInputs.Operator.IsValid())
374   Завершает вызов без значения
378 Объявляет — FScopeLock Lock(&CriticalSection);
379 Вызывает Stack.Add(InOperatorID)
380 Ветка препроцессора — #if METASOUND_OPERATORCACHEPROFILER_ENABLED
381   Вызывает TRACE_COUNTER_INCREMENT(MetaSound_OperatorPool_NumOperators)
382   Вызывает CacheStatTracker->OnOperatorAdded(InOperatorID)
385 Вызывает UE_LOGF(LogMetasoundGenerator, VeryVerbose, "Adding operator with ID %ls to operator pool", *InOperatorID.ToString())
387 Если (TArray<FOperatorAndInputs>* OperatorArray = Operators.Find(InOperatorID))
390   Вызывает OperatorArray->Add(MoveTemp(OperatorAndInputs))
392 Иначе
395   Объявляет — TArray<FOperatorAndInputs> NewOperatorArray;
396   Вызывает NewOperatorArray.Add(MoveTemp(OperatorAndInputs))
397   Вызывает Operators.Add(InOperatorID, MoveTemp(NewOperatorArray))
406 Вызывает Trim()
```

<a id="sym-689317"></a>

## Metasound::FOperatorPool::IsStopping

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 409 · function

```
bool Metasound::FOperatorPool::IsStopping() const
```

Возвращает результат bStopping.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает bStopping.load()
```

<a id="sym-689318"></a>

## Metasound::FOperatorPool::StopAsyncTasks

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 414 · function

```
void Metasound::FOperatorPool::StopAsyncTasks()
```

AST · строки 414–445

```
416 Объявляет — using namespace UE::Tasks;
418 Вызывает bStopping.store(true)
423 Объявляет — TMap<FTaskId, FTask> TasksToCancel;
425 Объявляет — FScopeLock Lock(&CriticalSection);
426 Записывает в TasksToCancel значение MoveTemp(ActiveBuildTasks)
427 Вызывает ActiveBuildTasks.Reset()
430 Если (!TasksToCancel.IsEmpty())
432   Вызывает UE_LOGF(LogMetasoundGenerator, Display, "Cancelling active MetaSound Cache Pool Operator build requests...")
434   Перебор — for (TPair<FTaskId, FTask>& Pair : TasksToCancel)
436     Объявляет — FTask& TaskToCancel = Pair.Value;
437     Если (!TaskToCancel.IsCompleted())
439       Вызывает TaskToCancel.Wait()
444 Вызывает bStopping.store(false)
```

<a id="sym-689319"></a>

## Metasound::FOperatorPool::BuildAndAddOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 447 · function

```
void Metasound::FOperatorPool::BuildAndAddOperator(TUniquePtr<FOperatorBuildData> InBuildData)
```

AST с фрагментами · строки 447–556

```
449 Объявляет — using namespace UE::Tasks;
450 Объявляет — using namespace OperatorPoolPrivate;
452 Если (!ensure(InBuildData))
454   Завершает вызов без значения
457 Объявляет — TSharedPtr<const Metasound::FGraph> Graph;
458 Если (bMetasoundPoolSyncGraphRetrieval)
461   Записывает в Graph значение FMetasoundFrontendRegistryContainer::Get()->GetGraph(InBuildData->RegistryKey)
462   Если (!Graph.IsValid())
464     Вызывает UE_LOGF(LogMetasoundGenerator, Error, "Failed to retrieve graph '%ls' synchronously when attempting to BuildAndAddOperator to pool", *InBuildData->RegistryKey.ToString())
465     Завершает вызов без значения
470 Вызывает ExecuteTaskAsync([Graph, PreCacheData = MoveTemp(InBuildData)](FTaskId, TWeakPtr<FOperatorPool> WeakPoolPtr) { using namespace OperatorPoolPrivate; LLM_SCOPE_BYTAG(Audio_Metasound_OperatorPool); METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FOperatorPool::AsyncOperatorPrecache) if (!ensure(PreCacheData)) { return; } if (Graph.IsValid()) { PreCacheData->InitParams.Graph = Graph; } else { if (bMetasoundPoolSyncGraphRetrieval) { return; } else { // get the metasound graph and add to init params (might wait for async registration to complete) PreCacheData->InitParams.Graph = FMetasoundFrontendRegistryContainer::Get()->GetGraph(PreCacheData->RegistryKey); } } if (!PreCacheData->InitParams.Graph) { UE_LOGF(LogMetasoundGenerator, Error, "Failed to retrieve graph '%ls' async when attempting to BuildAndAddOperator to pool", *PreCacheData->RegistryKey.ToString()); return; } int32 NumToBuild = PreCacheData->NumInstances; const FOperatorPoolEntryID EntryID{PreCacheData->InitParams.Graph->GetInstanceID(), PreCacheData->InitParams.OperatorSettings}; if (PreCacheData->bTouchExisting) { TSharedPtr<FOperatorPool> OperatorPool = WeakPoolPtr.Pin(); if (OperatorPool.IsValid()) { // Get the number of instances already in the cache & move pre-existing to the top of the cache const int32 NumInCache = OperatorPool->GetNumCachedOperatorsWithID(EntryID); OperatorPool->TouchOperators(EntryID, FMath::Min(NumInCache, NumToBuild)); NumToBuild -= NumInCache; } } #if METASOUND_OPERATORCACHEPROFILER_ENABLED if (TSharedPtr<FOperatorPool> OperatorPool = WeakPoolPtr.Pin(); OperatorPool.IsValid()) { const int32 NumInCache = OperatorPool->GetNumCachedOperatorsWithID(EntryID); OperatorPool->CacheStatTracker->RecordPreCacheRequest(*PreCacheData, NumToBuild, NumInCache); } #endif // METASOUND_OPERATORCACHEPROFILER_ENABLED for (int32 i = 0; i < NumToBuild; ++i) { // These build operations can take a fair bit of time, so // check continually for the validity of the operator pool // on each build request to abort if necessary if cancellation // is requested. TSharedPtr<FOperatorPool> OperatorPool = WeakPoolPtr.Pin(); if (!OperatorPool.IsValid() || OperatorPool->IsStopping()) { return; } FBuildResults BuildResults; // First operator to add will use the given graph render cost if set, // but subsequent ones must be recreated so they aren't shared between multiple instances if (i != 0 || !PreCacheData->InitParams.GraphRenderCost) { PreCacheData->InitParams.GraphRenderCost = FGraphRenderCost::MakeGraphRenderCost(); } FOperatorAndInputs OperatorAndInputs = GeneratorBuilder::BuildGraphOperator(PreCacheData->InitParams.OperatorSettings, PreCacheData->InitParams, BuildResults); GeneratorBuilder::LogBuildErrors(PreCacheData->InitParams.AssetPath, BuildResults); OperatorPool->AddOperatorInternal(EntryID, MoveTemp(OperatorAndInputs)); OperatorPool->AddAssetIdToGraphIdLookUpInternal(PreCacheData->AssetClassID, EntryID); } })
```

<a id="sym-689320"></a>

## Metasound::FOperatorPool::BuildAndAddOperator::__anonb7c7fc990302

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 471 · function

```
Metasound::FOperatorPool::BuildAndAddOperator::__anonb7c7fc990302(FTaskId, TWeakPtr<FOperatorPool> WeakPoolPtr)
```

Лямбда AST с фрагментами · строки 471–555

```
470 Захват лямбды — [Graph, PreCacheData = MoveTemp(InBuildData)]
472 Объявляет — using namespace OperatorPoolPrivate;
474 Вызывает LLM_SCOPE_BYTAG(Audio_Metasound_OperatorPool)
475 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FOperatorPool::AsyncOperatorPrecache)
477 Если (!ensure(PreCacheData))
479   Завершает вызов без значения
482 Если (Graph.IsValid())
484   Записывает в PreCacheData->InitParams.Graph значение Graph
486 Иначе
488   Если (bMetasoundPoolSyncGraphRetrieval)
490     Завершает вызов без значения
492   Иначе
495     Записывает в PreCacheData->InitParams.Graph значение FMetasoundFrontendRegistryContainer::Get()->GetGraph(PreCacheData->RegistryKey)
499 Если (!PreCacheData->InitParams.Graph)
501   Вызывает UE_LOGF(LogMetasoundGenerator, Error, "Failed to retrieve graph '%ls' async when attempting to BuildAndAddOperator to pool", *PreCacheData->RegistryKey.ToString())
502   Завершает вызов без значения
505 Объявляет — int32 NumToBuild = PreCacheData->NumInstances;
506 Объявляет — const FOperatorPoolEntryID EntryID{PreCacheData->InitParams.Graph->GetInstanceID(), PreCacheData->InitParams.OperatorSettings};
508 Если (PreCacheData->bTouchExisting)
510   Объявляет — TSharedPtr<FOperatorPool> OperatorPool = WeakPoolPtr.Pin();
511   Если (OperatorPool.IsValid())
514     Объявляет — const int32 NumInCache = OperatorPool->GetNumCachedOperatorsWithID(EntryID);
515     Вызывает OperatorPool->TouchOperators(EntryID, FMath::Min(NumInCache, NumToBuild))
516     Обновляет NumToBuild операцией -= с NumInCache
520 Ветка препроцессора — #if METASOUND_OPERATORCACHEPROFILER_ENABLED
521   Если (TSharedPtr<FOperatorPool> OperatorPool = WeakPoolPtr.Pin(); OperatorPool.IsValid())
524     Объявляет — const int32 NumInCache = OperatorPool->GetNumCachedOperatorsWithID(EntryID);
525     Вызывает OperatorPool->CacheStatTracker->RecordPreCacheRequest(*PreCacheData, NumToBuild, NumInCache)
529 Цикл — for (int32 i = 0; i < NumToBuild; ++i)
535   Объявляет — TSharedPtr<FOperatorPool> OperatorPool = WeakPoolPtr.Pin();
536   Если (!OperatorPool.IsValid() || OperatorPool->IsStopping())
538     Завершает вызов без значения
541   Объявляет — FBuildResults BuildResults;
544   Если (i != 0 || !PreCacheData->InitParams.GraphRenderCost)
546     Записывает в PreCacheData->InitParams.GraphRenderCost значение FGraphRenderCost::MakeGraphRenderCost()
549   Объявляет — FOperatorAndInputs OperatorAndInputs = GeneratorBuilder::BuildGraphOperator(PreCacheData->InitParams.OperatorSettings, PreCacheData->InitParams, BuildResults);
550   Вызывает GeneratorBuilder::LogBuildErrors(PreCacheData->InitParams.AssetPath, BuildResults)
552   Вызывает OperatorPool->AddOperatorInternal(EntryID, MoveTemp(OperatorAndInputs))
553   Вызывает OperatorPool->AddAssetIdToGraphIdLookUpInternal(PreCacheData->AssetClassID, EntryID)
```

<a id="sym-689321"></a>

## Metasound::FOperatorPool::TouchOperators

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 558 · function

```
void Metasound::FOperatorPool::TouchOperators(const FOperatorPoolEntryID & InOperatorID,int32 NumToTouch)
```

AST · строки 558–584

```
560 Если (!IsStopping())
562   Объявляет — FScopeLock Lock(&CriticalSection);
565   Объявляет — const int32 NumToMove = FMath::Min(NumToTouch, GetNumCachedOperatorsWithID(InOperatorID));
566   Вызывает UE_LOGF(LogMetasoundGenerator, VeryVerbose, "Touching operator %d operators with ID %ls in operator pool", NumToMove, *InOperatorID.ToString())
567   Если (!NumToMove)
569     Завершает вызов без значения
573   Цикл — for (int32 i = 0; i < NumToMove; ++i)
575     Вызывает Stack.Add(InOperatorID)
579   Цикл — for (int32 i = 0; i < NumToMove; ++i)
581     Вызывает Stack.RemoveSingle(InOperatorID)
```

<a id="sym-689322"></a>

## Metasound::FOperatorPool::TouchOperatorsViaAssetClassID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 586 · function

```
void Metasound::FOperatorPool::TouchOperatorsViaAssetClassID(const FGuid & InAssetClassID,int32 NumToTouch)
```

AST · строки 586–597

```
588 Если (!IsStopping())
590   Объявляет — FScopeLock Lock(&CriticalSection);
591   Объявляет — FOperatorPoolEntryID* GraphIdPtr = AssetIdToGraphIdLookUp.Find(InAssetClassID);
592   Если (GraphIdPtr)
594     Вызывает TouchOperators(*GraphIdPtr, NumToTouch)
```

<a id="sym-689323"></a>

## Metasound::FOperatorPool::RemoveOperatorsWithID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 599 · function

```
void Metasound::FOperatorPool::RemoveOperatorsWithID(const FOperatorPoolEntryID & InOperatorID)
```

AST · строки 599–641

```
601 Объявляет — using namespace UE::Tasks;
603 Если (IsStopping())
605   Завершает вызов без значения
608 Вызывает ExecuteTaskAsync([OperatorID = InOperatorID](FTaskId, TWeakPtr<FOperatorPool> WeakPoolPtr) { if (TSharedPtr<FOperatorPool> Pool = WeakPoolPtr.Pin()) { UE_LOGF(LogMetasoundGenerator, VeryVerbose, "Removing operators with ID %ls from operator pool", *OperatorID.ToString()); // Move operators out of the map while holding CritSec, then destroy // them after the lock is released. Operator dtors (e.g. // FEnvelopeFollowerGenerator::~) call OnAudioDeviceDestroyed.Remove(), // which acquires the TS delegate write lock. Destroying under CritSec // while the broadcast thread holds the read lock causes an A->B / B->A // deadlock. By moving first, CritSec is released before destruction. TArray<FOperatorAndInputs> OperatorsToDestroy; int32 NumRemoved = 0; { FScopeLock Lock(&Pool->CriticalSection); if (TArray<FOperatorAndInputs>* Found = Pool->Operators.Find(OperatorID)) { OperatorsToDestroy = MoveTemp(*Found); } Pool->Operators.Remove(OperatorID); NumRemoved = Pool->Stack.Remove(OperatorID); #if METASOUND_OPERATORCACHEPROFILER_ENABLED TRACE_COUNTER_SUBTRACT(MetaSound_OperatorPool_NumOperators, int64(NumRemoved)); Pool->CacheStatTracker->OnOperatorRemoved(OperatorID); #endif // #if METASOUND_OPERATORCACHEPROFILER_ENABLED } OperatorsToDestroy.Empty(); } })
```

<a id="sym-689324"></a>

## Metasound::FOperatorPool::RemoveOperatorsWithID::__anonb7c7fc990402

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 609 · function

```
Metasound::FOperatorPool::RemoveOperatorsWithID::__anonb7c7fc990402(FTaskId, TWeakPtr<FOperatorPool> WeakPoolPtr)
```

Лямбда AST · строки 609–640

```
608 Захват лямбды — [OperatorID = InOperatorID]
610 Если (TSharedPtr<FOperatorPool> Pool = WeakPoolPtr.Pin())
612   Вызывает UE_LOGF(LogMetasoundGenerator, VeryVerbose, "Removing operators with ID %ls from operator pool", *OperatorID.ToString())
620   Объявляет — TArray<FOperatorAndInputs> OperatorsToDestroy;
621   Объявляет — int32 NumRemoved = 0;
623   Объявляет — FScopeLock Lock(&Pool->CriticalSection);
624   Если (TArray<FOperatorAndInputs>* Found = Pool->Operators.Find(OperatorID))
626     Записывает в OperatorsToDestroy значение MoveTemp(*Found)
628   Вызывает Pool->Operators.Remove(OperatorID)
629   Записывает в NumRemoved значение Pool->Stack.Remove(OperatorID)
631   Ветка препроцессора — #if METASOUND_OPERATORCACHEPROFILER_ENABLED
632     Вызывает TRACE_COUNTER_SUBTRACT(MetaSound_OperatorPool_NumOperators, int64(NumRemoved))
634     Вызывает Pool->CacheStatTracker->OnOperatorRemoved(OperatorID)
638   Вызывает OperatorsToDestroy.Empty()
```

<a id="sym-689325"></a>

## Metasound::FOperatorPool::RemoveOperatorsWithAssetClassID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 643 · function

```
void Metasound::FOperatorPool::RemoveOperatorsWithAssetClassID(const FGuid & InAssetClassID)
```

AST · строки 643–658

```
645 Объявляет — FScopeLock Lock(&CriticalSection);
646 Объявляет — const FOperatorPoolEntryID* GraphIdPtr = AssetIdToGraphIdLookUp.Find(InAssetClassID);
647 Если (GraphIdPtr)
649   Если (GraphIdToAssetIdLookUp.Num(*GraphIdPtr) <= 1)
652     Вызывает RemoveOperatorsWithID(*GraphIdPtr)
655   Вызывает GraphIdToAssetIdLookUp.Remove(*GraphIdPtr, InAssetClassID)
656   Вызывает AssetIdToGraphIdLookUp.Remove(InAssetClassID)
```

<a id="sym-689326"></a>

## Metasound::FOperatorPool::SetMaxNumOperators

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 660 · function

```
void Metasound::FOperatorPool::SetMaxNumOperators(uint32 InMaxNumOperators)
```

AST · строки 660–673

```
662 Если (!IsStopping())
665   Объявляет — FScopeLock Lock(&CriticalSection);
666   Записывает в Settings.MaxNumOperators значение InMaxNumOperators
671   Вызывает Trim()
```

<a id="sym-689327"></a>

## Metasound::FOperatorPool::GetNumCachedOperatorsWithID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 675 · function

```
int32 Metasound::FOperatorPool::GetNumCachedOperatorsWithID(const FOperatorPoolEntryID & InOperatorID) const
```

AST · строки 675–684

```
677 Объявляет — FScopeLock Lock(&CriticalSection);
678 Если (TArray<FOperatorAndInputs> const* OperatorsWithID = Operators.Find(InOperatorID))
680   Возвращает OperatorsWithID->Num()
683 Возвращает 0
```

<a id="sym-689328"></a>

## Metasound::FOperatorPool::GetNumCachedOperatorsWithAssetClassID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 686 · function

```
int32 Metasound::FOperatorPool::GetNumCachedOperatorsWithAssetClassID(const FGuid & InAssetClassID) const
```

AST · строки 686–695

```
688 Объявляет — FScopeLock Lock(&CriticalSection);
689 Если (const FOperatorPoolEntryID* GraphIdPtr = AssetIdToGraphIdLookUp.Find(InAssetClassID))
691   Возвращает GetNumCachedOperatorsWithID(*GraphIdPtr)
694 Возвращает 0
```

<a id="sym-689329"></a>

## Metasound::FOperatorPool::AddAssetIdToGraphIdLookUpInternal

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 697 · function

```
void Metasound::FOperatorPool::AddAssetIdToGraphIdLookUpInternal(const FGuid & InAssetClassID,const FOperatorPoolEntryID & InOperatorID)
```

AST · строки 697–702

```
699 Объявляет — FScopeLock Lock(&CriticalSection);
700 Вызывает AssetIdToGraphIdLookUp.Add(InAssetClassID, InOperatorID)
701 Вызывает GraphIdToAssetIdLookUp.AddUnique(InOperatorID, InAssetClassID)
```

<a id="sym-689330"></a>

## Metasound::FOperatorPool::UpdateHitRateTracker

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 705 · function

```
void Metasound::FOperatorPool::UpdateHitRateTracker()
```

Передаёт управление HitRateTracker.Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 705–708

```
707 Вызывает HitRateTracker.Update()
```

<a id="sym-689331"></a>

## Metasound::FOperatorPool::Trim

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCache.cpp, строка 711 · function

```
void Metasound::FOperatorPool::Trim()
```

AST · строки 711–762

```
718 Объявляет — TArray<FOperatorAndInputs> TrimmedOperators;
720 Объявляет — FScopeLock Lock(&CriticalSection);
721 Объявляет — int32 NumToTrim = Stack.Num() - Settings.MaxNumOperators;
722 Если (NumToTrim > 0)
724   Вызывает TrimmedOperators.Reserve(NumToTrim)
725   Вызывает UE_LOGF(LogMetasoundGenerator, Verbose, "Trimming %d operators", NumToTrim)
726   Цикл — for (int32 i = 0; i < NumToTrim; i++)
728     Вызывает UE_LOGF(LogMetasoundGenerator, VeryVerbose, "Trimming operator with ID %ls", *Stack[i].ToString())
729     Объявляет — TArray<FOperatorAndInputs>* OperatorArray = Operators.Find(Stack[i]);
730     Если (ensure(OperatorArray))
732       Если (ensure(OperatorArray->Num() > 0))
734         Вызывает TrimmedOperators.Add(OperatorArray->Pop(EAllowShrinking::No))
735         Если (OperatorArray->Num() == 0)
737           Вызывает Operators.Remove(Stack[i])
739           Объявляет — TArray<FGuid> RelatedAssetIDs;
740           Вызывает GraphIdToAssetIdLookUp.MultiFind(Stack[i], RelatedAssetIDs)
742           Перебор — for (const FGuid& AssetID : RelatedAssetIDs)
744             Вызывает AssetIdToGraphIdLookUp.Remove(AssetID)
745             Вызывает GraphIdToAssetIdLookUp.Remove(Stack[i], AssetID)
749         Ветка препроцессора — #if METASOUND_OPERATORCACHEPROFILER_ENABLED
750           Вызывает CacheStatTracker->OnOperatorTrimmed(Stack[i])
755   Вызывает Stack.RemoveAt(0, NumToTrim)
756   Ветка препроцессора — #if METASOUND_OPERATORCACHEPROFILER_ENABLED
757     Вызывает TRACE_COUNTER_SUBTRACT(MetaSound_OperatorPool_NumOperators, NumToTrim)
```

<a id="sym-689332"></a>

## Metasound::CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 12 · prototype

```
Metasound::CSV_DECLARE_CATEGORY_EXTERN(MetaSound_OperatorPool)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-689333"></a>

## Metasound::Engine::CSV_DEFINE_CATEGORY

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 17 · prototype

```
Metasound::Engine::CSV_DEFINE_CATEGORY(MetaSound_OperatorCacheUtilization,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-689334"></a>

## Metasound::Engine::CSV_DEFINE_CATEGORY

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 18 · prototype

```
Metasound::Engine::CSV_DEFINE_CATEGORY(MetaSound_AvailableCachedOperators,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-689335"></a>

## Metasound::Engine::CSV_DEFINE_CATEGORY

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 19 · prototype

```
Metasound::Engine::CSV_DEFINE_CATEGORY(Metasound_OperatorCacheMiss,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-689336"></a>

## Metasound::Engine::FOperatorCacheStatTracker::FOperatorCacheStatTracker

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 37 · function

```
Metasound::Engine::FOperatorCacheStatTracker::FOperatorCacheStatTracker()
```

AST · строки 37–42

```
39 Ветка препроцессора — #if CSV_PROFILER_STATS
40   Записывает в CsvEndFrameDelegateHandle значение FCsvProfiler::Get()->OnCSVProfileEndFrame().AddRaw(this, &FOperatorCacheStatTracker::OnCsvProfileEndFrame)
```

<a id="sym-689337"></a>

## Metasound::Engine::FOperatorCacheStatTracker::~FOperatorCacheStatTracker

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 44 · function

```
Metasound::Engine::FOperatorCacheStatTracker::~FOperatorCacheStatTracker()
```

AST · строки 44–50

```
46 Ветка препроцессора — #if CSV_PROFILER_STATS
47   Вызывает FCsvProfiler::Get()->OnCSVProfileEndFrame().Remove(CsvEndFrameDelegateHandle)
48   Вызывает CsvEndFrameDelegateHandle.Reset()
```

<a id="sym-689338"></a>

## Metasound::Engine::FOperatorCacheStatTracker::RecordPreCacheRequest

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 52 · function

```
void Metasound::Engine::FOperatorCacheStatTracker::RecordPreCacheRequest(const FOperatorBuildData & BuildData,int32 NumInstancesToBuild,int32 NumInstancesInCache)
```

AST · строки 52–144

```
54 Если (BuildData.NumInstances <= 0)
56   Завершает вызов без значения
59 Объявляет — const FOperatorPoolEntryID EntryID{ BuildData.InitParams.Graph->GetInstanceID(), BuildData.InitParams.OperatorSettings };
61 Объявляет — FScopeLock Lock(&CriticalSection);
63 Если (FStatEntry* Entry = StatEntries.Find(EntryID))
65   Обновляет Entry->NumCacheSlots операцией += с NumInstancesToBuild
68   Вызывает UE_LOGF(LogMetasoundGenerator, Log, "Pre-cached MetaSound: %ls [Graph: %ls]. Added %d instances, Total: %d.", *BuildData.InitParams.AssetPath.ToString(), *Entry->GraphAssetPath.ToString(), NumInstancesToBuild, Entry->NumCacheSlots)
75 Иначе
77   Объявляет — FStatEntry& StatEntry = StatEntries.Add(EntryID, FStatEntry { .GraphAssetPath = BuildData.InitParams.Graph->GetAssetPath(), .NumInstancesBuilt = NumInstancesToBuild, .NumCacheSlots = NumInstancesToBuild });
84   Если (StatEntry.GraphAssetPath == BuildData.InitParams.AssetPath)
86     Вызывает UE_LOGF(LogMetasoundGenerator, Log, "Pre-cached MetaSound: %ls. Requested: %d, Built: %d.", *BuildData.InitParams.AssetPath.ToString(), BuildData.NumInstances, NumInstancesToBuild)
92   Иначе
95     Вызывает UE_LOGF(LogMetasoundGenerator, Log, "Pre-cached MetaSound: %ls [Graph: %ls] Requested: %d, Built: %d.", *BuildData.InitParams.AssetPath.ToString(), *StatEntry.GraphAssetPath.ToString(), BuildData.NumInstances, NumInstancesToBuild)
124 Объявляет — FStatEntry& StatEntry = StatEntries[EntryID];
125 Объявляет — const int32 ExpectedCacheSlots = NumInstancesToBuild + NumInstancesInCache;
128 Если (ExpectedCacheSlots > StatEntry.NumCacheSlots)
130   Объявляет — const int32 NumMissing = ExpectedCacheSlots - StatEntry.NumCacheSlots;
131   Вызывает UE_LOGF(LogMetasoundGenerator, Log, "FOperatorCacheStatTracker detected a cache slot mismatch for %ls. Have %d, expected %d. Updating to expected value.", *StatEntry.GraphAssetPath.ToString(), StatEntry.NumCacheSlots, ExpectedCacheSlots)
137   Записывает в StatEntry.NumCacheSlots значение ExpectedCacheSlots
138   Цикл — for (int32 Index = 0; Index < NumMissing; ++Index)
140     Вызывает OnOperatorAdded(EntryID)
```

<a id="sym-689339"></a>

## Metasound::Engine::FOperatorCacheStatTracker::RecordCacheEvent

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 146 · function

```
void Metasound::Engine::FOperatorCacheStatTracker::RecordCacheEvent(const FOperatorPoolEntryID & OperatorID,bool bCacheHit,const FOperatorContext & Context)
```

AST · строки 146–171

```
148 Если (!bCacheHit)
150   Ветка препроцессора — #if CSV_PROFILER_STATS
151     Если (Private::bMetasoundOperatorPoolCsvStatsEnabled && Private::CVarCacheMissCsvStatsEnabled->GetBool() && Context.GraphAssetPath.IsValid())
155       Вызывает RecordOperatorStat(Context.GraphAssetPath, CSV_CATEGORY_INDEX(Metasound_OperatorCacheMiss), 1, ECsvCustomStatOp::Accumulate)
158   Завершает вызов без значения
161 Объявляет — FScopeLock Lock(&CriticalSection);
163 Если (FStatEntry* StatEntry = StatEntries.Find(OperatorID))
165   Операция — --StatEntry->NumAvailableInCache
166   Вызывает ensure(StatEntry->NumAvailableInCache >= 0)
169 Операция — --NumInCache
170 Вызывает ensure(NumInCache >= 0)
```

<a id="sym-689340"></a>

## Metasound::Engine::FOperatorCacheStatTracker::OnOperatorAdded

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 173 · function

```
void Metasound::Engine::FOperatorCacheStatTracker::OnOperatorAdded(const FOperatorPoolEntryID & OperatorID)
```

AST · строки 173–183

```
175 Объявляет — FScopeLock Lock(&CriticalSection);
177 Если (FStatEntry* StatEntry = StatEntries.Find(OperatorID))
179   Операция — ++StatEntry->NumAvailableInCache
182 Операция — ++NumInCache
```

<a id="sym-689341"></a>

## Metasound::Engine::FOperatorCacheStatTracker::OnOperatorTrimmed

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 185 · function

```
void Metasound::Engine::FOperatorCacheStatTracker::OnOperatorTrimmed(const FOperatorPoolEntryID & OperatorID)
```

AST с фрагментами · строки 185–211

```
187 Объявляет — FScopeLock Lock(&CriticalSection);
189 Если (FStatEntry* StatEntry = StatEntries.Find(OperatorID))
191   Операция — --StatEntry->NumCacheSlots
192   Операция — --StatEntry->NumAvailableInCache
193   Вызывает ensure(StatEntry->NumCacheSlots >= 0)
194   Вызывает ensure(StatEntry->NumAvailableInCache >= 0)
196   Если (StatEntry->NumCacheSlots == 0)
198     Вызывает UE_LOGF(LogMetasoundGenerator, Log, "Evicted %ls from the Operator Pool.", *StatEntry->GraphAssetPath.ToString())
200   Иначе
202     Вызывает UE_LOGF(LogMetasoundGenerator, Log, "Trimmed 1 instance of %ls from the Operator Pool. %d instances remaining.", *StatEntry->GraphAssetPath.ToString(), StatEntry->NumCacheSlots)
209 Операция — --NumInCache
210 Вызывает ensure(NumInCache >= 0)
```

<a id="sym-689342"></a>

## Metasound::Engine::FOperatorCacheStatTracker::OnOperatorRemoved

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 213 · function

```
void Metasound::Engine::FOperatorCacheStatTracker::OnOperatorRemoved(const FOperatorPoolEntryID & OperatorID)
```

AST · строки 213–225

```
215 Объявляет — FScopeLock Lock(&CriticalSection);
217 Если (FStatEntry* StatEntry = StatEntries.Find(OperatorID))
219   Обновляет NumInCache операцией -= с StatEntry->NumAvailableInCache
222 Вызывает StatEntries.Remove(OperatorID)
224 Вызывает ensure(NumInCache >= 0)
```

<a id="sym-689343"></a>

## Metasound::Engine::FOperatorCacheStatTracker::OnCsvProfileEndFrame

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.cpp, строка 227 · function

```
void Metasound::Engine::FOperatorCacheStatTracker::OnCsvProfileEndFrame()
```

AST с фрагментами · строки 227–263

```
229 Ветка препроцессора — #if CSV_PROFILER_STATS
230   Если (!Private::bMetasoundOperatorPoolCsvStatsEnabled)
232     Завершает вызов без значения
235   Вызывает QUICK_SCOPE_CYCLE_COUNTER(OperatorCacheStatTracker_RecordStats)
237   Объявляет — FScopeLock Lock(&CriticalSection);
239   Вызывает CSV_CUSTOM_STAT(MetaSound_OperatorPool, TotalCachedOperators, NumInCache, ECsvCustomStatOp::Set)
241   Цикл — for (auto It = StatEntries.CreateIterator(); It; ++It)
243     Объявляет — const FOperatorPoolEntryID& PoolEntryID = It->Key;
244     Объявляет — FStatEntry& Entry = It->Value;
247     Если (Entry.NumCacheSlots <= 0)
249       Вызывает It.RemoveCurrent()
250       Переходит к следующей итерации — continue;
254     Если (ensure(Entry.NumCacheSlots > 0))
256       Вызывает RecordOperatorStat(Entry.GraphAssetPath, CSV_CATEGORY_INDEX(MetaSound_AvailableCachedOperators), Entry.NumAvailableInCache, ECsvCustomStatOp::Set)
258       Объявляет — const float UtilizationRatio = (Entry.NumCacheSlots - Entry.NumAvailableInCache) / static_cast<float>(Entry.NumCacheSlots);
259       Вызывает RecordOperatorStat(Entry.GraphAssetPath, CSV_CATEGORY_INDEX(MetaSound_OperatorCacheUtilization), UtilizationRatio, ECsvCustomStatOp::Set)
```

<a id="sym-689344"></a>

## Metasound::Engine::FOperatorCacheStatTracker::FOperatorCacheStatTracker

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.h, строка 23 · prototype

```
Metasound::Engine::FOperatorCacheStatTracker::FOperatorCacheStatTracker()
```

[Разбор связанной реализации](symbols-0690.md#sym-689336)

<a id="sym-689345"></a>

## Metasound::Engine::FOperatorCacheStatTracker::~FOperatorCacheStatTracker

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.h, строка 24 · prototype

```
Metasound::Engine::FOperatorCacheStatTracker::~FOperatorCacheStatTracker()
```

[Разбор связанной реализации](symbols-0690.md#sym-689337)

<a id="sym-689346"></a>

## Metasound::Engine::FOperatorCacheStatTracker::RecordPreCacheRequest

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.h, строка 27 · prototype

```
void Metasound::Engine::FOperatorCacheStatTracker::RecordPreCacheRequest(const FOperatorBuildData & BuildData,int32 NumInstancesToBuild,int32 NumInstancesInCache)
```

[Разбор связанной реализации](symbols-0690.md#sym-689338)

Комментарий исходника

```
Called when we're pre-caching an operator. Called before AddOperator.
```

<a id="sym-689347"></a>

## Metasound::Engine::FOperatorCacheStatTracker::RecordCacheEvent

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.h, строка 28 · prototype

```
void Metasound::Engine::FOperatorCacheStatTracker::RecordCacheEvent(const FOperatorPoolEntryID & OperatorID,bool bCacheHit,const FOperatorContext & Context)
```

[Разбор связанной реализации](symbols-0690.md#sym-689339)

<a id="sym-689348"></a>

## Metasound::Engine::FOperatorCacheStatTracker::OnOperatorAdded

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.h, строка 29 · prototype

```
void Metasound::Engine::FOperatorCacheStatTracker::OnOperatorAdded(const FOperatorPoolEntryID & OperatorID)
```

[Разбор связанной реализации](symbols-0690.md#sym-689340)

<a id="sym-689349"></a>

## Metasound::Engine::FOperatorCacheStatTracker::OnOperatorTrimmed

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.h, строка 30 · prototype

```
void Metasound::Engine::FOperatorCacheStatTracker::OnOperatorTrimmed(const FOperatorPoolEntryID & OperatorID)
```

[Разбор связанной реализации](symbols-0690.md#sym-689341)

<a id="sym-689350"></a>

## Metasound::Engine::FOperatorCacheStatTracker::OnOperatorRemoved

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.h, строка 31 · prototype

```
void Metasound::Engine::FOperatorCacheStatTracker::OnOperatorRemoved(const FOperatorPoolEntryID & OperatorID)
```

[Разбор связанной реализации](symbols-0690.md#sym-689342)

<a id="sym-689351"></a>

## Metasound::Engine::FOperatorCacheStatTracker::OnCsvProfileEndFrame

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Private/MetasoundOperatorCacheStatTracker.h, строка 34 · prototype

```
void Metasound::Engine::FOperatorCacheStatTracker::OnCsvProfileEndFrame()
```

[Разбор связанной реализации](symbols-0690.md#sym-689343)

<a id="sym-689352"></a>

## Metasound::MetasoundGeneratorPrivate::FParameterPackSetter::FParameterPackSetter

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 63 · function

```
Metasound::MetasoundGeneratorPrivate::FParameterPackSetter::FParameterPackSetter(FName InDataType,void * InDestination,const Frontend::IParameterAssignmentFunction & InSetter)
```

AST · строки 63–67

```
64 Инициализирует — : DataType(InDataType) , Destination(InDestination) , Setter(InSetter)
67 Пустое тело функции.
```

<a id="sym-689353"></a>

## Metasound::MetasoundGeneratorPrivate::FParameterPackSetter::SetParameterWithPayload

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 68 · function

```
void Metasound::MetasoundGeneratorPrivate::FParameterPackSetter::SetParameterWithPayload(const void * ParameterPayload) const
```

Передаёт управление Setter с аргументами ParameterPayload, Destination. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает Setter(ParameterPayload, Destination)
```

<a id="sym-689354"></a>

## Metasound::FOperatorPoolEntryID::FOperatorPoolEntryID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 97 · prototype

```
UE_API Metasound::FOperatorPoolEntryID::FOperatorPoolEntryID(FGuid InOperatorID,FOperatorSettings InSettings)
```

[Разбор связанной реализации](symbols-0690.md#sym-689304)

Комментарий исходника

```
Construct an ID

InOperatorID - ID of the operator.
InSettings - Operator settings used to create the operator.
```

<a id="sym-689355"></a>

## Metasound::FOperatorPoolEntryID::ToString

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 99 · prototype

```
UE_API FString Metasound::FOperatorPoolEntryID::ToString() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689305)

<a id="sym-689356"></a>

## Metasound::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 103 · function

```
uint32 Metasound::GetTypeHash(const FOperatorPoolEntryID & InID)
```

AST · строки 103–106

```
105 Возвращает HashCombineFast(GetTypeHash(InID.OperatorID), GetTypeHash(InID.OperatorSettings))
```

<a id="sym-689357"></a>

## Metasound::FGeneratorInitParams::Reset

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 134 · prototype

```
UE_API void Metasound::FGeneratorInitParams::Reset(FGeneratorInitParams & InParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689149)

<a id="sym-689358"></a>

## Metasound::DECLARE_TS_MULTICAST_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 159 · prototype

```
Metasound::DECLARE_TS_MULTICAST_DELEGATE(FOnSetGraph)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-689359"></a>

## Metasound::FMetasoundGenerator::FMetasoundGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 174 · prototype

```
UE_API Metasound::FMetasoundGenerator::FMetasoundGenerator(const FOperatorSettings & InOperatorSettings)
```

[Разбор связанной реализации](symbols-0690.md#sym-689151)

<a id="sym-689360"></a>

## Metasound::FMetasoundGenerator::~FMetasoundGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 176 · prototype

```
UE_API Metasound::FMetasoundGenerator::~FMetasoundGenerator()
```

[Разбор связанной реализации](symbols-0690.md#sym-689152)

<a id="sym-689361"></a>

## Metasound::FMetasoundGenerator::SetInputValue

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 184 · function

```
void Metasound::FMetasoundGenerator::SetInputValue(const FVertexName & InName,DataType InData)
```

AST · строки 184–190

```
186 Если (const FAnyDataReference* Ref = VertexInterfaceData.GetInputs().FindDataReference(InName))
188   Записывает в *(Ref->GetDataWriteReference<typename TDecay<DataType>::Type>()) значение InData
```

<a id="sym-689362"></a>

## Metasound::FMetasoundGenerator::ApplyToInputValue

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 198 · function

```
void Metasound::FMetasoundGenerator::ApplyToInputValue(const FVertexName & InName,TFunctionRef<void (DataType &)> InFunc)
```

AST · строки 198–204

```
200 Если (const FAnyDataReference* Ref = VertexInterfaceData.GetInputs().FindDataReference(InName))
202   Вызывает InFunc(*(Ref->GetDataWriteReference<typename TDecay<DataType>::Type>()))
```

<a id="sym-689363"></a>

## Metasound::FMetasoundGenerator::QueueParameterPack

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 206 · prototype

```
UE_API void Metasound::FMetasoundGenerator::QueueParameterPack(TSharedPtr<FMetasoundParameterPackStorage> ParameterPack)
```

[Разбор связанной реализации](symbols-0690.md#sym-689165)

<a id="sym-689364"></a>

## Metasound::FMetasoundGenerator::GetInputWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 217 · function

```
TOptional<TDataWriteReference<DataType>> Metasound::FMetasoundGenerator::GetInputWriteReference(const FVertexName InputName)
```

AST · строки 217–227

```
219 Объявляет — TOptional<TDataWriteReference<DataType>> WriteRef;
221 Если (const FAnyDataReference* Ref = VertexInterfaceData.GetInputs().FindDataReference(InputName))
223   Записывает в WriteRef значение Ref->GetDataWriteReference<typename TDecay<DataType>::Type>()
226 Возвращает WriteRef
```

<a id="sym-689365"></a>

## Metasound::FMetasoundGenerator::GetOutputReadReference

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 238 · function

```
TOptional<TDataReadReference<DataType>> Metasound::FMetasoundGenerator::GetOutputReadReference(const FVertexName OutputName)
```

AST · строки 238–248

```
240 Объявляет — TOptional<TDataReadReference<DataType>> ReadRef;
242 Если (const FAnyDataReference* Ref = VertexInterfaceData.GetOutputs().FindDataReference(OutputName))
244   Записывает в ReadRef значение Ref->GetDataReadReference<typename TDecay<DataType>::Type>()
247 Возвращает ReadRef
```

<a id="sym-689366"></a>

## Metasound::FMetasoundGenerator::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 250 · prototype

```
Metasound::FMetasoundGenerator::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnVertexInterfaceDataUpdated,FVertexInterfaceData)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-689367"></a>

## Metasound::FMetasoundGenerator::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 253 · prototype

```
Metasound::FMetasoundGenerator::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnVertexInterfaceDataUpdatedWithChanges,const TArray<FVertexInterfaceChange> &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-689368"></a>

## Metasound::FMetasoundGenerator::AddOutputVertexAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 261 · prototype

```
UE_API void Metasound::FMetasoundGenerator::AddOutputVertexAnalyzer(const Frontend::FAnalyzerAddress & AnalyzerAddress)
```

[Разбор связанной реализации](symbols-0690.md#sym-689168)

Комментарий исходника

```
Add a vertex analyzer for a named output with the given address info.

@param AnalyzerAddress - Address information for the analyzer
```

<a id="sym-689369"></a>

## Metasound::FMetasoundGenerator::RemoveOutputVertexAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 268 · prototype

```
UE_API void Metasound::FMetasoundGenerator::RemoveOutputVertexAnalyzer(const Frontend::FAnalyzerAddress & AnalyzerAddress)
```

[Разбор связанной реализации](symbols-0690.md#sym-689172)

Комментарий исходника

```
Remove a vertex analyzer for a named output

@param AnalyzerAddress - Address information for the analyzer
```

<a id="sym-689370"></a>

## Metasound::FMetasoundGenerator::DECLARE_TS_MULTICAST_DELEGATE_FourParams

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 270 · prototype

```
Metasound::FMetasoundGenerator::DECLARE_TS_MULTICAST_DELEGATE_FourParams(FOnOutputChanged,FName,FName,FName,TSharedPtr<IOutputStorage>)
```

[Одноимённые определения макроса](macros.md#macro-376)

<a id="sym-689371"></a>

## Metasound::FMetasoundGenerator::GetNumChannels

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 274 · prototype

```
UE_API int32 Metasound::FMetasoundGenerator::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689166)

Комментарий исходника

```
Return the number of audio channels.
```

<a id="sym-689372"></a>

## Metasound::FMetasoundGenerator::OnGenerateAudio

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 277 · prototype

```
UE_API int32 Metasound::FMetasoundGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-0690.md#sym-689175)

Комментарий исходника

```
~ Begin FSoundGenerator
```

<a id="sym-689373"></a>

## Metasound::FMetasoundGenerator::GetDesiredNumSamplesToRenderPerCallback

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 278 · prototype

```
UE_API int32 Metasound::FMetasoundGenerator::GetDesiredNumSamplesToRenderPerCallback() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689176)

<a id="sym-689374"></a>

## Metasound::FMetasoundGenerator::IsFinished

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 279 · prototype

```
UE_API bool Metasound::FMetasoundGenerator::IsFinished() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689177)

<a id="sym-689375"></a>

## Metasound::FMetasoundGenerator::GetRelativeRenderCost

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 280 · prototype

```
UE_API float Metasound::FMetasoundGenerator::GetRelativeRenderCost() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689179)

<a id="sym-689376"></a>

## Metasound::FMetasoundGenerator::EnableRuntimeRenderTiming

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 287 · function

```
void Metasound::FMetasoundGenerator::EnableRuntimeRenderTiming(bool Enable)
```

Выполняет присваивание bDoRuntimeRenderTiming из Enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–287

```
287 Записывает в bDoRuntimeRenderTiming значение Enable
```

<a id="sym-689377"></a>

## Metasound::FMetasoundGenerator::GetCPUCoreUtilization

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 290 · prototype

```
UE_API double Metasound::FMetasoundGenerator::GetCPUCoreUtilization() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689178)

Комментарий исходника

```
Fraction of a single CPU core used to render audio on a scale of 0.0 to 1.0
```

<a id="sym-689378"></a>

## Metasound::FMetasoundGenerator::AddGraphSetCallback

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 296 · prototype

```
UE_API FDelegateHandle Metasound::FMetasoundGenerator::AddGraphSetCallback(FOnSetGraph::FDelegate && Delegate)
```

[Разбор связанной реализации](symbols-0690.md#sym-689153)

Комментарий исходника

```
Called when a new graph has been "compiled" and set up as this generator's graph.
Note: We don't allow direct assignment to the FOnSetGraph delegate
because we want to give the Delegate an initial immediate callback if the generator
already has a graph.
```

<a id="sym-689379"></a>

## Metasound::FMetasoundGenerator::RemoveGraphSetCallback

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 297 · prototype

```
UE_API bool Metasound::FMetasoundGenerator::RemoveGraphSetCallback(const FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0690.md#sym-689157)

<a id="sym-689380"></a>

## Metasound::FMetasoundGenerator::OnNextBuffer

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 302 · function

```
void Metasound::FMetasoundGenerator::OnNextBuffer(TFunction<void (FMetasoundGenerator &)> Command)
```

AST · строки 302–305

```
304 Вызывает SynthCommand([this, Command = MoveTemp(Command)]() { Command(*this); })
```

<a id="sym-689381"></a>

## Metasound::FMetasoundGenerator::OnNextBuffer::__anon8ba03c490102

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 304 · function

```
Metasound::FMetasoundGenerator::OnNextBuffer::__anon8ba03c490102()
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — [this, Command = MoveTemp(Command)]
304 Вызывает Command(*this)
```

<a id="sym-689382"></a>

## Metasound::FMetasoundGenerator::InitBase

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 309 · prototype

```
UE_API void Metasound::FMetasoundGenerator::InitBase(FGeneratorInitParams & InInitParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689156)

<a id="sym-689383"></a>

## Metasound::FMetasoundGenerator::SetGraph

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 313 · prototype

```
UE_API void Metasound::FMetasoundGenerator::SetGraph(TUniquePtr<MetasoundGeneratorPrivate::FMetasoundGeneratorData> && InData,bool bTriggerGraph)
```

[Разбор связанной реализации](symbols-0690.md#sym-689161)

Комментарий исходника

```
SetGraph directly sets graph. Callers must ensure that no race conditions exist.
```

<a id="sym-689384"></a>

## Metasound::FMetasoundGenerator::ReleaseGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 316 · prototype

```
UE_API TUniquePtr<IOperator> Metasound::FMetasoundGenerator::ReleaseGraphOperator()
```

[Разбор связанной реализации](symbols-0690.md#sym-689162)

<a id="sym-689385"></a>

## Metasound::FMetasoundGenerator::ReleaseInputVertexData

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 317 · prototype

```
UE_API FInputVertexInterfaceData Metasound::FMetasoundGenerator::ReleaseInputVertexData()
```

[Разбор связанной реализации](symbols-0690.md#sym-689163)

<a id="sym-689386"></a>

## Metasound::FMetasoundGenerator::ClearGraph

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 325 · prototype

```
UE_API void Metasound::FMetasoundGenerator::ClearGraph()
```

[Разбор связанной реализации](symbols-0690.md#sym-689164)

Комментарий исходника

```
Release the graph operator and remove any references to data owned by
the graph operator.
```

<a id="sym-689387"></a>

## Metasound::FMetasoundGenerator::UpdateGraphIfPending

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 326 · prototype

```
UE_API bool Metasound::FMetasoundGenerator::UpdateGraphIfPending()
```

[Разбор связанной реализации](symbols-0690.md#sym-689160)

<a id="sym-689388"></a>

## Metasound::FMetasoundGenerator::SetPendingGraphBuildFailed

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 334 · prototype

```
UE_API void Metasound::FMetasoundGenerator::SetPendingGraphBuildFailed()
```

[Разбор связанной реализации](symbols-0690.md#sym-689159)

<a id="sym-689389"></a>

## Metasound::FMetasoundGenerator::SetPendingGraph

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 343 · prototype

```
UE_API void Metasound::FMetasoundGenerator::SetPendingGraph(MetasoundGeneratorPrivate::FMetasoundGeneratorData && InData,bool bTriggerGraph)
```

[Разбор связанной реализации](symbols-0690.md#sym-689158)

Комментарий исходника

```
Update the current graph operator with a new graph operator. The number of channels
of InGraphOutputAudioRef must match the existing number of channels reported by
GetNumChannels() in order for this function to successfully replace the graph operator.

@param InData - Metasound data of built graph.
@param bTriggerGraph - If true, "OnPlay" will be triggered on the new graph.
```

<a id="sym-689390"></a>

## Metasound::FMetasoundGenerator::FillWithBuffer

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 347 · prototype

```
UE_API int32 Metasound::FMetasoundGenerator::FillWithBuffer(const Audio::FAlignedFloatBuffer & InBuffer,float * OutAudio,int32 MaxNumOutputSamples)
```

[Разбор связанной реализации](symbols-0690.md#sym-689180)

Комментарий исходника

```
Fill OutAudio with data in InBuffer, up to maximum number of samples.
Returns the number of samples used.
```

<a id="sym-689391"></a>

## Metasound::FMetasoundGenerator::InterleaveGeneratedAudio

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 350 · prototype

```
UE_API void Metasound::FMetasoundGenerator::InterleaveGeneratedAudio()
```

[Разбор связанной реализации](symbols-0690.md#sym-689181)

Комментарий исходника

```
Metasound creates deinterleaved audio while sound generator requires interleaved audio.
```

<a id="sym-689392"></a>

## Metasound::FMetasoundGenerator::ApplyPendingUpdatesToInputs

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 352 · prototype

```
UE_API void Metasound::FMetasoundGenerator::ApplyPendingUpdatesToInputs()
```

[Разбор связанной реализации](symbols-0690.md#sym-689182)

<a id="sym-689393"></a>

## Metasound::FMetasoundGenerator::HandleRenderTimingEnableDisable

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 354 · prototype

```
UE_API void Metasound::FMetasoundGenerator::HandleRenderTimingEnableDisable()
```

[Разбор связанной реализации](symbols-0690.md#sym-689184)

<a id="sym-689394"></a>

## Metasound::FMetasoundConstGraphGenerator::FMetasoundConstGraphGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 436 · prototype

```
UE_API Metasound::FMetasoundConstGraphGenerator::FMetasoundConstGraphGenerator(FGeneratorInitParams && InParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689185)

<a id="sym-689395"></a>

## Metasound::FMetasoundConstGraphGenerator::FMetasoundConstGraphGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 438 · prototype

```
UE_API Metasound::FMetasoundConstGraphGenerator::FMetasoundConstGraphGenerator(const FOperatorSettings & InOperatorSettings)
```

[Разбор связанной реализации](symbols-0690.md#sym-689186)

<a id="sym-689396"></a>

## Metasound::FMetasoundConstGraphGenerator::Init

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 440 · prototype

```
UE_API void Metasound::FMetasoundConstGraphGenerator::Init(FGeneratorInitParams && InParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689187)

<a id="sym-689397"></a>

## Metasound::FMetasoundConstGraphGenerator::~FMetasoundConstGraphGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 442 · prototype

```
UE_API Metasound::FMetasoundConstGraphGenerator::~FMetasoundConstGraphGenerator()
```

[Разбор связанной реализации](symbols-0690.md#sym-689188)

<a id="sym-689398"></a>

## Metasound::FMetasoundConstGraphGenerator::BuildGraph

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 446 · prototype

```
UE_API void Metasound::FMetasoundConstGraphGenerator::BuildGraph(FGeneratorInitParams && InInitParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689191)

<a id="sym-689399"></a>

## Metasound::FMetasoundConstGraphGenerator::TryUseCachedOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 447 · prototype

```
UE_API bool Metasound::FMetasoundConstGraphGenerator::TryUseCachedOperator(FGeneratorInitParams & InParams,bool bTriggerGenerator)
```

[Разбор связанной реализации](symbols-0690.md#sym-689189)

<a id="sym-689400"></a>

## Metasound::FMetasoundConstGraphGenerator::ReleaseOperatorToCache

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 448 · prototype

```
UE_API void Metasound::FMetasoundConstGraphGenerator::ReleaseOperatorToCache()
```

[Разбор связанной реализации](symbols-0690.md#sym-689190)

<a id="sym-689401"></a>

## Metasound::FMetasoundDynamicGraphGeneratorInitParams::Reset

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 459 · prototype

```
UE_API void Metasound::FMetasoundDynamicGraphGeneratorInitParams::Reset(FMetasoundDynamicGraphGeneratorInitParams & InParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689150)

<a id="sym-689402"></a>

## Metasound::FMetasoundDynamicGraphGenerator::FMetasoundDynamicGraphGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 473 · prototype

```
UE_API Metasound::FMetasoundDynamicGraphGenerator::FMetasoundDynamicGraphGenerator(const FOperatorSettings & InOperatorSettings)
```

[Разбор связанной реализации](symbols-0690.md#sym-689192)

Комментарий исходника

```
Create the generator with a graph operator and an output audio reference.

@param InParams - The generator initialization parameters
```

<a id="sym-689403"></a>

## Metasound::FMetasoundDynamicGraphGenerator::Init

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 475 · prototype

```
UE_API void Metasound::FMetasoundDynamicGraphGenerator::Init(FMetasoundDynamicGraphGeneratorInitParams && InParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689194)

<a id="sym-689404"></a>

## Metasound::FMetasoundDynamicGraphGenerator::~FMetasoundDynamicGraphGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 477 · prototype

```
UE_API Metasound::FMetasoundDynamicGraphGenerator::~FMetasoundDynamicGraphGenerator()
```

[Разбор связанной реализации](symbols-0690.md#sym-689193)

<a id="sym-689405"></a>

## Metasound::FMetasoundDynamicGraphGenerator::OnInputAdded

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 480 · prototype

```
UE_API void Metasound::FMetasoundDynamicGraphGenerator::OnInputAdded(const FVertexName & InVertexName,const FInputVertexInterfaceData & InInputData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689196)

Комментарий исходника

```
The callbacks are executed when the equivalent change happens on the owned dynamic operator.
```

<a id="sym-689406"></a>

## Metasound::FMetasoundDynamicGraphGenerator::OnInputRemoved

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 481 · prototype

```
UE_API void Metasound::FMetasoundDynamicGraphGenerator::OnInputRemoved(const FVertexName & InVertexName,const FInputVertexInterfaceData & InInputData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689197)

<a id="sym-689407"></a>

## Metasound::FMetasoundDynamicGraphGenerator::OnOutputAdded

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 482 · prototype

```
UE_API void Metasound::FMetasoundDynamicGraphGenerator::OnOutputAdded(const FVertexName & InVertexName,const FOutputVertexInterfaceData & InOutputData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689198)

<a id="sym-689408"></a>

## Metasound::FMetasoundDynamicGraphGenerator::OnOutputUpdated

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 483 · prototype

```
UE_API void Metasound::FMetasoundDynamicGraphGenerator::OnOutputUpdated(const FVertexName & InVertexName,const FOutputVertexInterfaceData & InOutputData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689199)

<a id="sym-689409"></a>

## Metasound::FMetasoundDynamicGraphGenerator::OnOutputRemoved

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 484 · prototype

```
UE_API void Metasound::FMetasoundDynamicGraphGenerator::OnOutputRemoved(const FVertexName & InVertexName,const FOutputVertexInterfaceData & InOutputData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689200)

<a id="sym-689410"></a>

## Metasound::FMetasoundDynamicGraphGenerator::ReleaseGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 487 · prototype

```
UE_API TUniquePtr<IOperator> Metasound::FMetasoundDynamicGraphGenerator::ReleaseGraphOperator()
```

[Разбор связанной реализации](symbols-0690.md#sym-689201)

<a id="sym-689411"></a>

## Metasound::FMetasoundDynamicGraphGenerator::BuildGraph

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGenerator.h, строка 490 · prototype

```
void Metasound::FMetasoundDynamicGraphGenerator::BuildGraph(FMetasoundDynamicGraphGeneratorInitParams && InParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689195)

<a id="sym-689412"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGeneratorModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetasoundGenerator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-689413"></a>

## Metasound::IMetasoundGeneratorModule::GetOperatorPool

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGeneratorModule.h, строка 20 · prototype

```
TSharedPtr<FOperatorPool> Metasound::IMetasoundGeneratorModule::GetOperatorPool()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-689414"></a>

## Metasound::IMetasoundGeneratorModule::GetOperatorInstanceCounterManager

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundGeneratorModule.h, строка 21 · prototype

```
TSharedPtr<FConcurrentInstanceCounterManager> Metasound::IMetasoundGeneratorModule::GetOperatorInstanceCounterManager()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-689415"></a>

## Metasound::FConcurrentInstanceCounterManager::FConcurrentInstanceCounterManager

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 29 · prototype

```
Metasound::FConcurrentInstanceCounterManager::FConcurrentInstanceCounterManager(const FString InCategoryName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689270)

<a id="sym-689416"></a>

## Metasound::FConcurrentInstanceCounterManager::Increment

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 31 · prototype

```
void Metasound::FConcurrentInstanceCounterManager::Increment(const FTopLevelAssetPath & InstancePath)
```

[Разбор связанной реализации](symbols-0690.md#sym-689271)

<a id="sym-689417"></a>

## Metasound::FConcurrentInstanceCounterManager::Decrement

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 32 · prototype

```
void Metasound::FConcurrentInstanceCounterManager::Decrement(const FTopLevelAssetPath & InstancePath)
```

[Разбор связанной реализации](symbols-0690.md#sym-689272)

<a id="sym-689418"></a>

## Metasound::FConcurrentInstanceCounterManager::GetCountForPath

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 34 · prototype

```
int64 Metasound::FConcurrentInstanceCounterManager::GetCountForPath(const FTopLevelAssetPath & InPath)
```

[Разбор связанной реализации](symbols-0690.md#sym-689273)

<a id="sym-689419"></a>

## Metasound::FConcurrentInstanceCounterManager::GetPeakCountForPath

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 35 · prototype

```
int64 Metasound::FConcurrentInstanceCounterManager::GetPeakCountForPath(const FTopLevelAssetPath & InPath)
```

[Разбор связанной реализации](symbols-0690.md#sym-689274)

<a id="sym-689420"></a>

## Metasound::FConcurrentInstanceCounterManager::VisitStats

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 37 · prototype

```
void Metasound::FConcurrentInstanceCounterManager::VisitStats(TFunctionRef<void (const FTopLevelAssetPath &,int64)> Visitor)
```

[Разбор связанной реализации](symbols-0690.md#sym-689275)

<a id="sym-689421"></a>

## Metasound::FConcurrentInstanceCounterManager::FStats::FStats

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 44 · prototype

```
Metasound::FConcurrentInstanceCounterManager::FStats::FStats(const FString & InCategoryName,const FTopLevelAssetPath & InPath)
```

[Разбор связанной реализации](symbols-0690.md#sym-689276)

<a id="sym-689422"></a>

## Metasound::FConcurrentInstanceCounterManager::FStats::Increment

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 49 · prototype

```
void Metasound::FConcurrentInstanceCounterManager::FStats::Increment()
```

[Разбор связанной реализации](symbols-0690.md#sym-689277)

<a id="sym-689423"></a>

## Metasound::FConcurrentInstanceCounterManager::FStats::Decrement

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 50 · prototype

```
void Metasound::FConcurrentInstanceCounterManager::FStats::Decrement()
```

[Разбор связанной реализации](symbols-0690.md#sym-689278)

<a id="sym-689424"></a>

## Metasound::FConcurrentInstanceCounterManager::FStats::GetCount

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 52 · prototype

```
int64 Metasound::FConcurrentInstanceCounterManager::FStats::GetCount() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689279)

<a id="sym-689425"></a>

## Metasound::FConcurrentInstanceCounterManager::FStats::GetPeakCount

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 53 · prototype

```
int64 Metasound::FConcurrentInstanceCounterManager::FStats::GetPeakCount() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689280)

<a id="sym-689426"></a>

## Metasound::FConcurrentInstanceCounterManager::GetOrAddStats

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 61 · prototype

```
FStats & Metasound::FConcurrentInstanceCounterManager::GetOrAddStats(const FTopLevelAssetPath & AssetPath)
```

[Разбор связанной реализации](symbols-0690.md#sym-689281)

<a id="sym-689427"></a>

## Metasound::FConcurrentInstanceCounter::FConcurrentInstanceCounter

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 75 · prototype

```
Metasound::FConcurrentInstanceCounter::FConcurrentInstanceCounter()
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-689428"></a>

## Metasound::FConcurrentInstanceCounter::FConcurrentInstanceCounter

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 76 · prototype

```
Metasound::FConcurrentInstanceCounter::FConcurrentInstanceCounter(TSharedPtr<FConcurrentInstanceCounterManager> InCounterManager)
```

[Разбор связанной реализации](symbols-0690.md#sym-689282)

<a id="sym-689429"></a>

## Metasound::FConcurrentInstanceCounter::FConcurrentInstanceCounter

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 77 · prototype

```
Metasound::FConcurrentInstanceCounter::FConcurrentInstanceCounter(const FTopLevelAssetPath & InPath,TSharedPtr<FConcurrentInstanceCounterManager> InCounterManager)
```

[Разбор связанной реализации](symbols-0690.md#sym-689283)

<a id="sym-689430"></a>

## Metasound::FConcurrentInstanceCounter::~FConcurrentInstanceCounter

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 80 · prototype

```
Metasound::FConcurrentInstanceCounter::~FConcurrentInstanceCounter()
```

[Разбор связанной реализации](symbols-0690.md#sym-689284)

Комментарий исходника

```
dtor
```

<a id="sym-689431"></a>

## Metasound::FConcurrentInstanceCounter::Init

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 83 · prototype

```
void Metasound::FConcurrentInstanceCounter::Init(const FTopLevelAssetPath & InPath)
```

[Разбор связанной реализации](symbols-0690.md#sym-689285)

Комментарий исходника

```
for non-RAII clients
```

<a id="sym-689432"></a>

## Metasound::FConcurrentInstanceCounter::GetManagerChecked

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundInstanceCounter.h, строка 86 · prototype

```
FConcurrentInstanceCounterManager & Metasound::FConcurrentInstanceCounter::GetManagerChecked()
```

[Разбор связанной реализации](symbols-0690.md#sym-689286)

<a id="sym-689433"></a>

## Metasound::Engine::RecordOperatorStat

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 29 · prototype

```
void Metasound::Engine::RecordOperatorStat(const FTopLevelAssetPath & InAssetPath,int32 CategoryIndex,int32 Value,ECsvCustomStatOp StatOp)
```

[Разбор связанной реализации](symbols-0690.md#sym-689299)

<a id="sym-689434"></a>

## Metasound::Engine::RecordOperatorStat

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 30 · prototype

```
void Metasound::Engine::RecordOperatorStat(const FTopLevelAssetPath & InAssetPath,int32 CategoryIndex,float Value,ECsvCustomStatOp StatOp)
```

[Разбор связанной реализации](symbols-0690.md#sym-689300)

<a id="sym-689435"></a>

## Metasound::Engine::RecordOperatorStat

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 31 · prototype

```
void Metasound::Engine::RecordOperatorStat(const FTopLevelAssetPath & InAssetPath,int32 CategoryIndex,double Value,ECsvCustomStatOp StatOp)
```

[Разбор связанной реализации](symbols-0690.md#sym-689301)

<a id="sym-689436"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::FWindowedHitRate

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 41 · prototype

```
Metasound::OperatorPoolPrivate::FWindowedHitRate::FWindowedHitRate()
```

[Разбор связанной реализации](symbols-0690.md#sym-689290)

Комментарий исходника

```
ctor
```

<a id="sym-689437"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::Update

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 42 · prototype

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::Update()
```

[Разбор связанной реализации](symbols-0690.md#sym-689291)

<a id="sym-689438"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::AddHit

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 43 · prototype

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::AddHit()
```

[Разбор связанной реализации](symbols-0690.md#sym-689292)

<a id="sym-689439"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::AddMiss

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 44 · prototype

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::AddMiss()
```

[Разбор связанной реализации](symbols-0690.md#sym-689293)

<a id="sym-689440"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::FirstUpdate

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 66 · prototype

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::FirstUpdate()
```

[Разбор связанной реализации](symbols-0690.md#sym-689295)

<a id="sym-689441"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::SetWindowLength

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 67 · prototype

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::SetWindowLength(const float InNewLengthSeconds)
```

[Разбор связанной реализации](symbols-0690.md#sym-689294)

<a id="sym-689442"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::ExpireResult

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 68 · prototype

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::ExpireResult(const IntermediateResult & InResultToExpire)
```

[Разбор связанной реализации](symbols-0690.md#sym-689296)

<a id="sym-689443"></a>

## Metasound::OperatorPoolPrivate::FWindowedHitRate::TickResults

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 69 · prototype

```
void Metasound::OperatorPoolPrivate::FWindowedHitRate::TickResults(const float DeltaTimeSeconds)
```

[Разбор связанной реализации](symbols-0690.md#sym-689297)

<a id="sym-689444"></a>

## Metasound::FOperatorBuildData::FOperatorBuildData

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 93 · prototype

```
Metasound::FOperatorBuildData::FOperatorBuildData()
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-689445"></a>

## Metasound::FOperatorBuildData::FOperatorBuildData

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 94 · prototype

```
UE_API Metasound::FOperatorBuildData::FOperatorBuildData(FGeneratorInitParams && InInitParams,Frontend::FGraphRegistryKey InRegistryKey,FGuid InAssetID,int32 InNumInstances=1,bool bInTouchExisting=false)
```

[Разбор связанной реализации](symbols-0690.md#sym-689302)

<a id="sym-689446"></a>

## Metasound::FOperatorContext::FromInitParams

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 113 · prototype

```
UE_API FOperatorContext Metasound::FOperatorContext::FromInitParams(const FGeneratorInitParams & InParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689303)

<a id="sym-689447"></a>

## Metasound::FOperatorPool::FOperatorPool

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 122 · prototype

```
UE_API Metasound::FOperatorPool::FOperatorPool(FOperatorPoolSettings InSettings={ })
```

[Разбор связанной реализации](symbols-0690.md#sym-689308)

<a id="sym-689448"></a>

## Metasound::FOperatorPool::~FOperatorPool

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 123 · prototype

```
UE_API Metasound::FOperatorPool::~FOperatorPool()
```

[Разбор связанной реализации](symbols-0690.md#sym-689309)

<a id="sym-689449"></a>

## Metasound::FOperatorPool::ClaimOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 125 · prototype

```
UE_API FOperatorAndInputs Metasound::FOperatorPool::ClaimOperator(const FOperatorPoolEntryID & InOperatorID,const FOperatorContext & InContext)
```

[Разбор связанной реализации](symbols-0690.md#sym-689310)

<a id="sym-689450"></a>

## Metasound::FOperatorPool::AddOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 127 · prototype

```
UE_API void Metasound::FOperatorPool::AddOperator(const FOperatorPoolEntryID & InOperatorID,TUniquePtr<IOperator> && InOperator,FInputVertexInterfaceData && InputData,TSharedPtr<FGraphRenderCost> && InRenderCost={})
```

[Разбор связанной реализации](symbols-0690.md#sym-689311)

<a id="sym-689451"></a>

## Metasound::FOperatorPool::AddOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 128 · prototype

```
UE_API void Metasound::FOperatorPool::AddOperator(const FOperatorPoolEntryID & InOperatorID,FOperatorAndInputs && OperatorAndInputs)
```

[Разбор связанной реализации](symbols-0690.md#sym-689314)

<a id="sym-689452"></a>

## Metasound::FOperatorPool::BuildAndAddOperator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 130 · prototype

```
UE_API void Metasound::FOperatorPool::BuildAndAddOperator(TUniquePtr<FOperatorBuildData> InBuildData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689319)

<a id="sym-689453"></a>

## Metasound::FOperatorPool::TouchOperators

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 132 · prototype

```
UE_API void Metasound::FOperatorPool::TouchOperators(const FOperatorPoolEntryID & InOperatorID,int32 NumToTouch=1)
```

[Разбор связанной реализации](symbols-0690.md#sym-689321)

<a id="sym-689454"></a>

## Metasound::FOperatorPool::TouchOperatorsViaAssetClassID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 133 · prototype

```
UE_API void Metasound::FOperatorPool::TouchOperatorsViaAssetClassID(const FGuid & InAssetClassID,int32 NumToTouch=1)
```

[Разбор связанной реализации](symbols-0690.md#sym-689322)

<a id="sym-689455"></a>

## Metasound::FOperatorPool::IsStopping

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 135 · prototype

```
UE_API bool Metasound::FOperatorPool::IsStopping() const
```

[Разбор связанной реализации](symbols-0690.md#sym-689317)

<a id="sym-689456"></a>

## Metasound::FOperatorPool::RemoveOperatorsWithID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 137 · prototype

```
UE_API void Metasound::FOperatorPool::RemoveOperatorsWithID(const FOperatorPoolEntryID & InOperatorID)
```

[Разбор связанной реализации](symbols-0690.md#sym-689323)

<a id="sym-689457"></a>

## Metasound::FOperatorPool::RemoveOperatorsWithAssetClassID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 138 · prototype

```
UE_API void Metasound::FOperatorPool::RemoveOperatorsWithAssetClassID(const FGuid & InAssetClassID)
```

[Разбор связанной реализации](symbols-0690.md#sym-689325)

<a id="sym-689458"></a>

## Metasound::FOperatorPool::GetNumCachedOperatorsWithID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 140 · prototype

```
UE_API int32 Metasound::FOperatorPool::GetNumCachedOperatorsWithID(const FOperatorPoolEntryID & InOperatorID) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689327)

<a id="sym-689459"></a>

## Metasound::FOperatorPool::GetNumCachedOperatorsWithAssetClassID

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 141 · prototype

```
UE_API int32 Metasound::FOperatorPool::GetNumCachedOperatorsWithAssetClassID(const FGuid & InAssetClassID) const
```

[Разбор связанной реализации](symbols-0690.md#sym-689328)

<a id="sym-689460"></a>

## Metasound::FOperatorPool::SetMaxNumOperators

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 143 · prototype

```
UE_API void Metasound::FOperatorPool::SetMaxNumOperators(uint32 InMaxNumOperators)
```

[Разбор связанной реализации](symbols-0690.md#sym-689326)

<a id="sym-689461"></a>

## Metasound::FOperatorPool::UpdateHitRateTracker

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 145 · prototype

```
UE_API void Metasound::FOperatorPool::UpdateHitRateTracker()
```

[Разбор связанной реализации](symbols-0690.md#sym-689330)

<a id="sym-689462"></a>

## Metasound::FOperatorPool::StopAsyncTasks

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 148 · prototype

```
UE_API void Metasound::FOperatorPool::StopAsyncTasks()
```

[Разбор связанной реализации](symbols-0690.md#sym-689318)

<a id="sym-689463"></a>

## Metasound::FOperatorPool::AddAssetIdToGraphIdLookUpInternal

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 156 · prototype

```
UE_API void Metasound::FOperatorPool::AddAssetIdToGraphIdLookUpInternal(const FGuid & InAssetClassID,const FOperatorPoolEntryID & InOperatorID)
```

[Разбор связанной реализации](symbols-0690.md#sym-689329)

<a id="sym-689464"></a>

## Metasound::FOperatorPool::AddOperatorInternal

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 157 · prototype

```
UE_API void Metasound::FOperatorPool::AddOperatorInternal(const FOperatorPoolEntryID & InOperatorID,FOperatorAndInputs && OperatorAndInputs)
```

[Разбор связанной реализации](symbols-0690.md#sym-689316)

<a id="sym-689465"></a>

## Metasound::FOperatorPool::ExecuteTaskAsync

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 158 · prototype

```
UE_API bool Metasound::FOperatorPool::ExecuteTaskAsync(FTaskFunction && InFunction)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 361](symbols-0690.md#sym-689314) · [строка 470](symbols-0690.md#sym-689319) · [строка 608](symbols-0690.md#sym-689323)

<a id="sym-689466"></a>

## Metasound::FOperatorPool::Trim

Plugins/Runtime/Metasound/Source/MetasoundGenerator/Public/MetasoundOperatorCache.h, строка 159 · prototype

```
UE_API void Metasound::FOperatorPool::Trim()
```

[Разбор связанной реализации](symbols-0690.md#sym-689331)

<a id="sym-689467"></a>

## Metasound::FBasicNode::FBasicNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBasicNode.cpp, строка 10 · function

```
Metasound::FBasicNode::FBasicNode(const FNodeData & InNodeData,const TSharedRef<const FNodeClassMetadata> & InClassMetadata)
```

AST · строки 10–14

```
11 Инициализирует — : NodeData(InNodeData) , ClassMetadata(InClassMetadata)
13 Пустое тело функции.
```

<a id="sym-689468"></a>

## Metasound::FBasicNode::GetInstanceName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBasicNode.cpp, строка 17 · function

```
const FName & Metasound::FBasicNode::GetInstanceName() const
```

Границы Ctags · строки 17–20

```
19 Возвращает NodeData.Name
```

<a id="sym-689469"></a>

## Metasound::FBasicNode::GetInstanceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBasicNode.cpp, строка 23 · function

```
const FGuid & Metasound::FBasicNode::GetInstanceID() const
```

Границы Ctags · строки 23–26

```
25 Возвращает NodeData.ID
```

<a id="sym-689470"></a>

## Metasound::FBasicNode::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBasicNode.cpp, строка 29 · function

```
const FNodeClassMetadata & Metasound::FBasicNode::GetMetadata() const
```

Границы Ctags · строки 29–32

```
31 Возвращает *ClassMetadata
```

<a id="sym-689471"></a>

## Metasound::FBasicNode::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBasicNode.cpp, строка 34 · function

```
const FVertexInterface & Metasound::FBasicNode::GetVertexInterface() const
```

Границы Ctags · строки 34–37

```
36 Возвращает NodeData.Interface
```

<a id="sym-689472"></a>

## Metasound::FBasicNode::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBasicNode.cpp, строка 39 · function

```
TSharedPtr<const IOperatorData> Metasound::FBasicNode::GetOperatorData() const
```

AST · строки 39–42

```
41 Возвращает NodeData.OperatorData
```

<a id="sym-689473"></a>

## Metasound::FBasicNode::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBasicNode.cpp, строка 44 · function

```
void Metasound::FBasicNode::SetDefaultInput(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

AST · строки 44–54

```
46 Если (FInputDataVertex* Vertex = NodeData.Interface.GetInputInterface().Find(InVertexName))
48   Вызывает Vertex->SetDefaultLiteral(InLiteral)
50 Иначе
52   Вызывает UE_LOGF(LogMetaSound, Error, "Could not set default input. Could not find input vertex %ls on node %ls of node class %ls", *InVertexName.ToString(), *NodeData.Name.ToString(), *ClassMetadata->ClassName.ToString())
```

<a id="sym-689474"></a>

## Metasound::FBuildErrorBase::FBuildErrorBase

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 15 · function

```
Metasound::FBuildErrorBase::FBuildErrorBase(const FName & InErrorType,const FText & InErrorDescription)
```

AST · строки 15–19

```
16 Инициализирует — : ErrorType(InErrorType) , ErrorDescription(InErrorDescription)
18 Пустое тело функции.
```

<a id="sym-689475"></a>

## Metasound::FBuildErrorBase::GetErrorType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 22 · function

```
const FName & Metasound::FBuildErrorBase::GetErrorType() const
```

Границы Ctags · строки 22–25

```
24 Возвращает ErrorType
```

<a id="sym-689476"></a>

## Metasound::FBuildErrorBase::GetErrorDescription

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 28 · function

```
const FText & Metasound::FBuildErrorBase::GetErrorDescription() const
```

Границы Ctags · строки 28–31

```
30 Возвращает ErrorDescription
```

<a id="sym-689477"></a>

## Metasound::FBuildErrorBase::GetInputDataDestinations

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 34 · function

```
const TArray<FInputDataDestination> & Metasound::FBuildErrorBase::GetInputDataDestinations() const
```

Границы Ctags · строки 34–37

```
36 Возвращает Destinations
```

<a id="sym-689478"></a>

## Metasound::FBuildErrorBase::GetOutputDataSources

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 40 · function

```
const TArray<FOutputDataSource> & Metasound::FBuildErrorBase::GetOutputDataSources() const
```

Границы Ctags · строки 40–43

```
42 Возвращает Sources
```

<a id="sym-689479"></a>

## Metasound::FBuildErrorBase::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 46 · function

```
const TArray<const INode * > & Metasound::FBuildErrorBase::GetNodes() const
```

Границы Ctags · строки 46–49

```
48 Возвращает Nodes
```

<a id="sym-689480"></a>

## Metasound::FBuildErrorBase::GetDataEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 52 · function

```
const TArray<FDataEdge> & Metasound::FBuildErrorBase::GetDataEdges() const
```

Границы Ctags · строки 52–55

```
54 Возвращает Edges
```

<a id="sym-689481"></a>

## Metasound::FBuildErrorBase::AddInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 57 · function

```
void Metasound::FBuildErrorBase::AddInputDataDestination(const FInputDataDestination & InDestination)
```

Передаёт управление Destinations.Add с аргументами InDestination. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Destinations.Add(InDestination)
```

<a id="sym-689482"></a>

## Metasound::FBuildErrorBase::AddInputDataDestinations

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 62 · function

```
void Metasound::FBuildErrorBase::AddInputDataDestinations(TArrayView<const FInputDataDestination> InDestinations)
```

AST · строки 62–65

```
64 Вызывает Destinations.Append(InDestinations.GetData(), InDestinations.Num())
```

<a id="sym-689483"></a>

## Metasound::FBuildErrorBase::AddOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 67 · function

```
void Metasound::FBuildErrorBase::AddOutputDataSource(const FOutputDataSource & InSource)
```

Передаёт управление Sources.Add с аргументами InSource. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Sources.Add(InSource)
```

<a id="sym-689484"></a>

## Metasound::FBuildErrorBase::AddOutputDataSources

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 72 · function

```
void Metasound::FBuildErrorBase::AddOutputDataSources(TArrayView<const FOutputDataSource> InSources)
```

AST · строки 72–75

```
74 Вызывает Sources.Append(InSources.GetData(), InSources.Num())
```

<a id="sym-689485"></a>

## Metasound::FBuildErrorBase::AddDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 77 · function

```
void Metasound::FBuildErrorBase::AddDataEdge(const FDataEdge & InEdge)
```

Передаёт управление Edges.Add с аргументами InEdge. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Edges.Add(InEdge)
```

<a id="sym-689486"></a>

## Metasound::FBuildErrorBase::AddDataEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 82 · function

```
void Metasound::FBuildErrorBase::AddDataEdges(TArrayView<const FDataEdge> InEdges)
```

AST · строки 82–85

```
84 Вызывает Edges.Append(InEdges.GetData(), InEdges.Num())
```

<a id="sym-689487"></a>

## Metasound::FBuildErrorBase::AddNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 87 · function

```
void Metasound::FBuildErrorBase::AddNode(const INode & InNode)
```

Передаёт управление Nodes.Add с аргументами &InNode. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает Nodes.Add(&InNode)
```

<a id="sym-689488"></a>

## Metasound::FBuildErrorBase::AddNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 92 · function

```
void Metasound::FBuildErrorBase::AddNodes(TArrayView<INode const * const> InNodes)
```

AST · строки 92–95

```
94 Вызывает Nodes.Append(InNodes.GetData(), InNodes.Num())
```

<a id="sym-689489"></a>

## Metasound::FDanglingVertexError::FDanglingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 99 · function

```
Metasound::FDanglingVertexError::FDanglingVertexError()
```

AST · строки 99–101

```
100 Инициализирует — : FBuildErrorBase(ErrorType, LOCTEXT("DanglingVertexError", "Edge is not connected"))
101 Пустое тело функции.
```

<a id="sym-689490"></a>

## Metasound::FDanglingVertexError::FDanglingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 103 · function

```
Metasound::FDanglingVertexError::FDanglingVertexError(const FInputDataDestination & InDestination)
```

AST · строки 103–107

```
104 Инициализирует — : FDanglingVertexError()
106 Вызывает AddInputDataDestination(InDestination)
```

<a id="sym-689491"></a>

## Metasound::FDanglingVertexError::FDanglingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 109 · function

```
Metasound::FDanglingVertexError::FDanglingVertexError(const FOutputDataSource & InSource)
```

AST · строки 109–113

```
110 Инициализирует — : FDanglingVertexError()
112 Вызывает AddOutputDataSource(InSource)
```

<a id="sym-689492"></a>

## Metasound::FDanglingVertexError::FDanglingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 115 · function

```
Metasound::FDanglingVertexError::FDanglingVertexError(const FDataEdge & InEdge)
```

AST · строки 115–119

```
116 Инициализирует — : FDanglingVertexError()
118 Вызывает AddDataEdge(InEdge)
```

<a id="sym-689493"></a>

## Metasound::FMissingVertexError::FMissingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 123 · function

```
Metasound::FMissingVertexError::FMissingVertexError(const FInputDataDestination & InDest)
```

AST · строки 123–127

```
124 Инициализирует — : FBuildErrorBase(ErrorType, LOCTEXT("MissingVertexError", "Node is missing a vertex"))
126 Вызывает AddInputDataDestination(InDest)
```

<a id="sym-689494"></a>

## Metasound::FMissingVertexError::FMissingVertexError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 129 · function

```
Metasound::FMissingVertexError::FMissingVertexError(const FOutputDataSource & InSource)
```

AST · строки 129–133

```
130 Инициализирует — : FBuildErrorBase(ErrorType, LOCTEXT("MissingVertexError", "Node is missing a vertex"))
132 Вызывает AddOutputDataSource(InSource)
```

<a id="sym-689495"></a>

## Metasound::FDuplicateInputError::FDuplicateInputError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 137 · function

```
Metasound::FDuplicateInputError::FDuplicateInputError(const TArrayView<FDataEdge> InEdges)
```

AST · строки 137–141

```
138 Инициализирует — : FBuildErrorBase(ErrorType, LOCTEXT("DuplicateInputError", "Node has duplicate connections to input"))
140 Вызывает AddDataEdges(InEdges)
```

<a id="sym-689496"></a>

## Metasound::FGraphCycleError::FGraphCycleError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 145 · function

```
Metasound::FGraphCycleError::FGraphCycleError(TArrayView<INode const * const> InNodes,const TArray<FDataEdge> & InEdges)
```

AST · строки 145–150

```
146 Инициализирует — : FBuildErrorBase(ErrorType, LOCTEXT("GraphCycleError", "Graph contains cycles."))
148 Вызывает AddNodes(InNodes)
149 Вызывает AddDataEdges(InEdges)
```

<a id="sym-689497"></a>

## Metasound::FNodePrunedError::FNodePrunedError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 154 · function

```
Metasound::FNodePrunedError::FNodePrunedError(const INode * InNode)
```

AST · строки 154–161

```
155 Инициализирует — : FBuildErrorBase(ErrorType, LOCTEXT("NodePrunedError", "Unreachable node pruned from graph."))
157 Если (ensure(nullptr != InNode))
159   Вызывает AddNode(*InNode)
```

<a id="sym-689498"></a>

## Metasound::FInternalError::FInternalError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 165 · function

```
Metasound::FInternalError::FInternalError(const FString & InFileName,int32 InLineNumber)
```

AST · строки 165–170

```
166 Инициализирует — : FBuildErrorBase(ErrorType, LOCTEXT("InternalError", "Internal error.")) , FileName(InFileName) , LineNumber(InLineNumber)
169 Пустое тело функции.
```

<a id="sym-689499"></a>

## Metasound::FInternalError::GetFileName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 172 · function

```
const FString & Metasound::FInternalError::GetFileName() const
```

Границы Ctags · строки 172–175

```
174 Возвращает FileName
```

<a id="sym-689500"></a>

## Metasound::FInternalError::GetLineNumber

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 177 · function

```
int32 Metasound::FInternalError::GetLineNumber() const
```

AST · строки 177–180

```
179 Возвращает LineNumber
```

<a id="sym-689501"></a>

## Metasound::FMissingInputDataReferenceError::FMissingInputDataReferenceError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 184 · function

```
Metasound::FMissingInputDataReferenceError::FMissingInputDataReferenceError(const FInputDataDestination & InInputDataDestination)
```

AST · строки 184–188

```
185 Инициализирует — : FBuildErrorBase(ErrorType, LOCTEXT("MissingInputDataReferenceError", "Missing input data reference."))
187 Вызывает AddInputDataDestination(InInputDataDestination)
```

<a id="sym-689502"></a>

## Metasound::FMissingOutputDataReferenceError::FMissingOutputDataReferenceError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 193 · function

```
Metasound::FMissingOutputDataReferenceError::FMissingOutputDataReferenceError(const FOutputDataSource & InOutputDataSource)
```

AST · строки 193–197

```
194 Инициализирует — : FBuildErrorBase(ErrorType, LOCTEXT("MissingOutputDataReferenceError", "Missing output data reference."))
196 Вызывает AddOutputDataSource(InOutputDataSource)
```

<a id="sym-689503"></a>

## Metasound::FInvalidConnectionDataTypeError::FInvalidConnectionDataTypeError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 201 · function

```
Metasound::FInvalidConnectionDataTypeError::FInvalidConnectionDataTypeError(const FDataEdge & InEdge)
```

AST · строки 201–205

```
202 Инициализирует — : FBuildErrorBase(ErrorType, LOCTEXT("InvalidConnectionDataTypeError", "Source and destination data types do not match."))
204 Вызывает AddDataEdge(InEdge)
```

<a id="sym-689504"></a>

## Metasound::FInputReceiverInitializationError::FInputReceiverInitializationError

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundBuildError.cpp, строка 209 · function

```
Metasound::FInputReceiverInitializationError::FInputReceiverInitializationError(const INode & InInputNode,const FName & InVertexKey,const FName & InDataType)
```

AST · строки 209–216

```
210 Инициализирует — : FBuildErrorBase(ErrorType, FText::Format(LOCTEXT("InputReceiverInitializationError", "Failed to create transmission receiever for input '{0}' of type '{1}'.") , FText::FromName(InVertexKey) , FText::FromName(InDataType) ))
215 Вызывает AddNode(InInputNode)
```

<a id="sym-689505"></a>

## Metasound::TDataReferenceTypeInfo::GetTypeDisplayText

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDataReference.cpp, строка 9 · function

```
const FText & Metasound::TDataReferenceTypeInfo::GetTypeDisplayText()
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9–12

```
11 Возвращает FText::GetEmpty()
```

<a id="sym-689506"></a>

## Metasound::CreateArrayTypeNameFromElementTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDataReference.cpp, строка 18 · function

```
FName Metasound::CreateArrayTypeNameFromElementTypeName(const FName InTypeName)
```

AST · строки 18–21

```
20 Возвращает FName(InTypeName.ToString() + TEXT(METASOUND_DATA_TYPE_NAME_ARRAY_TYPE_SPECIFIER))
```

<a id="sym-689507"></a>

## Metasound::CreateElementTypeNameFromArrayTypeName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDataReference.cpp, строка 23 · function

```
FName Metasound::CreateElementTypeNameFromArrayTypeName(const FName InArrayTypeName)
```

AST · строки 23–28

```
25 Объявляет — auto GetSuffixLength = []() { return FString(TEXT(METASOUND_DATA_TYPE_NAME_ARRAY_TYPE_SPECIFIER)).Len(); };
26 Объявляет — static const int32 SuffixLength = GetSuffixLength();
27 Возвращает *InArrayTypeName.ToString().LeftChop(SuffixLength)
```

<a id="sym-689508"></a>

## Metasound::CreateElementTypeNameFromArrayTypeName::__anon9de336560102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDataReference.cpp, строка 25 · function

```
Metasound::CreateElementTypeNameFromArrayTypeName::__anon9de336560102()
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Возвращает FString(TEXT(METASOUND_DATA_TYPE_NAME_ARRAY_TYPE_SPECIFIER)).Len()
```

<a id="sym-689509"></a>

## LexToString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDataReference.cpp, строка 31 · function

```
FString LexToString(Metasound::EDataReferenceAccessType InAccessType)
```

AST · строки 31–55

```
33 Объявляет — using namespace Metasound;
35 Выбор ветви — switch (InAccessType)
37   Ветка EDataReferenceAccessType::None
38     Возвращает FString(TEXT("None"))
40   Ветка EDataReferenceAccessType::Read
41     Возвращает FString(TEXT("Read"))
43   Ветка EDataReferenceAccessType::Write
44     Возвращает FString(TEXT("Write"))
46   Ветка EDataReferenceAccessType::Value
47     Возвращает FString(TEXT("Value"))
49   Ветка default
51     Вызывает checkNoEntry()
54 Возвращает FString(TEXT(""))
```

<a id="sym-689510"></a>

## Metasound::FDataReferenceCollection::ContainsDataReadReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDataReferenceCollection.cpp, строка 11 · function

```
bool Metasound::FDataReferenceCollection::ContainsDataReadReference(const FVertexName & InName,const FName & InTypeName) const
```

AST · строки 11–23

```
13 Если (const FAnyDataReference* DataRef = FindDataReference(InName))
15   Если (InTypeName == DataRef->GetDataTypeName())
17     Объявляет — const EDataReferenceAccessType AccessType = DataRef->GetAccessType();
18     Возвращает (AccessType == EDataReferenceAccessType::Read) || (AccessType == EDataReferenceAccessType::Write)
22 Возвращает false
```

<a id="sym-689511"></a>

## Metasound::FDataReferenceCollection::ContainsDataWriteReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDataReferenceCollection.cpp, строка 25 · function

```
bool Metasound::FDataReferenceCollection::ContainsDataWriteReference(const FVertexName & InName,const FName & InTypeName) const
```

AST · строки 25–37

```
27 Если (const FAnyDataReference* DataRef = FindDataReference(InName))
29   Если (InTypeName == DataRef->GetDataTypeName())
31     Объявляет — const EDataReferenceAccessType AccessType = DataRef->GetAccessType();
32     Возвращает (AccessType == EDataReferenceAccessType::Write)
36 Возвращает false
```

<a id="sym-689512"></a>

## Metasound::FDataReferenceCollection::FindDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDataReferenceCollection.cpp, строка 39 · function

```
const FAnyDataReference * Metasound::FDataReferenceCollection::FindDataReference(const FVertexName & InName) const
```

Возвращает результат DataRefMap.Find с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает DataRefMap.Find(InName)
```

<a id="sym-689513"></a>

## Metasound::FDataReferenceCollection::AddDataReadReferenceFrom

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDataReferenceCollection.cpp, строка 45 · function

```
bool Metasound::FDataReferenceCollection::AddDataReadReferenceFrom(const FVertexName & InName,const FDataReferenceCollection & OtherCollection,const FVertexName & OtherName,const FName & OtherTypeName)
```

AST · строки 45–57

```
47 Если (const FAnyDataReference* OtherRef = OtherCollection.FindDataReference(OtherName))
49   Если (OtherRef->GetDataTypeName() == OtherTypeName)
51     Вызывает DataRefMap.Add(InName, *OtherRef)
52     Возвращает true
56 Возвращает false
```

<a id="sym-689514"></a>

## Metasound::FDataReferenceCollection::AddDataWriteReferenceFrom

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDataReferenceCollection.cpp, строка 59 · function

```
bool Metasound::FDataReferenceCollection::AddDataWriteReferenceFrom(const FVertexName & InName,const FDataReferenceCollection & OtherCollection,const FVertexName & OtherName,const FName & OtherTypeName)
```

AST · строки 59–73

```
61 Если (const FAnyDataReference* OtherRef = OtherCollection.FindDataReference(OtherName))
63   Если (OtherRef->GetDataTypeName() == OtherTypeName)
65     Если (OtherRef->GetAccessType() == EDataReferenceAccessType::Write)
67       Вызывает DataRefMap.Add(InName, *OtherRef)
68       Возвращает true
72 Возвращает false
```

<a id="sym-689515"></a>

## Metasound::FDataReferenceCollection::AddDataReference

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDataReferenceCollection.cpp, строка 75 · function

```
void Metasound::FDataReferenceCollection::AddDataReference(const FVertexName & InName,FAnyDataReference && InDataRef)
```

Передаёт управление DataRefMap.Add с аргументами InName, InDataRef. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает DataRefMap.Add(InName, InDataRef)
```

<a id="sym-689516"></a>

## Metasound::DynamicGraph::DynamicGraphAlgoPrivate::TGetOrdinal::operator ()

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 26 · function

```
int32 Metasound::DynamicGraph::DynamicGraphAlgoPrivate::TGetOrdinal::operator ()(const EntryType & InEntry) const
```

AST · строки 26–29

```
28 Возвращает InEntry.Ordinal
```

<a id="sym-689517"></a>

## Metasound::DynamicGraph::DynamicGraphAlgoPrivate::SortExecutionTable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 33 · function

```
void Metasound::DynamicGraph::DynamicGraphAlgoPrivate::SortExecutionTable(TArrayView<EntryType> InTable)
```

AST · строки 33–36

```
35 Вызывает Algo::SortBy(InTable, TGetOrdinal<EntryType>())
```

<a id="sym-689518"></a>

## Metasound::DynamicGraph::DynamicGraphAlgoPrivate::SetOrdinalsAndSortTable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 39 · function

```
void Metasound::DynamicGraph::DynamicGraphAlgoPrivate::SetOrdinalsAndSortTable(const TMap<FOperatorID,int32> & InOrdinals,TArray<EntryType> & InOutTable)
```

AST · строки 39–59

```
42 Перебор — for (EntryType& Entry : InOutTable)
44   Если (const int32* Ordinal = InOrdinals.Find(Entry.OperatorID))
46     Записывает в Entry.Ordinal значение *Ordinal
48   Иначе
50     Записывает в Entry.Ordinal значение ORDINAL_NONE
55 Вызывает SortExecutionTable<EntryType>(InOutTable)
58 Вызывает InOutTable.RemoveAll([](const EntryType& InEntry) { return InEntry.Ordinal == ORDINAL_NONE; })
```

<a id="sym-689519"></a>

## Metasound::DynamicGraph::DynamicGraphAlgoPrivate::SetOrdinalsAndSortTable::__anon9a21aa070102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 58 · function

```
Metasound::DynamicGraph::DynamicGraphAlgoPrivate::SetOrdinalsAndSortTable::__anon9a21aa070102(const EntryType& InEntry)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Возвращает InEntry.Ordinal == ORDINAL_NONE
```

<a id="sym-689520"></a>

## Metasound::DynamicGraph::DynamicGraphAlgoPrivate::SwapOrdinalsAndSortTable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 62 · function

```
void Metasound::DynamicGraph::DynamicGraphAlgoPrivate::SwapOrdinalsAndSortTable(int32 InMinOrdinal,int32 InMaxOrdinal,const TArray<FOrdinalSwap> & InSwaps,TArray<EntryType> & InOutTable)
```

AST · строки 62–102

```
64 Объявляет — int32 StartTableIndex = Algo::LowerBoundBy(InOutTable, InMinOrdinal, TGetOrdinal<EntryType>());
65 Объявляет — int32 EndTableIndex = Algo::UpperBoundBy(InOutTable, InMaxOrdinal, TGetOrdinal<EntryType>());
67 Если ((StartTableIndex >= InOutTable.Num()) || (EndTableIndex <= StartTableIndex))
71   Завершает вызов без значения
74 Объявляет — const FOrdinalSwap* SwapPtr = InSwaps.GetData();
75 Объявляет — const FOrdinalSwap* const EndSwapPtr = SwapPtr + InSwaps.Num();
76 Объявляет — EntryType* EntryPtr = InOutTable.GetData() + StartTableIndex;
77 Объявляет — EntryType* const EndEntryPtr = InOutTable.GetData() + EndTableIndex;
81 Цикл с условием — while ((SwapPtr != EndSwapPtr) && (EntryPtr != EndEntryPtr))
83   Если (SwapPtr->OriginalOrdinal == EntryPtr->Ordinal)
86     Записывает в EntryPtr->Ordinal значение SwapPtr->NewOrdinal
87     Операция — EntryPtr++
88     Операция — SwapPtr++
90   Иначе
90     Если (SwapPtr->OriginalOrdinal < EntryPtr->Ordinal)
92       Операция — SwapPtr++
94     Иначе
96       Операция — EntryPtr++
101 Вызывает SortExecutionTable(TArrayView<const EntryType>(InOutTable.GetData() + StartTableIndex, EndTableIndex - StartTableIndex))
```

<a id="sym-689521"></a>

## Metasound::DynamicGraph::DynamicGraphAlgoPrivate::UpdateTableEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 105 · function

```
void Metasound::DynamicGraph::DynamicGraphAlgoPrivate::UpdateTableEntry(const FOperatorID & InOperatorID,FOperatorInfo & InOperatorInfo,TArray<EntryType> & InOutTable,FunctionType InFunction)
```

AST · строки 105–134

```
107 Объявляет — using namespace DirectedGraphAlgo;
109 Объявляет — int32 OperatorOrdinal = InOperatorInfo.Ordinal;
110 Объявляет — int32 EntryIndex = Algo::BinarySearchBy(InOutTable, OperatorOrdinal, TGetOrdinal<EntryType>());
112 Объявляет — bool bEntryShouldExist = (nullptr != InFunction);
113 Объявляет — bool bEntryCurrentlyExists = (EntryIndex != INDEX_NONE);
115 Если (bEntryCurrentlyExists && bEntryShouldExist)
118   Записывает в InOutTable[EntryIndex].Function значение InFunction
119   Записывает в InOutTable[EntryIndex].Operator значение InOperatorInfo.Operator.Get()
121 Иначе
121   Если (bEntryCurrentlyExists)
124     Вызывает InOutTable.RemoveAt(EntryIndex)
126   Иначе
126     Если (bEntryShouldExist)
128       Вызывает check(InOperatorInfo.Operator.IsValid())
131       Объявляет — int32 InsertLocation = Algo::UpperBoundBy(InOutTable, OperatorOrdinal, TGetOrdinal<EntryType>());
132       Вызывает InOutTable.Insert(EntryType{OperatorOrdinal, InOperatorID, *InOperatorInfo.Operator, InFunction}, InsertLocation)
```

<a id="sym-689522"></a>

## Metasound::DynamicGraph::DynamicGraphAlgoPrivate::UpdateGraphRuntimeTableEntries

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 136 · function

```
void Metasound::DynamicGraph::DynamicGraphAlgoPrivate::UpdateGraphRuntimeTableEntries(const FOperatorID & InOperatorID,FOperatorInfo & InOperatorInfo,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST с фрагментами · строки 136–145

```
138 Объявляет — using namespace DynamicGraphAlgoPrivate;
139 Операция — METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicGraphAlgo::UpdateOperatorRuntimeTableEntries) IOperator* Operator = InOperatorInfo.Operator.Get()
142 Вызывает UpdateTableEntry(InOperatorID, InOperatorInfo, InOutGraphOperatorData.ExecuteTable, Operator ? Operator->GetExecuteFunction() : nullptr)
143 Вызывает UpdateTableEntry(InOperatorID, InOperatorInfo, InOutGraphOperatorData.PostExecuteTable, Operator ? Operator->GetPostExecuteFunction() : nullptr)
144 Вызывает UpdateTableEntry(InOperatorID, InOperatorInfo, InOutGraphOperatorData.ResetTable, Operator ? Operator->GetResetFunction() : nullptr)
```

<a id="sym-689523"></a>

## Metasound::DynamicGraph::DynamicGraphAlgoPrivate::SetOutputVertexData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 147 · function

```
void Metasound::DynamicGraph::DynamicGraphAlgoPrivate::SetOutputVertexData(FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST · строки 147–174

```
149 Объявляет — using namespace DirectedGraphAlgo;
153 Перебор — for (const TPair<FVertexName, FOperatorID>& OutputVertexInfo : InOutGraphOperatorData.OutputVertexMap)
155   Объявляет — const FVertexName& VertexName = OutputVertexInfo.Get<0>();
156   Объявляет — const FOperatorID& OperatorID = OutputVertexInfo.Get<1>();
158   Если (const FGraphOperatorData::FOperatorInfo* OperatorInfo = InOutGraphOperatorData.OperatorMap.Find(OperatorID))
160     Если (const FAnyDataReference* Ref = OperatorInfo->VertexData.GetOutputs().FindDataReference(OutputVertexInfo.Get<0>()))
162       Вызывает InOutGraphOperatorData.VertexData.GetOutputs().SetVertex(VertexName, *Ref)
164     Иначе
164       Если (InOutGraphOperatorData.VertexData.GetOutputs().IsVertexBound(VertexName))
166         Вызывает UE_LOGF(LogMetaSound, Error, "Output vertex (%ls) lost data reference after rebinding graph", *VertexName.ToString())
169   Иначе
171     Вызывает UE_LOGF(LogMetaSound, Error, "Failed to update graph operator outputs. Could not find output operator info with ID %ls for vertex %ls", *LexToString(OperatorID), *VertexName.ToString())
```

<a id="sym-689524"></a>

## Metasound::DynamicGraph::SetOrdinalsAndSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 177 · function

```
void Metasound::DynamicGraph::SetOrdinalsAndSort(const TMap<FOperatorID,int32> & InOrdinals,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST · строки 177–198

```
179 Объявляет — using namespace DynamicGraphAlgoPrivate;
182 Перебор — for (TPair<FOperatorID, FOperatorInfo>& Pair : InOutGraphOperatorData.OperatorMap)
184   Если (const int32* Ordinal = InOrdinals.Find(Pair.Key))
186     Записывает в Pair.Value.Ordinal значение *Ordinal
188   Иначе
190     Записывает в Pair.Value.Ordinal значение ORDINAL_NONE
195 Вызывает SetOrdinalsAndSortTable(InOrdinals, InOutGraphOperatorData.ExecuteTable)
196 Вызывает SetOrdinalsAndSortTable(InOrdinals, InOutGraphOperatorData.PostExecuteTable)
197 Вызывает SetOrdinalsAndSortTable(InOrdinals, InOutGraphOperatorData.ResetTable)
```

<a id="sym-689525"></a>

## Metasound::DynamicGraph::SwapOrdinalsAndSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 200 · function

```
void Metasound::DynamicGraph::SwapOrdinalsAndSort(const TArray<FOrdinalSwap> & InSwaps,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST · строки 200–227

```
202 Объявляет — using namespace DynamicGraphAlgoPrivate;
204 Вызывает checkf(Algo::IsSorted(InSwaps, FOrdinalSwap::OriginalOrdinalLessThan), TEXT("Dynamic MetaSound ordinal swaps must be presorted by the original ordinal."))
206 Если (InSwaps.Num() < 1)
208   Завершает вызов без значения
211 Объявляет — const int32 MinOrdinal = InSwaps[0].OriginalOrdinal;
212 Объявляет — const int32 MaxOrdinal = InSwaps.Last().OriginalOrdinal;
215 Перебор — for (const FOrdinalSwap& Swap : InSwaps)
217   Если (FOperatorInfo* OpInfo = InOutGraphOperatorData.OperatorMap.Find(Swap.OperatorID))
219     Записывает в OpInfo->Ordinal значение Swap.NewOrdinal
224 Вызывает SwapOrdinalsAndSortTable(MinOrdinal, MaxOrdinal, InSwaps, InOutGraphOperatorData.ExecuteTable)
225 Вызывает SwapOrdinalsAndSortTable(MinOrdinal, MaxOrdinal, InSwaps, InOutGraphOperatorData.PostExecuteTable)
226 Вызывает SwapOrdinalsAndSortTable(MinOrdinal, MaxOrdinal, InSwaps, InOutGraphOperatorData.ResetTable)
```

<a id="sym-689526"></a>

## Metasound::DynamicGraph::PropagateBindUpdate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 230 · function

```
void Metasound::DynamicGraph::PropagateBindUpdate(FOperatorID InInitialOperatorID,const FVertexName & InVertexName,const FAnyDataReference & InNewReference,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST с фрагментами · строки 230–294

```
232 Объявляет — using namespace DirectedGraphAlgo;
233 Объявляет — using namespace DynamicGraphAlgoPrivate;
235 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicGraphAlgo::PropagateBindUpdate)
237 Операция — struct FInputToUpdate { FOperatorID OperatorID; FVertexName VertexName; FAnyDataReference DataReference; }
244 Объявляет — TArray<FInputToUpdate> PropagateStack;
245 Вызывает PropagateStack.Emplace(FInputToUpdate{InInitialOperatorID, InVertexName, InNewReference})
247 Объявляет — TArray<FVertexDataState> InitialOutputState;
248 Объявляет — TSortedVertexNameMap<FAnyDataReference> OutputUpdates;
249 Цикл с условием — while (PropagateStack.Num())
251   Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicGraphAlgo::PropagateBindUpdate_Iteration)
252   Объявляет — FInputToUpdate Current = PropagateStack.Pop();
253   Если (FOperatorInfo* OpInfo = InOutGraphOperatorData.OperatorMap.Find(Current.OperatorID))
255     Объявляет — IOperator& Operator = *(OpInfo->Operator);
257     Вызывает InitialOutputState.Reset()
258     Вызывает GetVertexInterfaceDataState(OpInfo->VertexData.GetOutputs(), InitialOutputState)
261     Вызывает OpInfo->VertexData.GetInputs().SetVertex(Current.VertexName, MoveTemp(Current.DataReference))
264     Вызывает Operator.BindInputs(OpInfo->VertexData.GetInputs())
265     Вызывает Operator.BindOutputs(OpInfo->VertexData.GetOutputs())
268     Вызывает UpdateGraphRuntimeTableEntries(Current.OperatorID, *OpInfo, InOutGraphOperatorData)
271     Вызывает OutputUpdates.Reset()
272     Вызывает CompareVertexInterfaceDataToPriorState(OpInfo->VertexData.GetOutputs(), InitialOutputState, OutputUpdates)
275     Перебор — for (const TPair<FVertexName, FAnyDataReference>& OutputUpdate : OutputUpdates)
277       Объявляет — const FVertexName& OutputVertexName = OutputUpdate.Get<0>();
278       Объявляет — const FAnyDataReference& OutputDataReference = OutputUpdate.Get<1>();
280       Если (const TArray<FGraphOperatorData::FVertexDestination>* Destinations = OpInfo->OutputConnections.Find(OutputVertexName))
282         Перебор — for (const FGraphOperatorData::FVertexDestination& Destination : *Destinations)
284           Вызывает PropagateStack.Push({Destination.OperatorID, Destination.VertexName, OutputDataReference})
289   Иначе
291     Вызывает UE_LOGF(LogMetaSound, Error, "Failed to rebind graph operator state. Could not find operator info with ID %ls", *LexToString(Current.OperatorID))
```

<a id="sym-689527"></a>

## Metasound::DynamicGraph::FExecuteEntry::FExecuteEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 296 · function

```
Metasound::DynamicGraph::FExecuteEntry::FExecuteEntry(int32 InOrdinal,DirectedGraphAlgo::FOperatorID InOperatorID,IOperator & InOperator,IOperator::FExecuteFunction InFunc)
```

AST · строки 296–302

```
297 Инициализирует — : Ordinal(InOrdinal) , OperatorID(InOperatorID) , Operator(&InOperator) , Function(InFunc)
301 Пустое тело функции.
```

<a id="sym-689528"></a>

## Metasound::DynamicGraph::FPostExecuteEntry::FPostExecuteEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 304 · function

```
Metasound::DynamicGraph::FPostExecuteEntry::FPostExecuteEntry(int32 InOrdinal,DirectedGraphAlgo::FOperatorID InOperatorID,IOperator & InOperator,IOperator::FPostExecuteFunction InFunc)
```

AST · строки 304–310

```
305 Инициализирует — : Ordinal(InOrdinal) , OperatorID(InOperatorID) , Operator(&InOperator) , Function(InFunc)
309 Пустое тело функции.
```

<a id="sym-689529"></a>

## Metasound::DynamicGraph::FResetEntry::FResetEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 312 · function

```
Metasound::DynamicGraph::FResetEntry::FResetEntry(int32 InOrdinal,DirectedGraphAlgo::FOperatorID InOperatorID,IOperator & InOperator,IOperator::FResetFunction InFunc)
```

AST · строки 312–318

```
313 Инициализирует — : Ordinal(InOrdinal) , OperatorID(InOperatorID) , Operator(&InOperator) , Function(InFunc)
317 Пустое тело функции.
```

<a id="sym-689530"></a>

## Metasound::DynamicGraph::FDynamicGraphOperatorData::FDynamicGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 320 · function

```
Metasound::DynamicGraph::FDynamicGraphOperatorData::FDynamicGraphOperatorData(const FOperatorSettings & InSettings)
```

AST · строки 320–323

```
321 Инициализирует — : DirectedGraphAlgo::FGraphOperatorData(InSettings)
322 Пустое тело функции.
```

<a id="sym-689531"></a>

## Metasound::DynamicGraph::FDynamicGraphOperatorData::FDynamicGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 326 · function

```
Metasound::DynamicGraph::FDynamicGraphOperatorData::FDynamicGraphOperatorData(const FOperatorSettings & InSettings,const FDynamicOperatorUpdateCallbacks & InCallbacks)
```

AST · строки 326–330

```
327 Инициализирует — : DirectedGraphAlgo::FGraphOperatorData(InSettings) , OperatorUpdateCallbacks(InCallbacks)
329 Пустое тело функции.
```

<a id="sym-689532"></a>

## Metasound::DynamicGraph::FDynamicGraphOperatorData::InitTables

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 332 · function

```
void Metasound::DynamicGraph::FDynamicGraphOperatorData::InitTables()
```

AST · строки 332–363

```
335 Перебор — for (TPair<FOperatorID, FOperatorInfo>& Pair : OperatorMap)
337   Объявляет — const FOperatorID OperatorID = Pair.Key;
338   Объявляет — FOperatorInfo& OperatorInfo = Pair.Value;
340   Вызывает check(OperatorInfo.Operator.IsValid())
341   Объявляет — IOperator& Operator = *OperatorInfo.Operator;
343   Если (IOperator::FExecuteFunction ExecuteFunc = Operator.GetExecuteFunction())
345     Вызывает ExecuteTable.Emplace(FExecuteEntry{OperatorInfo.Ordinal, OperatorID, Operator, ExecuteFunc})
348   Если (IOperator::FPostExecuteFunction PostExecuteFunc = Operator.GetPostExecuteFunction())
350     Вызывает PostExecuteTable.Emplace(FPostExecuteEntry{OperatorInfo.Ordinal, OperatorID, Operator, PostExecuteFunc})
353   Если (IOperator::FResetFunction ResetFunc = Operator.GetResetFunction())
355     Вызывает ResetTable.Emplace(FResetEntry{OperatorInfo.Ordinal, OperatorID, Operator, ResetFunc})
360 Вызывает DynamicGraphAlgoPrivate::SortExecutionTable<FExecuteEntry>(ExecuteTable)
361 Вызывает DynamicGraphAlgoPrivate::SortExecutionTable<FPostExecuteEntry>(PostExecuteTable)
362 Вызывает DynamicGraphAlgoPrivate::SortExecutionTable<FResetEntry>(ResetTable)
```

<a id="sym-689533"></a>

## Metasound::DynamicGraph::UpdateOutputVertexData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 365 · function

```
void Metasound::DynamicGraph::UpdateOutputVertexData(FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST с фрагментами · строки 365–401

```
367 Объявляет — using namespace DirectedGraphAlgo;
368 Объявляет — using namespace DynamicGraphAlgoPrivate;
370 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicGraphAlgo::UpdateOutputVertexData)
374 Если (InOutGraphOperatorData.OperatorUpdateCallbacks.OnOutputUpdated)
378   Объявляет — TArray<FVertexDataState> OriginalOutputVertexState;
379   Вызывает GetVertexInterfaceDataState(InOutGraphOperatorData.VertexData.GetOutputs(), OriginalOutputVertexState)
382   Вызывает SetOutputVertexData(InOutGraphOperatorData)
385   Объявляет — TSortedVertexNameMap<FAnyDataReference> OutputVertexUpdates;
386   Вызывает CompareVertexInterfaceDataToPriorState(InOutGraphOperatorData.VertexData.GetOutputs(), OriginalOutputVertexState, OutputVertexUpdates)
389   Перебор — for (const TPair<FVertexName, FAnyDataReference>& Updates : OutputVertexUpdates)
391     Вызывает InOutGraphOperatorData.OperatorUpdateCallbacks.OnOutputUpdated(Updates.Key, InOutGraphOperatorData.VertexData.GetOutputs())
395 Иначе
399   Вызывает SetOutputVertexData(InOutGraphOperatorData)
```

<a id="sym-689534"></a>

## Metasound::DynamicGraph::RebindWrappedOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 403 · function

```
void Metasound::DynamicGraph::RebindWrappedOperator(const FOperatorID & InOperatorID,FOperatorInfo & InOperatorInfo,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST с фрагментами · строки 403–450

```
405 Объявляет — using namespace DirectedGraphAlgo;
406 Объявляет — using namespace DynamicGraphAlgoPrivate;
408 Вызывает check(InOperatorInfo.Operator)
409 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicGraphAlgo::RebindWrappedOperator)
414 Объявляет — FOutputVertexInterfaceData& OutputVertexData = InOperatorInfo.VertexData.GetOutputs();
415 Объявляет — TArray<FVertexDataState> InitialVertexDataState;
416 Вызывает GetVertexInterfaceDataState(OutputVertexData, InitialVertexDataState)
419 Вызывает InOperatorInfo.Operator->BindInputs(InOperatorInfo.VertexData.GetInputs())
420 Вызывает InOperatorInfo.Operator->BindOutputs(InOperatorInfo.VertexData.GetOutputs())
423 Вызывает UpdateGraphRuntimeTableEntries(InOperatorID, InOperatorInfo, InOutGraphOperatorData)
426 Объявляет — TSortedVertexNameMap<FAnyDataReference> OutputsToUpdate;
427 Вызывает CompareVertexInterfaceDataToPriorState(OutputVertexData, InitialVertexDataState, OutputsToUpdate)
434 Перебор — for (const TPair<FVertexName, FAnyDataReference>& OutputToUpdate : OutputsToUpdate)
436   Объявляет — const FVertexName& VertexName = OutputToUpdate.Get<0>();
437   Если (const TArray<FGraphOperatorData::FVertexDestination>* Destinations = InOperatorInfo.OutputConnections.Find(VertexName))
439     Перебор — for (const FGraphOperatorData::FVertexDestination& Destination : *Destinations)
441       Вызывает PropagateBindUpdate(Destination.OperatorID, Destination.VertexName, OutputToUpdate.Get<1>(), InOutGraphOperatorData)
449 Вызывает UpdateOutputVertexData(InOutGraphOperatorData)
```

<a id="sym-689535"></a>

## Metasound::DynamicGraph::RebindGraphInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 452 · function

```
void Metasound::DynamicGraph::RebindGraphInputs(FInputVertexInterfaceData & InOutVertexData,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST с фрагментами · строки 452–492

```
454 Объявляет — using namespace DirectedGraphAlgo;
455 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicGraphAlgo::RebindGraphInputs)
458 Объявляет — FInputVertexInterfaceData& InputVertexData = InOutGraphOperatorData.VertexData.GetInputs();
459 Объявляет — TArray<FVertexDataState> InitialVertexDataState;
460 Вызывает GetVertexInterfaceDataState(InputVertexData, InitialVertexDataState)
463 Вызывает InOutVertexData.Bind(InputVertexData)
466 Объявляет — TSortedVertexNameMap<FAnyDataReference> GraphInputsToUpdate;
467 Вызывает CompareVertexInterfaceDataToPriorState(InputVertexData, InitialVertexDataState, GraphInputsToUpdate)
472 Если (GraphInputsToUpdate.Num() > 0)
475   Перебор — for (const TPair<FVertexName, FAnyDataReference>& InputToUpdate : GraphInputsToUpdate)
477     Объявляет — const FVertexName& VertexName = InputToUpdate.Get<0>();
478     Если (const FOperatorID* OperatorID = InOutGraphOperatorData.InputVertexMap.Find(VertexName))
480       Вызывает PropagateBindUpdate(*OperatorID, VertexName, InputToUpdate.Get<1>(), InOutGraphOperatorData)
482     Иначе
484       Вызывает UE_LOGF(LogMetaSound, Error, "No input operator exists for input vertex %ls", *VertexName.ToString())
490   Вызывает UpdateOutputVertexData(InOutGraphOperatorData)
```

<a id="sym-689536"></a>

## Metasound::DynamicGraph::RebindGraphOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 494 · function

```
void Metasound::DynamicGraph::RebindGraphOutputs(FOutputVertexInterfaceData & InOutVertexData,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST с фрагментами · строки 494–500

```
496 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicGraphAlgo::RebindGraphOutputs)
499 Вызывает InOutVertexData.Bind(InOutGraphOperatorData.VertexData.GetOutputs())
```

<a id="sym-689537"></a>

## Metasound::DynamicGraph::InsertOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 502 · function

```
void Metasound::DynamicGraph::InsertOperator(FOperatorID InOperatorID,FOperatorInfo InOperatorInfo,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST с фрагментами · строки 502–548

```
504 Объявляет — using namespace DynamicGraphAlgoPrivate;
506 Объявляет — IOperator* Operator = InOperatorInfo.Operator.Get();
507 Если (nullptr == Operator)
509   Завершает вызов без значения
512 Если (FOperatorInfo* ExistingInfo = InOutGraphOperatorData.OperatorMap.Find(InOperatorID))
518   Вызывает UE_LOG(LogMetaSound, Warning, TEXT("Overriding existing operator with the same operator ID %" UPTRINT_FMT ". Duplicate operator IDs will lead to undefined behavior. Remove existing operators before adding a new one with the same ID"), InOperatorID)
520   Объявляет — TArray<FOperatorID> ConnectionsToRemove;
521   Вызывает RemoveOperator(InOperatorID, ConnectionsToRemove, InOutGraphOperatorData)
525 Если (InOperatorInfo.Ordinal != ORDINAL_NONE)
527   Если (IOperator::FExecuteFunction ExecuteFunc = Operator->GetExecuteFunction())
529     Объявляет — int32 InsertLocation = Algo::UpperBoundBy(InOutGraphOperatorData.ExecuteTable, InOperatorInfo.Ordinal, TGetOrdinal<FExecuteEntry>());
530     Вызывает InOutGraphOperatorData.ExecuteTable.Insert(FExecuteEntry(InOperatorInfo.Ordinal, InOperatorID, *Operator, ExecuteFunc), InsertLocation)
533   Если (IOperator::FPostExecuteFunction PostExecuteFunc = Operator->GetPostExecuteFunction())
535     Объявляет — int32 InsertLocation = Algo::UpperBoundBy(InOutGraphOperatorData.PostExecuteTable, InOperatorInfo.Ordinal, TGetOrdinal<FPostExecuteEntry>());
536     Вызывает InOutGraphOperatorData.PostExecuteTable.Insert(FPostExecuteEntry(InOperatorInfo.Ordinal, InOperatorID, *Operator, PostExecuteFunc), InsertLocation)
539   Если (IOperator::FResetFunction ResetFunc = Operator->GetResetFunction())
541     Объявляет — int32 InsertLocation = Algo::UpperBoundBy(InOutGraphOperatorData.ResetTable, InOperatorInfo.Ordinal, TGetOrdinal<FResetEntry>());
542     Вызывает InOutGraphOperatorData.ResetTable.Insert(FResetEntry(InOperatorInfo.Ordinal, InOperatorID, *Operator, ResetFunc), InsertLocation)
547 Вызывает InOutGraphOperatorData.OperatorMap.Add(InOperatorID, MoveTemp(InOperatorInfo))
```

<a id="sym-689538"></a>

## Metasound::DynamicGraph::RemoveOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 550 · function

```
void Metasound::DynamicGraph::RemoveOperator(FOperatorID InOperatorID,const TArray<FOperatorID> & InOperatorsConnectedToInput,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST · строки 550–573

```
552 Объявляет — using namespace DirectedGraphAlgo;
555 Перебор — for (const FOperatorID& ConnectedOperatorID : InOperatorsConnectedToInput)
557   Если (FOperatorInfo* ConnectedOperatorInfo = InOutGraphOperatorData.OperatorMap.Find(ConnectedOperatorID))
559     Перебор — for (TPair<FVertexName, TArray<FGraphOperatorData::FVertexDestination>>& VertexDestinations : ConnectedOperatorInfo->OutputConnections)
561       Вызывает VertexDestinations.Value.RemoveAllSwap([&InOperatorID](const FGraphOperatorData::FVertexDestination& Destination) { return Destination.OperatorID == InOperatorID; })
567 Вызывает InOutGraphOperatorData.OperatorMap.Remove(InOperatorID)
570 Вызывает InOutGraphOperatorData.ExecuteTable.RemoveAll([&InOperatorID](const FExecuteEntry& InEntry) { return InEntry.OperatorID == InOperatorID; })
571 Вызывает InOutGraphOperatorData.PostExecuteTable.RemoveAll([&InOperatorID](const FPostExecuteEntry& InEntry) { return InEntry.OperatorID == InOperatorID; })
572 Вызывает InOutGraphOperatorData.ResetTable.RemoveAll([&InOperatorID](const FResetEntry& InEntry) { return InEntry.OperatorID == InOperatorID; })
```

<a id="sym-689539"></a>

## Metasound::DynamicGraph::RemoveOperator::__anon9a21aa070202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 561 · function

```
Metasound::DynamicGraph::RemoveOperator::__anon9a21aa070202(const FGraphOperatorData::FVertexDestination& Destination)
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — [&InOperatorID]
561 Возвращает Destination.OperatorID == InOperatorID
```

<a id="sym-689540"></a>

## Metasound::DynamicGraph::RemoveOperator::__anon9a21aa070302

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 570 · function

```
Metasound::DynamicGraph::RemoveOperator::__anon9a21aa070302(const FExecuteEntry& InEntry)
```

Лямбда AST · строки 570–570

```
570 Захват лямбды — [&InOperatorID]
570 Возвращает InEntry.OperatorID == InOperatorID
```

<a id="sym-689541"></a>

## Metasound::DynamicGraph::RemoveOperator::__anon9a21aa070402

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 571 · function

```
Metasound::DynamicGraph::RemoveOperator::__anon9a21aa070402(const FPostExecuteEntry& InEntry)
```

Лямбда AST · строки 571–571

```
571 Захват лямбды — [&InOperatorID]
571 Возвращает InEntry.OperatorID == InOperatorID
```

<a id="sym-689542"></a>

## Metasound::DynamicGraph::RemoveOperator::__anon9a21aa070502

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 572 · function

```
Metasound::DynamicGraph::RemoveOperator::__anon9a21aa070502(const FResetEntry& InEntry)
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — [&InOperatorID]
572 Возвращает InEntry.OperatorID == InOperatorID
```

<a id="sym-689543"></a>

## Metasound::DynamicGraph::Debug::EnsureIfDynamicGraphOperatorDataTableIsCorrupt

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 578 · function

```
void Metasound::DynamicGraph::Debug::EnsureIfDynamicGraphOperatorDataTableIsCorrupt(const FDynamicGraphOperatorData & InData,const TArray<EntryType> & InTable)
```

AST · строки 578–601

```
580 Объявляет — TSet<FOperatorID> OperatorIDs;
581 Объявляет — TSet<const IOperator*> Operators;
582 Объявляет — TSet<int32> Ordinals;
584 Перебор — for (const EntryType& Entry : InTable)
586   Объявляет — bool bIsAlreadyInSet = false;
588   Вызывает Ordinals.Add(Entry.Ordinal, &bIsAlreadyInSet)
589   Вызывает ensure(!bIsAlreadyInSet)
590   Вызывает OperatorIDs.Add(Entry.OperatorID, &bIsAlreadyInSet)
591   Вызывает ensure(!bIsAlreadyInSet)
592   Вызывает Operators.Add(Entry.Operator, &bIsAlreadyInSet)
593   Вызывает ensure(!bIsAlreadyInSet)
594   Вызывает ensure(nullptr != Entry.Function)
596   Вызывает ensure(InData.OperatorMap.Contains(Entry.OperatorID))
597   Объявляет — const FOperatorInfo& Info = InData.OperatorMap[Entry.OperatorID];
598   Вызывает ensure(Info.Ordinal == Entry.Ordinal)
599   Вызывает ensure(Info.Operator.Get() == Entry.Operator)
```

<a id="sym-689544"></a>

## Metasound::DynamicGraph::Debug::EnsureIfDynamicGraphOperatorDataIsCorrupt

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.cpp, строка 603 · function

```
void Metasound::DynamicGraph::Debug::EnsureIfDynamicGraphOperatorDataIsCorrupt(const FDynamicGraphOperatorData & InData)
```

AST · строки 603–608

```
605 Вызывает EnsureIfDynamicGraphOperatorDataTableIsCorrupt<FExecuteEntry>(InData, InData.ExecuteTable)
606 Вызывает EnsureIfDynamicGraphOperatorDataTableIsCorrupt<FPostExecuteEntry>(InData, InData.PostExecuteTable)
607 Вызывает EnsureIfDynamicGraphOperatorDataTableIsCorrupt<FResetEntry>(InData, InData.ResetTable)
```

<a id="sym-689545"></a>

## Metasound::DynamicGraph::FExecuteEntry::FExecuteEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 24 · prototype

```
Metasound::DynamicGraph::FExecuteEntry::FExecuteEntry(int32 InOrdinal,FOperatorID InOperatorID,IOperator & InOperator,IOperator::FExecuteFunction InFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-689546"></a>

## Metasound::DynamicGraph::FExecuteEntry::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 26 · function

```
void Metasound::DynamicGraph::FExecuteEntry::Execute()
```

AST · строки 26–31

```
28 Вызывает check(Operator)
29 Вызывает check(Function)
30 Вызывает Function(Operator)
```

<a id="sym-689547"></a>

## Metasound::DynamicGraph::FPostExecuteEntry::FPostExecuteEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 42 · prototype

```
Metasound::DynamicGraph::FPostExecuteEntry::FPostExecuteEntry(int32 InOrdinal,FOperatorID InOperatorID,IOperator & InOperator,IOperator::FPostExecuteFunction InFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-689548"></a>

## Metasound::DynamicGraph::FPostExecuteEntry::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 44 · function

```
void Metasound::DynamicGraph::FPostExecuteEntry::PostExecute()
```

AST · строки 44–49

```
46 Вызывает check(Operator)
47 Вызывает check(Function)
48 Вызывает Function(Operator)
```

<a id="sym-689549"></a>

## Metasound::DynamicGraph::FResetEntry::FResetEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 60 · prototype

```
Metasound::DynamicGraph::FResetEntry::FResetEntry(int32 InOrdinal,FOperatorID InOperatorID,IOperator & InOperator,IOperator::FResetFunction InFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-689550"></a>

## Metasound::DynamicGraph::FResetEntry::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 62 · function

```
void Metasound::DynamicGraph::FResetEntry::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 62–67

```
64 Вызывает check(Operator)
65 Вызывает check(Function)
66 Вызывает Function(Operator, InParams)
```

<a id="sym-689551"></a>

## Metasound::DynamicGraph::FDynamicGraphOperatorData::FDynamicGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 79 · prototype

```
Metasound::DynamicGraph::FDynamicGraphOperatorData::FDynamicGraphOperatorData(const FOperatorSettings & InSettings)
```

[Разбор связанной реализации](symbols-0690.md#sym-689530)

<a id="sym-689552"></a>

## Metasound::DynamicGraph::FDynamicGraphOperatorData::FDynamicGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 80 · prototype

```
Metasound::DynamicGraph::FDynamicGraphOperatorData::FDynamicGraphOperatorData(const FOperatorSettings & InSettings,const FDynamicOperatorUpdateCallbacks & InCallbacks)
```

[Разбор связанной реализации](symbols-0690.md#sym-689531)

<a id="sym-689553"></a>

## Metasound::DynamicGraph::FDynamicGraphOperatorData::InitTables

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 83 · prototype

```
void Metasound::DynamicGraph::FDynamicGraphOperatorData::InitTables()
```

[Разбор связанной реализации](symbols-0690.md#sym-689532)

Комментарий исходника

```
Initialize the Execute/PostExecute/Reset tables.
```

<a id="sym-689554"></a>

## Metasound::DynamicGraph::IDynamicGraphInPlaceBuildable::~IDynamicGraphInPlaceBuildable

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 100 · prototype

```
Metasound::DynamicGraph::IDynamicGraphInPlaceBuildable::~IDynamicGraphInPlaceBuildable()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-689555"></a>

## Metasound::DynamicGraph::IDynamicGraphInPlaceBuildable::GetDynamicGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 111 · prototype

```
FDynamicGraphOperatorData & Metasound::DynamicGraph::IDynamicGraphInPlaceBuildable::GetDynamicGraphOperatorData()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-689556"></a>

## Metasound::DynamicGraph::SetOrdinalsAndSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 118 · prototype

```
void Metasound::DynamicGraph::SetOrdinalsAndSort(const TMap<FOperatorID,int32> & InOrdinals,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689524)

Комментарий исходника

```
Sets the ordinals of operators and sorts executions tables. 
@param InOrdinals - A map of FOperatorID to ordinal.
@param InOutGraphOperatorData - The graph data where the updated ordinals should be applied.
```

<a id="sym-689557"></a>

## Metasound::DynamicGraph::SwapOrdinalsAndSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 124 · prototype

```
void Metasound::DynamicGraph::SwapOrdinalsAndSort(const TArray<FOrdinalSwap> & InSwaps,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689525)

Комментарий исходника

```
Applies the ordinal swaps to operators and sorts execution tables.
@param InSwaps - An array of ordinal swaps.
@param InOutGraphOperatorData - The graph data where the updated ordinals should be applied.
```

<a id="sym-689558"></a>

## Metasound::DynamicGraph::PropagateBindUpdate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 137 · prototype

```
void Metasound::DynamicGraph::PropagateBindUpdate(FOperatorID InInitialOperatorID,const FVertexName & InVertexName,const FAnyDataReference & InNewReference,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689526)

Комментарий исходника

```
Propagate FVertexInterfaceData updates through the operators in the Dynamic Graph Operator Data. 

A change to an operator's input may result in a change to the operator's output. The updates to the
operator's output and any subsequent knock-on operator output updates need to be propagated through
all the relevant operators in the graph.

@param InInitialOperatorID - ID of operator which will have it's input updated.
@param InVertexName - Vertex name on the initial operator which will have it's input updated.
@param InNewReference - New data reference to apply to the operators input vertex.
@param InOutGraphOperatorData - Graph data which will be updated with new references.
```

<a id="sym-689559"></a>

## Metasound::DynamicGraph::UpdateOutputVertexData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 142 · prototype

```
void Metasound::DynamicGraph::UpdateOutputVertexData(FDynamicGraphOperatorData & InOutGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689533)

Комментарий исходника

```
Iterate through the output operators and make force that their output data references
are reflected in the graph's FOutputVertexInterfaceData
```

<a id="sym-689560"></a>

## Metasound::DynamicGraph::RebindWrappedOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 145 · prototype

```
void Metasound::DynamicGraph::RebindWrappedOperator(const FOperatorID & InOperatorID,FOperatorInfo & InOperatorInfo,FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689534)

Комментарий исходника

```
Rebinds an operator which is wrapping another operator.
```

<a id="sym-689561"></a>

## Metasound::DynamicGraph::RebindGraphInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 148 · prototype

```
void Metasound::DynamicGraph::RebindGraphInputs(FInputVertexInterfaceData & InOutVertexData,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689535)

Комментарий исходника

```
Rebind the graph inputs, updating internal operator bindings as needed.
```

<a id="sym-689562"></a>

## Metasound::DynamicGraph::RebindGraphOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 151 · prototype

```
void Metasound::DynamicGraph::RebindGraphOutputs(FOutputVertexInterfaceData & InOutVertexData,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689536)

Комментарий исходника

```
Rebind the graph inputs, updating internal operator bindings as needed.
```

<a id="sym-689563"></a>

## Metasound::DynamicGraph::InsertOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 159 · prototype

```
void Metasound::DynamicGraph::InsertOperator(FOperatorID InOperatorID,FOperatorInfo InOperatorInfo,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689537)

Комментарий исходника

```
Insert an operator into the graph data and add to execution tables.

@param InOperatorID - ID of new operator.
@param InOperatorInfo - Info containing describing operator.
@param InOutGraphOperatorData - Graph data where the operator will be inserted.
```

<a id="sym-689564"></a>

## Metasound::DynamicGraph::RemoveOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 167 · prototype

```
void Metasound::DynamicGraph::RemoveOperator(FOperatorID InOperatorID,const TArray<FOperatorID> & InOperatorsConnectedToInput,FDynamicGraphOperatorData & InOutGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689538)

Комментарий исходника

```
Remove operator and related connections from the graph data.

@param InOperatorID - ID of operator to remove.
@param InOperatorsConnectedToInput - An array of operator IDs denoting which operators connect to the input of operator being removed. 
@param InOutGraphOperatorData - Graph data where the operator will be removed from.
```

<a id="sym-689565"></a>

## Metasound::DynamicGraph::Debug::EnsureIfDynamicGraphOperatorDataIsCorrupt

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicGraphAlgo.h, строка 171 · prototype

```
void Metasound::DynamicGraph::Debug::EnsureIfDynamicGraphOperatorDataIsCorrupt(const FDynamicGraphOperatorData & InData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689544)

<a id="sym-689566"></a>

## Metasound::DynamicGraph::LexToString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 21 · function

```
const TCHAR * Metasound::DynamicGraph::LexToString(EDynamicOperatorTransformQueueAction InTransformResult)
```

AST · строки 21–37

```
23 Выбор ветви — switch (InTransformResult)
25   Ветка EDynamicOperatorTransformQueueAction::Continue
26     Возвращает TEXT("Continue")
28   Ветка EDynamicOperatorTransformQueueAction::Fence
29     Возвращает TEXT("Fence")
31   Ветка default
33     Вызывает checkNoEntry()
34     Возвращает TEXT("Unhandled")
```

<a id="sym-689567"></a>

## Metasound::DynamicGraph::DynamicOperatorPrivate::TScopeUnfreeze::TScopeUnfreeze

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 54 · function

```
Metasound::DynamicGraph::DynamicOperatorPrivate::TScopeUnfreeze::TScopeUnfreeze(VertexInterfaceDataType & InVertexData)
```

AST · строки 54–59

```
55 Инициализирует — : bIsOriginallyFrozen(InVertexData.IsVertexInterfaceFrozen()) , VertexData(InVertexData)
58 Вызывает VertexData.SetIsVertexInterfaceFrozen(false)
```

<a id="sym-689568"></a>

## Metasound::DynamicGraph::DynamicOperatorPrivate::TScopeUnfreeze::~TScopeUnfreeze

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 61 · function

```
Metasound::DynamicGraph::DynamicOperatorPrivate::TScopeUnfreeze::~TScopeUnfreeze()
```

Передаёт управление VertexData.SetIsVertexInterfaceFrozen с аргументами bIsOriginallyFrozen. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает VertexData.SetIsVertexInterfaceFrozen(bIsOriginallyFrozen)
```

<a id="sym-689569"></a>

## Metasound::DynamicGraph::FDynamicOperator::FDynamicOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 74 · function

```
Metasound::DynamicGraph::FDynamicOperator::FDynamicOperator(const FOperatorSettings & InSettings)
```

AST · строки 74–82

```
75 Инициализирует — : DynamicOperatorData(InSettings)
78 Если (!TransformQueue.IsValid())
80   Записывает в TransformQueue значение MakeShared<TSpscQueue<TUniquePtr<IDynamicOperatorTransform>>>()
```

<a id="sym-689570"></a>

## Metasound::DynamicGraph::FDynamicOperator::FDynamicOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 84 · function

```
Metasound::DynamicGraph::FDynamicOperator::FDynamicOperator(const FOperatorSettings & InSettings,TSharedPtr<TSpscQueue<TUniquePtr<IDynamicOperatorTransform>>> InTransformQueue,const FDynamicOperatorUpdateCallbacks & InOperatorUpdateCallbacks)
```

AST · строки 84–93

```
85 Инициализирует — : DynamicOperatorData(InSettings, InOperatorUpdateCallbacks) , TransformQueue(InTransformQueue)
89 Если (!TransformQueue.IsValid())
91   Записывает в TransformQueue значение MakeShared<TSpscQueue<TUniquePtr<IDynamicOperatorTransform>>>()
```

<a id="sym-689571"></a>

## Metasound::DynamicGraph::FDynamicOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 95 · function

```
void Metasound::DynamicGraph::FDynamicOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

Передаёт управление RebindGraphInputs с аргументами InOutVertexData, DynamicOperatorData. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает RebindGraphInputs(InOutVertexData, DynamicOperatorData)
```

<a id="sym-689572"></a>

## Metasound::DynamicGraph::FDynamicOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 100 · function

```
void Metasound::DynamicGraph::FDynamicOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

Передаёт управление RebindGraphOutputs с аргументами InOutVertexData, DynamicOperatorData. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает RebindGraphOutputs(InOutVertexData, DynamicOperatorData)
```

<a id="sym-689573"></a>

## Metasound::DynamicGraph::FDynamicOperator::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 105 · function

```
IOperator::FResetFunction Metasound::DynamicGraph::FDynamicOperator::GetResetFunction()
```

Применяет унарный оператор & к StaticReset и возвращает результат.

AST · строки 105–108

```
107 Возвращает &StaticReset
```

<a id="sym-689574"></a>

## Metasound::DynamicGraph::FDynamicOperator::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 110 · function

```
IOperator::FExecuteFunction Metasound::DynamicGraph::FDynamicOperator::GetExecuteFunction()
```

Применяет унарный оператор & к StaticExecute и возвращает результат.

AST · строки 110–113

```
112 Возвращает &StaticExecute
```

<a id="sym-689575"></a>

## Metasound::DynamicGraph::FDynamicOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 115 · function

```
IOperator::FPostExecuteFunction Metasound::DynamicGraph::FDynamicOperator::GetPostExecuteFunction()
```

Применяет унарный оператор & к StaticPostExecute и возвращает результат.

AST · строки 115–118

```
117 Возвращает &StaticPostExecute
```

<a id="sym-689576"></a>

## Metasound::DynamicGraph::FDynamicOperator::FlushEnqueuedTransforms

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 120 · function

```
void Metasound::DynamicGraph::FDynamicOperator::FlushEnqueuedTransforms()
```

AST с фрагментами · строки 120–134

```
122 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperator::FlushEnqueuedTransforms)
124 Цикл с условием — while (TOptional<TUniquePtr<IDynamicOperatorTransform>> Transform = TransformQueue->Dequeue())
126   Если (Transform.IsSet())
128     Если (Transform->IsValid())
130       Вызывает (*Transform)->Transform(DynamicOperatorData)
```

<a id="sym-689577"></a>

## Metasound::DynamicGraph::FDynamicOperator::GetDynamicGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 136 · function

```
FDynamicGraphOperatorData & Metasound::DynamicGraph::FDynamicOperator::GetDynamicGraphOperatorData()
```

Границы Ctags · строки 136–139

```
138 Возвращает DynamicOperatorData
```

<a id="sym-689578"></a>

## Metasound::DynamicGraph::FDynamicOperator::ApplyTransformsUntilFence

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 141 · function

```
void Metasound::DynamicGraph::FDynamicOperator::ApplyTransformsUntilFence()
```

AST с фрагментами · строки 141–163

```
143 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperator::ApplyTransformsUntilFence)
145 Если (!bExecuteFenceIsSet)
147   Цикл с условием — while (TOptional<TUniquePtr<IDynamicOperatorTransform>> Transform = TransformQueue->Dequeue())
149     Если (Transform.IsSet())
151       Если (Transform->IsValid())
153         Объявляет — EDynamicOperatorTransformQueueAction Result = (*Transform)->Transform(DynamicOperatorData);
154         Если (EDynamicOperatorTransformQueueAction::Fence == Result)
156           Записывает в bExecuteFenceIsSet значение true
157           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-689579"></a>

## Metasound::DynamicGraph::FDynamicOperator::ApplyTransformsUntilFenceOrTimeout

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 165 · function

```
void Metasound::DynamicGraph::FDynamicOperator::ApplyTransformsUntilFenceOrTimeout(double InTimeoutInSeconds)
```

AST с фрагментами · строки 165–201

```
167 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperator::ApplyTransformsUntilFenceOrTimeout)
169 Если (bExecuteFenceIsSet)
172   Завершает вызов без значения
175 Объявляет — TOptional<TUniquePtr<IDynamicOperatorTransform>> Transform = TransformQueue->Dequeue();
177 Если (Transform)
179   Вызывает check(FPlatformTime::GetSecondsPerCycle() > 0)
180   Объявляет — const uint64 BreakTimeInCycles = FPlatformTime::Cycles64() + static_cast<uint64>(InTimeoutInSeconds / FPlatformTime::GetSecondsPerCycle());
181   Тело цикла — do
183     Если (Transform.IsSet() && Transform->IsValid())
185       Объявляет — EDynamicOperatorTransformQueueAction Result = (*Transform)->Transform(DynamicOperatorData);
186       Если (EDynamicOperatorTransformQueueAction::Fence == Result)
188         Записывает в bExecuteFenceIsSet значение true
189         Выходит из ближайшего цикла или switch — break;
193     Если (FPlatformTime::Cycles64() >= BreakTimeInCycles)
195       Вызывает UE_LOGF(LogMetaSound, Verbose, "Transforms exceeded duration.")
196       Выходит из ближайшего цикла или switch — break;
181   Условие продолжения — ((Transform = TransformQueue->Dequeue()))
```

<a id="sym-689580"></a>

## Metasound::DynamicGraph::FDynamicOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 203 · function

```
void Metasound::DynamicGraph::FDynamicOperator::Execute()
```

AST · строки 203–220

```
205 Объявляет — using namespace DynamicOperatorPrivate;
207 Если (MetaSoundExperimentalTransformTimeoutInSeconds > 0)
209   Вызывает ApplyTransformsUntilFenceOrTimeout(MetaSoundExperimentalTransformTimeoutInSeconds)
211 Иначе
213   Вызывает ApplyTransformsUntilFence()
216 Перебор — for (FExecuteEntry& Entry : DynamicOperatorData.ExecuteTable)
218   Вызывает Entry.Execute()
```

<a id="sym-689581"></a>

## Metasound::DynamicGraph::FDynamicOperator::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 222 · function

```
void Metasound::DynamicGraph::FDynamicOperator::PostExecute()
```

AST · строки 222–230

```
224 Перебор — for (FPostExecuteEntry& Entry : ReverseIterate(DynamicOperatorData.PostExecuteTable))
226   Вызывает Entry.PostExecute()
229 Записывает в bExecuteFenceIsSet значение false
```

<a id="sym-689582"></a>

## Metasound::DynamicGraph::FDynamicOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 232 · function

```
void Metasound::DynamicGraph::FDynamicOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 232–239

```
234 Вызывает FlushEnqueuedTransforms()
235 Перебор — for (FResetEntry& Entry : DynamicOperatorData.ResetTable)
237   Вызывает Entry.Reset(InParams)
```

<a id="sym-689583"></a>

## Metasound::DynamicGraph::FDynamicOperator::StaticReset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 241 · function

```
void Metasound::DynamicGraph::FDynamicOperator::StaticReset(IOperator * InOperator,const IOperator::FResetParams & InParams)
```

AST · строки 241–244

```
243 Вызывает static_cast<FDynamicOperator*>(InOperator)->Reset(InParams)
```

<a id="sym-689584"></a>

## Metasound::DynamicGraph::FDynamicOperator::StaticExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 246 · function

```
void Metasound::DynamicGraph::FDynamicOperator::StaticExecute(IOperator * InOperator)
```

AST · строки 246–249

```
248 Вызывает static_cast<FDynamicOperator*>(InOperator)->Execute()
```

<a id="sym-689585"></a>

## Metasound::DynamicGraph::FDynamicOperator::StaticPostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 251 · function

```
void Metasound::DynamicGraph::FDynamicOperator::StaticPostExecute(IOperator * InOperator)
```

AST · строки 251–254

```
253 Вызывает static_cast<FDynamicOperator*>(InOperator)->PostExecute()
```

<a id="sym-689586"></a>

## Metasound::DynamicGraph::FNullTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 256 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FNullTransform::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST · строки 256–259

```
258 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689587"></a>

## Metasound::DynamicGraph::FSetOperatorOrdinalsAndSort::FSetOperatorOrdinalsAndSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 262 · function

```
Metasound::DynamicGraph::FSetOperatorOrdinalsAndSort::FSetOperatorOrdinalsAndSort(TMap<FOperatorID,int32> InOrdinals)
```

AST · строки 262–265

```
263 Инициализирует — : Ordinals(MoveTemp(InOrdinals))
264 Пустое тело функции.
```

<a id="sym-689588"></a>

## Metasound::DynamicGraph::FSetOperatorOrdinalsAndSort::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 267 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FSetOperatorOrdinalsAndSort::Transform(FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST с фрагментами · строки 267–274

```
269 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::SetOperatorOrdinalsAndSort)
271 Вызывает SetOrdinalsAndSort(Ordinals, InOutGraphOperatorData)
273 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689589"></a>

## Metasound::DynamicGraph::FSwapOperatorOrdinalsAndSort::FSwapOperatorOrdinalsAndSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 277 · function

```
Metasound::DynamicGraph::FSwapOperatorOrdinalsAndSort::FSwapOperatorOrdinalsAndSort(TArray<FOrdinalSwap> InSwaps)
```

AST · строки 277–280

```
278 Инициализирует — : Swaps(MoveTemp(InSwaps))
279 Пустое тело функции.
```

<a id="sym-689590"></a>

## Metasound::DynamicGraph::FSwapOperatorOrdinalsAndSort::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 282 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FSwapOperatorOrdinalsAndSort::Transform(FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST с фрагментами · строки 282–289

```
284 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::SwapOperatorOrdinalsAndSort)
286 Вызывает SwapOrdinalsAndSort(Swaps, InOutGraphOperatorData)
288 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689591"></a>

## Metasound::DynamicGraph::FInsertOperator::FInsertOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 292 · function

```
Metasound::DynamicGraph::FInsertOperator::FInsertOperator(FOperatorID InOperatorID,FOperatorInfo InInfo)
```

AST · строки 292–296

```
293 Инициализирует — : OperatorID(InOperatorID) , OperatorInfo(MoveTemp(InInfo))
295 Пустое тело функции.
```

<a id="sym-689592"></a>

## Metasound::DynamicGraph::FInsertOperator::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 298 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FInsertOperator::Transform(FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST с фрагментами · строки 298–305

```
300 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::InsertOperator)
302 Вызывает InsertOperator(OperatorID, MoveTemp(OperatorInfo), InOutGraphOperatorData)
304 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689593"></a>

## Metasound::DynamicGraph::FRemoveOperator::FRemoveOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 308 · function

```
Metasound::DynamicGraph::FRemoveOperator::FRemoveOperator(FOperatorID InOperatorID,TArray<FOperatorID> InOperatorsConnectedToInput)
```

AST · строки 308–312

```
309 Инициализирует — : OperatorID(InOperatorID) , OperatorsConnectedToInput(MoveTemp(InOperatorsConnectedToInput))
311 Пустое тело функции.
```

<a id="sym-689594"></a>

## Metasound::DynamicGraph::FRemoveOperator::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 314 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FRemoveOperator::Transform(FDynamicGraphOperatorData & InOutGraphOperatorData)
```

AST с фрагментами · строки 314–321

```
316 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::RemoveOperator)
318 Вызывает RemoveOperator(OperatorID, OperatorsConnectedToInput, InOutGraphOperatorData)
320 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689595"></a>

## Metasound::DynamicGraph::FAddInput::FAddInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 324 · function

```
Metasound::DynamicGraph::FAddInput::FAddInput(FOperatorID InOperatorID,const FVertexName & InVertexName,FAnyDataReference InDataReference)
```

AST · строки 324–329

```
325 Инициализирует — : OperatorID(InOperatorID) , VertexName(InVertexName) , DataReference(InDataReference)
328 Пустое тело функции.
```

<a id="sym-689596"></a>

## Metasound::DynamicGraph::FAddInput::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 331 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FAddInput::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST с фрагментами · строки 331–370

```
333 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::AddInput)
335 Объявляет — FOperatorInfo* OpInfo = InGraphOperatorData.OperatorMap.Find(OperatorID);
336 Если (nullptr == OpInfo)
338   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find operator with ID %" UPTRINT_FMT " when adding input %s."), OperatorID, *VertexName.ToString())
339   Возвращает EDynamicOperatorTransformQueueAction::Continue
342 Объявляет — const FInputDataVertex& OperatorInputVertex = OpInfo->VertexData.GetInputs().GetVertex(VertexName);
344 Объявляет — FInputVertexInterfaceData& GraphInputData = InGraphOperatorData.VertexData.GetInputs();
347 Объявляет — DynamicOperatorPrivate::TScopeUnfreeze Unfreeze(GraphInputData);
350 Вызывает GraphInputData.AddVertex(OperatorInputVertex)
352 Вызывает GraphInputData.SetVertex(VertexName, DataReference)
354 Вызывает InGraphOperatorData.InputVertexMap.Add(VertexName, OperatorID)
357 Если (InGraphOperatorData.OperatorUpdateCallbacks.OnInputAdded)
359   Вызывает InGraphOperatorData.OperatorUpdateCallbacks.OnInputAdded(VertexName, InGraphOperatorData.VertexData.GetInputs())
363 Вызывает PropagateBindUpdate(OperatorID, VertexName, DataReference, InGraphOperatorData)
367 Вызывает UpdateOutputVertexData(InGraphOperatorData)
369 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689597"></a>

## Metasound::DynamicGraph::FRemoveInput::FRemoveInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 373 · function

```
Metasound::DynamicGraph::FRemoveInput::FRemoveInput(const FVertexName & InVertexName)
```

AST · строки 373–376

```
374 Инициализирует — : VertexName(InVertexName)
375 Пустое тело функции.
```

<a id="sym-689598"></a>

## Metasound::DynamicGraph::FRemoveInput::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 378 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FRemoveInput::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST с фрагментами · строки 378–396

```
380 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::RemoveInput)
382 Вызывает InGraphOperatorData.InputVertexMap.Remove(VertexName)
385 Объявляет — DynamicOperatorPrivate::TScopeUnfreeze Unfreeze(InGraphOperatorData.VertexData.GetInputs());
386 Вызывает InGraphOperatorData.VertexData.GetInputs().RemoveVertex(VertexName)
390 Если (InGraphOperatorData.OperatorUpdateCallbacks.OnInputRemoved)
392   Вызывает InGraphOperatorData.OperatorUpdateCallbacks.OnInputRemoved(VertexName, InGraphOperatorData.VertexData.GetInputs())
395 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689599"></a>

## Metasound::DynamicGraph::FAddOutput::FAddOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 399 · function

```
Metasound::DynamicGraph::FAddOutput::FAddOutput(FOperatorID InOperatorID,const FVertexName & InVertexName)
```

AST · строки 399–403

```
400 Инициализирует — : OperatorID(InOperatorID) , VertexName(InVertexName)
402 Пустое тело функции.
```

<a id="sym-689600"></a>

## Metasound::DynamicGraph::FAddOutput::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 405 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FAddOutput::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST с фрагментами · строки 405–444

```
407 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::AddOutput)
409 Объявляет — FOperatorInfo* OpInfo = InGraphOperatorData.OperatorMap.Find(OperatorID);
410 Если (nullptr == OpInfo)
412   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find operator with ID %" UPTRINT_FMT " when adding output %s."), OperatorID, *VertexName.ToString())
413   Возвращает EDynamicOperatorTransformQueueAction::Continue
416 Объявляет — const FOutputDataVertex& OperatorOutputVertex = OpInfo->VertexData.GetOutputs().GetVertex(VertexName);
417 Объявляет — const FAnyDataReference* Ref = OpInfo->VertexData.GetOutputs().FindDataReference(VertexName);
419 Если (nullptr == Ref)
421   Вызывает UE_LOGF(LogMetaSound, Error, "Could not find data reference when creating output %ls", *VertexName.ToString())
422   Возвращает EDynamicOperatorTransformQueueAction::Continue
425 Объявляет — FOutputVertexInterfaceData& GraphOutputData = InGraphOperatorData.VertexData.GetOutputs();
428 Объявляет — DynamicOperatorPrivate::TScopeUnfreeze Unfreeze(GraphOutputData);
431 Вызывает GraphOutputData.AddVertex(OperatorOutputVertex)
433 Вызывает GraphOutputData.SetVertex(VertexName, *Ref)
435 Вызывает InGraphOperatorData.OutputVertexMap.Add(VertexName, OperatorID)
438 Если (InGraphOperatorData.OperatorUpdateCallbacks.OnOutputAdded)
440   Вызывает InGraphOperatorData.OperatorUpdateCallbacks.OnOutputAdded(VertexName, InGraphOperatorData.VertexData.GetOutputs())
443 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689601"></a>

## Metasound::DynamicGraph::FRemoveOutput::FRemoveOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 447 · function

```
Metasound::DynamicGraph::FRemoveOutput::FRemoveOutput(const FVertexName & InVertexName)
```

AST · строки 447–450

```
448 Инициализирует — : VertexName(InVertexName)
449 Пустое тело функции.
```

<a id="sym-689602"></a>

## Metasound::DynamicGraph::FRemoveOutput::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 452 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FRemoveOutput::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST с фрагментами · строки 452–470

```
454 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::RemoveOutput)
456 Вызывает InGraphOperatorData.OutputVertexMap.Remove(VertexName)
459 Объявляет — DynamicOperatorPrivate::TScopeUnfreeze Unfreeze(InGraphOperatorData.VertexData.GetOutputs());
460 Вызывает InGraphOperatorData.VertexData.GetOutputs().RemoveVertex(VertexName)
464 Если (InGraphOperatorData.OperatorUpdateCallbacks.OnOutputRemoved)
466   Вызывает InGraphOperatorData.OperatorUpdateCallbacks.OnOutputRemoved(VertexName, InGraphOperatorData.VertexData.GetOutputs())
469 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689603"></a>

## Metasound::DynamicGraph::FExecuteFence::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 473 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FExecuteFence::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST · строки 473–476

```
475 Возвращает EDynamicOperatorTransformQueueAction::Fence
```

<a id="sym-689604"></a>

## Metasound::DynamicGraph::FConnectOperators::FConnectOperators

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 479 · function

```
Metasound::DynamicGraph::FConnectOperators::FConnectOperators(FOperatorID InFromOpID,const FName & InFromVert,FOperatorID InToOpID,const FName & InToVert)
```

AST · строки 479–485

```
480 Инициализирует — : FromOpID(InFromOpID) , ToOpID(InToOpID) , FromVert(InFromVert) , ToVert(InToVert)
484 Пустое тело функции.
```

<a id="sym-689605"></a>

## Metasound::DynamicGraph::FConnectOperators::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 487 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FConnectOperators::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST с фрагментами · строки 487–525

```
489 Объявляет — using namespace DirectedGraphAlgo;
491 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::ConnectOperators)
493 Объявляет — FOperatorInfo* FromOpInfo = InGraphOperatorData.OperatorMap.Find(FromOpID);
494 Объявляет — FOperatorInfo* ToOpInfo = InGraphOperatorData.OperatorMap.Find(ToOpID);
496 Если (nullptr == FromOpInfo)
498   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find operator with ID %" UPTRINT_FMT " when connecting from %" UPTRINT_FMT ":%s to %" UPTRINT_FMT ":%s"), FromOpID, FromOpID, *FromVert.ToString(), ToOpID, *ToVert.ToString())
499   Возвращает EDynamicOperatorTransformQueueAction::Continue
502 Если (nullptr == ToOpInfo)
504   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find operator with ID %" UPTRINT_FMT " when connecting from %" UPTRINT_FMT ":%s to %" UPTRINT_FMT ":%s"), ToOpID, FromOpID, *FromVert.ToString(), ToOpID, *ToVert.ToString())
505   Возвращает EDynamicOperatorTransformQueueAction::Continue
508 Объявляет — const FAnyDataReference* FromRef = FromOpInfo->VertexData.GetOutputs().FindDataReference(FromVert);
509 Если (nullptr == FromRef)
511   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find output data reference with vertex name %s when connecting from %" UPTRINT_FMT ":%s to %" UPTRINT_FMT ":%s"), *FromVert.ToString(), FromOpID, *FromVert.ToString(), ToOpID, *ToVert.ToString())
512   Возвращает EDynamicOperatorTransformQueueAction::Continue
516 Вызывает PropagateBindUpdate(ToOpID, ToVert, *FromRef, InGraphOperatorData)
520 Вызывает UpdateOutputVertexData(InGraphOperatorData)
522 Вызывает FromOpInfo->OutputConnections.FindOrAdd(FromVert).Add(FGraphOperatorData::FVertexDestination{ToOpID, ToVert})
524 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689606"></a>

## Metasound::DynamicGraph::FSwapOperatorConnection::FSwapOperatorConnection

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 528 · function

```
Metasound::DynamicGraph::FSwapOperatorConnection::FSwapOperatorConnection(FOperatorID InOriginalFromOpID,const FName & InOriginalFromVert,FOperatorID InNewFromOpID,const FName & InNewFromVert,FOperatorID InToOpID,const FName & InToVert)
```

AST · строки 528–535

```
529 Инициализирует — : ConnectTransform(InNewFromOpID, InNewFromVert, InToOpID, InToVert) , OriginalFromOpID(InOriginalFromOpID) , ToOpID(InToOpID) , OriginalFromVert(InOriginalFromVert) , ToVert(InToVert)
534 Пустое тело функции.
```

<a id="sym-689607"></a>

## Metasound::DynamicGraph::FSwapOperatorConnection::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 537 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FSwapOperatorConnection::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST с фрагментами · строки 537–565

```
539 Объявляет — using namespace DirectedGraphAlgo;
541 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::DisconnectOperators)
545 Объявляет — EDynamicOperatorTransformQueueAction NextAction = ConnectTransform.Transform(InGraphOperatorData);
546 Вызывает check(NextAction == EDynamicOperatorTransformQueueAction::Continue)
549 Объявляет — FOperatorInfo* OriginalFromOpInfo = InGraphOperatorData.OperatorMap.Find(OriginalFromOpID);
551 Если (nullptr == OriginalFromOpInfo)
553   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find operator with ID %" UPTRINT_FMT " when disconnecting from %" UPTRINT_FMT ":%s to %" UPTRINT_FMT ":%s"), OriginalFromOpID, OriginalFromOpID, *OriginalFromVert.ToString(), ToOpID, *ToVert.ToString())
554   Возвращает EDynamicOperatorTransformQueueAction::Continue
558 Объявляет — auto IsDestinationToRemove = [&](const FGraphOperatorData::FVertexDestination& Dst) { return (Dst.OperatorID == ToOpID) && (Dst.VertexName == ToVert); };
562 Вызывает OriginalFromOpInfo->OutputConnections.FindOrAdd(OriginalFromVert).RemoveAll(IsDestinationToRemove)
564 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689608"></a>

## Metasound::DynamicGraph::FSwapOperatorConnection::Transform::__anon90ed07fe0102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 559 · function

```
Metasound::DynamicGraph::FSwapOperatorConnection::Transform::__anon90ed07fe0102(const FGraphOperatorData::FVertexDestination& Dst)
```

Лямбда AST · строки 559–561

```
558 Захват лямбды — [&]
560 Возвращает (Dst.OperatorID == ToOpID) && (Dst.VertexName == ToVert)
```

<a id="sym-689609"></a>

## Metasound::DynamicGraph::FRemoveOperatorConnection::FRemoveOperatorConnection

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 568 · function

```
Metasound::DynamicGraph::FRemoveOperatorConnection::FRemoveOperatorConnection(FOperatorID InFromOpID,const FName & InFromVertName,FOperatorID InToOpID,const FName & InToVertName,FAnyDataReference InDataReference)
```

AST · строки 568–575

```
569 Инициализирует — : SetOperatorInputTransform(InToOpID, InToVertName, MoveTemp(InDataReference)) , FromOpID(InFromOpID) , ToOpID(InToOpID) , FromVertName(InFromVertName) , ToVertName(InToVertName)
574 Пустое тело функции.
```

<a id="sym-689610"></a>

## Metasound::DynamicGraph::FRemoveOperatorConnection::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 577 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FRemoveOperatorConnection::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST с фрагментами · строки 577–604

```
579 Объявляет — using namespace DirectedGraphAlgo;
581 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::DisconnectOperators)
584 Объявляет — FOperatorInfo* FromOpInfo = InGraphOperatorData.OperatorMap.Find(FromOpID);
586 Если (nullptr == FromOpInfo)
588   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find operator with ID %" UPTRINT_FMT " when disconnecting from %" UPTRINT_FMT ":%s to %" UPTRINT_FMT ":%s"), FromOpID, FromOpID, *FromVertName.ToString(), ToOpID, *ToVertName.ToString())
589   Возвращает EDynamicOperatorTransformQueueAction::Continue
593 Объявляет — auto IsDestinationToRemove = [&](const FGraphOperatorData::FVertexDestination& Dst) { return (Dst.OperatorID == ToOpID) && (Dst.VertexName == ToVertName); };
597 Вызывает FromOpInfo->OutputConnections.FindOrAdd(FromVertName).RemoveAll(IsDestinationToRemove)
600 Объявляет — EDynamicOperatorTransformQueueAction NextAction = SetOperatorInputTransform.Transform(InGraphOperatorData);
601 Вызывает check(NextAction == EDynamicOperatorTransformQueueAction::Continue)
603 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689611"></a>

## Metasound::DynamicGraph::FRemoveOperatorConnection::Transform::__anon90ed07fe0202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 594 · function

```
Metasound::DynamicGraph::FRemoveOperatorConnection::Transform::__anon90ed07fe0202(const FGraphOperatorData::FVertexDestination& Dst)
```

Лямбда AST · строки 594–596

```
593 Захват лямбды — [&]
595 Возвращает (Dst.OperatorID == ToOpID) && (Dst.VertexName == ToVertName)
```

<a id="sym-689612"></a>

## Metasound::DynamicGraph::FSetOperatorInput::FSetOperatorInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 607 · function

```
Metasound::DynamicGraph::FSetOperatorInput::FSetOperatorInput(FOperatorID InToOpID,const FName & InToVert,FAnyDataReference InDataRef)
```

AST · строки 607–612

```
608 Инициализирует — : ToOpID(InToOpID) , ToVert(InToVert) , DataRef(InDataRef)
611 Пустое тело функции.
```

<a id="sym-689613"></a>

## Metasound::DynamicGraph::FSetOperatorInput::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 614 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FSetOperatorInput::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST с фрагментами · строки 614–643

```
616 Объявляет — using namespace DirectedGraphAlgo;
618 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::SetOperatorInput)
620 Объявляет — FOperatorInfo* ToOpInfo = InGraphOperatorData.OperatorMap.Find(ToOpID);
622 Если (nullptr == ToOpInfo)
624   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find operator with ID %" UPTRINT_FMT " when setting value for %" UPTRINT_FMT ":%s"), ToOpID, ToOpID, *ToVert.ToString())
625   Возвращает EDynamicOperatorTransformQueueAction::Continue
628 Объявляет — const FAnyDataReference* Ref = ToOpInfo->VertexData.GetInputs().FindDataReference(ToVert);
629 Если (nullptr == Ref)
631   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find input data reference with vertex name %s when setting %" UPTRINT_FMT ":%s"), *ToVert.ToString(), ToOpID, *ToVert.ToString())
632   Возвращает EDynamicOperatorTransformQueueAction::Continue
636 Вызывает PropagateBindUpdate(ToOpID, ToVert, MoveTemp(DataRef), InGraphOperatorData)
640 Вызывает UpdateOutputVertexData(InGraphOperatorData)
642 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689614"></a>

## Metasound::DynamicGraph::FAtomicTransform::FAtomicTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 646 · function

```
Metasound::DynamicGraph::FAtomicTransform::FAtomicTransform(TArray<TUniquePtr<IDynamicOperatorTransform>> InTransforms)
```

AST · строки 646–649

```
647 Инициализирует — : Transforms(MoveTemp(InTransforms))
648 Пустое тело функции.
```

<a id="sym-689615"></a>

## Metasound::DynamicGraph::FAtomicTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 651 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FAtomicTransform::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST с фрагментами · строки 651–671

```
653 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::AtomicTransform)
655 Объявляет — EDynamicOperatorTransformQueueAction Result = EDynamicOperatorTransformQueueAction::Continue;
657 Перебор — for (TUniquePtr<IDynamicOperatorTransform>& TransformPtr : Transforms)
659   Если (TransformPtr.IsValid())
661     Если (EDynamicOperatorTransformQueueAction::Continue != Result)
663       Вызывает UE_LOGF(LogMetaSound, Error, "Encountered unsupported dynamic operator transform result (%ls) during atomic operator trasnform.", LexToString(Result))
666     Записывает в Result значение TransformPtr->Transform(InGraphOperatorData)
670 Возвращает Result
```

<a id="sym-689616"></a>

## Metasound::DynamicGraph::FBeginAudioFadeTransform::FBeginAudioFadeTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 673 · function

```
Metasound::DynamicGraph::FBeginAudioFadeTransform::FBeginAudioFadeTransform(FOperatorID InOperatorIDToFade,EAudioFadeType InFadeType,TArrayView<const FVertexName> InInputVerticesToFade,TArrayView<const FVertexName> InOutputVerticesToFade)
```

AST · строки 673–679

```
674 Инициализирует — : OperatorIDToFade(InOperatorIDToFade) , InitFadeState(InFadeType == EAudioFadeType::FadeIn ? FAudioFadeOperatorWrapper::EFadeState::FadingIn : FAudioFadeOperatorWrapper::EFadeState::FadingOut) , InputVerticesToFade(InInputVerticesToFade) , OutputVerticesToFade(InOutputVerticesToFade)
678 Пустое тело функции.
```

<a id="sym-689617"></a>

## Metasound::DynamicGraph::FBeginAudioFadeTransform::FBeginAudioFadeTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 681 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FBeginAudioFadeTransform::FBeginAudioFadeTransform::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

Границы Ctags с фрагментами · строки 681–699

```
683 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::BeginAudioFadeTransform)
685 Если (FOperatorInfo* OperatorInfo = InGraphOperatorData.OperatorMap.Find(OperatorIDToFade))
688   Записывает в OperatorInfo->Operator значение MakeUnique<FAudioFadeOperatorWrapper>(InitFadeState, InGraphOperatorData.OperatorSettings, OperatorInfo->VertexData.GetInputs(), MoveTemp(OperatorInfo->Operator), InputVerticesToFade, OutputVerticesToFade)
691   Вызывает RebindWrappedOperator(OperatorIDToFade, *OperatorInfo, InGraphOperatorData)
693 Иначе
695   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find operator with ID %" UPTRINT_FMT " when applying audio fade out."), OperatorIDToFade)
698 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689618"></a>

## Metasound::DynamicGraph::FEndAudioFadeTransform::FEndAudioFadeTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 701 · function

```
Metasound::DynamicGraph::FEndAudioFadeTransform::FEndAudioFadeTransform(FOperatorID InOperatorIDToFade)
```

AST · строки 701–704

```
702 Инициализирует — : OperatorIDToFade(InOperatorIDToFade)
703 Пустое тело функции.
```

<a id="sym-689619"></a>

## Metasound::DynamicGraph::FEndAudioFadeTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.cpp, строка 706 · function

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FEndAudioFadeTransform::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

AST с фрагментами · строки 706–727

```
708 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::DynamicOperator::EndAudioFadeTransform)
710 Если (FOperatorInfo* OperatorInfo = InGraphOperatorData.OperatorMap.Find(OperatorIDToFade))
712   Объявляет — FAudioFadeOperatorWrapper* Wrapper = static_cast<FAudioFadeOperatorWrapper*>(OperatorInfo->Operator.Get());
713   Вызывает check(Wrapper)
716   Записывает в OperatorInfo->Operator значение Wrapper->ReleaseOperator()
719   Вызывает RebindWrappedOperator(OperatorIDToFade, *OperatorInfo, InGraphOperatorData)
721 Иначе
723   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find operator with ID %" UPTRINT_FMT " when applying audio fade out."), OperatorIDToFade)
726 Возвращает EDynamicOperatorTransformQueueAction::Continue
```

<a id="sym-689620"></a>

## Metasound::DynamicGraph::IDynamicOperatorTransform::~IDynamicOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 48 · prototype

```
Metasound::DynamicGraph::IDynamicOperatorTransform::~IDynamicOperatorTransform()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-689621"></a>

## Metasound::DynamicGraph::IDynamicOperatorTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 49 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::IDynamicOperatorTransform::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-689622"></a>

## Metasound::DynamicGraph::FDynamicOperator::FDynamicOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 60 · prototype

```
Metasound::DynamicGraph::FDynamicOperator::FDynamicOperator(const FOperatorSettings & InSettings)
```

[Разбор связанной реализации](symbols-0690.md#sym-689569)

<a id="sym-689623"></a>

## Metasound::DynamicGraph::FDynamicOperator::FDynamicOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 61 · prototype

```
Metasound::DynamicGraph::FDynamicOperator::FDynamicOperator(const FOperatorSettings & InSettings,TSharedPtr<TSpscQueue<TUniquePtr<IDynamicOperatorTransform>>> TransformQueue,const FDynamicOperatorUpdateCallbacks & InOperatorUpdateCallbacks)
```

[Разбор связанной реализации](symbols-0690.md#sym-689570)

<a id="sym-689624"></a>

## Metasound::DynamicGraph::FDynamicOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 63 · prototype

```
void Metasound::DynamicGraph::FDynamicOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689571)

<a id="sym-689625"></a>

## Metasound::DynamicGraph::FDynamicOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 64 · prototype

```
void Metasound::DynamicGraph::FDynamicOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689572)

<a id="sym-689626"></a>

## Metasound::DynamicGraph::FDynamicOperator::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 66 · prototype

```
IOperator::FResetFunction Metasound::DynamicGraph::FDynamicOperator::GetResetFunction()
```

[Разбор связанной реализации](symbols-0690.md#sym-689573)

<a id="sym-689627"></a>

## Metasound::DynamicGraph::FDynamicOperator::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 68 · prototype

```
IOperator::FExecuteFunction Metasound::DynamicGraph::FDynamicOperator::GetExecuteFunction()
```

[Разбор связанной реализации](symbols-0690.md#sym-689574)

<a id="sym-689628"></a>

## Metasound::DynamicGraph::FDynamicOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 70 · prototype

```
IOperator::FPostExecuteFunction Metasound::DynamicGraph::FDynamicOperator::GetPostExecuteFunction()
```

[Разбор связанной реализации](symbols-0690.md#sym-689575)

<a id="sym-689629"></a>

## Metasound::DynamicGraph::FDynamicOperator::FlushEnqueuedTransforms

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 73 · prototype

```
void Metasound::DynamicGraph::FDynamicOperator::FlushEnqueuedTransforms()
```

[Разбор связанной реализации](symbols-0690.md#sym-689576)

Комментарий исходника

```
Force all transformations in the transaction queue to be applied.
```

<a id="sym-689630"></a>

## Metasound::DynamicGraph::FDynamicOperator::GetDynamicGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 80 · prototype

```
FDynamicGraphOperatorData & Metasound::DynamicGraph::FDynamicOperator::GetDynamicGraphOperatorData()
```

[Разбор связанной реализации](symbols-0690.md#sym-689577)

<a id="sym-689631"></a>

## Metasound::DynamicGraph::FDynamicOperator::ApplyTransformsUntilFence

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 82 · prototype

```
void Metasound::DynamicGraph::FDynamicOperator::ApplyTransformsUntilFence()
```

[Разбор связанной реализации](symbols-0690.md#sym-689578)

<a id="sym-689632"></a>

## Metasound::DynamicGraph::FDynamicOperator::ApplyTransformsUntilFenceOrTimeout

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 83 · prototype

```
void Metasound::DynamicGraph::FDynamicOperator::ApplyTransformsUntilFenceOrTimeout(double InTimeoutInSeconds)
```

[Разбор связанной реализации](symbols-0690.md#sym-689579)

<a id="sym-689633"></a>

## Metasound::DynamicGraph::FDynamicOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 84 · prototype

```
void Metasound::DynamicGraph::FDynamicOperator::Execute()
```

[Разбор связанной реализации](symbols-0690.md#sym-689580)

<a id="sym-689634"></a>

## Metasound::DynamicGraph::FDynamicOperator::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 85 · prototype

```
void Metasound::DynamicGraph::FDynamicOperator::PostExecute()
```

[Разбор связанной реализации](symbols-0690.md#sym-689581)

<a id="sym-689635"></a>

## Metasound::DynamicGraph::FDynamicOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 86 · prototype

```
void Metasound::DynamicGraph::FDynamicOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689582)

<a id="sym-689636"></a>

## Metasound::DynamicGraph::FDynamicOperator::StaticReset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 88 · prototype

```
void Metasound::DynamicGraph::FDynamicOperator::StaticReset(IOperator * InOperator,const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689583)

<a id="sym-689637"></a>

## Metasound::DynamicGraph::FDynamicOperator::StaticExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 89 · prototype

```
void Metasound::DynamicGraph::FDynamicOperator::StaticExecute(IOperator * InOperator)
```

[Разбор связанной реализации](symbols-0690.md#sym-689584)

<a id="sym-689638"></a>

## Metasound::DynamicGraph::FDynamicOperator::StaticPostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 90 · prototype

```
void Metasound::DynamicGraph::FDynamicOperator::StaticPostExecute(IOperator * InOperator)
```

[Разбор связанной реализации](symbols-0690.md#sym-689585)

<a id="sym-689639"></a>

## Metasound::DynamicGraph::FNullTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 102 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FNullTransform::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689586)

<a id="sym-689640"></a>

## Metasound::DynamicGraph::FSetOperatorOrdinalsAndSort::FSetOperatorOrdinalsAndSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 109 · prototype

```
Metasound::DynamicGraph::FSetOperatorOrdinalsAndSort::FSetOperatorOrdinalsAndSort(TMap<FOperatorID,int32> InOrdinals)
```

[Разбор связанной реализации](symbols-0690.md#sym-689587)

<a id="sym-689641"></a>

## Metasound::DynamicGraph::FSetOperatorOrdinalsAndSort::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 110 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FSetOperatorOrdinalsAndSort::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689588)

<a id="sym-689642"></a>

## Metasound::DynamicGraph::FSwapOperatorOrdinalsAndSort::FSwapOperatorOrdinalsAndSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 119 · prototype

```
Metasound::DynamicGraph::FSwapOperatorOrdinalsAndSort::FSwapOperatorOrdinalsAndSort(TArray<FOrdinalSwap> InSwaps)
```

[Разбор связанной реализации](symbols-0690.md#sym-689589)

<a id="sym-689643"></a>

## Metasound::DynamicGraph::FSwapOperatorOrdinalsAndSort::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 120 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FSwapOperatorOrdinalsAndSort::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689590)

<a id="sym-689644"></a>

## Metasound::DynamicGraph::FInsertOperator::FInsertOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 129 · prototype

```
Metasound::DynamicGraph::FInsertOperator::FInsertOperator(FOperatorID InOperatorID,FOperatorInfo InInfo)
```

[Разбор связанной реализации](symbols-0690.md#sym-689591)

<a id="sym-689645"></a>

## Metasound::DynamicGraph::FInsertOperator::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 130 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FInsertOperator::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689592)

<a id="sym-689646"></a>

## Metasound::DynamicGraph::FRemoveOperator::FRemoveOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 140 · prototype

```
Metasound::DynamicGraph::FRemoveOperator::FRemoveOperator(FOperatorID InOperatorID,TArray<FOperatorID> InOperatorsConnectedToInput)
```

[Разбор связанной реализации](symbols-0690.md#sym-689593)

<a id="sym-689647"></a>

## Metasound::DynamicGraph::FRemoveOperator::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 141 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FRemoveOperator::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689594)

<a id="sym-689648"></a>

## Metasound::DynamicGraph::FAddInput::FAddInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 151 · prototype

```
Metasound::DynamicGraph::FAddInput::FAddInput(FOperatorID InOperatorID,const FVertexName & InVertexName,FAnyDataReference InDataReference)
```

[Разбор связанной реализации](symbols-0690.md#sym-689595)

<a id="sym-689649"></a>

## Metasound::DynamicGraph::FAddInput::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 152 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FAddInput::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689596)

<a id="sym-689650"></a>

## Metasound::DynamicGraph::FRemoveInput::FRemoveInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 163 · prototype

```
Metasound::DynamicGraph::FRemoveInput::FRemoveInput(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689597)

<a id="sym-689651"></a>

## Metasound::DynamicGraph::FRemoveInput::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 164 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FRemoveInput::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689598)

<a id="sym-689652"></a>

## Metasound::DynamicGraph::FAddOutput::FAddOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 173 · prototype

```
Metasound::DynamicGraph::FAddOutput::FAddOutput(FOperatorID InOperatorID,const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689599)

<a id="sym-689653"></a>

## Metasound::DynamicGraph::FAddOutput::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 174 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FAddOutput::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689600)

<a id="sym-689654"></a>

## Metasound::DynamicGraph::FRemoveOutput::FRemoveOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 184 · prototype

```
Metasound::DynamicGraph::FRemoveOutput::FRemoveOutput(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0690.md#sym-689601)

<a id="sym-689655"></a>

## Metasound::DynamicGraph::FRemoveOutput::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 185 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FRemoveOutput::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689602)

<a id="sym-689656"></a>

## Metasound::DynamicGraph::FExecuteFence::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 194 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FExecuteFence::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689603)

<a id="sym-689657"></a>

## Metasound::DynamicGraph::FConnectOperators::FConnectOperators

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 201 · prototype

```
Metasound::DynamicGraph::FConnectOperators::FConnectOperators(FOperatorID InFromOpID,const FName & InFromVert,FOperatorID InToOpID,const FName & InToVert)
```

[Разбор связанной реализации](symbols-0690.md#sym-689604)

<a id="sym-689658"></a>

## Metasound::DynamicGraph::FConnectOperators::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 202 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FConnectOperators::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689605)

<a id="sym-689659"></a>

## Metasound::DynamicGraph::FSwapOperatorConnection::FSwapOperatorConnection

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 214 · prototype

```
Metasound::DynamicGraph::FSwapOperatorConnection::FSwapOperatorConnection(FOperatorID InOriginalFromOpID,const FName & InOriginalFromVert,FOperatorID InNewFromOpID,const FName & InNewFromVert,FOperatorID InToOpID,const FName & InToVert)
```

[Разбор связанной реализации](symbols-0690.md#sym-689606)

<a id="sym-689660"></a>

## Metasound::DynamicGraph::FSwapOperatorConnection::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 215 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FSwapOperatorConnection::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689607)

<a id="sym-689661"></a>

## Metasound::DynamicGraph::FSetOperatorInput::FSetOperatorInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 229 · prototype

```
Metasound::DynamicGraph::FSetOperatorInput::FSetOperatorInput(FOperatorID InToOpID,const FName & InToVert,FAnyDataReference InDataRef)
```

[Разбор связанной реализации](symbols-0690.md#sym-689612)

<a id="sym-689662"></a>

## Metasound::DynamicGraph::FSetOperatorInput::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 231 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FSetOperatorInput::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689613)

<a id="sym-689663"></a>

## Metasound::DynamicGraph::FRemoveOperatorConnection::FRemoveOperatorConnection

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 243 · prototype

```
Metasound::DynamicGraph::FRemoveOperatorConnection::FRemoveOperatorConnection(FOperatorID InFromOpID,const FName & InFromVertName,FOperatorID InToOpID,const FName & InToVertName,FAnyDataReference InReplacementDataRef)
```

[Разбор связанной реализации](symbols-0690.md#sym-689609)

<a id="sym-689664"></a>

## Metasound::DynamicGraph::FRemoveOperatorConnection::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 244 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FRemoveOperatorConnection::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689610)

<a id="sym-689665"></a>

## Metasound::DynamicGraph::FAtomicTransform::FAtomicTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 260 · prototype

```
Metasound::DynamicGraph::FAtomicTransform::FAtomicTransform(TArray<TUniquePtr<IDynamicOperatorTransform>> InTransforms)
```

[Разбор связанной реализации](symbols-0690.md#sym-689614)

<a id="sym-689666"></a>

## Metasound::DynamicGraph::FAtomicTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 261 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FAtomicTransform::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689615)

<a id="sym-689667"></a>

## Metasound::DynamicGraph::FBeginAudioFadeTransform::FBeginAudioFadeTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 288 · prototype

```
Metasound::DynamicGraph::FBeginAudioFadeTransform::FBeginAudioFadeTransform(FOperatorID InOperatorIDToFade,EAudioFadeType InFadeType,TArrayView<const FVertexName> InInputVerticesToFade,TArrayView<const FVertexName> InOutputVerticesToFade)
```

[Разбор связанной реализации](symbols-0690.md#sym-689616)

<a id="sym-689668"></a>

## Metasound::DynamicGraph::FBeginAudioFadeTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 289 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FBeginAudioFadeTransform::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

Реализация для этой записи пока не установлена.

<a id="sym-689669"></a>

## Metasound::DynamicGraph::FEndAudioFadeTransform::FEndAudioFadeTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 301 · prototype

```
Metasound::DynamicGraph::FEndAudioFadeTransform::FEndAudioFadeTransform(FOperatorID InOperatorIDToFade)
```

[Разбор связанной реализации](symbols-0690.md#sym-689618)

<a id="sym-689670"></a>

## Metasound::DynamicGraph::FEndAudioFadeTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperator.h, строка 302 · prototype

```
EDynamicOperatorTransformQueueAction Metasound::DynamicGraph::FEndAudioFadeTransform::Transform(FDynamicGraphOperatorData & InGraphOperatorData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689619)

<a id="sym-689671"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::FAudioFadeOperatorWrapper

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.cpp, строка 16 · function

```
Metasound::DynamicGraph::FAudioFadeOperatorWrapper::FAudioFadeOperatorWrapper(EFadeState InInitialFadeState,const FOperatorSettings & InOperatorSettings,const FInputVertexInterfaceData & InInputData,TUniquePtr<IOperator> InOperator,TArrayView<const FVertexName> InInputVerticesToFade,TArrayView<const FVertexName> InOutputVerticesToFade)
```

AST · строки 16–30

```
17 Инициализирует — : WrappedOperator(MoveTemp(InOperator)) , InputVerticesToFade(InInputVerticesToFade) , OutputVerticesToFade(InOutputVerticesToFade) , InitialFadeState(InInitialFadeState) , FadeState(InInitialFadeState)
24 Вызывает InitInputBuffers(InOperatorSettings, InInputData)
26 Вызывает SetWrappedOperatorInputs(InInputData)
29 Вызывает InitOutputBuffers(InOperatorSettings)
```

<a id="sym-689672"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::ReleaseOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.cpp, строка 32 · function

```
TUniquePtr<IOperator> Metasound::DynamicGraph::FAudioFadeOperatorWrapper::ReleaseOperator()
```

AST · строки 32–44

```
35 Вызывает InputVerticesToFade.Reset()
36 Вызывает OutputVerticesToFade.Reset()
38 Вызывает WrappedInputAudioBuffers.Reset()
39 Вызывает FadedInputAudioBuffers.Reset()
40 Вызывает WrappedOutputAudioBuffers.Reset()
41 Вызывает FadedOutputAudioBuffers.Reset()
43 Возвращает WrappedOperator.ReleaseOperator()
```

<a id="sym-689673"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.cpp, строка 46 · function

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 46–57

```
49 Цикл — for (int i = 0; i < InputVerticesToFade.Num(); i++)
51   Объявляет — const FVertexName& VertexName = InputVerticesToFade[i];
52   Вызывает InOutVertexData.BindVertex(VertexName, WrappedInputAudioBuffers[i])
56 Вызывает SetWrappedOperatorInputs(InOutVertexData)
```

<a id="sym-689674"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.cpp, строка 59 · function

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 59–82

```
62 Вызывает WrappedOperator.BindOutputs(InOutVertexData)
65 Цикл — for (int i = 0; i < OutputVerticesToFade.Num(); i++)
67   Объявляет — const FVertexName& VertexName = OutputVerticesToFade[i];
70   Если (const FAnyDataReference* DataRef = InOutVertexData.FindDataReference(VertexName))
72     Записывает в WrappedOutputAudioBuffers[i] значение DataRef->GetDataReadReference<FAudioBuffer>()
74   Иначе
76     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find output audio buffer '%ls' when attempting to fade out audio buffer.", *VertexName.ToString())
80   Вызывает InOutVertexData.BindVertex(VertexName, FadedOutputAudioBuffers[i])
```

<a id="sym-689675"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.cpp, строка 84 · function

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::Execute()
```

AST · строки 84–103

```
87 Вызывает FadeBuffers(WrappedInputAudioBuffers, FadedInputAudioBuffers)
89 Вызывает WrappedOperator.Execute()
92 Вызывает FadeBuffers(WrappedOutputAudioBuffers, FadedOutputAudioBuffers)
95 Если (FadeState == EFadeState::FadingIn)
97   Записывает в FadeState значение EFadeState::FullVolume
99 Иначе
99   Если (FadeState == EFadeState::FadingOut)
101     Записывает в FadeState значение EFadeState::Silence
```

<a id="sym-689676"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.cpp, строка 105 · function

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::PostExecute()
```

AST · строки 105–122

```
107 Вызывает WrappedOperator.PostExecute()
109 Если (FadeState == EFadeState::Silence)
113   Перебор — for (TDataWriteReference<FAudioBuffer>& FadedBufferRef : FadedInputAudioBuffers)
115     Вызывает FadedBufferRef->Zero()
117   Перебор — for (TDataWriteReference<FAudioBuffer>& FadedBufferRef : FadedOutputAudioBuffers)
119     Вызывает FadedBufferRef->Zero()
```

<a id="sym-689677"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.cpp, строка 124 · function

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 124–128

```
126 Вызывает WrappedOperator.Reset(InParams)
127 Записывает в FadeState значение InitialFadeState
```

<a id="sym-689678"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::InitInputBuffers

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.cpp, строка 130 · function

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::InitInputBuffers(const FOperatorSettings & InOperatorSettings,const FInputVertexInterfaceData & InInputData)
```

AST · строки 130–144

```
132 Перебор — for (const FVertexName& VertexName : InputVerticesToFade)
134   Вызывает FadedInputAudioBuffers.Add(TDataWriteReference<FAudioBuffer>::CreateNew(InOperatorSettings))
135   Если (const FAnyDataReference* DataRef = InInputData.FindDataReference(VertexName))
137     Вызывает WrappedInputAudioBuffers.Add(DataRef->GetDataReadReference<FAudioBuffer>())
139   Иначе
141     Вызывает WrappedInputAudioBuffers.Add(TDataReadReference<FAudioBuffer>::CreateNew(InOperatorSettings))
```

<a id="sym-689679"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::InitOutputBuffers

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.cpp, строка 146 · function

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::InitOutputBuffers(const FOperatorSettings & InOperatorSettings)
```

AST · строки 146–164

```
148 Объявляет — FOutputVertexInterfaceData OutputData;
149 Вызывает WrappedOperator.BindOutputs(OutputData)
151 Перебор — for (const FVertexName& VertexName : OutputVerticesToFade)
153   Вызывает FadedOutputAudioBuffers.Add(TDataWriteReference<FAudioBuffer>::CreateNew(InOperatorSettings))
154   Если (const FAnyDataReference* DataRef = OutputData.FindDataReference(VertexName))
156     Вызывает WrappedOutputAudioBuffers.Add(DataRef->GetDataReadReference<FAudioBuffer>())
158   Иначе
160     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find output audio buffer '%ls' when attempting to fade audio buffer.", *VertexName.ToString())
161     Вызывает WrappedOutputAudioBuffers.Add(TDataReadReference<FAudioBuffer>::CreateNew(InOperatorSettings))
```

<a id="sym-689680"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::FadeBuffers

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.cpp, строка 166 · function

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::FadeBuffers(const TArray<TDataReadReference<FAudioBuffer>> & InSrc,const TArray<TDataWriteReference<FAudioBuffer>> & InDst)
```

AST · строки 166–200

```
168 Если (FadeState == EFadeState::FadingIn)
170   Цикл — for (int32 i = 0; i < InSrc.Num(); i++)
172     Объявляет — const FAudioBuffer& WrappedBuffer = *InSrc[i];
173     Объявляет — FAudioBuffer& OutputBuffer = *InDst[i];
175     Вызывает FMemory::Memcpy(OutputBuffer.GetData(), WrappedBuffer.GetData(), WrappedBuffer.Num() * sizeof(float))
176     Вызывает Audio::ArrayFade(OutputBuffer, 0.f, 1.f)
179 Иначе
179   Если (FadeState == EFadeState::FadingOut)
181     Цикл — for (int32 i = 0; i < InSrc.Num(); i++)
183       Объявляет — const FAudioBuffer& WrappedBuffer = *InSrc[i];
184       Объявляет — FAudioBuffer& OutputBuffer = *InDst[i];
186       Вызывает FMemory::Memcpy(OutputBuffer.GetData(), WrappedBuffer.GetData(), WrappedBuffer.Num() * sizeof(float))
187       Вызывает Audio::ArrayFade(OutputBuffer, 1.f, 0.f)
190   Иначе
190     Если (FadeState == EFadeState::FullVolume)
192       Цикл — for (int32 i = 0; i < InSrc.Num(); i++)
194         Объявляет — const FAudioBuffer& WrappedBuffer = *InSrc[i];
195         Объявляет — FAudioBuffer& OutputBuffer = *InDst[i];
197         Вызывает FMemory::Memcpy(OutputBuffer.GetData(), WrappedBuffer.GetData(), WrappedBuffer.Num() * sizeof(float))
```

<a id="sym-689681"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::SetWrappedOperatorInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.cpp, строка 202 · function

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::SetWrappedOperatorInputs(const FInputVertexInterfaceData & InInputData)
```

AST · строки 202–218

```
206 Объявляет — FInputVertexInterfaceData InputDataCopy = InInputData;
208 Если (InputVerticesToFade.Num() > 0)
210   Цикл — for (int i = 0; i < InputVerticesToFade.Num(); i++)
212     Объявляет — const FVertexName& VertexName = InputVerticesToFade[i];
213     Вызывает InputDataCopy.SetVertex(VertexName, FadedInputAudioBuffers[i])
217 Вызывает WrappedOperator.BindInputs(InputDataCopy)
```

<a id="sym-689682"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::FAudioFadeOperatorWrapper

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.h, строка 36 · prototype

```
Metasound::DynamicGraph::FAudioFadeOperatorWrapper::FAudioFadeOperatorWrapper(EFadeState InInitialFadeState,const FOperatorSettings & InOperatorSettings,const FInputVertexInterfaceData & InInputData,TUniquePtr<IOperator> InOperator,TArrayView<const FVertexName> InInputVerticesToFade,TArrayView<const FVertexName> InOutputVerticesToFade)
```

[Разбор связанной реализации](symbols-0690.md#sym-689671)

<a id="sym-689683"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::ReleaseOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.h, строка 38 · prototype

```
TUniquePtr<IOperator> Metasound::DynamicGraph::FAudioFadeOperatorWrapper::ReleaseOperator()
```

[Разбор связанной реализации](symbols-0690.md#sym-689672)

<a id="sym-689684"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.h, строка 40 · prototype

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689673)

<a id="sym-689685"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.h, строка 41 · prototype

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689674)

<a id="sym-689686"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.h, строка 43 · prototype

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::Execute()
```

[Разбор связанной реализации](symbols-0690.md#sym-689675)

<a id="sym-689687"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.h, строка 44 · prototype

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::PostExecute()
```

[Разбор связанной реализации](symbols-0690.md#sym-689676)

<a id="sym-689688"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.h, строка 45 · prototype

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0690.md#sym-689677)

<a id="sym-689689"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::InitInputBuffers

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.h, строка 49 · prototype

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::InitInputBuffers(const FOperatorSettings & InOperatorSettings,const FInputVertexInterfaceData & InInputData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689678)

<a id="sym-689690"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::InitOutputBuffers

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.h, строка 50 · prototype

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::InitOutputBuffers(const FOperatorSettings & InOperatorSettings)
```

[Разбор связанной реализации](symbols-0690.md#sym-689679)

<a id="sym-689691"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::FadeBuffers

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.h, строка 52 · prototype

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::FadeBuffers(const TArray<TDataReadReference<FAudioBuffer>> & InSrc,const TArray<TDataWriteReference<FAudioBuffer>> & InDst)
```

[Разбор связанной реализации](symbols-0690.md#sym-689680)

<a id="sym-689692"></a>

## Metasound::DynamicGraph::FAudioFadeOperatorWrapper::SetWrappedOperatorInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorAudioFade.h, строка 53 · prototype

```
void Metasound::DynamicGraph::FAudioFadeOperatorWrapper::SetWrappedOperatorInputs(const FInputVertexInterfaceData & InInputData)
```

[Разбор связанной реализации](symbols-0690.md#sym-689681)

<a id="sym-689693"></a>

## Metasound::DynamicGraph::DynamicOperatorTransactorPrivate::GetOperatorBuilderSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 33 · function

```
FOperatorBuilderSettings Metasound::DynamicGraph::DynamicOperatorTransactorPrivate::GetOperatorBuilderSettings()
```

AST · строки 33–42

```
35 Объявляет — FOperatorBuilderSettings Settings = FOperatorBuilderSettings::GetDefaultSettings();
39 Записывает в Settings.bEnableOperatorRebind значение true
41 Возвращает Settings
```

<a id="sym-689694"></a>

## Metasound::DynamicGraph::DynamicOperatorTransactorPrivate::GetDebugNodeNameString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 47 · function

```
FString Metasound::DynamicGraph::DynamicOperatorTransactorPrivate::GetDebugNodeNameString(const INode & InNode)
```

AST · строки 47–50

```
49 Возвращает FString::Printf(TEXT("%s_v%d.%d"), *InNode.GetMetadata().ClassName.ToString(), InNode.GetMetadata().MajorVersion, InNode.GetMetadata().MinorVersion)
```

<a id="sym-689695"></a>

## Metasound::DynamicGraph::DynamicOperatorTransactorPrivate::GetDebugNodeNameString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 52 · function

```
FString Metasound::DynamicGraph::DynamicOperatorTransactorPrivate::GetDebugNodeNameString(const FGuid & InNodeID,const INode & InNode)
```

AST · строки 52–55

```
54 Возвращает FString::Printf(TEXT("%s:%s"), *InNodeID.ToString(), *GetDebugNodeNameString(InNode))
```

<a id="sym-689696"></a>

## Metasound::DynamicGraph::Debug::operator <

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 75 · function

```
bool Metasound::DynamicGraph::Debug::operator <(const FOperatorEdge & InLHS,const FOperatorEdge & InRHS)
```

AST · строки 75–108

```
77 Если (InLHS.FromOperator == InRHS.FromOperator)
79   Если (InLHS.ToOperator == InRHS.ToOperator)
81     Если (InLHS.FromVertex.IsNone() || InRHS.ToVertex.IsNone())
85       Возвращает false
87     Иначе
89       Если (InLHS.FromVertex == InRHS.FromVertex)
91         Возвращает InLHS.ToVertex.FastLess(InRHS.ToVertex)
93       Иначе
95         Возвращает InLHS.FromVertex.FastLess(InRHS.FromVertex)
99   Иначе
101     Возвращает InLHS.ToOperator < InRHS.ToOperator
104 Иначе
106   Возвращает InLHS.FromOperator < InRHS.FromOperator
```

<a id="sym-689697"></a>

## Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::FindGraphOperatorEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 121 · function

```
TArray<FOperatorEdge> Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::FindGraphOperatorEdges(const IGraph & InGraph)
```

AST · строки 121–142

```
123 Объявляет — auto DataEdgeToOperatorEdge = [](const FDataEdge& InDataEdge) -> FOperatorEdge { return FOperatorEdge { DirectedGraphAlgo::GetOperatorID(InDataEdge.From.Node), DirectedGraphAlgo::GetOperatorID(InDataEdge.To.Node), InDataEdge.From.Vertex.VertexName, InDataEdge.To.Vertex.VertexName }; };
134 Объявляет — auto IsValidEdge = [](const FDataEdge& InDataEdge) -> bool { return (InDataEdge.From.Node != nullptr) && (InDataEdge.To.Node != nullptr); };
139 Объявляет — TArray<FOperatorEdge> OperatorEdges;
140 Вызывает Algo::TransformIf(InGraph.GetDataEdges(), OperatorEdges, IsValidEdge, DataEdgeToOperatorEdge)
141 Возвращает OperatorEdges
```

<a id="sym-689698"></a>

## Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::FindGraphOperatorEdges::__anonff11291f0102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 124 · function

```
FOperatorEdge Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::FindGraphOperatorEdges::__anonff11291f0102(const FDataEdge& InDataEdge)
```

Лямбда AST · строки 124–132

```
123 Захват лямбды — []
125 Возвращает FOperatorEdge { DirectedGraphAlgo::GetOperatorID(InDataEdge.From.Node), DirectedGraphAlgo::GetOperatorID(InDataEdge.To.Node), InDataEdge.From.Vertex.VertexName, InDataEdge.To.Vertex.VertexName }
```

<a id="sym-689699"></a>

## Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::FindGraphOperatorEdges::__anonff11291f0202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 135 · function

```
bool Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::FindGraphOperatorEdges::__anonff11291f0202(const FDataEdge& InDataEdge)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — []
136 Возвращает (InDataEdge.From.Node != nullptr) && (InDataEdge.To.Node != nullptr)
```

<a id="sym-689700"></a>

## Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::FindGraphOperatorEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 145 · function

```
TArray<FOperatorEdge> Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::FindGraphOperatorEdges(const FDynamicGraphIncrementalSorter & InGraphSorter)
```

AST · строки 145–160

```
147 Объявляет — TArray<FOperatorEdge> OperatorEdges;
149 Перебор — for (const TPair<FOperatorID, FDynamicGraphIncrementalSorter::FIncrementalSortOperatorInfo>& Pair : InGraphSorter.OperatorMap)
151   Перебор — for (const FOperatorID& Output : Pair.Value.Outputs)
155     Вызывает OperatorEdges.Add(FOperatorEdge{Pair.Key, Output})
159 Возвращает OperatorEdges
```

<a id="sym-689701"></a>

## Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::FindGraphOperatorEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 163 · function

```
TArray<FOperatorEdge> Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::FindGraphOperatorEdges(const DirectedGraphAlgo::FGraphOperatorData & InGraphData)
```

AST · строки 163–181

```
165 Объявляет — using namespace DirectedGraphAlgo;
167 Объявляет — TArray<FOperatorEdge> OperatorEdges;
169 Перебор — for (const TPair<FOperatorID, FGraphOperatorData::FOperatorInfo>& OpInfoPair : InGraphData.OperatorMap)
171   Перебор — for (const TPair<FVertexName, TArray<FGraphOperatorData::FVertexDestination>>& OutConnectPair : OpInfoPair.Value.OutputConnections)
173     Перебор — for (const FGraphOperatorData::FVertexDestination& Destination : OutConnectPair.Value)
175       Вызывает OperatorEdges.Add(FOperatorEdge{OpInfoPair.Key, Destination.OperatorID, OutConnectPair.Key, Destination.VertexName})
180 Возвращает OperatorEdges
```

<a id="sym-689702"></a>

## Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::LogMissingEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 183 · function

```
void Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::LogMissingEdge(const TCHAR * InWhereIsMissing,const FOperatorEdge & InEdge)
```

AST с фрагментами · строки 183–186

```
185 Вызывает UE_LOG(LogMetaSound, Display, TEXT("%s Missing Edge %" UPTRINT_FMT " %s -> %" UPTRINT_FMT " %s"), InWhereIsMissing, InEdge.FromOperator, *InEdge.FromVertex.ToString(), InEdge.ToOperator, *InEdge.ToVertex.ToString())
```

<a id="sym-689703"></a>

## Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::CompareAndLogEdgeArrays

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 191 · function

```
bool Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::CompareAndLogEdgeArrays(const TCHAR * InSourceA,const TArray<FOperatorEdge> & InEdgesA,const TCHAR * InSourceB,const TArray<FOperatorEdge> & InEdgesB)
```

AST · строки 191–239

```
193 Объявляет — bool bEqual = true;
195 Объявляет — const FOperatorEdge* EdgeA = InEdgesA.GetData();
196 Объявляет — const FOperatorEdge* const EdgeAEnd = EdgeA + InEdgesA.Num();
197 Объявляет — const FOperatorEdge* EdgeB = InEdgesB.GetData();
198 Объявляет — const FOperatorEdge* const EdgeBEnd = EdgeB + InEdgesB.Num();
201 Цикл с условием — while ((EdgeA != EdgeAEnd) && (EdgeB != EdgeBEnd))
203   Если (*EdgeA < *EdgeB)
205     Вызывает LogMissingEdge(InSourceB, *EdgeA)
206     Операция — EdgeA++
207     Записывает в bEqual значение false
209   Иначе
209     Если (*EdgeB < *EdgeA)
211       Вызывает LogMissingEdge(InSourceA, *EdgeB)
212       Операция — EdgeB++
213       Записывает в bEqual значение false
215     Иначе
218       Операция — EdgeA++
219       Операция — EdgeB++
224 Цикл с условием — while (EdgeA != EdgeAEnd)
226   Вызывает LogMissingEdge(InSourceB, *EdgeA)
227   Операция — EdgeA++
228   Записывает в bEqual значение false
231 Цикл с условием — while (EdgeB != EdgeBEnd)
233   Вызывает LogMissingEdge(InSourceA, *EdgeB)
234   Операция — EdgeB++
235   Записывает в bEqual значение false
238 Возвращает bEqual
```

<a id="sym-689704"></a>

## Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::CompareAndLogGraphRepresentationDiscrepancies

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 243 · function

```
bool Metasound::DynamicGraph::Debug::FDynamicOperatorDebugger::CompareAndLogGraphRepresentationDiscrepancies(const FDynamicOperatorTransactor & InTransactor,const FDynamicOperator & InDynamicOperator)
```

AST · строки 243–263

```
245 Объявляет — using namespace Debug;
248 Объявляет — TArray<FOperatorEdge> GraphEdges = FindGraphOperatorEdges(InTransactor.Graph);
249 Объявляет — TArray<FOperatorEdge> GraphSorterEdges = FindGraphOperatorEdges(InTransactor.GraphSorter);
250 Объявляет — TArray<FOperatorEdge> RuntimeEdges = FindGraphOperatorEdges(InDynamicOperator.DynamicOperatorData);
253 Вызывает GraphEdges.Sort()
254 Вызывает GraphSorterEdges.Sort()
255 Вызывает RuntimeEdges.Sort()
258 Объявляет — bool bEqualGraphAndSorter = CompareAndLogEdgeArrays(TEXT("Graph"), GraphEdges, TEXT("GraphSorter"), GraphSorterEdges);
259 Объявляет — bool bEqualGraphAndRuntime = CompareAndLogEdgeArrays(TEXT("Graph"), GraphEdges, TEXT("DynamicRuntime"), RuntimeEdges);
260 Объявляет — bool bEqualRuntimeAndSorter = CompareAndLogEdgeArrays(TEXT("DynamicRuntime"), RuntimeEdges, TEXT("GraphSorter"), GraphSorterEdges);
262 Возвращает bEqualGraphAndSorter && bEqualGraphAndRuntime && bEqualRuntimeAndSorter
```

<a id="sym-689705"></a>

## Metasound::DynamicGraph::Debug::CompareAndLogGraphRepresentationDiscrepancies

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 268 · function

```
bool Metasound::DynamicGraph::Debug::CompareAndLogGraphRepresentationDiscrepancies(const FDynamicOperatorTransactor & InTransactor,const FDynamicOperator & InDynamicOperator)
```

Возвращает результат FDynamicOperatorDebugger::CompareAndLogGraphRepresentationDiscrepancies с аргументами InTransactor, InDynamicOperator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает FDynamicOperatorDebugger::CompareAndLogGraphRepresentationDiscrepancies(InTransactor, InDynamicOperator)
```

<a id="sym-689706"></a>

## Metasound::DynamicGraph::operator <

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 275 · function

```
bool Metasound::DynamicGraph::operator <(const FDynamicOperatorTransactor::FLiteralNodeID & InLHS,const FDynamicOperatorTransactor::FLiteralNodeID & InRHS)
```

AST · строки 275–289

```
277 Если (InLHS.ToNode < InRHS.ToNode)
279   Возвращает true
281 Иначе
281   Если (InRHS.ToNode < InLHS.ToNode)
283     Возвращает false
285   Иначе
287     Возвращает InLHS.ToVertex.FastLess(InRHS.ToVertex)
```

<a id="sym-689707"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::FDynamicGraphIncrementalSorter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 291 · function

```
Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::FDynamicGraphIncrementalSorter()
```

AST · строки 291–293

```
292 Пустое тело функции.
```

<a id="sym-689708"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::FDynamicGraphIncrementalSorter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 295 · function

```
Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::FDynamicGraphIncrementalSorter(const FGraph & InGraph)
```

Передаёт управление Init с аргументами InGraph. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает Init(InGraph)
```

<a id="sym-689709"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::InsertOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 301 · function

```
int32 Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::InsertOperator(FOperatorID InOperator,FDynamicGraphIncrementalSorter::EInsertLocation InLocation)
```

AST с фрагментами · строки 301–331

```
303 Объявляет — int32 NewOrdinal = ORDINAL_NONE;
305 Выбор ветви — switch (InLocation)
307   Ветка EInsertLocation::First
308     Операция — MinOrdinal--
309     Записывает в NewOrdinal значение MinOrdinal
310     Выходит из ближайшего цикла или switch — break;
312   Ветка EInsertLocation::Last
313     Операция — MaxOrdinal++
314     Записывает в NewOrdinal значение MaxOrdinal
315     Выходит из ближайшего цикла или switch — break;
318 Вызывает check(NewOrdinal != ORDINAL_NONE)
320 Если (FIncrementalSortOperatorInfo* Info = OperatorMap.Find(InOperator))
322   Вызывает UE_LOG(LogMetaSound, Warning, TEXT("Attempt to add operator %" UPTRINT_FMT " when operator already exists"), InOperator)
323   Записывает в Info->Ordinal значение NewOrdinal
325 Иначе
327   Вызывает OperatorMap.Add(InOperator, { NewOrdinal })
330 Возвращает NewOrdinal
```

<a id="sym-689710"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::RemoveOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 334 · function

```
int32 Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::RemoveOperator(FOperatorID InOperatorID)
```

AST · строки 334–364

```
336 Объявляет — int32 RemovedOrdinal = ORDINAL_NONE;
338 Если (FIncrementalSortOperatorInfo* Info = OperatorMap.Find(InOperatorID))
340   Записывает в RemovedOrdinal значение Info->Ordinal
343   Перебор — for (FOperatorID InputOperatorID : Info->Inputs)
345     Если (FIncrementalSortOperatorInfo* InputInfo = OperatorMap.Find(InputOperatorID))
347       Вызывает InputInfo->Outputs.RemoveSwap(InOperatorID)
351   Перебор — for (FOperatorID OutputOperatorID : Info->Outputs)
353     Если (FIncrementalSortOperatorInfo* OutputInfo = OperatorMap.Find(OutputOperatorID))
355       Вызывает OutputInfo->Inputs.RemoveSwap(InOperatorID)
360   Вызывает OperatorMap.Remove(InOperatorID)
363 Возвращает RemovedOrdinal
```

<a id="sym-689711"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::GenerateOrdinals

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 366 · function

```
void Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::GenerateOrdinals(TMap<FOperatorID,int32> & OutOrdinals) const
```

AST · строки 366–372

```
368 Перебор — for (const TPair<FOperatorID, FIncrementalSortOperatorInfo>& Entry : OperatorMap)
370   Вызывает OutOrdinals.Emplace(Entry.Key, Entry.Value.Ordinal)
```

<a id="sym-689712"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::AddDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 381 · function

```
void Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::AddDataEdge(FOperatorID InFromOperatorID,FOperatorID InToOperatorID,TArray<FOrdinalSwap> & OutOrdinalUpdates)
```

AST с фрагментами · строки 381–417

```
386 Объявляет — FIncrementalSortOperatorInfo* FromInfo = OperatorMap.Find(InFromOperatorID);
387 Если (!FromInfo)
389   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find source operator ID %" UPTRINT_FMT " for adding edge. Dynamic MetaSound may not render properly."), InFromOperatorID)
390   Завершает вызов без значения
393 Объявляет — FIncrementalSortOperatorInfo* ToInfo = OperatorMap.Find(InToOperatorID);
394 Если (!ToInfo)
396   Вызывает UE_LOG(LogMetaSound, Error, TEXT("Could not find destination operator ID %" UPTRINT_FMT " for adding edge. Dynamic MetaSound may not render properly."), InToOperatorID)
397   Завершает вызов без значения
402 Вызывает FromInfo->Outputs.Add(InToOperatorID)
403 Вызывает ToInfo->Inputs.Add(InFromOperatorID)
406 Если (FromInfo->Ordinal > ToInfo->Ordinal)
409   Вызывает IncrementalTopologicalSortForNewEdge(InFromOperatorID, FromInfo->Ordinal, InToOperatorID, ToInfo->Ordinal, OutOrdinalUpdates)
412   Перебор — for (const FOrdinalSwap& Update: OutOrdinalUpdates)
414     Записывает в OperatorMap[Update.OperatorID].Ordinal значение Update.NewOrdinal
```

<a id="sym-689713"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::RemoveDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 420 · function

```
void Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::RemoveDataEdge(FOperatorID InFromOperatorID,FOperatorID InToOperatorID)
```

AST с фрагментами · строки 420–442

```
425 Если (FIncrementalSortOperatorInfo* FromInfo = OperatorMap.Find(InFromOperatorID))
427   Вызывает FromInfo->Outputs.RemoveSingleSwap(InToOperatorID)
429 Иначе
431   Вызывает UE_LOG(LogMetaSound, Warning, TEXT("Could not find source operator ID %" UPTRINT_FMT " for removing edge. Dynamic MetaSound may not render properly."), InFromOperatorID)
434 Если (FIncrementalSortOperatorInfo* ToInfo = OperatorMap.Find(InToOperatorID))
436   Вызывает ToInfo->Inputs.RemoveSingleSwap(InFromOperatorID)
438 Иначе
440   Вызывает UE_LOG(LogMetaSound, Warning, TEXT("Could not find destination operator ID %" UPTRINT_FMT " for removing edge. Dynamic MetaSound may not render properly."), InToOperatorID)
```

<a id="sym-689714"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::Init

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 445 · function

```
void Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::Init(const FGraph & InGraph)
```

AST · строки 445–496

```
448 Объявляет — TArray<const INode*> NodeOrder;
450 Объявляет — bool bSuccess = DirectedGraphAlgo::DepthFirstTopologicalSort(InGraph, NodeOrder);
451 Если (!bSuccess)
453   Вызывает UE_LOGF(LogMetaSound, Error, "Cycles found in dynamic graph")
457 Объявляет — const int32 Num = NodeOrder.Num();
458 Объявляет — const INode** NodeData = NodeOrder.GetData();
459 Цикл — for (int32 Ordinal = 0; Ordinal < Num; Ordinal++)
461   Вызывает OperatorMap.Add(DirectedGraphAlgo::GetOperatorID(*NodeData[Ordinal]), FIncrementalSortOperatorInfo{ Ordinal })
465 Записывает в MaxOrdinal значение Num
468 Перебор — for (const FDataEdge& Edge : InGraph.GetDataEdges())
470   Объявляет — FOperatorID FromOperatorID = DirectedGraphAlgo::GetOperatorID(Edge.From.Node);
471   Объявляет — FOperatorID ToOperatorID = DirectedGraphAlgo::GetOperatorID(Edge.To.Node);
473   Если (FIncrementalSortOperatorInfo* FromInfo = OperatorMap.Find(FromOperatorID))
475     Если (FIncrementalSortOperatorInfo* ToInfo = OperatorMap.Find(ToOperatorID))
477       Вызывает FromInfo->Outputs.Add(ToOperatorID)
478       Вызывает ToInfo->Inputs.Add(FromOperatorID)
488 Объявляет — TArray<TPair<FGuid, const INode*>> UnconnectedNodes;
489 Если (InGraph.FindUnconnectedNodes(UnconnectedNodes) > 0)
491   Перебор — for (const TPair<FGuid, const INode*>& GuidAndNode : UnconnectedNodes)
493     Вызывает InsertOperator(DirectedGraphAlgo::GetOperatorID(GuidAndNode.Value), FDynamicGraphIncrementalSorter::EInsertLocation::Last)
```

<a id="sym-689715"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::IncrementalTopologicalSortForNewEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 498 · function

```
void Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::IncrementalTopologicalSortForNewEdge(FOperatorID InFromOperatorID,int32 InFromOrdinal,FOperatorID InToOperatorID,int32 InToOrdinal,TArray<FOrdinalSwap> & OutUpdates)
```

AST · строки 498–589

```
500 Вызывает UE_CLOGF(InToOrdinal > InFromOrdinal, LogMetaSound, Warning, "Operators are already in order. Only perform incremental sort if necessary.")
512 Объявляет — TArray<FOperatorID> SearchStack;
520 Вызывает SearchStack.Add(InFromOperatorID)
521 Цикл с условием — while (SearchStack.Num())
523   Объявляет — FOperatorID CandidateOperatorID = SearchStack.Pop();
524   Если (!OutUpdates.Contains(CandidateOperatorID))
526     Объявляет — const FIncrementalSortOperatorInfo& CandidateOperatorInfo = OperatorMap[CandidateOperatorID];
527     Если (CandidateOperatorInfo.Ordinal > InToOrdinal)
529       Вызывает OutUpdates.Add({CandidateOperatorID, CandidateOperatorInfo.Ordinal, CandidateOperatorInfo.Ordinal})
530       Перебор — for (const FOperatorID& Connection : CandidateOperatorInfo.Inputs)
532         Вызывает SearchStack.AddUnique(Connection)
539 Объявляет — const int32 NumOutputsLessThanOrdinal = OutUpdates.Num();
540 Вызывает OutUpdates.Sort(FOrdinalSwap::OriginalOrdinalLessThan)
548 Вызывает SearchStack.Add(InToOperatorID)
549 Цикл с условием — while (SearchStack.Num())
551   Объявляет — FOperatorID CandidateOperatorID = SearchStack.Pop();
552   Если (!OutUpdates.Contains(CandidateOperatorID))
554     Объявляет — const FIncrementalSortOperatorInfo& CandidateOperatorInfo = OperatorMap[CandidateOperatorID];
555     Если (CandidateOperatorInfo.Ordinal < InFromOrdinal)
557       Вызывает OutUpdates.Add({CandidateOperatorID, CandidateOperatorInfo.Ordinal, CandidateOperatorInfo.Ordinal})
558       Перебор — for (const FOperatorID& Connection : CandidateOperatorInfo.Outputs)
560         Вызывает SearchStack.AddUnique(Connection)
565 Объявляет — const int32 NumInputsGreaterThanOrdinal = OutUpdates.Num() - NumOutputsLessThanOrdinal;
570 Вызывает Algo::Sort(TArrayView<FOrdinalSwap>(&OutUpdates[NumOutputsLessThanOrdinal], NumInputsGreaterThanOrdinal), FOrdinalSwap::OriginalOrdinalLessThan)
573 Объявляет — TArray<int32> AvailableOrdinals;
574 Вызывает Algo::Transform(OutUpdates, AvailableOrdinals, [](const FOrdinalSwap& InOperatorOrdinal) { return InOperatorOrdinal.OriginalOrdinal; })
575 Вызывает AvailableOrdinals.Sort()
578 Объявляет — const int32 Num = OutUpdates.Num();
579 Объявляет — const int32* AvailableOrdinalData = AvailableOrdinals.GetData();
580 Объявляет — FOrdinalSwap* UpdateData = OutUpdates.GetData();
582 Цикл — for (int32 i = 0; i < Num; i++)
584   Записывает в UpdateData[i].NewOrdinal значение AvailableOrdinalData[i]
588 Вызывает OutUpdates.Sort(FOrdinalSwap::OriginalOrdinalLessThan)
```

<a id="sym-689716"></a>

## Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::IncrementalTopologicalSortForNewEdge::__anonff11291f0302

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 574 · function

```
Metasound::DynamicGraph::FDynamicGraphIncrementalSorter::IncrementalTopologicalSortForNewEdge::__anonff11291f0302(const FOrdinalSwap& InOperatorOrdinal)
```

Лямбда AST · строки 574–574

```
574 Захват лямбды — []
574 Возвращает InOperatorOrdinal.OriginalOrdinal
```

<a id="sym-689717"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::FDynamicOperatorTransactor

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 591 · function

```
Metasound::DynamicGraph::FDynamicOperatorTransactor::FDynamicOperatorTransactor(const FGraph & InGraph)
```

AST · строки 591–596

```
592 Инициализирует — : OperatorBuilder(DynamicOperatorTransactorPrivate::GetOperatorBuilderSettings()) , Graph(InGraph) , GraphSorter(InGraph)
595 Пустое тело функции.
```

<a id="sym-689718"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::FDynamicOperatorTransactor

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 598 · function

```
Metasound::DynamicGraph::FDynamicOperatorTransactor::FDynamicOperatorTransactor()
```

AST · строки 598–602

```
599 Инициализирует — : OperatorBuilder(DynamicOperatorTransactorPrivate::GetOperatorBuilderSettings()) , Graph(FTopLevelAssetPath(), FGuid())
601 Пустое тело функции.
```

<a id="sym-689719"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateTransformQueue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 604 · function

```
TSharedRef<TSpscQueue<TUniquePtr<IDynamicOperatorTransform>>> Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateTransformQueue(const FOperatorSettings & InOperatorSettings,const FMetasoundEnvironment & InEnvironment)
```

AST · строки 604–608

```
606 Объявляет — TSharedPtr<FGraphRenderCost> GraphRenderCost;
607 Возвращает CreateTransformQueue(InOperatorSettings, InEnvironment, GraphRenderCost)
```

<a id="sym-689720"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateTransformQueue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 610 · function

```
TSharedRef<TSpscQueue<TUniquePtr<IDynamicOperatorTransform>>> Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateTransformQueue(const FOperatorSettings & InOperatorSettings,const FMetasoundEnvironment & InEnvironment,const TSharedPtr<FGraphRenderCost> & InGraphRenderCost)
```

AST · строки 610–656

```
612 Объявляет — TSharedRef<TSpscQueue<TUniquePtr<IDynamicOperatorTransform>>> Queue = MakeShared<TSpscQueue<TUniquePtr<IDynamicOperatorTransform>>>();
613 Вызывает OperatorInfos.Add(FDynamicOperatorInfo{InOperatorSettings, InEnvironment, InGraphRenderCost, Queue})
615 Объявляет — TMap<FOperatorID, int32> OperatorOrdinals;
616 Вызывает GraphSorter.GenerateOrdinals(OperatorOrdinals)
621 Объявляет — TArray<TUniquePtr<IDynamicOperatorTransform>> AtomicTransforms;
628 Объявляет — TArray<TPair<FGuid, const INode*>> UnconnectedNodes;
629 Если (Graph.FindUnconnectedNodes(UnconnectedNodes) > 0)
631   Перебор — for (const TPair<FGuid, const INode*>& GuidAndNode : UnconnectedNodes)
633     Если (const int32* Ordinal = OperatorOrdinals.Find(DirectedGraphAlgo::GetOperatorID(GuidAndNode.Value)))
635       Вызывает AtomicTransforms.Add(CreateInsertOperatorTransform(*GuidAndNode.Value, *Ordinal, InOperatorSettings, InEnvironment, InGraphRenderCost.Get()))
649 Вызывает AtomicTransforms.Add(MakeUnique<FSetOperatorOrdinalsAndSort>(OperatorOrdinals))
653 Вызывает Queue->Enqueue(MakeUnique<FAtomicTransform>(MoveTemp(AtomicTransforms)))
655 Возвращает Queue
```

<a id="sym-689721"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 658 · function

```
bool Metasound::DynamicGraph::FDynamicOperatorTransactor::AddNode(const FGuid & InNodeID,TUniquePtr<INode> InNode)
```

AST · строки 658–677

```
660 Объявляет — using namespace DirectedGraphAlgo;
662 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperatorTransactor::AddNode)
664 Если (!InNode)
666   Возвращает false
670 Объявляет — const INode* NodePtr = InNode.Get();
672 Вызывает Graph.AddNode(InNodeID, MoveTemp(InNode))
673 Объявляет — int32 OperatorOrdinal = GraphSorter.InsertOperator(GetOperatorID(NodePtr), FDynamicGraphIncrementalSorter::EInsertLocation::Last);
675 Вызывает EnqueueInsertOperatorTransform(*NodePtr, OperatorOrdinal)
676 Возвращает true
```

<a id="sym-689722"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 679 · function

```
bool Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveNode(const FGuid & InNodeID)
```

AST · строки 679–712

```
681 Объявляет — using namespace DirectedGraphAlgo;
683 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperatorTransactor::RemoveNode)
685 Если (const INode* Node = Graph.FindNode(InNodeID))
687   Объявляет — TArray<FVertexName> OutputsToFade;
688   Объявляет — const FOutputVertexInterface& OutputInterface = Node->GetVertexInterface().GetOutputInterface();
689   Перебор — for (const FOutputDataVertex& OutputVertex : OutputInterface)
691     Если (OutputVertex.DataTypeName == GetMetasoundDataTypeName<FAudioBuffer>())
693       Вызывает OutputsToFade.Add(OutputVertex.VertexName)
697   Объявляет — constexpr bool bRemoveDataEdgesWithNode = true;
698   Если (OutputsToFade.Num())
700     Вызывает FadeAndRemoveNodeInternal(*Node, OutputsToFade, bRemoveDataEdgesWithNode)
702   Иначе
704     Вызывает RemoveNodeInternal(*Node, bRemoveDataEdgesWithNode)
707   Возвращает true
710 Вызывает UE_LOGF(LogMetaSound, Error, "No node found in dynamic transactor graph with ID %ls", *InNodeID.ToString())
711 Возвращает false
```

<a id="sym-689723"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 715 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::AddDataEdge(const FGuid & InFromNodeID,const FVertexName & InFromVertex,const FGuid & InToNodeID,const FVertexName & InToVertex)
```

AST · строки 715–731

```
717 Объявляет — using namespace DirectedGraphAlgo;
719 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperatorTransactor::AddDataEdge)
721 Объявляет — const INode* FromNode = Graph.FindNode(InFromNodeID);
722 Объявляет — const INode* ToNode = Graph.FindNode(InToNodeID);
724 Если ((nullptr == ToNode) || (nullptr == FromNode))
726   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot add edge from %ls:%ls to %ls:%ls because of missing node", *InFromNodeID.ToString(), *InFromVertex.ToString(), *InToNodeID.ToString(), *InToVertex.ToString())
727   Завершает вызов без значения
730 Вызывает AddDataEdgeInternal(*FromNode, InFromVertex, InToNodeID, *ToNode, InToVertex)
```

<a id="sym-689724"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 733 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveDataEdge(const FGuid & InFromNodeID,const FVertexName & InFromVertex,const FGuid & InToNodeID,const FVertexName & InToVertex,TUniquePtr<INode> InReplacementLiteralNode)
```

AST · строки 733–805

```
735 Объявляет — using namespace DirectedGraphAlgo;
737 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperatorTransactor::RemoveDataEdge)
739 Объявляет — const INode* FromNode = Graph.FindNode(InFromNodeID);
740 Объявляет — const INode* ToNode = Graph.FindNode(InToNodeID);
741 Объявляет — const FOperatorID FromOperatorID = DirectedGraphAlgo::GetOperatorID(FromNode);
742 Объявляет — const FOperatorID ToOperatorID = DirectedGraphAlgo::GetOperatorID(ToNode);
743 Объявляет — const FOperatorID LiteralOperatorID = DirectedGraphAlgo::GetOperatorID(InReplacementLiteralNode.Get());
745 Если ((nullptr == ToNode) || (nullptr == FromNode))
747   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot remove edge from %ls:%ls to %ls:%ls because of missing node", *InFromNodeID.ToString(), *InFromVertex.ToString(), *InToNodeID.ToString(), *InToVertex.ToString())
748   Завершает вызов без значения
751 Если (!ToNode->GetVertexInterface().ContainsInputVertex(InToVertex))
753   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot remove edge from %ls:%ls to %ls:%ls because of destination node does not contain vertex %ls.", *InFromNodeID.ToString(), *InFromVertex.ToString(), *InToNodeID.ToString(), *InToVertex.ToString(), *InToVertex.ToString())
754   Завершает вызов без значения
757 Если (!InReplacementLiteralNode.IsValid())
759   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot remove edge from %ls:%ls to %ls:%ls because of invalid pointer to replacement literal node.", *InFromNodeID.ToString(), *InFromVertex.ToString(), *InToNodeID.ToString(), *InToVertex.ToString())
760   Завершает вызов без значения
764 Объявляет — bool bSuccess = Graph.RemoveDataEdge(*FromNode, InFromVertex, *ToNode, InToVertex);
765 Если (!bSuccess)
767   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to remove edge from %ls:%ls to %ls:%ls on internal graph.", *InFromNodeID.ToString(), *InFromVertex.ToString(), *InToNodeID.ToString(), *InToVertex.ToString())
768   Завершает вызов без значения
770 Вызывает GraphSorter.RemoveDataEdge(FromOperatorID, ToOperatorID)
773 Записывает в bSuccess значение Graph.AddDataEdge(*InReplacementLiteralNode, DynamicOperatorTransactorPrivate::LiteralNodeOutputVertexName, *ToNode, InToVertex)
774 Если (!bSuccess)
776   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to add literal for %ls:%ls on internal graph.", *InToNodeID.ToString(), *InToVertex.ToString())
777   Завершает вызов без значения
780 Объявляет — INode& LiteralNodeRef = *InReplacementLiteralNode;
782 Вызывает LiteralNodeMap.Add(FLiteralNodeID{ InToNodeID, InToVertex }, MoveTemp(InReplacementLiteralNode))
787 Объявляет — int32 LiteralOrdinal = GraphSorter.InsertOperator(LiteralOperatorID, FDynamicGraphIncrementalSorter::EInsertLocation::First);
788 Объявляет — TArray<FOrdinalSwap> OrdinalSwaps;
789 Вызывает GraphSorter.AddDataEdge(LiteralOperatorID, ToOperatorID, OrdinalSwaps)
793 Вызывает check(OrdinalSwaps.Num() == 0)
796 Если (ToNode->GetVertexInterface().GetInputVertex(InToVertex).DataTypeName == GetMetasoundDataTypeName<FAudioBuffer>())
799   Вызывает EnqueueFadeAndRemoveEdgeOperatorTransform_Deprecated(*FromNode, InFromVertex, *ToNode, InToVertex, LiteralNodeRef, LiteralOrdinal)
801 Иначе
803   Вызывает EnqueueRemoveEdgeOperatorTransform_Deprecated(*FromNode, InFromVertex, *ToNode, InToVertex, LiteralNodeRef, LiteralOrdinal)
```

<a id="sym-689725"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 807 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveDataEdge(const FGuid & InFromNodeID,const FVertexName & InFromVertexName,const FGuid & InToNodeID,const FVertexName & InToVertexName,FLiteral InReplacementLiteral,const FReferenceCreationFunction InReferenceCreateFunc)
```

AST · строки 807–851

```
809 Объявляет — using namespace DirectedGraphAlgo;
811 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperatorTransactor::RemoveDataEdge)
813 Объявляет — const INode* FromNode = Graph.FindNode(InFromNodeID);
814 Объявляет — const INode* ToNode = Graph.FindNode(InToNodeID);
815 Объявляет — const FOperatorID FromOperatorID = DirectedGraphAlgo::GetOperatorID(FromNode);
816 Объявляет — const FOperatorID ToOperatorID = DirectedGraphAlgo::GetOperatorID(ToNode);
818 Если ((nullptr == ToNode) || (nullptr == FromNode))
820   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot remove edge from %ls:%ls to %ls:%ls because of missing node", *InFromNodeID.ToString(), *InFromVertexName.ToString(), *InToNodeID.ToString(), *InToVertexName.ToString())
821   Завершает вызов без значения
824 Если (!ToNode->GetVertexInterface().ContainsInputVertex(InToVertexName))
826   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot remove edge from %ls:%ls to %ls:%ls because of destination node does not contain vertex %ls.", *InFromNodeID.ToString(), *InFromVertexName.ToString(), *InToNodeID.ToString(), *InToVertexName.ToString(), *InToVertexName.ToString())
827   Завершает вызов без значения
830 Объявляет — bool bSuccess = Graph.RemoveDataEdge(*FromNode, InFromVertexName, *ToNode, InToVertexName);
831 Если (!bSuccess)
833   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to remove edge from %ls:%ls to %ls:%ls on internal graph.", *InFromNodeID.ToString(), *InFromVertexName.ToString(), *InToNodeID.ToString(), *InToVertexName.ToString())
834   Завершает вызов без значения
836 Вызывает GraphSorter.RemoveDataEdge(FromOperatorID, ToOperatorID)
839 Вызывает Graph.SetNodeDefaultInput(InToNodeID, InToVertexName, InReplacementLiteral)
842 Если (ToNode->GetVertexInterface().GetInputVertex(InToVertexName).DataTypeName == GetMetasoundDataTypeName<FAudioBuffer>())
845   Вызывает EnqueueFadeAndRemoveEdgeOperatorTransform(*FromNode, InFromVertexName, *ToNode, InToVertexName, InReplacementLiteral, InReferenceCreateFunc)
847 Иначе
849   Вызывает EnqueueRemoveEdgeOperatorTransform(*FromNode, InFromVertexName, *ToNode, InToVertexName, InReplacementLiteral, InReferenceCreateFunc)
```

<a id="sym-689726"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 853 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue(const FGuid & InNodeID,const FVertexName & InVertex,TUniquePtr<INode> InLiteralNode)
```

AST · строки 853–886

```
855 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperatorTransactor::SetValue)
857 Объявляет — const INode* Node = Graph.FindNode(InNodeID);
858 Объявляет — const INode* LiteralNode = InLiteralNode.Get();
860 Если (nullptr == Node)
862   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot set node value of %ls:%ls because of missing node", *InNodeID.ToString(), *InVertex.ToString())
863   Завершает вызов без значения
866 Если (!InLiteralNode.IsValid())
868   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot set value on %ls:%ls because of invalid pointer to literal node.", *InNodeID.ToString(), *InVertex.ToString())
869   Завершает вызов без значения
873 Объявляет — int32 LiteralOrdinal = GraphSorter.InsertOperator(DirectedGraphAlgo::GetOperatorID(LiteralNode), FDynamicGraphIncrementalSorter::EInsertLocation::First);
875 Объявляет — auto CreateAddNodeTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { return CreateInsertOperatorTransform(*LiteralNode, LiteralOrdinal, InInfo.OperatorSettings, InInfo.Environment, InInfo.GraphRenderCost.Get()); };
880 Вызывает EnqueueTransformOnOperatorQueues(CreateAddNodeTransform)
882 Вызывает AddDataEdgeInternal(*LiteralNode, DynamicOperatorTransactorPrivate::LiteralNodeOutputVertexName, InNodeID, *Node, InVertex)
885 Вызывает LiteralNodeMap.Add(FLiteralNodeID{InNodeID, InVertex }, MoveTemp(InLiteralNode))
```

<a id="sym-689727"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue::__anonff11291f0402

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 876 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue::__anonff11291f0402(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 876–878

```
875 Захват лямбды — [&]
877 Возвращает CreateInsertOperatorTransform(*LiteralNode, LiteralOrdinal, InInfo.OperatorSettings, InInfo.Environment, InInfo.GraphRenderCost.Get())
```

<a id="sym-689728"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 888 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue(const FGuid & InNodeID,const FVertexName & InVertexName,const FLiteral & InLiteral,const FReferenceCreationFunction InReferenceCreateFunc)
```

AST · строки 888–923

```
890 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperatorTransactor::SetValue)
892 Объявляет — const INode* Node = Graph.FindNode(InNodeID);
893 Если (nullptr == Node)
895   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot set node value of %ls:%ls because of missing node", *InNodeID.ToString(), *InVertexName.ToString())
896   Завершает вызов без значения
899 Вызывает Graph.SetNodeDefaultInput(InNodeID, InVertexName, InLiteral)
901 Объявляет — const FOperatorID OperatorID = DirectedGraphAlgo::GetOperatorID(Node);
902 Объявляет — const FInputDataVertex& InputVertex = Node->GetVertexInterface().GetInputVertex(InVertexName);
903 Объявляет — EDataReferenceAccessType ReferenceAccessType = InputVertex.AccessType == EVertexAccessType::Value ? EDataReferenceAccessType::Value : EDataReferenceAccessType::Write;
905 Объявляет — auto CreateSetValueTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { TOptional<FAnyDataReference> NewDataReference = InReferenceCreateFunc(InInfo.OperatorSettings, InputVertex.DataTypeName, InLiteral, ReferenceAccessType); if (NewDataReference.IsSet()) { return MakeUnique<FSetOperatorInput>(FSetOperatorInput( OperatorID, InVertexName, MoveTemp(*NewDataReference) )); } else { UE_LOGF(LogMetaSound, Error, "Cannot Set Value %ls:%ls because of failure to create data reference for transform.", *InNodeID.ToString(), *InVertexName.ToString()); return TUniquePtr<IDynamicOperatorTransform>(nullptr); } };
922 Вызывает EnqueueTransformOnOperatorQueues(CreateSetValueTransform)
```

<a id="sym-689729"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue::__anonff11291f0502

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 906 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::SetValue::__anonff11291f0502(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 906–920

```
905 Захват лямбды — [&]
907 Объявляет — TOptional<FAnyDataReference> NewDataReference = InReferenceCreateFunc(InInfo.OperatorSettings, InputVertex.DataTypeName, InLiteral, ReferenceAccessType);
909 Если (NewDataReference.IsSet())
911   Возвращает MakeUnique<FSetOperatorInput>(FSetOperatorInput( OperatorID, InVertexName, MoveTemp(*NewDataReference) ))
915 Иначе
917   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot Set Value %ls:%ls because of failure to create data reference for transform.", *InNodeID.ToString(), *InVertexName.ToString())
918   Возвращает TUniquePtr<IDynamicOperatorTransform>(nullptr)
```

<a id="sym-689730"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 932 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::AddInputDataDestination(const FGuid & InNodeID,const FVertexName & InVertexName,const FLiteral & InDefaultLiteral,FReferenceCreationFunction InFunc)
```

AST · строки 932–970

```
934 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperatorTransactor::AddInputDataDestination)
936 Объявляет — const INode* Node = Graph.FindNode(InNodeID);
937 Если (nullptr == Node)
939   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot add Input Data Destination %ls:%ls because of missing node", *InNodeID.ToString(), *InVertexName.ToString())
940   Завершает вызов без значения
943 Если (!Node->GetVertexInterface().ContainsInputVertex(InVertexName))
945   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot add Input Data Destination %ls:%ls because of node does not contain input vertex with name %ls.", *InNodeID.ToString(), *InVertexName.ToString(), *InVertexName.ToString())
946   Завершает вызов без значения
949 Объявляет — const FInputDataVertex& InputVertex = Node->GetVertexInterface().GetInputVertex(InVertexName);
950 Объявляет — EDataReferenceAccessType ReferenceAccessType = InputVertex.AccessType == EVertexAccessType::Value ? EDataReferenceAccessType::Value : EDataReferenceAccessType::Write;
951 Объявляет — FOperatorID OperatorID = DirectedGraphAlgo::GetOperatorID(Node);
953 Вызывает Graph.AddInputDataDestination(*Node, InVertexName)
955 Объявляет — auto CreateAddInputTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { TOptional<FAnyDataReference> NewDataReference = InFunc(InInfo.OperatorSettings, InputVertex.DataTypeName, InDefaultLiteral, ReferenceAccessType); if (NewDataReference.IsSet()) { return MakeUnique<FAddInput>(OperatorID, InVertexName, MoveTemp(*NewDataReference)); } else { UE_LOGF(LogMetaSound, Error, "Cannot add Input Data Destination %ls:%ls because of failure to create data reference.", *InNodeID.ToString(), *InVertexName.ToString()); return TUniquePtr<IDynamicOperatorTransform>(nullptr); } };
969 Вызывает EnqueueTransformOnOperatorQueues(CreateAddInputTransform)
```

<a id="sym-689731"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddInputDataDestination::__anonff11291f0602

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 956 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::AddInputDataDestination::__anonff11291f0602(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 956–967

```
955 Захват лямбды — [&]
957 Объявляет — TOptional<FAnyDataReference> NewDataReference = InFunc(InInfo.OperatorSettings, InputVertex.DataTypeName, InDefaultLiteral, ReferenceAccessType);
958 Если (NewDataReference.IsSet())
960   Возвращает MakeUnique<FAddInput>(OperatorID, InVertexName, MoveTemp(*NewDataReference))
962 Иначе
964   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot add Input Data Destination %ls:%ls because of failure to create data reference.", *InNodeID.ToString(), *InVertexName.ToString())
965   Возвращает TUniquePtr<IDynamicOperatorTransform>(nullptr)
```

<a id="sym-689732"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 972 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveInputDataDestination(const FVertexName & InVertexName)
```

AST · строки 972–984

```
974 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperatorTransactor::RemoveInputDataDestination)
976 Вызывает Graph.RemoveInputDataDestination(InVertexName)
978 Объявляет — auto CreateRemoveInputTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { return MakeUnique<FRemoveInput>(InVertexName); };
983 Вызывает EnqueueTransformOnOperatorQueues(CreateRemoveInputTransform)
```

<a id="sym-689733"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveInputDataDestination::__anonff11291f0702

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 979 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveInputDataDestination::__anonff11291f0702(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 979–981

```
978 Захват лямбды — [&]
980 Возвращает MakeUnique<FRemoveInput>(InVertexName)
```

<a id="sym-689734"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 992 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::AddOutputDataSource(const FGuid & InNodeID,const FVertexName & InVertexName)
```

AST · строки 992–1012

```
994 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperatorTransactor::AddOutputDataSource)
996 Объявляет — const INode* Node = Graph.FindNode(InNodeID);
997 Если (nullptr == Node)
999   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot add Output Data Source %ls:%ls because of missing node", *InNodeID.ToString(), *InVertexName.ToString())
1000   Завершает вызов без значения
1003 Вызывает Graph.AddOutputDataSource(*Node, InVertexName)
1004 Объявляет — const FOperatorID OperatorID = DirectedGraphAlgo::GetOperatorID(Node);
1006 Объявляет — auto CreateAddOutputTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { return MakeUnique<FAddOutput>(OperatorID, InVertexName); };
1011 Вызывает EnqueueTransformOnOperatorQueues(CreateAddOutputTransform)
```

<a id="sym-689735"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddOutputDataSource::__anonff11291f0802

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1007 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::AddOutputDataSource::__anonff11291f0802(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 1007–1009

```
1006 Захват лямбды — [&]
1008 Возвращает MakeUnique<FAddOutput>(OperatorID, InVertexName)
```

<a id="sym-689736"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1014 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveOutputDataSource(const FVertexName & InVertexName)
```

AST · строки 1014–1026

```
1016 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FDynamicOperatorTransactor::RemoveOutputDataSource)
1018 Вызывает Graph.RemoveOutputDataSource(InVertexName)
1020 Объявляет — auto CreateRemoveOutputTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { return MakeUnique<FRemoveOutput>(InVertexName); };
1025 Вызывает EnqueueTransformOnOperatorQueues(CreateRemoveOutputTransform)
```

<a id="sym-689737"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveOutputDataSource::__anonff11291f0902

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1021 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveOutputDataSource::__anonff11291f0902(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 1021–1023

```
1020 Захват лямбды — [&]
1022 Возвращает MakeUnique<FRemoveOutput>(InVertexName)
```

<a id="sym-689738"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1028 · function

```
const FGraph & Metasound::DynamicGraph::FDynamicOperatorTransactor::GetGraph() const
```

Границы Ctags · строки 1028–1031

```
1030 Возвращает Graph
```

<a id="sym-689739"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::AddDataEdgeInternal

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1033 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::AddDataEdgeInternal(const INode & InFromNode,const FVertexName & InFromVertex,const FGuid & InToNodeID,const INode & InToNode,const FVertexName & InToVertex)
```

AST · строки 1033–1085

```
1035 Объявляет — using namespace DirectedGraphAlgo;
1036 Объявляет — using namespace DynamicOperatorTransactorPrivate;
1038 Объявляет — const FInputDataVertex* InputVertex = InToNode.GetVertexInterface().GetInputInterface().Find(InToVertex);
1039 Если (nullptr == InputVertex)
1041   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot connect nodes because destination node %ls does not contain input vertex %ls", *GetDebugNodeNameString(InToNodeID, InToNode), *InToVertex.ToString())
1042   Завершает вызов без значения
1049 Объявляет — TUniquePtr<INode> PriorLiteralNode;
1050 Объявляет — bool bPriorLiteralNodeExists = LiteralNodeMap.RemoveAndCopyValue(FLiteralNodeID{InToNodeID, InToVertex}, PriorLiteralNode);
1053 Объявляет — const FOperatorID PriorLiteralOperatorID = DirectedGraphAlgo::GetOperatorID(PriorLiteralNode.Get());
1054 Объявляет — const FOperatorID ToOperatorID = DirectedGraphAlgo::GetOperatorID(InToNode);
1055 Объявляет — const FOperatorID FromOperatorID = DirectedGraphAlgo::GetOperatorID(InFromNode);
1058 Если (bPriorLiteralNodeExists)
1060   Вызывает Graph.RemoveDataEdge(*PriorLiteralNode, DynamicOperatorTransactorPrivate::LiteralNodeOutputVertexName, InToNode, InToVertex)
1061   Вызывает GraphSorter.RemoveDataEdge(PriorLiteralOperatorID, ToOperatorID)
1063 Вызывает Graph.AddDataEdge(InFromNode, InFromVertex, InToNode, InToVertex)
1064 Объявляет — TArray<FOrdinalSwap> OrdinalUpdates;
1065 Вызывает GraphSorter.AddDataEdge(FromOperatorID, ToOperatorID, OrdinalUpdates)
1067 Если (bPriorLiteralNodeExists)
1072   Вызывает GraphSorter.RemoveOperator(PriorLiteralOperatorID)
1075 Если (InputVertex->DataTypeName == GetMetasoundDataTypeName<FAudioBuffer>())
1078   Вызывает EnqueueFadeAndAddEdgeOperatorTransform(InFromNode, InFromVertex, InToNode, InToVertex, OrdinalUpdates)
1080 Иначе
1083   Вызывает EnqueueAddEdgeOperatorTransform(InFromNode, InFromVertex, InToNode, InToVertex, OrdinalUpdates)
```

<a id="sym-689740"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueInsertOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1087 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueInsertOperatorTransform(const INode & InNode,int32 InOrdinal)
```

AST · строки 1087–1095

```
1089 Объявляет — auto CreateAddNodeTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { return CreateInsertOperatorTransform(InNode, InOrdinal, InInfo.OperatorSettings, InInfo.Environment, InInfo.GraphRenderCost.Get()); };
1094 Вызывает EnqueueTransformOnOperatorQueues(CreateAddNodeTransform)
```

<a id="sym-689741"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueInsertOperatorTransform::__anonff11291f0a02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1090 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueInsertOperatorTransform::__anonff11291f0a02(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 1090–1092

```
1089 Захват лямбды — [&]
1091 Возвращает CreateInsertOperatorTransform(InNode, InOrdinal, InInfo.OperatorSettings, InInfo.Environment, InInfo.GraphRenderCost.Get())
```

<a id="sym-689742"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1097 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::RemoveNodeInternal(const INode & InNode,bool bInRemoveDataEdgesWithNode)
```

AST · строки 1097–1132

```
1100 Объявляет — TArray<FOperatorID> OperatorsConnectedToInput;
1101 Если (bInRemoveDataEdgesWithNode)
1103   Перебор — for (const FDataEdge& Edge : Graph.GetDataEdges())
1105     Если ((Edge.From.Node == &InNode) || (Edge.To.Node == &InNode))
1107       Если ((Edge.From.Node != nullptr) && (Edge.To.Node != nullptr))
1110         Вызывает GraphSorter.RemoveDataEdge(DirectedGraphAlgo::GetOperatorID(Edge.From.Node), DirectedGraphAlgo::GetOperatorID(Edge.To.Node))
1112         Если (Edge.To.Node == &InNode)
1115           Вызывает OperatorsConnectedToInput.AddUnique(DirectedGraphAlgo::GetOperatorID(Edge.From.Node))
1123 Вызывает GraphSorter.RemoveOperator(DirectedGraphAlgo::GetOperatorID(InNode))
1128 Вызывает EnqueueRemoveOperatorTransform(InNode, OperatorsConnectedToInput)
1130 Объявляет — bool bRemovedNodeFromGraph = Graph.RemoveNode(InNode.GetInstanceID(), bInRemoveDataEdgesWithNode);
1131 Вызывает check(bRemovedNodeFromGraph)
```

<a id="sym-689743"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::FadeAndRemoveNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1134 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::FadeAndRemoveNodeInternal(const INode & InNode,TArrayView<const FVertexName> InOutputsToFade,bool bInRemoveDataEdgesWithNode)
```

AST · строки 1134–1145

```
1136 Объявляет — TArrayView<const FVertexName> InputsToFade;
1138 Вызывает EnqueueBeginFadeOperatorTransform(InNode, EAudioFadeType::FadeOut, InputsToFade, InOutputsToFade)
1144 Вызывает RemoveNodeInternal(InNode, bInRemoveDataEdgesWithNode)
```

<a id="sym-689744"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueAddEdgeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1147 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueAddEdgeOperatorTransform(const INode & InFromNode,const FVertexName & InFromVertex,const INode & InToNode,const FVertexName & InToVertex,const TArray<FOrdinalSwap> & InOrdinalUpdates)
```

AST · строки 1147–1169

```
1150 Объявляет — const FOperatorID FromOperatorID = DirectedGraphAlgo::GetOperatorID(InFromNode);
1151 Объявляет — const FOperatorID ToOperatorID = DirectedGraphAlgo::GetOperatorID(InToNode);
1154 Объявляет — auto CreateAddEdgeTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { TArray<TUniquePtr<IDynamicOperatorTransform>> AtomicTransforms; if (InOrdinalUpdates.Num() > 0) { AtomicTransforms.Add(MakeUnique<FSwapOperatorOrdinalsAndSort>(InOrdinalUpdates)); } AtomicTransforms.Add(MakeUnique<FConnectOperators>(FromOperatorID, InFromVertex, ToOperatorID, InToVertex)); return MakeUnique<FAtomicTransform>(MoveTemp(AtomicTransforms)); };
1168 Вызывает EnqueueTransformOnOperatorQueues(CreateAddEdgeTransform)
```

<a id="sym-689745"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueAddEdgeOperatorTransform::__anonff11291f0b02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1155 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueAddEdgeOperatorTransform::__anonff11291f0b02(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 1155–1166

```
1154 Захват лямбды — [&]
1156 Объявляет — TArray<TUniquePtr<IDynamicOperatorTransform>> AtomicTransforms;
1158 Если (InOrdinalUpdates.Num() > 0)
1160   Вызывает AtomicTransforms.Add(MakeUnique<FSwapOperatorOrdinalsAndSort>(InOrdinalUpdates))
1163 Вызывает AtomicTransforms.Add(MakeUnique<FConnectOperators>(FromOperatorID, InFromVertex, ToOperatorID, InToVertex))
1165 Возвращает MakeUnique<FAtomicTransform>(MoveTemp(AtomicTransforms))
```

<a id="sym-689746"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndAddEdgeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1171 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndAddEdgeOperatorTransform(const INode & InFromNode,const FVertexName & InFromVertex,const INode & InToNode,const FVertexName & InToVertex,const TArray<FOrdinalSwap> & InOrdinalUpdates)
```

AST · строки 1171–1207

```
1173 Объявляет — const FOperatorID FromOperatorID = DirectedGraphAlgo::GetOperatorID(InFromNode);
1174 Объявляет — const FOperatorID ToOperatorID = DirectedGraphAlgo::GetOperatorID(InToNode);
1178 Объявляет — TArrayView<const FVertexName> InputsToFade(&InToVertex, 1);
1179 Объявляет — TArrayView<const FVertexName> OutputsToFade;
1181 Объявляет — auto CreateBeginFadeAndAddEdgeTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { TArray<TUniquePtr<IDynamicOperatorTransform>> AtomicTransforms; if (InOrdinalUpdates.Num() > 0) { AtomicTransforms.Add(MakeUnique<FSwapOperatorOrdinalsAndSort>(InOrdinalUpdates)); } AtomicTransforms.Add(MakeUnique<FConnectOperators>(FromOperatorID, InFromVertex, ToOperatorID, InToVertex)); AtomicTransforms.Add(MakeUnique<FBeginAudioFadeTransform>(ToOperatorID, EAudioFadeType::FadeIn, InputsToFade, OutputsToFade)); // Fence must be the last transform since the fade must be performed // before anything else happens in the graph. To apply a fade, the // graph must execute. This FExecuteFence transform ensures that the graph // is executed before any additional transforms are applied. AtomicTransforms.Add(MakeUnique<FExecuteFence>()); return MakeUnique<FAtomicTransform>(MoveTemp(AtomicTransforms)); };
1204 Вызывает EnqueueTransformOnOperatorQueues(CreateBeginFadeAndAddEdgeTransform)
1206 Вызывает EnqueueEndFadeOperatorTransform(InToNode)
```

<a id="sym-689747"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndAddEdgeOperatorTransform::__anonff11291f0c02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1182 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndAddEdgeOperatorTransform::__anonff11291f0c02(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 1182–1202

```
1181 Захват лямбды — [&]
1183 Объявляет — TArray<TUniquePtr<IDynamicOperatorTransform>> AtomicTransforms;
1186 Если (InOrdinalUpdates.Num() > 0)
1188   Вызывает AtomicTransforms.Add(MakeUnique<FSwapOperatorOrdinalsAndSort>(InOrdinalUpdates))
1191 Вызывает AtomicTransforms.Add(MakeUnique<FConnectOperators>(FromOperatorID, InFromVertex, ToOperatorID, InToVertex))
1193 Вызывает AtomicTransforms.Add(MakeUnique<FBeginAudioFadeTransform>(ToOperatorID, EAudioFadeType::FadeIn, InputsToFade, OutputsToFade))
1199 Вызывает AtomicTransforms.Add(MakeUnique<FExecuteFence>())
1201 Возвращает MakeUnique<FAtomicTransform>(MoveTemp(AtomicTransforms))
```

<a id="sym-689748"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueBeginFadeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1209 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueBeginFadeOperatorTransform(const INode & InNode,EAudioFadeType InFadeType,TArrayView<const FVertexName> InInputsToFade,TArrayView<const FVertexName> InOutputsToFade)
```

AST · строки 1209–1228

```
1211 Объявляет — const FOperatorID OperatorID = DirectedGraphAlgo::GetOperatorID(InNode);
1213 Объявляет — auto CreateBeginAudioFadeTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { TArray<TUniquePtr<IDynamicOperatorTransform>> BeginAudioFadeAtomicTransforms; BeginAudioFadeAtomicTransforms.Add(MakeUnique<FBeginAudioFadeTransform>(OperatorID, InFadeType, InInputsToFade, InOutputsToFade)); // Fence must be the last transform since the fade must be performed // before anything else happens in the graph. To apply a fade, the // graph must execute. This FExecuteFence transform ensures that the graph // is executed before any additional transforms are applied. BeginAudioFadeAtomicTransforms.Add(MakeUnique<FExecuteFence>()); return MakeUnique<FAtomicTransform>(MoveTemp(BeginAudioFadeAtomicTransforms)); };
1227 Вызывает EnqueueTransformOnOperatorQueues(CreateBeginAudioFadeTransform)
```

<a id="sym-689749"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueBeginFadeOperatorTransform::__anonff11291f0d02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1214 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueBeginFadeOperatorTransform::__anonff11291f0d02(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 1214–1225

```
1213 Захват лямбды — [&]
1215 Объявляет — TArray<TUniquePtr<IDynamicOperatorTransform>> BeginAudioFadeAtomicTransforms;
1217 Вызывает BeginAudioFadeAtomicTransforms.Add(MakeUnique<FBeginAudioFadeTransform>(OperatorID, InFadeType, InInputsToFade, InOutputsToFade))
1222 Вызывает BeginAudioFadeAtomicTransforms.Add(MakeUnique<FExecuteFence>())
1224 Возвращает MakeUnique<FAtomicTransform>(MoveTemp(BeginAudioFadeAtomicTransforms))
```

<a id="sym-689750"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueEndFadeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1230 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueEndFadeOperatorTransform(const INode & InNode)
```

AST · строки 1230–1240

```
1232 Объявляет — const FOperatorID OperatorID = DirectedGraphAlgo::GetOperatorID(InNode);
1234 Объявляет — auto CreateEndAudioFadeTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { return MakeUnique<FEndAudioFadeTransform>(OperatorID); };
1239 Вызывает EnqueueTransformOnOperatorQueues(CreateEndAudioFadeTransform)
```

<a id="sym-689751"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueEndFadeOperatorTransform::__anonff11291f0e02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1235 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueEndFadeOperatorTransform::__anonff11291f0e02(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 1235–1237

```
1234 Захват лямбды — [&]
1236 Возвращает MakeUnique<FEndAudioFadeTransform>(OperatorID)
```

<a id="sym-689752"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1242 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveOperatorTransform(const INode & InNode,const TArray<FOperatorID> & InOperatorsConnectedToInput)
```

AST · строки 1242–1251

```
1244 Объявляет — const FOperatorID OperatorID = DirectedGraphAlgo::GetOperatorID(InNode);
1246 Объявляет — auto CreateRemoveNodeTransform = [&OperatorID, &InOperatorsConnectedToInput](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { return MakeUnique<FRemoveOperator>(OperatorID, InOperatorsConnectedToInput); };
1250 Вызывает EnqueueTransformOnOperatorQueues(CreateRemoveNodeTransform)
```

<a id="sym-689753"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveOperatorTransform::__anonff11291f0f02

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1247 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveOperatorTransform::__anonff11291f0f02(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 1247–1249

```
1246 Захват лямбды — [&OperatorID, &InOperatorsConnectedToInput]
1248 Возвращает MakeUnique<FRemoveOperator>(OperatorID, InOperatorsConnectedToInput)
```

<a id="sym-689754"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform_Deprecated

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1253 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform_Deprecated(const INode & InFromNode,const FVertexName & InFromVertexName,const INode & InToNode,const FVertexName & InToVertexName,const INode & InReplacementLiteralNode,int32 InLiteralOrdinal)
```

AST · строки 1253–1288

```
1255 Объявляет — using namespace DynamicOperatorTransactorPrivate;
1257 Объявляет — const FOperatorID FromOperatorID = DirectedGraphAlgo::GetOperatorID(InFromNode);
1258 Объявляет — const FOperatorID ToOperatorID = DirectedGraphAlgo::GetOperatorID(InToNode);
1259 Объявляет — const FOperatorID LiteralOperatorID = DirectedGraphAlgo::GetOperatorID(InReplacementLiteralNode);
1261 Объявляет — auto CreateRemoveEdgeTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { // Add the literal node. TUniquePtr<IDynamicOperatorTransform> AddNodeTransform = CreateInsertOperatorTransform(InReplacementLiteralNode, InLiteralOrdinal, InInfo.OperatorSettings, InInfo.Environment, InInfo.GraphRenderCost.Get()); // Swap prior connection with new connections. TUniquePtr<IDynamicOperatorTransform> ConnectOperatorsTransform = MakeUnique<FSwapOperatorConnection>(FromOperatorID, InFromVertexName, LiteralOperatorID, DynamicOperatorTransactorPrivate::LiteralNodeOutputVertexName, ToOperatorID, InToVertexName); if (AddNodeTransform.IsValid() && ConnectOperatorsTransform.IsValid()) { // Create an atomic transform so all sub-transforms happen before next execution. TArray<TUniquePtr<IDynamicOperatorTransform>> AtomicTransforms; AtomicTransforms.Emplace(MoveTemp(AddNodeTransform)); AtomicTransforms.Emplace(MoveTemp(ConnectOperatorsTransform)); return MakeUnique<FAtomicTransform>(MoveTemp(AtomicTransforms)); } else { UE_LOGF(LogMetaSound, Error, "Cannot remove edge from %ls:%ls to %ls:%ls because of failure to create all transforms needed to perform operatorn.", *GetDebugNodeNameString(InFromNode), *InFromVertexName.ToString(), *GetDebugNodeNameString(InToNode), *InToVertexName.ToString()); return TUniquePtr<IDynamicOperatorTransform>(nullptr); } };
1287 Вызывает EnqueueTransformOnOperatorQueues(CreateRemoveEdgeTransform)
```

<a id="sym-689755"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform_Deprecated::__anonff11291f1002

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1262 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform_Deprecated::__anonff11291f1002(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 1262–1285

```
1261 Захват лямбды — [&]
1264 Объявляет — TUniquePtr<IDynamicOperatorTransform> AddNodeTransform = CreateInsertOperatorTransform(InReplacementLiteralNode, InLiteralOrdinal, InInfo.OperatorSettings, InInfo.Environment, InInfo.GraphRenderCost.Get());
1267 Объявляет — TUniquePtr<IDynamicOperatorTransform> ConnectOperatorsTransform = MakeUnique<FSwapOperatorConnection>(FromOperatorID, InFromVertexName, LiteralOperatorID, DynamicOperatorTransactorPrivate::LiteralNodeOutputVertexName, ToOperatorID, InToVertexName);
1269 Если (AddNodeTransform.IsValid() && ConnectOperatorsTransform.IsValid())
1272   Объявляет — TArray<TUniquePtr<IDynamicOperatorTransform>> AtomicTransforms;
1274   Вызывает AtomicTransforms.Emplace(MoveTemp(AddNodeTransform))
1275   Вызывает AtomicTransforms.Emplace(MoveTemp(ConnectOperatorsTransform))
1277   Возвращает MakeUnique<FAtomicTransform>(MoveTemp(AtomicTransforms))
1279 Иначе
1282   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot remove edge from %ls:%ls to %ls:%ls because of failure to create all transforms needed to perform operatorn.", *GetDebugNodeNameString(InFromNode), *InFromVertexName.ToString(), *GetDebugNodeNameString(InToNode), *InToVertexName.ToString())
1283   Возвращает TUniquePtr<IDynamicOperatorTransform>(nullptr)
```

<a id="sym-689756"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1290 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform(const INode & InFromNode,const FVertexName & InFromVertexName,const INode & InToNode,const FVertexName & InToVertexName,const FLiteral & InReplacementLiteral,const FReferenceCreationFunction InReferenceCreateFunc)
```

AST · строки 1290–1314

```
1292 Объявляет — using namespace DynamicOperatorTransactorPrivate;
1294 Объявляет — const FOperatorID FromOperatorID = DirectedGraphAlgo::GetOperatorID(InFromNode);
1295 Объявляет — const FOperatorID ToOperatorID = DirectedGraphAlgo::GetOperatorID(InToNode);
1296 Объявляет — const FInputDataVertex& InputVertex = InToNode.GetVertexInterface().GetInputVertex(InToVertexName);
1297 Объявляет — EDataReferenceAccessType ReferenceAccessType = InputVertex.AccessType == EVertexAccessType::Value ? EDataReferenceAccessType::Value : EDataReferenceAccessType::Write;
1299 Объявляет — auto CreateRemoveEdgeTransform = [&](const FDynamicOperatorInfo& InInfo) -> TUniquePtr<IDynamicOperatorTransform> { TOptional<FAnyDataReference> NewDataReference = InReferenceCreateFunc(InInfo.OperatorSettings, InputVertex.DataTypeName, InReplacementLiteral, ReferenceAccessType); if (NewDataReference.IsSet()) { return MakeUnique<FRemoveOperatorConnection>(FromOperatorID, InFromVertexName, ToOperatorID, InToVertexName, MoveTemp(*NewDataReference)); } else { UE_LOGF(LogMetaSound, Error, "Cannot add Remove Edge %ls:%ls because of failure to create data reference for replacement literal.", *GetDebugNodeNameString(InToNode), *InToVertexName.ToString()); return TUniquePtr<IDynamicOperatorTransform>(nullptr); } };
1313 Вызывает EnqueueTransformOnOperatorQueues(CreateRemoveEdgeTransform)
```

<a id="sym-689757"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform::__anonff11291f1102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1300 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueRemoveEdgeOperatorTransform::__anonff11291f1102(const FDynamicOperatorInfo& InInfo)
```

Лямбда AST · строки 1300–1311

```
1299 Захват лямбды — [&]
1301 Объявляет — TOptional<FAnyDataReference> NewDataReference = InReferenceCreateFunc(InInfo.OperatorSettings, InputVertex.DataTypeName, InReplacementLiteral, ReferenceAccessType);
1302 Если (NewDataReference.IsSet())
1304   Возвращает MakeUnique<FRemoveOperatorConnection>(FromOperatorID, InFromVertexName, ToOperatorID, InToVertexName, MoveTemp(*NewDataReference))
1306 Иначе
1308   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot add Remove Edge %ls:%ls because of failure to create data reference for replacement literal.", *GetDebugNodeNameString(InToNode), *InToVertexName.ToString())
1309   Возвращает TUniquePtr<IDynamicOperatorTransform>(nullptr)
```

<a id="sym-689758"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndRemoveEdgeOperatorTransform_Deprecated

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1316 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndRemoveEdgeOperatorTransform_Deprecated(const INode & InFromNode,const FVertexName & InFromVertexName,const INode & InToNode,const FVertexName & InToVertexName,const INode & InReplacementLiteralNode,int32 InLiteralOrdinal)
```

AST · строки 1316–1337

```
1320 Объявляет — TArrayView<const FVertexName> InputVerticesToFade(&InToVertexName, 1);
1321 Объявляет — TArrayView<const FVertexName> OutputVerticesToFade;
1323 Вызывает EnqueueBeginFadeOperatorTransform(InToNode, EAudioFadeType::FadeOut, InputVerticesToFade, OutputVerticesToFade)
1333 Вызывает EnqueueRemoveEdgeOperatorTransform_Deprecated(InFromNode, InFromVertexName, InToNode, InToVertexName, InReplacementLiteralNode, InLiteralOrdinal)
1336 Вызывает EnqueueEndFadeOperatorTransform(InToNode)
```

<a id="sym-689759"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndRemoveEdgeOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1339 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueFadeAndRemoveEdgeOperatorTransform(const INode & InFromNode,const FVertexName & InFromVertexName,const INode & InToNode,const FVertexName & InToVertexName,const FLiteral & InReplacementLiteral,const FReferenceCreationFunction InReferenceCreateFunc)
```

AST · строки 1339–1360

```
1343 Объявляет — TArrayView<const FVertexName> InputVerticesToFade(&InToVertexName, 1);
1344 Объявляет — TArrayView<const FVertexName> OutputVerticesToFade;
1346 Вызывает EnqueueBeginFadeOperatorTransform(InToNode, EAudioFadeType::FadeOut, InputVerticesToFade, OutputVerticesToFade)
1356 Вызывает EnqueueRemoveEdgeOperatorTransform(InFromNode, InFromVertexName, InToNode, InToVertexName, InReplacementLiteral, InReferenceCreateFunc)
1359 Вызывает EnqueueEndFadeOperatorTransform(InToNode)
```

<a id="sym-689760"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateInsertOperatorTransform

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1362 · function

```
TUniquePtr<IDynamicOperatorTransform> Metasound::DynamicGraph::FDynamicOperatorTransactor::CreateInsertOperatorTransform(const INode & InNode,int32 InOrdinal,const FOperatorSettings & InOperatorSettings,const FMetasoundEnvironment & InEnvironment,FGraphRenderCost * InGraphRenderCost) const
```

AST · строки 1362–1407

```
1364 Объявляет — using namespace DynamicOperatorTransactorPrivate;
1366 Объявляет — const FOperatorID OperatorID = DirectedGraphAlgo::GetOperatorID(InNode);
1367 Объявляет — FVertexInterfaceData InterfaceData(InNode.GetVertexInterface());
1368 Объявляет — FBuildOperatorParams OperatorParams { InNode, InOperatorSettings, InterfaceData.GetInputs(), InEnvironment, &OperatorBuilder, // Supply an operator builder set to build rebindable inputs to ensure that subgraphs have their data references updated. InGraphRenderCost };
1378 Объявляет — FBuildResults Results;
1379 Объявляет — TUniquePtr<IOperator> Operator = InNode.GetDefaultOperatorFactory()->CreateOperator(OperatorParams, Results);
1381 Перебор — for (const TUniquePtr<IOperatorBuildError>& Error : Results.Errors)
1383   Если (Error.IsValid())
1385     Вызывает UE_LOGF(LogMetaSound, Warning, "Encountered error while building operator for node %ls. %ls:%ls", *GetDebugNodeNameString(InNode), *Error->GetErrorType().ToString(), *Error->GetErrorDescription().ToString())
1389 Если (Operator.IsValid())
1391   Вызывает Operator->BindInputs(InterfaceData.GetInputs())
1392   Вызывает Operator->BindOutputs(InterfaceData.GetOutputs())
1394   Объявляет — FOperatorInfo OpInfo { InOrdinal, MoveTemp(Operator), MoveTemp(InterfaceData) };
1401   Возвращает MakeUnique<FInsertOperator>(OperatorID, MoveTemp(OpInfo))
1403 Иначе
1405   Возвращает TUniquePtr<IDynamicOperatorTransform>(nullptr)
```

<a id="sym-689761"></a>

## Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueTransformOnOperatorQueues

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundDynamicOperatorTransactor.cpp, строка 1410 · function

```
void Metasound::DynamicGraph::FDynamicOperatorTransactor::EnqueueTransformOnOperatorQueues(FCreateTransformFunctionRef InFunc)
```

AST · строки 1410–1434

```
1412 Объявляет — TArray<FDynamicOperatorInfo>::TIterator OperatorInfoIterator = OperatorInfos.CreateIterator();
1413 Цикл с условием — while (OperatorInfoIterator)
1415   Объявляет — TSharedPtr<TSpscQueue<TUniquePtr<IDynamicOperatorTransform>>> OperatorQueue = OperatorInfoIterator->Queue.Pin();
1416   Если (OperatorQueue.IsValid())
1418     Объявляет — TUniquePtr<IDynamicOperatorTransform> Transform = InFunc(*OperatorInfoIterator);
1419     Если (Transform.IsValid())
1421       Объявляет — IDynamicOperatorTransform* InnerTransform = Transform.Release();
1422       Вложенное определение — UE_AUTORTFM_ONCOMMIT(OperatorQueue, InnerTransform)
1425       Операция — ;
1428   Иначе
1430     Вызывает OperatorInfoIterator.RemoveCurrent()
1432   Операция — OperatorInfoIterator++
```

<a id="sym-689762"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 6 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(void)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689763"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 7 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(bool)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689764"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 8 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(int8)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689765"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 9 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(uint8)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689766"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 10 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(int16)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689767"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 11 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(uint16)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689768"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 12 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(int32)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689769"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 13 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(uint32)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689770"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 14 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(int64)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689771"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 15 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(uint64)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689772"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 16 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(float)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689773"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 17 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(double)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689774"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 18 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(FString)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689775"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 19 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(FName)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689776"></a>

## DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 20 · prototype

```
DEFINE_METASOUND_ENVIRONMENT_VARIABLE_TYPE(TArray<FGuid>)
```

[Одноимённые определения макроса](macros.md#macro-425)

<a id="sym-689777"></a>

## Metasound::FMetasoundEnvironment::FMetasoundEnvironment

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 24 · function

```
Metasound::FMetasoundEnvironment::FMetasoundEnvironment(const FMetasoundEnvironment & InOther)
```

AST · строки 24–27

```
26 Записывает в *this значение InOther
```

<a id="sym-689778"></a>

## Metasound::FMetasoundEnvironment::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundEnvironment.cpp, строка 29 · function

```
FMetasoundEnvironment & Metasound::FMetasoundEnvironment::operator =(const FMetasoundEnvironment & InOther)
```

Границы Ctags · строки 29–42

```
31 Вызывает Variables.Reset()
33 Перебор — for (auto& VarTuple : InOther.Variables)
35   Если (ensure(VarTuple.Value.IsValid()))
37     Вызывает Variables.Add(VarTuple.Key, VarTuple.Value->Clone())
41 Возвращает *this
```

<a id="sym-689779"></a>

## Metasound::FNodeFacade::FFactory::FFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundFacade.cpp, строка 7 · function

```
Metasound::FNodeFacade::FFactory::FFactory(FCreateOperatorFunction InCreateFunc)
```

Границы Ctags · строки 7–10

```
9 Пустое тело функции.
```

<a id="sym-689780"></a>

## Metasound::FNodeFacade::FFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundFacade.cpp, строка 12 · function

```
TUniquePtr<IOperator> Metasound::FNodeFacade::FFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

Возвращает результат CreateFunc с аргументами InParams, OutResults. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12–15

```
14 Возвращает CreateFunc(InParams, OutResults)
```

<a id="sym-689781"></a>

## Metasound::FNodeFacade::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundFacade.cpp, строка 18 · function

```
FOperatorFactorySharedRef Metasound::FNodeFacade::GetDefaultOperatorFactory() const
```

AST · строки 18–21

```
20 Возвращает Factory
```

<a id="sym-689782"></a>

## Metasound::CanEverExecuteGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGlobals.cpp, строка 21 · function

```
bool Metasound::CanEverExecuteGraph(bool bIsCooking)
```

AST · строки 21–35

```
23 Если (bIsCooking || IsRunningCookCommandlet())
25   Возвращает false
34 Возвращает true
```

<a id="sym-689783"></a>

## Metasound::FGraph::FDeprecationNodeStorageAdapter::GetConstNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 14 · function

```
const INode * Metasound::FGraph::FDeprecationNodeStorageAdapter::GetConstNode() const
```

Возвращает результат Storage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–17

```
16 Возвращает Storage.Get()
```

<a id="sym-689784"></a>

## Metasound::FGraph::FDeprecationNodeStorageAdapter::GetMutableNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 19 · function

```
INode * Metasound::FGraph::FDeprecationNodeStorageAdapter::GetMutableNode() const
```

Границы Ctags · строки 19–22

```
21 Возвращает MutableNode
```

<a id="sym-689785"></a>

## Metasound::FGraph::FGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 24 · function

```
Metasound::FGraph::FGraph(const FString & InInstanceName,const FGuid & InInstanceID,TSharedPtr<const IOperatorData> InOperatorData)
```

AST · строки 24–34

```
25 Инициализирует — : AssetPath(FTopLevelAssetPath(InInstanceName)) , InstanceName(AssetPath.GetPackageName().IsNone() ? AssetPath.GetAssetName() : AssetPath.GetPackageName()) , InstanceID(InInstanceID) , Metadata(FNodeClassMetadata::GetEmpty()) , OperatorData(MoveTemp(InOperatorData))
33 Вызывает ensure(!Metadata.DefaultInterface.ContainsSubInterfaces() && !Metadata.DefaultInterface.ContainsVariants())
```

<a id="sym-689786"></a>

## Metasound::FGraph::FGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 36 · function

```
Metasound::FGraph::FGraph(const FName & InInstanceName,const FGuid & InInstanceID,TSharedPtr<const IOperatorData> InOperatorData)
```

AST · строки 36–44

```
37 Инициализирует — : AssetPath(FTopLevelAssetPath({ }, InInstanceName)) , InstanceName(InInstanceName) , InstanceID(InInstanceID) , Metadata(FNodeClassMetadata::GetEmpty()) , OperatorData(MoveTemp(InOperatorData))
43 Вызывает ensure(!Metadata.DefaultInterface.ContainsSubInterfaces() && !Metadata.DefaultInterface.ContainsVariants())
```

<a id="sym-689787"></a>

## Metasound::FGraph::FGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 46 · function

```
Metasound::FGraph::FGraph(const FTopLevelAssetPath & InAssetPath,const FGuid & InInstanceID,TSharedPtr<const IOperatorData> InOperatorData)
```

AST · строки 46–54

```
47 Инициализирует — : AssetPath(InAssetPath) , InstanceName(InAssetPath.GetPackageName().IsNone() ? InAssetPath.GetAssetName() : InAssetPath.GetPackageName()) , InstanceID(InInstanceID) , Metadata(FNodeClassMetadata::GetEmpty()) , OperatorData(MoveTemp(InOperatorData))
53 Вызывает ensure(!Metadata.DefaultInterface.ContainsSubInterfaces() && !Metadata.DefaultInterface.ContainsVariants())
```

<a id="sym-689788"></a>

## Metasound::FGraph::GetAssetPath

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 56 · function

```
const FTopLevelAssetPath & Metasound::FGraph::GetAssetPath() const
```

Границы Ctags · строки 56–59

```
58 Возвращает AssetPath
```

<a id="sym-689789"></a>

## Metasound::FGraph::GetInstanceName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 61 · function

```
const FVertexName & Metasound::FGraph::GetInstanceName() const
```

Границы Ctags · строки 61–64

```
63 Возвращает InstanceName
```

<a id="sym-689790"></a>

## Metasound::FGraph::GetInstanceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 66 · function

```
const FGuid & Metasound::FGraph::GetInstanceID() const
```

Границы Ctags · строки 66–69

```
68 Возвращает InstanceID
```

<a id="sym-689791"></a>

## Metasound::FGraph::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 71 · function

```
const FNodeClassMetadata & Metasound::FGraph::GetMetadata() const
```

Границы Ctags · строки 71–74

```
73 Возвращает Metadata
```

<a id="sym-689792"></a>

## Metasound::FGraph::AddInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 76 · function

```
bool Metasound::FGraph::AddInputDataDestination(const INode & InNode,const FVertexName & InVertexName)
```

AST · строки 76–88

```
78 Если (!InNode.GetVertexInterface().ContainsInputVertex(InVertexName))
80   Возвращает false
83 Объявляет — FInputDataDestination Destination(InNode, InNode.GetVertexInterface().GetInputVertex(InVertexName));
85 Вызывает AddInputDataDestination(Destination)
87 Возвращает true
```

<a id="sym-689793"></a>

## Metasound::FGraph::AddInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 90 · function

```
void Metasound::FGraph::AddInputDataDestination(const FInputDataDestination & InDestination)
```

AST · строки 90–95

```
92 Вызывает GraphInterface.GetInputInterface().Add(InDestination.Vertex)
93 Вызывает InputDestinations.Add(MakeDestinationDataVertexKey(InDestination), InDestination)
94 Записывает в Metadata.DefaultInterface значение GraphInterface
```

<a id="sym-689794"></a>

## Metasound::FGraph::RemoveInputDataDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 97 · function

```
bool Metasound::FGraph::RemoveInputDataDestination(const FVertexName & InVertexName)
```

AST · строки 97–114

```
99 Объявляет — bool bSuccessRemoveFromInterface = GraphInterface.GetInputInterface().Remove(InVertexName);
100 Записывает в Metadata.DefaultInterface значение GraphInterface
102 Объявляет — FInputDataDestinationCollection::TIterator Iter = InputDestinations.CreateIterator();
103 Объявляет — bool bSuccessRemoveFromDestinations = false;
104 Тело цикла — do
106   Если (Iter.Value().Vertex.VertexName == InVertexName)
108     Вызывает Iter.RemoveCurrent()
109     Записывает в bSuccessRemoveFromDestinations значение true
104 Условие продолжения — (++Iter)
113 Возвращает bSuccessRemoveFromInterface && bSuccessRemoveFromDestinations
```

<a id="sym-689795"></a>

## Metasound::FGraph::GetInputDataDestinations

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 116 · function

```
const FInputDataDestinationCollection & Metasound::FGraph::GetInputDataDestinations() const
```

Границы Ctags · строки 116–119

```
118 Возвращает InputDestinations
```

<a id="sym-689796"></a>

## Metasound::FGraph::AddOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 121 · function

```
bool Metasound::FGraph::AddOutputDataSource(const INode & InNode,const FVertexName & InVertexName)
```

AST · строки 121–133

```
123 Если (!InNode.GetVertexInterface().ContainsOutputVertex(InVertexName))
125   Возвращает false
128 Объявляет — FOutputDataSource Source(InNode, InNode.GetVertexInterface().GetOutputVertex(InVertexName));
130 Вызывает AddOutputDataSource(Source)
132 Возвращает true
```

<a id="sym-689797"></a>

## Metasound::FGraph::AddOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 135 · function

```
void Metasound::FGraph::AddOutputDataSource(const FOutputDataSource & InSource)
```

AST · строки 135–140

```
137 Вызывает GraphInterface.GetOutputInterface().Add(InSource.Vertex)
138 Вызывает OutputSources.Add(MakeSourceDataVertexKey(InSource), InSource)
139 Записывает в Metadata.DefaultInterface значение GraphInterface
```

<a id="sym-689798"></a>

## Metasound::FGraph::RemoveOutputDataSource

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 142 · function

```
bool Metasound::FGraph::RemoveOutputDataSource(const FVertexName & InVertexName)
```

AST · строки 142–159

```
144 Объявляет — bool bSuccessRemoveFromInterface = GraphInterface.GetOutputInterface().Remove(InVertexName);
145 Записывает в Metadata.DefaultInterface значение GraphInterface
147 Объявляет — FOutputDataSourceCollection::TIterator Iter = OutputSources.CreateIterator();
148 Объявляет — bool bSuccessRemoveFromSources = false;
149 Тело цикла — do
151   Если (Iter.Value().Vertex.VertexName == InVertexName)
153     Вызывает Iter.RemoveCurrent()
154     Записывает в bSuccessRemoveFromSources значение true
149 Условие продолжения — (++Iter)
158 Возвращает bSuccessRemoveFromInterface && bSuccessRemoveFromSources
```

<a id="sym-689799"></a>

## Metasound::FGraph::GetOutputDataSources

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 161 · function

```
const FOutputDataSourceCollection & Metasound::FGraph::GetOutputDataSources() const
```

Границы Ctags · строки 161–164

```
163 Возвращает OutputSources
```

<a id="sym-689800"></a>

## Metasound::FGraph::AddDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 166 · function

```
void Metasound::FGraph::AddDataEdge(const FDataEdge & InEdge)
```

Передаёт управление Edges.Add с аргументами InEdge. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает Edges.Add(InEdge)
```

<a id="sym-689801"></a>

## Metasound::FGraph::AddDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 171 · function

```
bool Metasound::FGraph::AddDataEdge(const INode & FromNode,const FVertexName & FromKey,const INode & ToNode,const FVertexName & ToKey)
```

AST · строки 171–198

```
173 Объявляет — const FVertexInterface& FromVertexInterface = FromNode.GetVertexInterface();
174 Объявляет — const FVertexInterface& ToVertexInterface = ToNode.GetVertexInterface();
176 Если (!FromVertexInterface.ContainsOutputVertex(FromKey))
178   Возвращает false
181 Если (!ToVertexInterface.ContainsInputVertex(ToKey))
183   Возвращает false
186 Объявляет — const FOutputDataVertex& FromVertex = FromVertexInterface.GetOutputVertex(FromKey);
187 Объявляет — const FInputDataVertex& ToVertex = ToVertexInterface.GetInputVertex(ToKey);
190 Если (!IsCastable(FromVertex.DataTypeName, ToVertex.DataTypeName))
192   Возвращает false
195 Вызывает Edges.Add(FDataEdge{FOutputDataSource(FromNode, FromVertex), FInputDataDestination(ToNode, ToVertex)})
197 Возвращает true
```

<a id="sym-689802"></a>

## Metasound::FGraph::RemoveDataEdge

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 200 · function

```
bool Metasound::FGraph::RemoveDataEdge(const INode & FromNode,const FVertexName & FromVertexKey,const INode & ToNode,const FVertexName & ToVertexKey)
```

AST · строки 200–209

```
202 Объявляет — auto IsTargetDataEdge = [&](const FDataEdge& InEdge) { return (InEdge.To.Node == &ToNode) && (InEdge.To.Vertex.VertexName == ToVertexKey) && (InEdge.From.Node == &FromNode) && (InEdge.From.Vertex.VertexName == FromVertexKey); };
206 Объявляет — int32 NumRemoved = Edges.RemoveAllSwap(IsTargetDataEdge);
208 Возвращает (NumRemoved > 0)
```

<a id="sym-689803"></a>

## Metasound::FGraph::RemoveDataEdge::__anonac03a1ff0102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 203 · function

```
Metasound::FGraph::RemoveDataEdge::__anonac03a1ff0102(const FDataEdge& InEdge)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [&]
204 Возвращает (InEdge.To.Node == &ToNode) && (InEdge.To.Vertex.VertexName == ToVertexKey) && (InEdge.From.Node == &FromNode) && (InEdge.From.Vertex.VertexName == FromVertexKey)
```

<a id="sym-689804"></a>

## Metasound::FGraph::RemoveDataEdgesWithNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 211 · function

```
void Metasound::FGraph::RemoveDataEdgesWithNode(const INode & InNode)
```

AST · строки 211–218

```
213 Объявляет — auto ContainsNode = [&](const FDataEdge& InEdge) { return (InEdge.To.Node == &InNode) || (InEdge.From.Node == &InNode); };
217 Вызывает Edges.RemoveAllSwap(ContainsNode)
```

<a id="sym-689805"></a>

## Metasound::FGraph::RemoveDataEdgesWithNode::__anonac03a1ff0202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 214 · function

```
Metasound::FGraph::RemoveDataEdgesWithNode::__anonac03a1ff0202(const FDataEdge& InEdge)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [&]
215 Возвращает (InEdge.To.Node == &InNode) || (InEdge.From.Node == &InNode)
```

<a id="sym-689806"></a>

## Metasound::FGraph::AddNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 220 · function

```
void Metasound::FGraph::AddNode(const FGuid & InNodeID,TSharedPtr<const INode> InNode)
```

Передаёт управление Nodes.Add с аргументами InNodeID, InNode. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает Nodes.Add(InNodeID, InNode)
```

<a id="sym-689807"></a>

## Metasound::FGraph::AddNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 225 · function

```
void Metasound::FGraph::AddNode(const FGuid & InNodeID,TUniquePtr<INode> InNode)
```

AST · строки 225–228

```
227 Вызывает Nodes.Add(InNodeID, MoveTemp(InNode))
```

<a id="sym-689808"></a>

## Metasound::FGraph::SetNodeDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 230 · function

```
void Metasound::FGraph::SetNodeDefaultInput(const FGuid & InNodeID,const FVertexName & InVertexName,const FLiteral & InLiteral)
```

AST с фрагментами · строки 230–240

```
232 Если (INode* Node = FindMutableNode(InNodeID))
234   Вызывает Node->SetDefaultInput(InVertexName, InLiteral)
236 Иначе
238   Вызывает UE_LOGF(LogMetaSound, Error, "Could not set input vertex literal on vertex %ls. No node with ID %ls found in graph %ls", *InVertexName.ToString(), *InNodeID.ToString(), *GetInstanceName().ToString())
```

<a id="sym-689809"></a>

## Metasound::FGraph::AddInputNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 242 · function

```
void Metasound::FGraph::AddInputNode(FGuid InNodeId,const FVertexName & InVertexName,TSharedPtr<const INode> InNode)
```

AST с фрагментами · строки 242–252

```
244 Если (InNode.IsValid())
246   Вызывает AddInputDataDestination(*InNode, InVertexName)
247   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AddNode(InNodeId, MoveTemp(InNode));
249   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-689810"></a>

## Metasound::FGraph::AddInputNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 254 · function

```
void Metasound::FGraph::AddInputNode(FGuid InNodeId,const FVertexName & InVertexName,TUniquePtr<INode> InNode)
```

AST · строки 254–261

```
256 Если (InNode.IsValid())
258   Вызывает AddInputDataDestination(*InNode, InVertexName)
259   Вызывает AddNode(InNodeId, MoveTemp(InNode))
```

<a id="sym-689811"></a>

## Metasound::FGraph::AddOutputNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 263 · function

```
void Metasound::FGraph::AddOutputNode(FGuid InNodeID,const FVertexName & InVertexName,TSharedPtr<const INode> InNode)
```

AST с фрагментами · строки 263–272

```
265 Если (InNode.IsValid())
267   Вызывает AddOutputDataSource(*InNode, InVertexName)
268   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AddNode(InNodeID, InNode);
270   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-689812"></a>

## Metasound::FGraph::AddOutputNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 274 · function

```
void Metasound::FGraph::AddOutputNode(FGuid InNodeID,const FVertexName & InVertexName,TUniquePtr<INode> InNode)
```

AST · строки 274–281

```
276 Если (InNode.IsValid())
278   Вызывает AddOutputDataSource(*InNode, InVertexName)
279   Вызывает AddNode(InNodeID, MoveTemp(InNode))
```

<a id="sym-689813"></a>

## Metasound::FGraph::FindNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 283 · function

```
const INode * Metasound::FGraph::FindNode(const FGuid & InNodeID) const
```

AST · строки 283–290

```
285 Если (const FDeprecationNodeStorageAdapter* NodeStorage = Nodes.Find(InNodeID))
287   Возвращает NodeStorage->GetConstNode()
289 Возвращает nullptr
```

<a id="sym-689814"></a>

## Metasound::FGraph::FindMutableNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 292 · function

```
INode * Metasound::FGraph::FindMutableNode(const FGuid & InNodeID)
```

AST · строки 292–299

```
294 Если (const FDeprecationNodeStorageAdapter* NodeStorage = Nodes.Find(InNodeID))
296   Возвращает NodeStorage->GetMutableNode()
298 Возвращает nullptr
```

<a id="sym-689815"></a>

## Metasound::FGraph::FindUnconnectedNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 301 · function

```
int32 Metasound::FGraph::FindUnconnectedNodes(TArray<TPair<FGuid,const INode * >> & OutUnconnectedNodes) const
```

AST · строки 301–355

```
303 Объявляет — TArray<const INode*> ConnectedNodes;
305 Объявляет — auto AddNodeIfUnique = [&](const INode* InNode) { // Find index >= InNode int32 Index = Algo::LowerBound(ConnectedNodes, InNode); if (Index < ConnectedNodes.Num()) { if (ConnectedNodes[Index] != InNode) { ConnectedNodes.Insert(InNode, Index); } } else { ConnectedNodes.Add(InNode); } };
324 Перебор — for (const FDataEdge& Edge : Edges)
326   Вызывает AddNodeIfUnique(Edge.From.Node)
327   Вызывает AddNodeIfUnique(Edge.To.Node)
331 Перебор — for (const TPair<FNodeDataVertexKey, FInputDataDestination>& Pair : InputDestinations)
333   Вызывает AddNodeIfUnique(Pair.Value.Node)
335 Перебор — for (const TPair<FNodeDataVertexKey, FOutputDataSource>& Pair : OutputSources)
337   Вызывает AddNodeIfUnique(Pair.Value.Node)
341 Объявляет — auto IsNodeUnconnected = [&](const TPair<FGuid, FDeprecationNodeStorageAdapter>& InGuidAndNode) { const INode* NodePtr = InGuidAndNode.Value.GetConstNode(); return (nullptr != NodePtr) && (INDEX_NONE == Algo::BinarySearch(ConnectedNodes, NodePtr)); };
347 Объявляет — auto RemoveSharedPtr = [&](const TPair<FGuid, FDeprecationNodeStorageAdapter>& InGuidAndNode) -> TPair<FGuid, const INode*> { return TPair<FGuid, const INode*>(InGuidAndNode.Key, InGuidAndNode.Value.GetConstNode()); };
352 Вызывает Algo::TransformIf(Nodes, OutUnconnectedNodes, IsNodeUnconnected, RemoveSharedPtr)
354 Возвращает OutUnconnectedNodes.Num()
```

<a id="sym-689816"></a>

## Metasound::FGraph::FindUnconnectedNodes::__anonac03a1ff0302

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 306 · function

```
Metasound::FGraph::FindUnconnectedNodes::__anonac03a1ff0302(const INode* InNode)
```

Лямбда AST · строки 306–321

```
305 Захват лямбды — [&]
308 Объявляет — int32 Index = Algo::LowerBound(ConnectedNodes, InNode);
310 Если (Index < ConnectedNodes.Num())
312   Если (ConnectedNodes[Index] != InNode)
314     Вызывает ConnectedNodes.Insert(InNode, Index)
317 Иначе
319   Вызывает ConnectedNodes.Add(InNode)
```

<a id="sym-689817"></a>

## Metasound::FGraph::FindUnconnectedNodes::__anonac03a1ff0402

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 342 · function

```
Metasound::FGraph::FindUnconnectedNodes::__anonac03a1ff0402(const TPair<FGuid, FDeprecationNodeStorageAdapter>& InGuidAndNode)
```

Лямбда AST · строки 342–345

```
341 Захват лямбды — [&]
343 Объявляет — const INode* NodePtr = InGuidAndNode.Value.GetConstNode();
344 Возвращает (nullptr != NodePtr) && (INDEX_NONE == Algo::BinarySearch(ConnectedNodes, NodePtr))
```

<a id="sym-689818"></a>

## Metasound::FGraph::FindUnconnectedNodes::__anonac03a1ff0502

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 348 · function

```
TPair<FGuid,const INode * > Metasound::FGraph::FindUnconnectedNodes::__anonac03a1ff0502(const TPair<FGuid, FDeprecationNodeStorageAdapter>& InGuidAndNode)
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — [&]
349 Возвращает TPair<FGuid, const INode*>(InGuidAndNode.Key, InGuidAndNode.Value.GetConstNode())
```

<a id="sym-689819"></a>

## Metasound::FGraph::RemoveNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 357 · function

```
bool Metasound::FGraph::RemoveNode(const FGuid & InNodeID,bool bInRemoveDataEdgesWithNode)
```

AST · строки 357–373

```
359 Если (bInRemoveDataEdgesWithNode)
361   Объявляет — FDeprecationNodeStorageAdapter NodePtr;
362   Если (Nodes.RemoveAndCopyValue(InNodeID, NodePtr))
364     Вызывает RemoveDataEdgesWithNode(*NodePtr.GetConstNode())
365     Возвращает true
367   Возвращает false
369 Иначе
371   Возвращает Nodes.Remove(InNodeID) != 0
```

<a id="sym-689820"></a>

## Metasound::FGraph::GetDataEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 375 · function

```
const TArray<FDataEdge> & Metasound::FGraph::GetDataEdges() const
```

Границы Ctags · строки 375–378

```
377 Возвращает Edges
```

<a id="sym-689821"></a>

## Metasound::FGraph::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 380 · function

```
const FVertexInterface & Metasound::FGraph::GetVertexInterface() const
```

Границы Ctags · строки 380–383

```
382 Возвращает GraphInterface
```

<a id="sym-689822"></a>

## Metasound::FGraph::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 385 · function

```
void Metasound::FGraph::SetDefaultInput(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

AST · строки 385–420

```
389 Если (FInputDataVertex* InputVertex = GraphInterface.GetInputInterface().Find(InVertexName))
392   Вызывает InputVertex->SetDefaultLiteral(InLiteral)
395   Объявляет — const INode* InputNode = nullptr;
396   Перебор — for (auto& Pair : InputDestinations)
398     Если (Pair.Key.Get<1>() == InVertexName)
400       Вызывает Pair.Value.Vertex.SetDefaultLiteral(InLiteral)
401       Записывает в InputNode значение Pair.Key.Get<0>()
402       Выходит из ближайшего цикла или switch — break;
407   Если (InputNode)
412     Если (INode* MutableInputNode = FindMutableNode(InputNode->GetInstanceID()))
414       Вызывает MutableInputNode->SetDefaultInput(InVertexName, InLiteral)
418   Записывает в Metadata.DefaultInterface значение GraphInterface
```

<a id="sym-689823"></a>

## Metasound::FGraph::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 422 · function

```
TSharedPtr<const IOperatorData> Metasound::FGraph::GetOperatorData() const
```

AST · строки 422–425

```
424 Возвращает OperatorData
```

<a id="sym-689824"></a>

## Metasound::FGraph::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 427 · function

```
FOperatorFactorySharedRef Metasound::FGraph::GetDefaultOperatorFactory() const
```

AST · строки 427–430

```
429 Возвращает MakeShared<FGraph::FFactory>()
```

<a id="sym-689825"></a>

## Metasound::FGraph::FFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraph.cpp, строка 432 · function

```
TUniquePtr<IOperator> Metasound::FGraph::FFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

Границы Ctags · строки 432–447

```
434 Объявляет — const FGraph& Graph = static_cast<const FGraph&>(InParams.Node);
436 Объявляет — FBuildGraphOperatorParams BuildParams = FBuildGraphOperatorParams::FromBuildOperatorParams(Graph, InParams);
438 Если (nullptr != InParams.Builder)
441   Возвращает InParams.Builder->BuildGraphOperator(BuildParams, OutResults)
443 Иначе
445   Возвращает FOperatorBuilder(FOperatorBuilderSettings::GetDefaultSettings()).BuildGraphOperator(BuildParams, OutResults)
```

<a id="sym-689826"></a>

## Metasound::FDirectedGraphAlgoAdapter::TLazyObject::operator *

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 33 · function

```
T & Metasound::FDirectedGraphAlgoAdapter::TLazyObject::operator *()
```

Границы Ctags · строки 33–33

```
33 Возвращает Object
```

<a id="sym-689827"></a>

## Metasound::FDirectedGraphAlgoAdapter::TLazyObject::operator *

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 34 · function

```
const T & Metasound::FDirectedGraphAlgoAdapter::TLazyObject::operator *() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Object
```

<a id="sym-689828"></a>

## Metasound::FDirectedGraphAlgoAdapter::TLazyObject::operator ->

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 36 · function

```
T * Metasound::FDirectedGraphAlgoAdapter::TLazyObject::operator ->()
```

Применяет унарный оператор & к Object и возвращает результат.

AST · строки 36–36

```
36 Возвращает &Object
```

<a id="sym-689829"></a>

## Metasound::FDirectedGraphAlgoAdapter::TLazyObject::operator ->

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 37 · function

```
const T * Metasound::FDirectedGraphAlgoAdapter::TLazyObject::operator ->() const
```

Применяет унарный оператор & к Object и возвращает результат.

AST · строки 37–37

```
37 Возвращает &Object
```

<a id="sym-689830"></a>

## Metasound::FDirectedGraphAlgoAdapter::FDirectedGraphAlgoAdapter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 44 · function

```
Metasound::FDirectedGraphAlgoAdapter::FDirectedGraphAlgoAdapter(const IGraph & InGraph)
```

AST · строки 44–108

```
47 Перебор — for (const FDataEdge& Edge : InGraph.GetDataEdges())
49   Если (nullptr != Edge.From.Node)
51     Вызывает MetasoundNodeSet.Add(Edge.From.Node)
54   Если (nullptr != Edge.To.Node)
56     Вызывает MetasoundNodeSet.Add(Edge.To.Node)
61 Перебор — for (const FInputDataDestinationCollection::ElementType& Dest : InGraph.GetInputDataDestinations())
63   Вызывает MetasoundNodeSet.Add(Dest.Value.Node)
67 Перебор — for (const FOutputDataSourceCollection::ElementType& Source : InGraph.GetOutputDataSources())
69   Вызывает MetasoundNodeSet.Add(Source.Value.Node)
74 Записывает в MetasoundUniqueNodes значение MetasoundNodeSet.Array()
76 Цикл — for (int32 i = 0; i < MetasoundUniqueNodes.Num(); i++)
78   Вызывает MetasoundNodeToInt.Add(MetasoundUniqueNodes[i], i)
81 Перебор — for (const FDataEdge& Edge : InGraph.GetDataEdges())
83   Если ((nullptr == Edge.From.Node) || (nullptr == Edge.To.Node))
86     Переходит к следующей итерации — continue;
89   Объявляет — int32 FromVertex = MetasoundNodeToInt[Edge.From.Node];
90   Объявляет — int32 ToVertex = MetasoundNodeToInt[Edge.To.Node];
92   Вызывает EdgeSet.Add(FDirectedEdge(FromVertex, ToVertex))
94   Вызывает MetasoundNodePairEdges.Emplace(FNodePair(Edge.From.Node, Edge.To.Node), Edge)
98 Перебор — for (const FInputDataDestinationCollection::ElementType& Dest : InGraph.GetInputDataDestinations())
100   Вызывает InputVertices.AddUnique(MetasoundNodeToInt[Dest.Value.Node])
104 Перебор — for (const FOutputDataSourceCollection::ElementType& Source : InGraph.GetOutputDataSources())
106   Вызывает OutputVertices.AddUnique(MetasoundNodeToInt[Source.Value.Node])
```

<a id="sym-689831"></a>

## Metasound::FDirectedGraphAlgoAdapter::GetUniqueVertices

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 111 · function

```
const TArray<int32> & Metasound::FDirectedGraphAlgoAdapter::GetUniqueVertices() const
```

Границы Ctags · строки 111–126

```
113 Если (!Lazy.UniqueVertices.bIsInitialized)
115   Вызывает Lazy.UniqueVertices->Reserve(MetasoundUniqueNodes.Num())
117   Цикл — for (int32 i = 0; i < MetasoundUniqueNodes.Num(); i++)
119     Вызывает Lazy.UniqueVertices->Add(i)
122   Записывает в Lazy.UniqueVertices.bIsInitialized значение true
125 Возвращает *Lazy.UniqueVertices
```

<a id="sym-689832"></a>

## Metasound::FDirectedGraphAlgoAdapter::GetUniqueInputVertices

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 129 · function

```
const TArray<int32> & Metasound::FDirectedGraphAlgoAdapter::GetUniqueInputVertices() const
```

Границы Ctags · строки 129–132

```
131 Возвращает InputVertices
```

<a id="sym-689833"></a>

## Metasound::FDirectedGraphAlgoAdapter::GetUniqueOutputVertices

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 135 · function

```
const TArray<int32> & Metasound::FDirectedGraphAlgoAdapter::GetUniqueOutputVertices() const
```

Границы Ctags · строки 135–138

```
137 Возвращает OutputVertices
```

<a id="sym-689834"></a>

## Metasound::FDirectedGraphAlgoAdapter::GetVertex

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 141 · function

```
int32 Metasound::FDirectedGraphAlgoAdapter::GetVertex(const INode * InNode) const
```

Возвращает результат индексирования MetasoundNodeToInt значением InNode. Проверка допустимости индекса внутри оператора [] зависит от типа MetasoundNodeToInt.

AST · строки 141–144

```
143 Возвращает MetasoundNodeToInt[InNode]
```

<a id="sym-689835"></a>

## Metasound::FDirectedGraphAlgoAdapter::GetUniqueEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 147 · function

```
const TArray<FDirectedEdge> & Metasound::FDirectedGraphAlgoAdapter::GetUniqueEdges() const
```

Границы Ctags · строки 147–156

```
149 Если (!Lazy.UniqueEdges.bIsInitialized)
151   Записывает в *Lazy.UniqueEdges значение EdgeSet.Array()
152   Записывает в Lazy.UniqueEdges.bIsInitialized значение true
155 Возвращает *Lazy.UniqueEdges
```

<a id="sym-689836"></a>

## Metasound::FDirectedGraphAlgoAdapter::GetEdgeSet

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 159 · function

```
const TSet<FDirectedEdge> & Metasound::FDirectedGraphAlgoAdapter::GetEdgeSet() const
```

Границы Ctags · строки 159–162

```
161 Возвращает EdgeSet
```

<a id="sym-689837"></a>

## Metasound::FDirectedGraphAlgoAdapter::GetNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 165 · function

```
const INode * Metasound::FDirectedGraphAlgoAdapter::GetNode(int32 InVertex) const
```

Возвращает результат индексирования MetasoundUniqueNodes значением InVertex. Проверка допустимости индекса внутри оператора [] зависит от типа MetasoundUniqueNodes.

AST · строки 165–168

```
167 Возвращает MetasoundUniqueNodes[InVertex]
```

<a id="sym-689838"></a>

## Metasound::FDirectedGraphAlgoAdapter::GetNodeSet

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 171 · function

```
void Metasound::FDirectedGraphAlgoAdapter::GetNodeSet(const TSet<int32> & InVertexSet,TSet<const INode * > & OutNodeSet) const
```

AST · строки 171–177

```
173 Перебор — for (int32 Vertex : InVertexSet)
175   Вызывает OutNodeSet.Add(MetasoundUniqueNodes[Vertex])
```

<a id="sym-689839"></a>

## Metasound::FDirectedGraphAlgoAdapter::GetDataEdges

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 180 · function

```
void Metasound::FDirectedGraphAlgoAdapter::GetDataEdges(const FDirectedEdge & InEdge,TArray<FDataEdge> & OutMetasoundDataEdges) const
```

AST · строки 180–186

```
182 Объявляет — const INode* FromNode = MetasoundUniqueNodes[InEdge.Get<0>()];
183 Объявляет — const INode* ToNode = MetasoundUniqueNodes[InEdge.Get<1>()];
185 Вызывает MetasoundNodePairEdges.MultiFind(FNodePair(FromNode, ToNode), OutMetasoundDataEdges)
```

<a id="sym-689840"></a>

## Metasound::FDirectedGraphAlgoAdapter::GetTree

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 189 · function

```
const UE::MathCore::Graph::FDirectedTree & Metasound::FDirectedGraphAlgoAdapter::GetTree() const
```

Границы Ctags · строки 189–198

```
191 Если (!Lazy.Tree.bIsInitialized)
193   Вызывает UE::MathCore::Graph::BuildDirectedTree(GetUniqueEdges(), *Lazy.Tree)
194   Записывает в Lazy.Tree.bIsInitialized значение true
197 Возвращает *Lazy.Tree
```

<a id="sym-689841"></a>

## Metasound::FDirectedGraphAlgoAdapter::GetTransposeTree

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 201 · function

```
const UE::MathCore::Graph::FDirectedTree & Metasound::FDirectedGraphAlgoAdapter::GetTransposeTree() const
```

Границы Ctags · строки 201–210

```
203 Если (!Lazy.TransposeTree.bIsInitialized)
205   Вызывает UE::MathCore::Graph::BuildTransposeDirectedTree(GetUniqueEdges(), *Lazy.TransposeTree)
206   Записывает в Lazy.TransposeTree.bIsInitialized значение true
209 Возвращает *Lazy.TransposeTree
```

<a id="sym-689842"></a>

## Metasound::FDirectedGraphAlgo::CreateDirectedGraphAlgoAdapter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 239 · function

```
TPimplPtr<FDirectedGraphAlgoAdapter> Metasound::FDirectedGraphAlgo::CreateDirectedGraphAlgoAdapter(const IGraph & InGraph)
```

Возвращает результат DirectedGraphAlgo::CreateDirectedGraphAlgoAdapter с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает DirectedGraphAlgo::CreateDirectedGraphAlgoAdapter(InGraph)
```

<a id="sym-689843"></a>

## Metasound::FDirectedGraphAlgo::DepthFirstTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 244 · function

```
bool Metasound::FDirectedGraphAlgo::DepthFirstTopologicalSort(const IGraph & InGraph,TArray<const INode * > & OutNodeOrder)
```

Возвращает результат DirectedGraphAlgo::DepthFirstTopologicalSort с аргументами InGraph, OutNodeOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает DirectedGraphAlgo::DepthFirstTopologicalSort(InGraph, OutNodeOrder)
```

<a id="sym-689844"></a>

## Metasound::FDirectedGraphAlgo::DepthFirstTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 249 · function

```
bool Metasound::FDirectedGraphAlgo::DepthFirstTopologicalSort(const FDirectedGraphAlgoAdapter & InAdapter,TArray<const INode * > & OutNodeOrder)
```

Возвращает результат DirectedGraphAlgo::DepthFirstTopologicalSort с аргументами InAdapter, OutNodeOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает DirectedGraphAlgo::DepthFirstTopologicalSort(InAdapter, OutNodeOrder)
```

<a id="sym-689845"></a>

## Metasound::FDirectedGraphAlgo::KahnTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 254 · function

```
bool Metasound::FDirectedGraphAlgo::KahnTopologicalSort(const IGraph & InGraph,TArray<const INode * > & OutNodeOrder)
```

Возвращает результат DirectedGraphAlgo::KahnTopologicalSort с аргументами InGraph, OutNodeOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает DirectedGraphAlgo::KahnTopologicalSort(InGraph, OutNodeOrder)
```

<a id="sym-689846"></a>

## Metasound::FDirectedGraphAlgo::KahnTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 259 · function

```
bool Metasound::FDirectedGraphAlgo::KahnTopologicalSort(const FDirectedGraphAlgoAdapter & InAdapter,TArray<const INode * > & OutNodeOrder)
```

Возвращает результат DirectedGraphAlgo::KahnTopologicalSort с аргументами InAdapter, OutNodeOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает DirectedGraphAlgo::KahnTopologicalSort(InAdapter, OutNodeOrder)
```

<a id="sym-689847"></a>

## Metasound::FDirectedGraphAlgo::TarjanStronglyConnectedComponents

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 264 · function

```
bool Metasound::FDirectedGraphAlgo::TarjanStronglyConnectedComponents(const IGraph & InGraph,TArray<DirectedGraphAlgo::FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex)
```

Возвращает результат DirectedGraphAlgo::TarjanStronglyConnectedComponents с аргументами InGraph, OutComponents, bExcludeSingleVertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает DirectedGraphAlgo::TarjanStronglyConnectedComponents(InGraph, OutComponents, bExcludeSingleVertex)
```

<a id="sym-689848"></a>

## Metasound::FDirectedGraphAlgo::TarjanStronglyConnectedComponents

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 269 · function

```
bool Metasound::FDirectedGraphAlgo::TarjanStronglyConnectedComponents(const FDirectedGraphAlgoAdapter & InAdapter,TArray<DirectedGraphAlgo::FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex)
```

Возвращает результат DirectedGraphAlgo::TarjanStronglyConnectedComponents с аргументами InAdapter, OutComponents, bExcludeSingleVertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает DirectedGraphAlgo::TarjanStronglyConnectedComponents(InAdapter, OutComponents, bExcludeSingleVertex)
```

<a id="sym-689849"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodesFromInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 275 · function

```
void Metasound::FDirectedGraphAlgo::FindReachableNodesFromInput(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

Передаёт управление DirectedGraphAlgo::FindReachableNodesFromInput с аргументами InGraph, OutNodes. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает DirectedGraphAlgo::FindReachableNodesFromInput(InGraph, OutNodes)
```

<a id="sym-689850"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodesFromInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 280 · function

```
void Metasound::FDirectedGraphAlgo::FindReachableNodesFromInput(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

Передаёт управление DirectedGraphAlgo::FindReachableNodesFromInput с аргументами InAdapter, OutNodes. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает DirectedGraphAlgo::FindReachableNodesFromInput(InAdapter, OutNodes)
```

<a id="sym-689851"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodesFromOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 285 · function

```
void Metasound::FDirectedGraphAlgo::FindReachableNodesFromOutput(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

Передаёт управление DirectedGraphAlgo::FindReachableNodesFromOutput с аргументами InGraph, OutNodes. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает DirectedGraphAlgo::FindReachableNodesFromOutput(InGraph, OutNodes)
```

<a id="sym-689852"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodesFromOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 290 · function

```
void Metasound::FDirectedGraphAlgo::FindReachableNodesFromOutput(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

Передаёт управление DirectedGraphAlgo::FindReachableNodesFromOutput с аргументами InAdapter, OutNodes. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает DirectedGraphAlgo::FindReachableNodesFromOutput(InAdapter, OutNodes)
```

<a id="sym-689853"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 295 · function

```
void Metasound::FDirectedGraphAlgo::FindReachableNodes(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

Передаёт управление DirectedGraphAlgo::FindReachableNodes с аргументами InGraph, OutNodes. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает DirectedGraphAlgo::FindReachableNodes(InGraph, OutNodes)
```

<a id="sym-689854"></a>

## Metasound::FDirectedGraphAlgo::FindReachableNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 300 · function

```
void Metasound::FDirectedGraphAlgo::FindReachableNodes(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

Передаёт управление DirectedGraphAlgo::FindReachableNodes с аргументами InAdapter, OutNodes. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает DirectedGraphAlgo::FindReachableNodes(InAdapter, OutNodes)
```

<a id="sym-689855"></a>

## Metasound::DirectedGraphAlgo::CreateDirectedGraphAlgoAdapter

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 307 · function

```
TPimplPtr<FDirectedGraphAlgoAdapter> Metasound::DirectedGraphAlgo::CreateDirectedGraphAlgoAdapter(const IGraph & InGraph)
```

AST · строки 307–310

```
309 Возвращает MakePimpl<FDirectedGraphAlgoAdapter>(InGraph)
```

<a id="sym-689856"></a>

## Metasound::DirectedGraphAlgo::DepthFirstTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 312 · function

```
bool Metasound::DirectedGraphAlgo::DepthFirstTopologicalSort(const IGraph & InGraph,TArray<const INode * > & OutNodeOrder)
```

AST · строки 312–315

```
314 Возвращает DepthFirstTopologicalSort(FDirectedGraphAlgoAdapter(InGraph), OutNodeOrder)
```

<a id="sym-689857"></a>

## Metasound::DirectedGraphAlgo::DepthFirstTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 317 · function

```
bool Metasound::DirectedGraphAlgo::DepthFirstTopologicalSort(const FDirectedGraphAlgoAdapter & InAdapter,TArray<const INode * > & OutNodeOrder)
```

AST · строки 317–340

```
319 Объявляет — using namespace Audio;
321 Объявляет — TArray<int32> VertexOrder;
324 Объявляет — bool bResult = UE::MathCore::Graph::DepthFirstTopologicalSort(InAdapter.GetUniqueVertices(), InAdapter.GetUniqueEdges(), VertexOrder);
326 Если (!bResult)
328   Возвращает false
332 Вызывает OutNodeOrder.Reserve(OutNodeOrder.Num() + VertexOrder.Num())
334 Перебор — for (int32 Vertex : VertexOrder)
336   Вызывает OutNodeOrder.Add(InAdapter.GetNode(Vertex))
339 Возвращает bResult
```

<a id="sym-689858"></a>

## Metasound::DirectedGraphAlgo::KahnTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 342 · function

```
bool Metasound::DirectedGraphAlgo::KahnTopologicalSort(const IGraph & InGraph,TArray<const INode * > & OutNodeOrder)
```

AST · строки 342–345

```
344 Возвращает KahnTopologicalSort(FDirectedGraphAlgoAdapter(InGraph), OutNodeOrder)
```

<a id="sym-689859"></a>

## Metasound::DirectedGraphAlgo::KahnTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 347 · function

```
bool Metasound::DirectedGraphAlgo::KahnTopologicalSort(const FDirectedGraphAlgoAdapter & InAdapter,TArray<const INode * > & OutNodeOrder)
```

AST · строки 347–370

```
349 Объявляет — using namespace Audio;
351 Объявляет — TArray<int32> VertexOrder;
354 Объявляет — bool bResult = UE::MathCore::Graph::KahnTopologicalSort(InAdapter.GetUniqueVertices(), InAdapter.GetUniqueEdges(), VertexOrder);
356 Если (!bResult)
358   Возвращает false
362 Вызывает OutNodeOrder.Reserve(OutNodeOrder.Num() + VertexOrder.Num())
364 Перебор — for (int32 Vertex : VertexOrder)
366   Вызывает OutNodeOrder.Add(InAdapter.GetNode(Vertex))
369 Возвращает bResult
```

<a id="sym-689860"></a>

## Metasound::DirectedGraphAlgo::TarjanStronglyConnectedComponents

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 372 · function

```
bool Metasound::DirectedGraphAlgo::TarjanStronglyConnectedComponents(const IGraph & InGraph,TArray<FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex)
```

AST · строки 372–375

```
374 Возвращает TarjanStronglyConnectedComponents(FDirectedGraphAlgoAdapter(InGraph), OutComponents, bExcludeSingleVertex)
```

<a id="sym-689861"></a>

## Metasound::DirectedGraphAlgo::TarjanStronglyConnectedComponents

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 377 · function

```
bool Metasound::DirectedGraphAlgo::TarjanStronglyConnectedComponents(const FDirectedGraphAlgoAdapter & InAdapter,TArray<FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex)
```

AST · строки 377–410

```
379 Объявляет — TArray<UE::MathCore::Graph::FStronglyConnectedComponent> StronglyConnectedComponents;
382 Если (UE::MathCore::Graph::TarjanStronglyConnectedComponents(InAdapter.GetEdgeSet(), StronglyConnectedComponents, bExcludeSingleVertex))
386   Перебор — for (const UE::MathCore::Graph::FStronglyConnectedComponent& Component : StronglyConnectedComponents)
388     Объявляет — FStronglyConnectedComponent& MetasoundGraphComponent = OutComponents.AddDefaulted_GetRef();
390     Перебор — for (int32 Vertex : Component.Vertices)
392       Вызывает MetasoundGraphComponent.Nodes.Add(InAdapter.GetNode(Vertex))
395     Перебор — for (const UE::MathCore::Graph::FDirectedEdge& Edge : Component.Edges)
397       Объявляет — TArray<FDataEdge> MetasoundComponentEdges;
399       Вызывает InAdapter.GetDataEdges(Edge, MetasoundComponentEdges)
401       Вызывает MetasoundGraphComponent.Edges.Append(MetasoundComponentEdges)
405   Возвращает true
409 Возвращает false
```

<a id="sym-689862"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodesFromInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 413 · function

```
void Metasound::DirectedGraphAlgo::FindReachableNodesFromInput(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

AST · строки 413–416

```
415 Вызывает FindReachableNodesFromInput(FDirectedGraphAlgoAdapter(InGraph), OutNodes)
```

<a id="sym-689863"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodesFromInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 418 · function

```
void Metasound::DirectedGraphAlgo::FindReachableNodesFromInput(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

AST · строки 418–435

```
420 Объявляет — TSet<int32> VisitedVertices;
422 Перебор — for (int32 Vertex : InAdapter.GetUniqueInputVertices())
424   Вызывает UE::MathCore::Graph::DepthFirstNodeTraversal(Vertex, InAdapter.GetTree(), [&](int32 InVertexBeingVisited) -> bool { bool bIsAlreadyInSet = false; VisitedVertices.Add(InVertexBeingVisited, &bIsAlreadyInSet); return !bIsAlreadyInSet; } )
434 Вызывает InAdapter.GetNodeSet(VisitedVertices, OutNodes)
```

<a id="sym-689864"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodesFromInput::__anon91abe0420102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 425 · function

```
bool Metasound::DirectedGraphAlgo::FindReachableNodesFromInput::__anon91abe0420102(int32 InVertexBeingVisited)
```

Лямбда AST · строки 425–430

```
424 Захват лямбды — [&]
426 Объявляет — bool bIsAlreadyInSet = false;
427 Вызывает VisitedVertices.Add(InVertexBeingVisited, &bIsAlreadyInSet)
429 Возвращает !bIsAlreadyInSet
```

<a id="sym-689865"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodesFromOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 437 · function

```
void Metasound::DirectedGraphAlgo::FindReachableNodesFromOutput(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

AST · строки 437–440

```
439 Вызывает FindReachableNodesFromOutput(FDirectedGraphAlgoAdapter(InGraph), OutNodes)
```

<a id="sym-689866"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodesFromOutput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 442 · function

```
void Metasound::DirectedGraphAlgo::FindReachableNodesFromOutput(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

AST · строки 442–459

```
444 Объявляет — TSet<int32> VisitedVertices;
446 Перебор — for (int32 Vertex : InAdapter.GetUniqueOutputVertices())
448   Вызывает UE::MathCore::Graph::DepthFirstNodeTraversal(Vertex, InAdapter.GetTransposeTree(), [&](int32 InVertexBeingVisited) -> bool { bool bIsAlreadyInSet = false; VisitedVertices.Add(InVertexBeingVisited, &bIsAlreadyInSet); return !bIsAlreadyInSet; } )
458 Вызывает InAdapter.GetNodeSet(VisitedVertices, OutNodes)
```

<a id="sym-689867"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodesFromOutput::__anon91abe0420202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 449 · function

```
bool Metasound::DirectedGraphAlgo::FindReachableNodesFromOutput::__anon91abe0420202(int32 InVertexBeingVisited)
```

Лямбда AST · строки 449–454

```
448 Захват лямбды — [&]
450 Объявляет — bool bIsAlreadyInSet = false;
451 Вызывает VisitedVertices.Add(InVertexBeingVisited, &bIsAlreadyInSet)
453 Возвращает !bIsAlreadyInSet
```

<a id="sym-689868"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 461 · function

```
void Metasound::DirectedGraphAlgo::FindReachableNodes(const IGraph & InGraph,TSet<const INode * > & OutNodes)
```

AST · строки 461–464

```
463 Вызывает FindReachableNodes(FDirectedGraphAlgoAdapter(InGraph), OutNodes)
```

<a id="sym-689869"></a>

## Metasound::DirectedGraphAlgo::FindReachableNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 466 · function

```
void Metasound::DirectedGraphAlgo::FindReachableNodes(const FDirectedGraphAlgoAdapter & InAdapter,TSet<const INode * > & OutNodes)
```

AST · строки 466–475

```
468 Объявляет — TSet<const INode*> NodesFromInput;
469 Вызывает FindReachableNodesFromInput(InAdapter, NodesFromInput)
471 Объявляет — TSet<const INode*> NodesFromOutput;
472 Вызывает FindReachableNodesFromOutput(InAdapter, NodesFromOutput)
474 Записывает в OutNodes значение NodesFromInput.Union(NodesFromOutput)
```

<a id="sym-689870"></a>

## Metasound::DirectedGraphAlgo::GetOperatorID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 477 · function

```
FOperatorID Metasound::DirectedGraphAlgo::GetOperatorID(const INode & InNode)
```

Возвращает результат GetOperatorID с аргументами &InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает GetOperatorID(&InNode)
```

<a id="sym-689871"></a>

## Metasound::DirectedGraphAlgo::GetOperatorID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 482 · function

```
FOperatorID Metasound::DirectedGraphAlgo::GetOperatorID(const INode * InNode)
```

AST · строки 482–485

```
484 Возвращает reinterpret_cast<FOperatorID>(InNode)
```

<a id="sym-689872"></a>

## Metasound::DirectedGraphAlgo::FGraphOperatorData::FGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgo.cpp, строка 487 · function

```
Metasound::DirectedGraphAlgo::FGraphOperatorData::FGraphOperatorData(const FOperatorSettings & InOperatorSettings)
```

AST · строки 487–490

```
488 Инициализирует — : OperatorSettings(InOperatorSettings)
489 Пустое тело функции.
```

<a id="sym-689873"></a>

## Metasound::DirectedGraphAlgo::GetOperatorID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgoPrivate.h, строка 22 · prototype

```
FOperatorID Metasound::DirectedGraphAlgo::GetOperatorID(const INode & InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689870)

Комментарий исходника

```
Retrieve an operator ID from a node.
```

<a id="sym-689874"></a>

## Metasound::DirectedGraphAlgo::GetOperatorID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgoPrivate.h, строка 23 · prototype

```
FOperatorID Metasound::DirectedGraphAlgo::GetOperatorID(const INode * InNode)
```

[Разбор связанной реализации](symbols-0690.md#sym-689871)

<a id="sym-689875"></a>

## Metasound::DirectedGraphAlgo::FGraphOperatorData::FGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphAlgoPrivate.h, строка 52 · prototype

```
Metasound::DirectedGraphAlgo::FGraphOperatorData::FGraphOperatorData(const FOperatorSettings & InOperatorSettings)
```

[Разбор связанной реализации](symbols-0690.md#sym-689872)

<a id="sym-689876"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphCoreModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaSound)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-689877"></a>

## Metasound::FMetasoundGraphCoreModule::StartupModule

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphCoreModule.cpp, строка 18 · function

```
void Metasound::FMetasoundGraphCoreModule::StartupModule()
```

Передаёт управление Profiling::Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Profiling::Init()
```

<a id="sym-689878"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphCoreModule.cpp, строка 25 · prototype

```
IMPLEMENT_MODULE(Metasound::FMetasoundGraphCoreModule,MetasoundGraphCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-689879"></a>

## Metasound::GraphLinterPrivate::IsInputDestinationValid

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphLinter.cpp, строка 20 · function

```
bool Metasound::GraphLinterPrivate::IsInputDestinationValid(const FInputDataDestination & InDest)
```

AST · строки 20–32

```
22 Если (InDest.Node)
24   Объявляет — const FInputVertexInterface& Interface = InDest.Node->GetVertexInterface().GetInputInterface();
25   Если (const FInputDataVertex* Vertex = Interface.Find(InDest.Vertex.VertexName))
27     Возвращает *Vertex == InDest.Vertex
31 Возвращает false
```

<a id="sym-689880"></a>

## Metasound::GraphLinterPrivate::IsOutputSourceValid

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphLinter.cpp, строка 35 · function

```
bool Metasound::GraphLinterPrivate::IsOutputSourceValid(const FOutputDataSource & InSource)
```

AST · строки 35–47

```
37 Если (InSource.Node)
39   Объявляет — const FOutputVertexInterface& Interface = InSource.Node->GetVertexInterface().GetOutputInterface();
40   Если (const FOutputDataVertex* Vertex = Interface.Find(InSource.Vertex.VertexName))
42     Возвращает *Vertex == InSource.Vertex
46 Возвращает false
```

<a id="sym-689881"></a>

## Metasound::GraphLinterPrivate::GetEdgePointer

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphLinter.cpp, строка 49 · function

```
const FDataEdge * Metasound::GraphLinterPrivate::GetEdgePointer(const FDataEdge & InEdge)
```

Применяет унарный оператор & к InEdge и возвращает результат.

AST · строки 49–52

```
51 Возвращает &InEdge
```

<a id="sym-689882"></a>

## Metasound::GraphLinterPrivate::CompareEdgeDestination

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphLinter.cpp, строка 55 · function

```
bool Metasound::GraphLinterPrivate::CompareEdgeDestination(const FDataEdge & InLHS,const FDataEdge & InRHS)
```

Результат определяет оператор < для левого операнда InLHS.To и правого операнда InRHS.To.

AST · строки 55–58

```
57 Возвращает InLHS.To < InRHS.To
```

<a id="sym-689883"></a>

## Metasound::FGraphLinter::ValidateEdgeDataTypesMatch

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphLinter.cpp, строка 61 · function

```
bool Metasound::FGraphLinter::ValidateEdgeDataTypesMatch(const IGraph & InGraph,TArray<FBuildErrorPtr> & OutErrors)
```

AST · строки 61–78

```
63 Объявляет — using namespace GraphLinterPrivate;
65 Объявляет — bool bIsValid = true;
67 Перебор — for (const FDataEdge& Edge : InGraph.GetDataEdges())
69   Если (!IsCastable(Edge.From.Vertex.DataTypeName, Edge.To.Vertex.DataTypeName))
71     Вызывает AddBuildError<FInvalidConnectionDataTypeError>(OutErrors, Edge)
73     Записывает в bIsValid значение false
77 Возвращает bIsValid
```

<a id="sym-689884"></a>

## Metasound::FGraphLinter::ValidateVerticesExist

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphLinter.cpp, строка 80 · function

```
bool Metasound::FGraphLinter::ValidateVerticesExist(const IGraph & InGraph,TArray<FBuildErrorPtr> & OutErrors)
```

AST · строки 80–134

```
82 Объявляет — using namespace GraphLinterPrivate;
84 Объявляет — bool bAllVerticesAreValid = true;
86 Перебор — for (const FDataEdge& Edge : InGraph.GetDataEdges())
88   Если (nullptr == Edge.From.Node)
90     Записывает в bAllVerticesAreValid значение false
91     Вызывает AddBuildError<FDanglingVertexError>(OutErrors, Edge.From)
94   Если (!IsOutputSourceValid(Edge.From))
96     Записывает в bAllVerticesAreValid значение false
97     Вызывает AddBuildError<FMissingVertexError>(OutErrors, Edge.From)
100   Если (nullptr == Edge.To.Node)
102     Записывает в bAllVerticesAreValid значение false
103     Вызывает AddBuildError<FDanglingVertexError>(OutErrors, Edge.To)
106   Если (!IsInputDestinationValid(Edge.To))
108     Записывает в bAllVerticesAreValid значение false
109     Вызывает AddBuildError<FMissingVertexError>(OutErrors, Edge.To)
113 Перебор — for (auto Element : InGraph.GetInputDataDestinations())
115   Объявляет — const FInputDataDestination& Dest = Element.Value;
116   Если (!IsInputDestinationValid(Dest))
118     Записывает в bAllVerticesAreValid значение false
119     Вызывает AddBuildError<FMissingVertexError>(OutErrors, Dest)
123 Перебор — for (auto Element : InGraph.GetOutputDataSources())
125   Объявляет — const FOutputDataSource& Source = Element.Value;
126   Если (!IsOutputSourceValid(Source))
128     Записывает в bAllVerticesAreValid значение false
129     Вызывает AddBuildError<FMissingVertexError>(OutErrors, Source)
133 Возвращает bAllVerticesAreValid
```

<a id="sym-689885"></a>

## Metasound::FGraphLinter::ValidateNoDuplicateInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphLinter.cpp, строка 136 · function

```
bool Metasound::FGraphLinter::ValidateNoDuplicateInputs(const IGraph & InGraph,TArray<FBuildErrorPtr> & OutErrors)
```

AST · строки 136–198

```
138 Объявляет — using namespace GraphLinterPrivate;
140 Объявляет — bool bIsValid = true;
142 Объявляет — TArray<const FDataEdge*> Edges;
144 Вызывает Algo::Transform(InGraph.GetDataEdges(), Edges, GetEdgePointer)
146 Вызывает Edges.Sort(CompareEdgeDestination)
148 Если (Edges.Num() < 1)
150   Возвращает bIsValid
154 Объявляет — int32 GroupStartIndex = 0;
155 Объявляет — int32 GroupEndIndex = 0;
156 Объявляет — const FInputDataDestination* CurrentDestination = &Edges[GroupStartIndex]->To;
158 Объявляет — auto AddErrorsIfGroupHasDuplicates = [&]() { if (GroupEndIndex > GroupStartIndex) { // This condition is hit when more than one edge refers to the // same destination. bIsValid = false; // Collected edges with same destination. TArray<FDataEdge> Duplicates; for (int32 j = GroupStartIndex; j <= GroupEndIndex; j++) { Duplicates.Add(*Edges[j]); } // Add error. AddBuildError<FDuplicateInputError>(OutErrors, Duplicates); } };
178 Цикл — for (int32 i = 1; i < Edges.Num(); i++)
180   Объявляет — const FInputDataDestination* Destination = &Edges[i]->To;
182   Если (*Destination == *CurrentDestination)
184     Записывает в GroupEndIndex значение i
186   Иначе
188     Вызывает AddErrorsIfGroupHasDuplicates()
190     Записывает в GroupStartIndex значение GroupEndIndex = i
191     Записывает в CurrentDestination значение Destination
195 Вызывает AddErrorsIfGroupHasDuplicates()
197 Возвращает bIsValid
```

<a id="sym-689886"></a>

## Metasound::FGraphLinter::ValidateNoDuplicateInputs::__anonf30ab4cd0102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphLinter.cpp, строка 159 · function

```
Metasound::FGraphLinter::ValidateNoDuplicateInputs::__anonf30ab4cd0102()
```

Лямбда AST · строки 159–176

```
158 Захват лямбды — [&]
160 Если (GroupEndIndex > GroupStartIndex)
164   Записывает в bIsValid значение false
167   Объявляет — TArray<FDataEdge> Duplicates;
168   Цикл — for (int32 j = GroupStartIndex; j <= GroupEndIndex; j++)
170     Вызывает Duplicates.Add(*Edges[j])
174   Вызывает AddBuildError<FDuplicateInputError>(OutErrors, Duplicates)
```

<a id="sym-689887"></a>

## Metasound::FGraphLinter::ValidateNoCyclesInGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphLinter.cpp, строка 200 · function

```
bool Metasound::FGraphLinter::ValidateNoCyclesInGraph(const IGraph & InGraph,TArray<FBuildErrorPtr> & OutErrors)
```

AST · строки 200–207

```
202 Объявляет — TPimplPtr<FDirectedGraphAlgoAdapter> Adapter = DirectedGraphAlgo::CreateDirectedGraphAlgoAdapter(InGraph);
204 Вызывает check(Adapter.IsValid())
206 Возвращает ValidateNoCyclesInGraph(*Adapter, OutErrors)
```

<a id="sym-689888"></a>

## Metasound::FGraphLinter::ValidateNoCyclesInGraph

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphLinter.cpp, строка 209 · function

```
bool Metasound::FGraphLinter::ValidateNoCyclesInGraph(const FDirectedGraphAlgoAdapter & InAdapter,TArray<FBuildErrorPtr> & OutErrors)
```

AST · строки 209–233

```
211 Объявляет — using namespace GraphLinterPrivate;
213 Объявляет — bool bIsValid = true;
215 Объявляет — TArray<DirectedGraphAlgo::FStronglyConnectedComponent> Cycles;
220 Объявляет — bool bExcludeSingleVertex = true;
222 Если (DirectedGraphAlgo::TarjanStronglyConnectedComponents(InAdapter, Cycles, bExcludeSingleVertex))
224   Записывает в bIsValid значение false
226   Перебор — for (const DirectedGraphAlgo::FStronglyConnectedComponent& Cycle : Cycles)
228     Вызывает AddBuildError<FGraphCycleError>(OutErrors, Cycle.Nodes, Cycle.Edges)
232 Возвращает bIsValid
```

<a id="sym-689889"></a>

## Metasound::MetasoundGraphPrivate::IsSupportedVertexData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 27 · function

```
bool Metasound::MetasoundGraphPrivate::IsSupportedVertexData(const InterfaceDataType & InCurrentData,const InterfaceDataType & InNewData)
```

AST · строки 27–79

```
29 Ветка препроцессора — #if DO_CHECK
30   Объявляет — TArray<FVertexDataState> CurrentState;
31   Вызывает GetVertexInterfaceDataState(InCurrentData, CurrentState)
33   Объявляет — TArray<FVertexDataState> NewState;
34   Вызывает GetVertexInterfaceDataState(InNewData, NewState)
36   Вызывает CurrentState.Sort()
37   Вызывает NewState.Sort()
39   Объявляет — TArray<FVertexDataState>::TConstIterator CurrentIter = CurrentState.CreateConstIterator();
40   Объявляет — TArray<FVertexDataState>::TConstIterator NewIter = NewState.CreateConstIterator();
42   Цикл с условием — while (CurrentIter && NewIter)
44     Если (NewIter->VertexName == CurrentIter->VertexName)
46       Если ((NewIter->ID != nullptr) && (NewIter->ID != CurrentIter->ID))
48         Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot bind to FGraphOperator because vertex %ls has mismatched data", *(NewIter->VertexName.ToString()))
49         Возвращает false
51       Иначе
53         Операция — NewIter++
54         Операция — CurrentIter++
57     Иначе
57       Если (*NewIter < *CurrentIter)
59         Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot bind to FGraphOperator because vertex %ls does not exist in current vertex data", *(NewIter->VertexName.ToString()))
60         Возвращает false
62       Иначе
65         Операция — CurrentIter++
69   Если (NewIter)
71     Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot bind to FGraphOperator because vertex %ls does not exist in current vertex data", *(NewIter->VertexName.ToString()))
72     Возвращает false
75   Возвращает true
76   Ветка препроцессора — #else
77     Возвращает true
```

<a id="sym-689890"></a>

## Metasound::FGraphOperator::FGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 82 · function

```
Metasound::FGraphOperator::FGraphOperator(TUniquePtr<DirectedGraphAlgo::FStaticGraphOperatorData> InOperatorState)
```

AST · строки 82–113

```
84 Объявляет — using namespace DirectedGraphAlgo;
86 Объявляет — const int32 NumNodes = InOperatorState->NodeOrder.Num();
87 Вызывает ExecuteStack.Reserve(NumNodes)
88 Вызывает PostExecuteStack.Reserve(NumNodes)
89 Вызывает ResetStack.Reserve(NumNodes)
92 Перебор — for (const INode* Node: InOperatorState->NodeOrder)
98   Объявляет — const FOperatorID OperatorID = GetOperatorID(Node);
100   Объявляет — FGraphOperatorData::FOperatorInfo* OperatorInfo = InOperatorState->OperatorMap.Find(OperatorID);
101   Если (ensureMsgf(OperatorInfo, TEXT("Encountered possible corrupt operator data")))
103     Вызывает AppendOperator(MoveTemp(OperatorInfo->Operator))
107 Вызывает ExecuteStack.Shrink()
108 Вызывает PostExecuteStack.Shrink()
109 Вызывает ResetStack.Shrink()
112 Вызывает SetVertexInterfaceData(MoveTemp(InOperatorState->VertexData))
```

<a id="sym-689891"></a>

## Metasound::FGraphOperator::AppendOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 115 · function

```
void Metasound::FGraphOperator::AppendOperator(FOperatorPtr InOperator)
```

AST · строки 115–144

```
117 Если (InOperator.IsValid())
119   Объявляет — bool bIsOperatorInAnyStack = false;
121   Если (FExecuteFunction ExecuteFunc = InOperator->GetExecuteFunction())
123     Вызывает ExecuteStack.Emplace(*InOperator, ExecuteFunc)
124     Записывает в bIsOperatorInAnyStack значение true
127   Если (FPostExecuteFunction PostExecuteFunc = InOperator->GetPostExecuteFunction())
129     Вызывает PostExecuteStack.Emplace(*InOperator, PostExecuteFunc)
130     Записывает в bIsOperatorInAnyStack значение true
133   Если (FResetFunction ResetFunc = InOperator->GetResetFunction())
135     Вызывает ResetStack.Emplace(*InOperator, ResetFunc)
136     Записывает в bIsOperatorInAnyStack значение true
139   Если (bIsOperatorInAnyStack)
141     Вызывает ActiveOperators.Add(MoveTemp(InOperator))
```

<a id="sym-689892"></a>

## Metasound::FGraphOperator::SetVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 146 · function

```
void Metasound::FGraphOperator::SetVertexInterfaceData(FVertexInterfaceData && InVertexData)
```

AST · строки 146–149

```
148 Записывает в VertexData значение MoveTemp(InVertexData)
```

<a id="sym-689893"></a>

## Metasound::FGraphOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 151 · function

```
void Metasound::FGraphOperator::BindInputs(FInputVertexInterfaceData & InInputVertexData)
```

AST · строки 151–159

```
153 Если (!MetasoundGraphPrivate::IsSupportedVertexData(VertexData.GetInputs(), InInputVertexData))
155   Вызывает UE_LOGF(LogMetaSound, Error, "FGraphOperator does not support rebinding with new data")
158 Записывает в InInputVertexData значение VertexData.GetInputs()
```

<a id="sym-689894"></a>

## Metasound::FGraphOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 161 · function

```
void Metasound::FGraphOperator::BindOutputs(FOutputVertexInterfaceData & InOutputVertexData)
```

AST · строки 161–164

```
163 Записывает в InOutputVertexData значение VertexData.GetOutputs()
```

<a id="sym-689895"></a>

## Metasound::FGraphOperator::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 166 · function

```
IOperator::FPostExecuteFunction Metasound::FGraphOperator::GetPostExecuteFunction()
```

Применяет унарный оператор & к StaticPostExecute и возвращает результат.

AST · строки 166–169

```
168 Возвращает &StaticPostExecute
```

<a id="sym-689896"></a>

## Metasound::FGraphOperator::StaticPostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 171 · function

```
void Metasound::FGraphOperator::StaticPostExecute(IOperator * InOperator)
```

AST · строки 171–177

```
173 Объявляет — FGraphOperator* GraphOperator = static_cast<FGraphOperator*>(InOperator);
174 Вызывает check(GraphOperator)
176 Вызывает GraphOperator->PostExecute()
```

<a id="sym-689897"></a>

## Metasound::FGraphOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 179 · function

```
void Metasound::FGraphOperator::Execute()
```

AST · строки 179–185

```
181 Перебор — for (FExecuteEntry& Entry : ExecuteStack)
183   Вызывает Entry.Execute()
```

<a id="sym-689898"></a>

## Metasound::FGraphOperator::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 187 · function

```
void Metasound::FGraphOperator::PostExecute()
```

AST · строки 187–195

```
191 Перебор — for (FPostExecuteEntry& Entry : ReverseIterate(PostExecuteStack))
193   Вызывает Entry.PostExecute()
```

<a id="sym-689899"></a>

## Metasound::FGraphOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 197 · function

```
void Metasound::FGraphOperator::Reset(const FGraphOperator::FResetParams & InParams)
```

AST · строки 197–203

```
199 Перебор — for (FResetEntry& Entry : ResetStack)
201   Вызывает Entry.Reset(InParams)
```

<a id="sym-689900"></a>

## Metasound::FGraphOperator::FExecuteEntry::FExecuteEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 205 · function

```
Metasound::FGraphOperator::FExecuteEntry::FExecuteEntry(IOperator & InOperator,FExecuteFunction InFunc)
```

Передаёт управление check с аргументами Function. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 205–210

```
209 Вызывает check(Function)
```

<a id="sym-689901"></a>

## Metasound::FGraphOperator::FExecuteEntry::Execute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 212 · function

```
void Metasound::FGraphOperator::FExecuteEntry::Execute()
```

Передаёт управление Function с аргументами Operator. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 212–215

```
214 Вызывает Function(Operator)
```

<a id="sym-689902"></a>

## Metasound::FGraphOperator::FPostExecuteEntry::FPostExecuteEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 217 · function

```
Metasound::FGraphOperator::FPostExecuteEntry::FPostExecuteEntry(IOperator & InOperator,FPostExecuteFunction InFunc)
```

Передаёт управление check с аргументами Function. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 217–222

```
221 Вызывает check(Function)
```

<a id="sym-689903"></a>

## Metasound::FGraphOperator::FPostExecuteEntry::PostExecute

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 224 · function

```
void Metasound::FGraphOperator::FPostExecuteEntry::PostExecute()
```

Передаёт управление Function с аргументами Operator. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 224–227

```
226 Вызывает Function(Operator)
```

<a id="sym-689904"></a>

## Metasound::FGraphOperator::FResetEntry::FResetEntry

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 229 · function

```
Metasound::FGraphOperator::FResetEntry::FResetEntry(IOperator & InOperator,FResetFunction InFunc)
```

Передаёт управление check с аргументами Function. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 229–234

```
233 Вызывает check(Function)
```

<a id="sym-689905"></a>

## Metasound::FGraphOperator::FResetEntry::Reset

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundGraphOperator.cpp, строка 236 · function

```
void Metasound::FGraphOperator::FResetEntry::Reset(const FGraphOperator::FResetParams & InParams)
```

Передаёт управление Function с аргументами Operator, InParams. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 236–239

```
238 Вызывает Function(Operator, InParams)
```

<a id="sym-689906"></a>

## Metasound::FLiteral::InitDebugString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundLiteral.cpp, строка 13 · function

```
void Metasound::FLiteral::InitDebugString() const
```

AST · строки 13–16

```
15 Записывает в DebugString значение LexToString(*this)
```

<a id="sym-689907"></a>

## Metasound::FLiteral::CreateInvalid

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundLiteral.cpp, строка 21 · function

```
FLiteral Metasound::FLiteral::CreateInvalid()
```

AST · строки 21–24

```
23 Возвращает FLiteral(FInvalid())
```

<a id="sym-689908"></a>

## Metasound::FLiteral::GetDefaultForType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundLiteral.cpp, строка 26 · function

```
FLiteral Metasound::FLiteral::GetDefaultForType(ELiteralType InType)
```

AST · строки 26–72

```
28 Выбор ветви — switch (InType)
30   Ветка ELiteralType::None
31     Возвращает FLiteral(TLiteralTypeInfo<FLiteral::FNone>::GetDefaultValue())
33   Ветка ELiteralType::Boolean
34     Возвращает FLiteral(TLiteralTypeInfo<bool>::GetDefaultValue())
36   Ветка ELiteralType::Integer
37     Возвращает FLiteral(TLiteralTypeInfo<int32>::GetDefaultValue())
39   Ветка ELiteralType::Float
40     Возвращает FLiteral(TLiteralTypeInfo<float>::GetDefaultValue())
42   Ветка ELiteralType::String
43     Возвращает FLiteral(TLiteralTypeInfo<FString>::GetDefaultValue())
45   Ветка ELiteralType::UObjectProxy
46     Возвращает FLiteral(TLiteralTypeInfo<TSharedPtr<Audio::IProxyData>>::GetDefaultValue())
48   Ветка ELiteralType::NoneArray
49     Возвращает FLiteral(TLiteralTypeInfo<TArray<FLiteral::FNone>>::GetDefaultValue())
51   Ветка ELiteralType::BooleanArray
52     Возвращает FLiteral(TLiteralTypeInfo<TArray<bool>>::GetDefaultValue())
54   Ветка ELiteralType::IntegerArray
55     Возвращает FLiteral(TLiteralTypeInfo<TArray<int32>>::GetDefaultValue())
57   Ветка ELiteralType::FloatArray
58     Возвращает FLiteral(TLiteralTypeInfo<TArray<float>>::GetDefaultValue())
60   Ветка ELiteralType::StringArray
61     Возвращает FLiteral(TLiteralTypeInfo<TArray<FString>>::GetDefaultValue())
63   Ветка ELiteralType::UObjectProxyArray
64     Возвращает FLiteral(TLiteralTypeInfo<TArray<TSharedPtr<Audio::IProxyData>>>::GetDefaultValue())
66   Ветка ELiteralType::Invalid
67   Ветка default
68   Операция — static_assert(static_cast<int32>(ELiteralType::Invalid) == 12, "Possible missing ELiteralType case coverage");
69   Возвращает FLiteral::CreateInvalid()
```

<a id="sym-689909"></a>

## Metasound::FLiteral::IsValid

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundLiteral.cpp, строка 74 · function

```
bool Metasound::FLiteral::IsValid() const
```

AST · строки 74–77

```
76 Возвращает GetType() != ELiteralType::Invalid
```

<a id="sym-689910"></a>

## Metasound::FLiteral::GetType

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundLiteral.cpp, строка 79 · function

```
ELiteralType Metasound::FLiteral::GetType() const
```

AST · строки 79–124

```
81 Выбор ветви — switch (Value.GetIndex())
83   Ветка 0
84     Возвращает ELiteralType::None
86   Ветка 1
87     Возвращает ELiteralType::Boolean
89   Ветка 2
90     Возвращает ELiteralType::Integer
92   Ветка 3
93     Возвращает ELiteralType::Float
95   Ветка 4
96     Возвращает ELiteralType::String
98   Ветка 5
99     Возвращает ELiteralType::UObjectProxy
101   Ветка 6
102     Возвращает ELiteralType::NoneArray
104   Ветка 7
105     Возвращает ELiteralType::BooleanArray
107   Ветка 8
108     Возвращает ELiteralType::IntegerArray
110   Ветка 9
111     Возвращает ELiteralType::FloatArray
113   Ветка 10
114     Возвращает ELiteralType::StringArray
116   Ветка 11
117     Возвращает ELiteralType::UObjectProxyArray
119   Ветка 12
120   Ветка default
121   Операция — static_assert(TVariantSize_V<FVariantType> == 13, "Possible missing FVariantType case coverage");
122   Возвращает ELiteralType::Invalid
```

<a id="sym-689911"></a>

## LexToString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundLiteral.cpp, строка 127 · function

```
FString LexToString(const Metasound::FLiteral & InLiteral)
```

AST · строки 127–184

```
129 Объявляет — using namespace Metasound;
131 Выбор ветви — switch (InLiteral.GetType())
133   Ветка ELiteralType::None
134     Возвращает TEXT("NONE")
136   Ветка ELiteralType::Boolean
137     Возвращает FString::Printf(TEXT("Boolean: %s"), InLiteral.Value.Get<bool>() ? TEXT("true") : TEXT("false"))
139   Ветка ELiteralType::Integer
140     Возвращает FString::Printf(TEXT("Int32: %d"), InLiteral.Value.Get<int32>())
142   Ветка ELiteralType::Float
143     Возвращает FString::Printf(TEXT("Float: %f"), InLiteral.Value.Get<float>())
145   Ветка ELiteralType::String
146     Возвращает FString::Printf(TEXT("String: %s"), *InLiteral.Value.Get<FString>())
148   Ветка ELiteralType::UObjectProxy
150     Объявляет — FString ProxyType = TEXT("nullptr");
151     Если (InLiteral.Value.Get<TSharedPtr<Audio::IProxyData>>().IsValid())
153       Записывает в ProxyType значение InLiteral.Value.Get<TSharedPtr<Audio::IProxyData>>()->GetProxyTypeName().ToString()
155     Возвращает FString::Printf(TEXT("TSharedPtr<Audio::IProxyData>: %s"), *ProxyType)
158   Ветка ELiteralType::NoneArray
159     Возвращает TEXT("TArray<NONE>")
161   Ветка ELiteralType::BooleanArray
162     Возвращает TEXT("TArray<Boolean>")
164   Ветка ELiteralType::IntegerArray
165     Возвращает TEXT("TArray<int32>")
167   Ветка ELiteralType::FloatArray
168     Возвращает TEXT("TArray<float>")
170   Ветка ELiteralType::StringArray
171     Возвращает TEXT("TArray<FString>")
173   Ветка ELiteralType::UObjectProxyArray
174     Возвращает TEXT("TArray<TSharedPtr<Audio::IProxyData>>")
176   Ветка ELiteralType::Invalid
177     Возвращает TEXT("INVALID")
179   Ветка default
180   Операция — static_assert(static_cast<int32>(ELiteralType::Invalid) == 12, "Possible missing ELiteralType case coverage");
181   Вызывает checkNoEntry()
182   Возвращает TEXT("INVALID")
```

<a id="sym-689912"></a>

## Metasound::FNode::FNode

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNode.cpp, строка 9 · function

```
Metasound::FNode::FNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,const FNodeClassMetadata & InInfo,TSharedPtr<const IOperatorData> InOperatorData)
```

AST · строки 9–16

```
10 Инициализирует — : InstanceName(InInstanceName) , InstanceID(InInstanceID) , Info(InInfo) , VertexInterface(InInfo.DefaultInterface) , OperatorData(MoveTemp(InOperatorData))
15 Пустое тело функции.
```

<a id="sym-689913"></a>

## Metasound::FNode::GetInstanceName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNode.cpp, строка 19 · function

```
const FVertexName & Metasound::FNode::GetInstanceName() const
```

Границы Ctags · строки 19–22

```
21 Возвращает InstanceName
```

<a id="sym-689914"></a>

## Metasound::FNode::GetInstanceID

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNode.cpp, строка 25 · function

```
const FGuid & Metasound::FNode::GetInstanceID() const
```

Границы Ctags · строки 25–28

```
27 Возвращает InstanceID
```

<a id="sym-689915"></a>

## Metasound::FNode::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNode.cpp, строка 31 · function

```
const FNodeClassMetadata & Metasound::FNode::GetMetadata() const
```

Границы Ctags · строки 31–34

```
33 Возвращает Info
```

<a id="sym-689916"></a>

## Metasound::FNode::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNode.cpp, строка 36 · function

```
const FVertexInterface & Metasound::FNode::GetVertexInterface() const
```

Границы Ctags · строки 36–39

```
38 Возвращает VertexInterface
```

<a id="sym-689917"></a>

## Metasound::FNode::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNode.cpp, строка 41 · function

```
void Metasound::FNode::SetDefaultInput(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

AST · строки 41–51

```
43 Если (FInputDataVertex* Vertex = VertexInterface.GetInputInterface().Find(InVertexName))
45   Вызывает Vertex->SetDefaultLiteral(InLiteral)
47 Иначе
49   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot set default input. Vertex %ls does not exist on node %ls", *InVertexName.ToString(), *InstanceName.ToString())
```

<a id="sym-689918"></a>

## Metasound::FNode::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNode.cpp, строка 53 · function

```
TSharedPtr<const IOperatorData> Metasound::FNode::GetOperatorData() const
```

AST · строки 53–56

```
55 Возвращает OperatorData
```

<a id="sym-689919"></a>

## Metasound::FNodeData::FNodeData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 12 · prototype

```
Metasound::FNodeData::FNodeData()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-689920"></a>

## Metasound::FNodeData::FNodeData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 14 · prototype

```
Metasound::FNodeData::FNodeData(const FNodeData &)
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-689921"></a>

## Metasound::FNodeData::FNodeData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 16 · function

```
Metasound::FNodeData::FNodeData(const FName & InName,const FGuid & InID,FVertexInterface InInterface)
```

AST · строки 16–19

```
17 Инициализирует — : FNodeData(InName, InID, MoveTemp(InInterface), TSharedPtr<const IOperatorData>())
18 Пустое тело функции.
```

<a id="sym-689922"></a>

## Metasound::FNodeData::FNodeData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 21 · function

```
Metasound::FNodeData::FNodeData(const FName & InName,const FGuid & InID,FVertexInterface InInterface,TSharedPtr<const IOperatorData> InOperatorData)
```

AST · строки 21–27

```
22 Инициализирует — : Name(InName) , ID(InID) , Interface(MoveTemp(InInterface)) , OperatorData(MoveTemp(InOperatorData))
26 Пустое тело функции.
```

<a id="sym-689923"></a>

## Metasound::FNodeData::~FNodeData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 29 · prototype

```
Metasound::FNodeData::~FNodeData()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-689924"></a>

## Metasound::FNodeClassName::FNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 40 · function

```
Metasound::FNodeClassName::FNodeClassName()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-689925"></a>

## Metasound::FNodeClassName::FNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 44 · function

```
Metasound::FNodeClassName::FNodeClassName(const FName & InNamespace,const FName & InName,const FName & InVariant)
```

AST · строки 44–49

```
45 Инициализирует — : Namespace(InNamespace) , Name(InName) , Variant(InVariant)
48 Пустое тело функции.
```

<a id="sym-689926"></a>

## Metasound::FNodeClassName::GetNamespace

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 52 · function

```
const FName & Metasound::FNodeClassName::GetNamespace() const
```

Границы Ctags · строки 52–55

```
54 Возвращает Namespace
```

<a id="sym-689927"></a>

## Metasound::FNodeClassName::GetName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 58 · function

```
const FName & Metasound::FNodeClassName::GetName() const
```

Границы Ctags · строки 58–61

```
60 Возвращает Name
```

<a id="sym-689928"></a>

## Metasound::FNodeClassName::GetVariant

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 64 · function

```
const FName & Metasound::FNodeClassName::GetVariant() const
```

Границы Ctags · строки 64–67

```
66 Возвращает Variant
```

<a id="sym-689929"></a>

## Metasound::FNodeClassName::ToString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 70 · function

```
const FString Metasound::FNodeClassName::ToString() const
```

AST · строки 70–75

```
72 Объявляет — FNameBuilder Builder;
73 Вызывает FormatFullName(Builder, Namespace, Name, Variant)
74 Возвращает *Builder
```

<a id="sym-689930"></a>

## Metasound::FNodeClassName::FormatFullName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 77 · function

```
FName Metasound::FNodeClassName::FormatFullName(const FName & InNamespace,const FName & InName,const FName & InVariant)
```

AST · строки 77–82

```
79 Объявляет — FNameBuilder Builder;
80 Вызывает FormatFullName(Builder, InNamespace, InName, InVariant)
81 Возвращает *Builder
```

<a id="sym-689931"></a>

## Metasound::FNodeClassName::FormatScopedName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 84 · function

```
FName Metasound::FNodeClassName::FormatScopedName(const FName & InNamespace,const FName & InName)
```

AST · строки 84–89

```
86 Объявляет — FNameBuilder Builder;
87 Вызывает FormatScopedName(Builder, InNamespace, InName)
88 Возвращает *Builder
```

<a id="sym-689932"></a>

## Metasound::FNodeClassName::FormatFullName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 91 · function

```
void Metasound::FNodeClassName::FormatFullName(FNameBuilder & InBuilder,const FName & InNamespace,const FName & InName,const FName & InVariant)
```

AST · строки 91–100

```
93 Вызывает FormatScopedName(InBuilder, InNamespace, InName)
95 Если (InVariant != NAME_None)
97   Вызывает InBuilder.Append(".")
98   Вызывает InVariant.AppendString(InBuilder)
```

<a id="sym-689933"></a>

## Metasound::FNodeClassName::FormatScopedName

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 102 · function

```
void Metasound::FNodeClassName::FormatScopedName(FNameBuilder & InBuilder,const FName & InNamespace,const FName & InName)
```

AST · строки 102–107

```
104 Вызывает InNamespace.AppendString(InBuilder)
105 Вызывает InBuilder.Append(".")
106 Вызывает InName.AppendString(InBuilder)
```

<a id="sym-689934"></a>

## Metasound::FNodeClassName::IsValid

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 109 · function

```
bool Metasound::FNodeClassName::IsValid() const
```

AST · строки 109–112

```
111 Возвращает *this != InvalidNodeClassName
```

<a id="sym-689935"></a>

## Metasound::FNodeClassMetadata::FNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 114 · function

```
Metasound::FNodeClassMetadata::FNodeClassMetadata()
```

AST · строки 114–133

```
115 Инициализирует — : ClassName() , MajorVersion(-1) , MinorVersion(-1) , DisplayName() , Description() , Author() , PromptIfMissing() , DefaultInterface() , CategoryHierarchy() , Keywords() , DisplayStyle() , AccessFlags(ENodeClassAccessFlags::Default) #if WITH_EDITORONLY_DATA PRAGMA_DISABLE_DEPRECATION_WARNINGS , bDeprecated(false)
132 Пустое тело функции.
```

<a id="sym-689936"></a>

## Metasound::FNodeClassMetadata::FNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 135 · function

```
Metasound::FNodeClassMetadata::FNodeClassMetadata(const FNodeClassMetadata & InOther)
```

AST · строки 135–154

```
136 Инициализирует — : ClassName(InOther.ClassName) , MajorVersion(InOther.MajorVersion) , MinorVersion(InOther.MinorVersion) , DisplayName(InOther.DisplayName) , Description(InOther.Description) , Author(InOther.Author) , PromptIfMissing(InOther.PromptIfMissing) , DefaultInterface(InOther.DefaultInterface) , CategoryHierarchy(InOther.CategoryHierarchy) , Keywords(InOther.Keywords) , DisplayStyle(InOther.DisplayStyle) , AccessFlags(InOther.AccessFlags) #if WITH_EDITORONLY_DATA PRAGMA_DISABLE_DEPRECATION_WARNINGS , bDeprecated(InOther.bDeprecated)
153 Пустое тело функции.
```

<a id="sym-689937"></a>

## Metasound::FNodeClassMetadata::FNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 156 · function

```
Metasound::FNodeClassMetadata::FNodeClassMetadata(FNodeClassName InClassName,int32 InMajorVersion,int32 InMinorVersion,FText InDisplayName,FText InDescription,FString InAuthor,FText InPromptIfMissing,FClassInterface InDefaultInterface,TArray<FText> InCategoryHierarchy,TArray<FText> InKeywords,FNodeDisplayStyle InDisplayStyle)
```

AST · строки 156–186

```
168 Инициализирует — : ClassName(MoveTemp(InClassName)) , MajorVersion(InMajorVersion) , MinorVersion(InMinorVersion) , DisplayName(MoveTemp(InDisplayName)) , Description(MoveTemp(InDescription)) , Author(MoveTemp(InAuthor)) , PromptIfMissing(MoveTemp(InPromptIfMissing)) , DefaultInterface(MoveTemp(InDefaultInterface)) , CategoryHierarchy(MoveTemp(InCategoryHierarchy)) , Keywords(MoveTemp(InKeywords)) , DisplayStyle(MoveTemp(InDisplayStyle)) , AccessFlags(ENodeClassAccessFlags::Default) #if WITH_EDITORONLY_DATA PRAGMA_DISABLE_DEPRECATION_WARNINGS , bDeprecated(false)
185 Пустое тело функции.
```

<a id="sym-689938"></a>

## Metasound::FNodeClassMetadata::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 188 · function

```
FNodeClassMetadata & Metasound::FNodeClassMetadata::operator =(const FNodeClassMetadata & InOther)
```

Границы Ctags с фрагментами · строки 188–210

```
190 Записывает в ClassName значение InOther.ClassName
191 Записывает в MajorVersion значение InOther.MajorVersion
192 Записывает в MinorVersion значение InOther.MinorVersion
193 Записывает в DisplayName значение InOther.DisplayName
194 Записывает в Description значение InOther.Description
195 Записывает в Author значение InOther.Author
196 Записывает в PromptIfMissing значение InOther.PromptIfMissing
197 Записывает в DefaultInterface значение InOther.DefaultInterface
198 Записывает в CategoryHierarchy значение InOther.CategoryHierarchy
199 Записывает в Keywords значение InOther.Keywords
200 Записывает в DisplayStyle значение InOther.DisplayStyle
201 Записывает в AccessFlags значение InOther.AccessFlags
203 Ветка препроцессора — #if WITH_EDITORONLY_DATA
204   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bDeprecated = InOther.bDeprecated;
206   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
209 Возвращает *this
```

<a id="sym-689939"></a>

## Metasound::FNodeClassMetadata::operator =

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 212 · function

```
FNodeClassMetadata & Metasound::FNodeClassMetadata::operator =(FNodeClassMetadata && InOther)
```

Границы Ctags с фрагментами · строки 212–234

```
214 Записывает в ClassName значение MoveTemp(InOther.ClassName)
215 Записывает в MajorVersion значение MoveTemp(InOther.MajorVersion)
216 Записывает в MinorVersion значение MoveTemp(InOther.MinorVersion)
217 Записывает в DisplayName значение MoveTemp(InOther.DisplayName)
218 Записывает в Description значение MoveTemp(InOther.Description)
219 Записывает в Author значение MoveTemp(InOther.Author)
220 Записывает в PromptIfMissing значение MoveTemp(InOther.PromptIfMissing)
221 Записывает в DefaultInterface значение MoveTemp(InOther.DefaultInterface)
222 Записывает в CategoryHierarchy значение MoveTemp(InOther.CategoryHierarchy)
223 Записывает в Keywords значение MoveTemp(InOther.Keywords)
224 Записывает в DisplayStyle значение MoveTemp(InOther.DisplayStyle)
225 Записывает в AccessFlags значение MoveTemp(InOther.AccessFlags)
227 Ветка препроцессора — #if WITH_EDITORONLY_DATA
228   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bDeprecated = InOther.bDeprecated;
230   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
233 Возвращает *this
```

<a id="sym-689940"></a>

## Metasound::FNodeClassMetadata::~FNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 236 · prototype

```
Metasound::FNodeClassMetadata::~FNodeClassMetadata()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-689941"></a>

## Metasound::FNodeClassMetadata::GetEmpty

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 238 · function

```
const FNodeClassMetadata & Metasound::FNodeClassMetadata::GetEmpty()
```

Границы Ctags · строки 238–242

```
240 Объявляет — static const FNodeClassMetadata EmptyInfo;
241 Возвращает EmptyInfo
```

<a id="sym-689942"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 244 · function

```
bool Metasound::operator ==(const FOutputDataSource & InLeft,const FOutputDataSource & InRight)
```

AST · строки 244–247

```
246 Возвращает (InLeft.Node == InRight.Node) && (InLeft.Vertex == InRight.Vertex)
```

<a id="sym-689943"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 249 · function

```
bool Metasound::operator !=(const FOutputDataSource & InLeft,const FOutputDataSource & InRight)
```

AST · строки 249–252

```
251 Возвращает !(InLeft == InRight)
```

<a id="sym-689944"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 254 · function

```
bool Metasound::operator <(const FOutputDataSource & InLeft,const FOutputDataSource & InRight)
```

AST · строки 254–264

```
256 Если (InLeft.Node == InRight.Node)
258   Возвращает InLeft.Vertex < InRight.Vertex
260 Иначе
262   Возвращает InLeft.Node < InRight.Node
```

<a id="sym-689945"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 267 · function

```
bool Metasound::operator ==(const FInputDataDestination & InLeft,const FInputDataDestination & InRight)
```

AST · строки 267–270

```
269 Возвращает (InLeft.Node == InRight.Node) && (InLeft.Vertex == InRight.Vertex)
```

<a id="sym-689946"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 272 · function

```
bool Metasound::operator !=(const FInputDataDestination & InLeft,const FInputDataDestination & InRight)
```

AST · строки 272–275

```
274 Возвращает !(InLeft == InRight)
```

<a id="sym-689947"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 277 · function

```
bool Metasound::operator <(const FInputDataDestination & InLeft,const FInputDataDestination & InRight)
```

AST · строки 277–287

```
279 Если (InLeft.Node == InRight.Node)
281   Возвращает InLeft.Vertex < InRight.Vertex
283 Иначе
285   Возвращает InLeft.Node < InRight.Node
```

<a id="sym-689948"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 290 · function

```
bool Metasound::operator ==(const FDataEdge & InLeft,const FDataEdge & InRight)
```

AST · строки 290–293

```
292 Возвращает (InLeft.From == InRight.From) && (InLeft.To == InRight.To)
```

<a id="sym-689949"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 295 · function

```
bool Metasound::operator !=(const FDataEdge & InLeft,const FDataEdge & InRight)
```

AST · строки 295–298

```
297 Возвращает !(InLeft == InRight)
```

<a id="sym-689950"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 300 · function

```
bool Metasound::operator <(const FDataEdge & InLeft,const FDataEdge & InRight)
```

AST · строки 300–310

```
302 Если (InLeft.From == InRight.From)
304   Возвращает InLeft.To < InRight.To
306 Иначе
308   Возвращает InLeft.From < InRight.From
```

<a id="sym-689951"></a>

## Metasound::INodeBase::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 313 · function

```
void Metasound::INodeBase::SetDefaultInput(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

AST · строки 313–321

```
315 Объявляет — static bool bDidWarn = false;
316 Если (!bDidWarn)
318   Вызывает UE_LOGF(LogMetaSound, Warning, "Ignoring input default for vertex %ls. Please implement INodeInterface::SetDefaultInput(...) for the class representing node %ls. This method will become pure virtual in future releases. Define UE_METASOUND_PURE_VIRTUAL_SET_DEFAULT_INPUT in order to build with this method as a pure virtual on the interface.", *InVertexName.ToString(), *GetInstanceName().ToString())
319   Записывает в bDidWarn значение true
```

<a id="sym-689952"></a>

## Metasound::INodeBase::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundNodeInterface.cpp, строка 325 · function

```
TSharedPtr<const IOperatorData> Metasound::INodeBase::GetOperatorData() const
```

AST · строки 325–334

```
327 Объявляет — static bool bDidWarn = false;
328 Если (!bDidWarn)
330   Вызывает UE_LOGF(LogMetaSound, Warning, "Please implement INodeInterface::GetOperatorData(...) for the class representing node %ls. This method will become pure virtual in future releases. Define UE_METASOUND_PURE_VIRTUAL_GET_OPERATOR_DATA in order to build with this method as a pure virtual on the interface.", *GetInstanceName().ToString())
331   Записывает в bDidWarn значение true
333 Возвращает {}
```

<a id="sym-689953"></a>

## Metasound::OperatorBuilder::FBuildContext::FBuildContext

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 50 · function

```
Metasound::OperatorBuilder::FBuildContext::FBuildContext(const IGraph & InGraph,const FDirectedGraphAlgoAdapter & InAlgoAdapter,const FOperatorSettings & InSettings,const FMetasoundEnvironment & InEnvironment,FGraphRenderCost * InGraphRenderCost,DirectedGraphAlgo::FGraphOperatorData & InGraphOperatorData,FBuildResults & OutResults)
```

AST · строки 50–66

```
58 Инициализирует — : Graph(InGraph) , AlgoAdapter(InAlgoAdapter) , Settings(InSettings) , Environment(InEnvironment) , GraphRenderCost(InGraphRenderCost) , GraphOperatorData(InGraphOperatorData) , Results(OutResults)
65 Пустое тело функции.
```

<a id="sym-689954"></a>

## Metasound::OperatorBuilderPrivate::AddBuildErrorsForCycles

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 75 · function

```
void Metasound::OperatorBuilderPrivate::AddBuildErrorsForCycles(const FDirectedGraphAlgoAdapter & InAdapter,TArray<FBuildErrorPtr> & OutErrors)
```

AST · строки 75–81

```
77 Если (FGraphLinter::ValidateNoCyclesInGraph(InAdapter, OutErrors))
79   Вызывает AddBuildError<FInternalError>(OutErrors, __FILE__, __LINE__)
```

<a id="sym-689955"></a>

## Metasound::FOperatorBuilder::FOperatorBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 84 · function

```
Metasound::FOperatorBuilder::FOperatorBuilder(const FOperatorBuilderSettings & InBuilderSettings)
```

AST · строки 84–87

```
85 Инициализирует — : BuilderSettings(InBuilderSettings)
86 Пустое тело функции.
```

<a id="sym-689956"></a>

## Metasound::FOperatorBuilder::~FOperatorBuilder

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 89 · function

```
Metasound::FOperatorBuilder::~FOperatorBuilder()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-689957"></a>

## Metasound::FOperatorBuilder::BuildGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 93 · function

```
TUniquePtr<IOperator> Metasound::FOperatorBuilder::BuildGraphOperator(const FBuildGraphOperatorParams & InParams,FBuildResults & OutResults) const
```

AST · строки 93–105

```
95 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::BuildGraphOperator, bVerboseTraceEvents)
97 Если (BuilderSettings.bEnableOperatorRebind)
99   Возвращает BuildRebindableGraphOperator(InParams, OutResults)
101 Иначе
103   Возвращает BuildStaticGraphOperator(InParams, OutResults)
```

<a id="sym-689958"></a>

## Metasound::FOperatorBuilder::BuildDynamicGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 107 · function

```
TUniquePtr<IOperator> Metasound::FOperatorBuilder::BuildDynamicGraphOperator(const FBuildDynamicGraphOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 107–123

```
109 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FOperatorBuilder::BuildDynamicGraphOperator)
110 Объявляет — using namespace DynamicGraph;
112 Объявляет — TArray<const INode*> NodeOrder;
113 Объявляет — TUniquePtr<FDynamicOperator> GraphOperator = MakeUnique<FDynamicOperator>(InParams.OperatorSettings, InParams.TransformQueue, InParams.OperatorUpdateCallbacks);
114 Объявляет — bool bSuccess = BuildGraphOperatorData(InParams, GetDynamicGraphOperatorData(*GraphOperator), NodeOrder, OutResults);
116 Если (bSuccess)
118   Вызывает GetDynamicGraphOperatorData(*GraphOperator).InitTables()
119   Возвращает GraphOperator
122 Возвращает TUniquePtr<IOperator>(nullptr)
```

<a id="sym-689959"></a>

## Metasound::FOperatorBuilder::BuildRebindableGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 125 · function

```
TUniquePtr<IOperator> Metasound::FOperatorBuilder::BuildRebindableGraphOperator(const FBuildGraphOperatorParams & InParams,FBuildResults & OutResults) const
```

AST · строки 125–140

```
127 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FOperatorBuilder::BuildRebindableGraphOperator)
129 Объявляет — TArray<const INode*> NodeOrder;
130 Объявляет — TUniquePtr<FRebindableGraphOperator> GraphOperator = MakeUnique<FRebindableGraphOperator>(InParams.OperatorSettings);
131 Объявляет — bool bSuccess = BuildGraphOperatorData(InParams, GetDynamicGraphOperatorData(*GraphOperator), NodeOrder, OutResults);
133 Если (bSuccess)
135   Вызывает GetDynamicGraphOperatorData(*GraphOperator).InitTables()
136   Возвращает GraphOperator
139 Возвращает TUniquePtr<IOperator>(nullptr)
```

<a id="sym-689960"></a>

## Metasound::FOperatorBuilder::BuildStaticGraphOperator

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 142 · function

```
TUniquePtr<IOperator> Metasound::FOperatorBuilder::BuildStaticGraphOperator(const FBuildGraphOperatorParams & InParams,FBuildResults & OutResults) const
```

AST · строки 142–157

```
144 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::BuildStaticGraphOperator, bVerboseTraceEvents)
146 Объявляет — TUniquePtr<DirectedGraphAlgo::FStaticGraphOperatorData> GraphOperatorData = MakeUnique<DirectedGraphAlgo::FStaticGraphOperatorData>(InParams.OperatorSettings);
148 Объявляет — bool bSuccess = BuildGraphOperatorData(InParams, *GraphOperatorData, GraphOperatorData->NodeOrder, OutResults);
150 Если (bSuccess)
153   Возвращает MakeUnique<FGraphOperator>(MoveTemp(GraphOperatorData))
156 Возвращает TUniquePtr<IOperator>(nullptr)
```

<a id="sym-689961"></a>

## Metasound::FOperatorBuilder::GetDynamicGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 159 · function

```
DynamicGraph::FDynamicGraphOperatorData & Metasound::FOperatorBuilder::GetDynamicGraphOperatorData(DynamicGraph::IDynamicGraphInPlaceBuildable & InBuildable) const
```

Возвращает результат InBuildable.GetDynamicGraphOperatorData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159–164

```
163 Возвращает InBuildable.GetDynamicGraphOperatorData()
```

<a id="sym-689962"></a>

## Metasound::FOperatorBuilder::BuildGraphOperatorData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 166 · function

```
bool Metasound::FOperatorBuilder::BuildGraphOperatorData(const FBuildGraphOperatorParams & InParams,DirectedGraphAlgo::FGraphOperatorData & OutGraphOperatorData,TArray<const INode * > & OutNodeOrder,FBuildResults & OutResults) const
```

AST · строки 166–303

```
168 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FOperatorBuilder::BuildGraphOperator)
170 Объявляет — using namespace OperatorBuilderPrivate;
171 Объявляет — using namespace DirectedGraphAlgo;
173 Объявляет — FBuildStatus BuildStatus = FBuildStatus::NoError;
177 Если (BuilderSettings.bValidateVerticesExist)
179   Если (!FGraphLinter::ValidateVerticesExist(InParams.Graph, OutResults.Errors))
181     Обновляет BuildStatus операцией |= с FBuildStatus::FatalError
186 Если (BuilderSettings.bValidateEdgeDataTypesMatch)
188   Если (!FGraphLinter::ValidateEdgeDataTypesMatch(InParams.Graph, OutResults.Errors))
190     Обновляет BuildStatus операцией |= с FBuildStatus::FatalError
195 Если (BuilderSettings.bValidateNoDuplicateInputs)
197   Если (!FGraphLinter::ValidateNoDuplicateInputs(InParams.Graph, OutResults.Errors))
199     Обновляет BuildStatus операцией |= с FBuildStatus::FatalError
204 Если (BuildStatus > GetMaxErrorLevel())
206   Возвращает false
210 Объявляет — TPimplPtr<FDirectedGraphAlgoAdapter> AlgoAdapter = DirectedGraphAlgo::CreateDirectedGraphAlgoAdapter(InParams.Graph);
212 Если (!AlgoAdapter.IsValid())
214   Вызывает AddBuildError<FInternalError>(OutResults.Errors, __FILE__, __LINE__)
215   Возвращает false
219 Объявляет — FMetasoundEnvironment NewEnvironment;
220 Если (!InParams.Environment.Contains<TArray<FGuid>>(CoreInterface::Environment::GraphHierarchy))
223   Записывает в NewEnvironment значение InParams.Environment
224   Объявляет — TArray<FGuid> GraphHierarchy;
225   Вызывает GraphHierarchy.Emplace(InParams.Graph.GetInstanceID())
226   Вызывает NewEnvironment.SetValue<TArray<FGuid>>(CoreInterface::Environment::GraphHierarchy, GraphHierarchy)
228 Иначе
231   Перебор — for (const auto& Iter : InParams.Environment)
233     Если (Iter.Key == CoreInterface::Environment::GraphHierarchy)
235       Объявляет — TArray<FGuid> GraphHierarchy;
236       Перебор — for (const FGuid Id : InParams.Environment.GetValue<TArray<FGuid>>(CoreInterface::Environment::GraphHierarchy))
238         Вызывает GraphHierarchy.Emplace(Id)
240       Вызывает GraphHierarchy.Emplace(InParams.Graph.GetInstanceID())
242       Вызывает NewEnvironment.SetValue<TArray<FGuid>>(CoreInterface::Environment::GraphHierarchy, GraphHierarchy)
244     Иначе
247       Вызывает NewEnvironment.SetValue(Iter.Value->Clone())
252 Объявляет — OperatorBuilder::FBuildContext BuildContext(InParams.Graph, *AlgoAdapter, InParams.OperatorSettings, NewEnvironment, InParams.GraphRenderCost, OutGraphOperatorData, OutResults);
255 Обновляет BuildStatus операцией |= с DepthFirstTopologicalSort(BuildContext, OutNodeOrder)
263 Если (BuildStatus > GetMaxErrorLevel())
265   Возвращает false
268 Вызывает InitializeVertexInterfaceData(InParams.Graph, BuildContext.GraphOperatorData)
270 Вызывает InitializeOperatorInfo(InParams.Graph, OutNodeOrder, BuildContext.GraphOperatorData)
273 Обновляет BuildStatus операцией |= с FOperatorBuilder::GatherExternalInputDataReferences(BuildContext, InParams.InputData)
276 Если (BuildStatus > GetMaxErrorLevel())
278   Возвращает false
282 Обновляет BuildStatus операцией |= с CreateOperators(BuildContext, OutNodeOrder, InParams.InputData)
284 Если (BuildStatus > GetMaxErrorLevel())
286   Возвращает false
289 Если (BuilderSettings.bPopulateInternalDataReferences)
291   Вызывает GatherInternalGraphDataReferences(BuildContext, OutNodeOrder, BuildContext.Results.InternalDataReferences)
295 Обновляет BuildStatus операцией |= с GatherGraphDataReferences(BuildContext, BuildContext.GraphOperatorData.VertexData)
297 Если (BuildStatus > GetMaxErrorLevel())
299   Возвращает false
302 Возвращает true
```

<a id="sym-689963"></a>

## Metasound::FOperatorBuilder::DepthFirstTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 305 · function

```
FOperatorBuilder::FBuildStatus Metasound::FOperatorBuilder::DepthFirstTopologicalSort(OperatorBuilder::FBuildContext & InOutContext,TArray<const INode * > & OutNodes) const
```

AST · строки 305–321

```
307 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::DepthFirstTopologicalSort, bVerboseTraceEvents)
308 Объявляет — using namespace OperatorBuilderPrivate;
310 Объявляет — bool bSuccess = DirectedGraphAlgo::DepthFirstTopologicalSort(InOutContext.AlgoAdapter, OutNodes);
312 Если (!bSuccess)
315   Вызывает AddBuildErrorsForCycles(InOutContext.AlgoAdapter, InOutContext.Results.Errors)
317   Возвращает FBuildStatus::FatalError
320 Возвращает FBuildStatus::NoError
```

<a id="sym-689964"></a>

## Metasound::FOperatorBuilder::KahnsTopologicalSort

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 323 · function

```
FOperatorBuilder::FBuildStatus Metasound::FOperatorBuilder::KahnsTopologicalSort(OperatorBuilder::FBuildContext & InOutContext,TArray<const INode * > & OutNodes) const
```

AST · строки 323–339

```
325 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::KahnsTopologicalSort, bVerboseTraceEvents)
326 Объявляет — using namespace OperatorBuilderPrivate;
328 Объявляет — bool bSuccess = DirectedGraphAlgo::KahnTopologicalSort(InOutContext.AlgoAdapter, OutNodes);
330 Если (!bSuccess)
333   Вызывает AddBuildErrorsForCycles(InOutContext.AlgoAdapter, InOutContext.Results.Errors)
335   Возвращает FBuildStatus::FatalError
338 Возвращает FBuildStatus::NoError
```

<a id="sym-689965"></a>

## Metasound::FOperatorBuilder::PruneNodes

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 341 · function

```
FOperatorBuilder::FBuildStatus Metasound::FOperatorBuilder::PruneNodes(OperatorBuilder::FBuildContext & InOutContext,TArray<const INode * > & InOutNodes) const
```

AST · строки 341–416

```
343 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FOperatorBuilder::PruneNodes)
344 Объявляет — using namespace OperatorBuilderPrivate;
346 Объявляет — FBuildStatus BuildStatus = FBuildStatus::NoError;
348 Объявляет — TSet<const INode*> ReachableNodes;
350 Выбор ветви — switch (BuilderSettings.PruningMode)
352   Ветка EOperatorBuilderNodePruning::PruneNodesWithoutExternalDependency
353     Вызывает DirectedGraphAlgo::FindReachableNodes(InOutContext.AlgoAdapter, ReachableNodes)
354     Выходит из ближайшего цикла или switch — break;
356   Ветка EOperatorBuilderNodePruning::PruneNodesWithoutOutputDependency
357     Вызывает DirectedGraphAlgo::FindReachableNodesFromOutput(InOutContext.AlgoAdapter, ReachableNodes)
358     Выходит из ближайшего цикла или switch — break;
360   Ветка EOperatorBuilderNodePruning::PruneNodesWithoutInputDependency
361     Вызывает DirectedGraphAlgo::FindReachableNodesFromInput(InOutContext.AlgoAdapter, ReachableNodes)
362     Выходит из ближайшего цикла или switch — break;
364   Ветка EOperatorBuilderNodePruning::None
365   Ветка default
366     Возвращает FBuildStatus::NoError
369 Если (InOutNodes.Num() == ReachableNodes.Num())
373   Возвращает FBuildStatus::NoError
376 Если (0 == ReachableNodes.Num())
379   Перебор — for (const INode* Node : InOutNodes)
381     Вызывает AddBuildError<FNodePrunedError>(InOutContext.Results.Errors, Node)
384   Вызывает InOutNodes.Reset()
387   Возвращает FBuildStatus::NonFatalError
392 Объявляет — TArray<const INode*> SortedNodesToKeep;
394 Вызывает SortedNodesToKeep.Reserve(ReachableNodes.Num())
396 Перебор — for (const INode* Node : InOutNodes)
398   Если (ReachableNodes.Contains(Node))
400     Вызывает SortedNodesToKeep.Add(Node)
402   Иначе
404     Вызывает AddBuildError<FNodePrunedError>(InOutContext.Results.Errors, Node)
409     Обновляет BuildStatus операцией |= с FBuildStatus::NonFatalError
413 Записывает в InOutNodes значение SortedNodesToKeep
415 Возвращает BuildStatus
```

<a id="sym-689966"></a>

## Metasound::FOperatorBuilder::InitializeVertexInterfaceData

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 418 · function

```
void Metasound::FOperatorBuilder::InitializeVertexInterfaceData(const IGraph & InGraph,DirectedGraphAlgo::FGraphOperatorData & InOutGraphOperatorData) const
```

AST · строки 418–421

```
420 Записывает в InOutGraphOperatorData.VertexData значение FVertexInterfaceData(InGraph.GetVertexInterface())
```

<a id="sym-689967"></a>

## Metasound::FOperatorBuilder::InitializeOperatorInfo

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 423 · function

```
void Metasound::FOperatorBuilder::InitializeOperatorInfo(const IGraph & InGraph,TArray<const INode * > & InSortedNodes,DirectedGraphAlgo::FGraphOperatorData & InOutGraphOperatorData) const
```

AST · строки 423–459

```
425 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::InitializeOperatorInfo, bVerboseTraceEvents)
426 Объявляет — using namespace DirectedGraphAlgo;
429 Объявляет — TSortedMap<FOperatorID, FGraphOperatorData::FOperatorInfo>& OperatorMap = InOutGraphOperatorData.OperatorMap;
431 Объявляет — const int32 NumNodes = InSortedNodes.Num();
432 Вызывает OperatorMap.Reserve(OperatorMap.Num() + NumNodes)
435 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::InitializeOperatorInfo::Nodes, bVerboseTraceEvents)
436 Объявляет — int32 Ordinal = 0;
437 Перебор — for (const INode* Node : InSortedNodes)
439   Объявляет — FOperatorID OperatorID = GetOperatorID(Node);
440   Вызывает OperatorMap.Add(OperatorID, FGraphOperatorData::FOperatorInfo{Ordinal, nullptr, Node->GetVertexInterface()})
441   Операция — Ordinal++
446 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::InitializeOperatorInfo::OutputDestinations, bVerboseTraceEvents)
448 Перебор — for (const FDataEdge& Edge : InGraph.GetDataEdges())
450   Если ((Edge.From.Node != nullptr) && (Edge.To.Node != nullptr))
452     Объявляет — const FOperatorID FromOperatorID = GetOperatorID(Edge.From.Node);
453     Объявляет — FGraphOperatorData::FOperatorInfo& OperatorInfo = OperatorMap.FindChecked(FromOperatorID);
455     Вызывает OperatorInfo.OutputConnections.FindOrAdd(Edge.From.Vertex.VertexName).Add(FGraphOperatorData::FVertexDestination{GetOperatorID(Edge.To.Node), Edge.To.Vertex.VertexName})
```

<a id="sym-689968"></a>

## Metasound::FOperatorBuilder::GatherExternalInputDataReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 461 · function

```
FOperatorBuilder::FBuildStatus Metasound::FOperatorBuilder::GatherExternalInputDataReferences(OperatorBuilder::FBuildContext & InOutContext,const FInputVertexInterfaceData & InExternalInputData) const
```

AST · строки 461–507

```
463 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::GatherExternalInputDataReferences, bVerboseTraceEvents)
464 Объявляет — using namespace DirectedGraphAlgo;
466 Объявляет — FBuildStatus BuildStatus;
468 Перебор — for (const TPair<FNodeDataVertexKey, FInputDataDestination>& InputDestinationKV : InOutContext.Graph.GetInputDataDestinations())
470   Объявляет — const FInputDataDestination& Destination = InputDestinationKV.Value;
472   Объявляет — FOperatorID OperatorID = GetOperatorID(Destination.Node);
473   Объявляет — FGraphOperatorData::FOperatorInfo& OperatorInfo = InOutContext.GraphOperatorData.OperatorMap.FindChecked(OperatorID);
475   Если (const FAnyDataReference* DataReference = InExternalInputData.FindDataReference(Destination.Vertex.VertexName))
477     Если (IsCastable(DataReference->GetDataTypeName(), Destination.Vertex.DataTypeName))
479       Вызывает OperatorInfo.VertexData.GetInputs().SetVertex(Destination.Vertex.VertexName, *DataReference)
481     Иначе
488       Объявляет — const FInputDataVertex& GraphVertex = InExternalInputData.GetVertex(Destination.Vertex.VertexName);
490       Объявляет — FOutputDataSource Source;
491       Записывает в Source.Vertex.VertexName значение GraphVertex.VertexName
492       Записывает в Source.Vertex.DataTypeName значение GraphVertex.DataTypeName
493       Ветка препроцессора — #if WITH_EDITORONLY_DATA
494         Записывает в Source.Vertex.Metadata значение GraphVertex.Metadata
497       Вызывает AddBuildError<FInvalidConnectionDataTypeError>(InOutContext.Results.Errors, FDataEdge{Source, Destination})
500   Иначе
502     Вызывает OperatorInfo.VertexData.GetInputs().SetDefaultLiteral(Destination.Vertex.VertexName, Destination.Vertex.GetDefaultLiteral())
506 Возвращает BuildStatus
```

<a id="sym-689969"></a>

## Metasound::FOperatorBuilder::GatherInternalGraphDataReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 509 · function

```
void Metasound::FOperatorBuilder::GatherInternalGraphDataReferences(OperatorBuilder::FBuildContext & InOutContext,const TArray<const INode * > & InNodes,TMap<FGuid,FDataReferenceCollection> & OutNodeVertexData) const
```

AST с фрагментами · строки 509–524

```
511 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::GatherInternalGraphDataReferences, bVerboseTraceEvents)
512 Объявляет — using namespace DirectedGraphAlgo;
514 Перебор — for (const INode* NodePtr : InNodes)
516   Вызывает check(NodePtr)
517   Если (const FGraphOperatorData::FOperatorInfo* OpInfo = InOutContext.GraphOperatorData.OperatorMap.Find(GetOperatorID(NodePtr)))
519     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OutNodeVertexData.Emplace(NodePtr->GetInstanceID(), OpInfo->VertexData.GetOutputs().ToDataReferenceCollection());
521     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-689970"></a>

## Metasound::FOperatorBuilder::ValidateOperatorOutputsAreBound

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 526 · function

```
FOperatorBuilder::FBuildStatus Metasound::FOperatorBuilder::ValidateOperatorOutputsAreBound(const INode & InNode,const FOutputVertexInterfaceData & InVertexData) const
```

AST · строки 526–549

```
528 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::ValidateOperatorOutputsAreBound, bVerboseTraceEvents)
529 Операция — using FOutputVertexBinding = VertexDataPrivate::FOutputBinding;
531 Объявляет — FBuildStatus BuildStatus = FBuildStatus::NoError;
532 Объявляет — bool bFoundUnboundVertex = false;
533 Перебор — for (const FOutputVertexBinding& OutputBinding : InVertexData)
535   Если (!OutputBinding.IsBound())
537     Записывает в bFoundUnboundVertex значение true
538     Объявляет — const FNodeClassMetadata& Metadata = InNode.GetMetadata();
539     Вызывает UE_LOGF(LogMetaSound, Warning, "Operator for node %ls v%d.%d contains unbound output vertex %ls", *Metadata.ClassName.ToString(), Metadata.MajorVersion, Metadata.MinorVersion, *OutputBinding.GetVertex().VertexName.ToString())
543 Если (bFoundUnboundVertex)
545   Обновляет BuildStatus операцией |= с FBuildStatus::NonFatalError
548 Возвращает BuildStatus
```

<a id="sym-689971"></a>

## Metasound::FOperatorBuilder::CreateOperators

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 551 · function

```
FOperatorBuilder::FBuildStatus Metasound::FOperatorBuilder::CreateOperators(OperatorBuilder::FBuildContext & InOutContext,const TArray<const INode * > & InSortedNodes,const FInputVertexInterfaceData & InExternalInputData) const
```

AST · строки 551–658

```
553 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FOperatorBuilder::CreateOperators)
554 Операция — METASOUND_DEBUG_DECLARE_SCOPE
556 Объявляет — using namespace DirectedGraphAlgo;
558 Объявляет — bool ProfileOperators = BuilderSettings.bProfileOperators || Profiling::ProfileAllGraphs();
560 Объявляет — FBuildStatus BuildStatus;
563 Объявляет — TSortedMap<FOperatorID, FGraphOperatorData::FOperatorInfo>& OperatorMap = InOutContext.GraphOperatorData.OperatorMap;
566 Перебор — for (const INode* Node : InSortedNodes)
568   Вызывает METASOUND_DEBUG_SET_ACTIVE_NODE_SCOPE(Node)
569   Объявляет — FOperatorID OperatorID = GetOperatorID(Node);
570   Объявляет — FGraphOperatorData::FOperatorInfo& OperatorInfo = OperatorMap.FindChecked(OperatorID);
573   Ветка препроцессора — #if METASOUND_CPUPROFILERTRACE_ENABLED
575     Объявляет — TStringBuilder<256> TraceNamePtr;
576     Объявляет — const FNodeClassName& NodeClassName = Node->GetMetadata().ClassName;
577     Объявляет — const FString NodeTraceName = NodeClassName.IsValid() ? NodeClassName.ToString() : Node->GetInstanceName().ToString();
578     Операция — TraceNamePtr << "Metasound::FOperatorBuilder::CreateOperators::CreateAndBind " << NodeTraceName
579     Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_COND(*TraceNamePtr, bVerboseTraceEvents)
582   Объявляет — FBuildOperatorParams CreateParams{*Node, InOutContext.Settings, OperatorInfo.VertexData.GetInputs(), InOutContext.Environment, this, InOutContext.GraphRenderCost};
583   Объявляет — FOperatorFactorySharedRef Factory = Node->GetDefaultOperatorFactory();
584   Если (ProfileOperators && Profiling::OperatorShouldBeProfiled(Node->GetMetadata()))
586     Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::CreateOperators::CreateOperator, bVerboseTraceEvents)
588     Объявляет — TUniquePtr<FProfilingOperator> ProfilingOperatorPtr = MakeUnique<FProfilingOperator>(Factory->CreateOperator(CreateParams, InOutContext.Results), Node);
589     Вызывает check(ProfilingOperatorPtr)
590     Ветка препроцессора — #if UE_METASOUND_DEBUG_ENABLED
591       Вызывает ProfilingOperatorPtr->SetAssetMetaData(METASOUND_DEBUG_ACTIVE_ASSET_SCOPE)
594     Записывает в OperatorInfo.Operator значение MoveTemp(ProfilingOperatorPtr)
596   Иначе
598     Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::CreateOperators::CreateOperator, bVerboseTraceEvents)
599     Записывает в OperatorInfo.Operator значение Factory->CreateOperator(CreateParams, InOutContext.Results)
602   Если (!OperatorInfo.Operator.IsValid())
604     Возвращает FBuildStatus::FatalError
609   Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::CreateOperators::BindInputsAndOutputs, bVerboseTraceEvents)
612   Если (BuilderSettings.bEnableOperatorRebind)
614     Вызывает OperatorInfo.Operator->BindInputs(OperatorInfo.VertexData.GetInputs())
616   Вызывает OperatorInfo.Operator->BindOutputs(OperatorInfo.VertexData.GetOutputs())
620   Если (BuilderSettings.bValidateOperatorOutputsAreBound)
622     Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FOperatorBuilder::CreateOperators::ValidateOperatorOutputsAreBound)
624     Обновляет BuildStatus операцией |= с ValidateOperatorOutputsAreBound(*Node, OperatorInfo.VertexData.GetOutputs())
631   Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::CreateOperators::RouteOutputs, bVerboseTraceEvents)
632   Перебор — for (const TPair<FVertexName, TArray<FGraphOperatorData::FVertexDestination>>& OutputRouting : OperatorInfo.OutputConnections)
634     Объявляет — const FVertexName& VertexName = OutputRouting.Key;
636     Если (const FAnyDataReference* Ref = OperatorInfo.VertexData.GetOutputs().FindDataReference(VertexName))
638       Перебор — for (const FGraphOperatorData::FVertexDestination& Destination : OutputRouting.Value)
640         Вызывает OperatorMap.FindChecked(Destination.OperatorID).VertexData.GetInputs().SetVertex(Destination.VertexName, *Ref)
643     Иначе
649       Вызывает AddBuildError<FMissingOutputDataReferenceError>(InOutContext.Results.Errors, FOutputDataSource{*Node, Node->GetVertexInterface().GetOutputVertex(VertexName)})
651       Обновляет BuildStatus операцией |= с FBuildStatus::NonFatalError
657 Возвращает BuildStatus
```

<a id="sym-689972"></a>

## Metasound::FOperatorBuilder::GatherGraphDataReferences

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 660 · function

```
FOperatorBuilder::FBuildStatus Metasound::FOperatorBuilder::GatherGraphDataReferences(OperatorBuilder::FBuildContext & InOutContext,FVertexInterfaceData & OutVertexData) const
```

AST · строки 660–728

```
662 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_COND(Metasound::FOperatorBuilder::GatherGraphDataReferences, bVerboseTraceEvents)
663 Объявляет — using namespace OperatorBuilderPrivate;
664 Объявляет — using namespace DirectedGraphAlgo;
665 Операция — using FDestinationElement = FInputDataDestinationCollection::ElementType;
666 Операция — using FSourceElement = FOutputDataSourceCollection::ElementType;
668 Объявляет — FBuildStatus BuildStatus;
670 Перебор — for (const FDestinationElement& Element : InOutContext.Graph.GetInputDataDestinations())
672   Объявляет — bool bFoundDataReference = false;
673   Объявляет — const FInputDataDestination& InputDestination = Element.Value;
675   Объявляет — const FOperatorID OperatorID = GetOperatorID(InputDestination.Node);
676   Если (FGraphOperatorData::FOperatorInfo* OperatorInfo = InOutContext.GraphOperatorData.OperatorMap.Find(OperatorID))
678     Объявляет — FInputVertexInterfaceData& NodeInputData = OperatorInfo->VertexData.GetInputs();
679     Вызывает OperatorInfo->Operator->BindInputs(NodeInputData)
681     Если (const FAnyDataReference* DataReference = NodeInputData.FindDataReference(InputDestination.Vertex.VertexName))
683       Если (IsCastable(DataReference->GetDataTypeName(), InputDestination.Vertex.DataTypeName))
685         Записывает в bFoundDataReference значение true
686         Вызывает OutVertexData.GetInputs().SetVertex(InputDestination.Vertex.VertexName, *DataReference)
689     Вызывает InOutContext.GraphOperatorData.InputVertexMap.Emplace(InputDestination.Vertex.VertexName, OperatorID)
692   Если (!bFoundDataReference)
694     Вызывает AddBuildError<FMissingInputDataReferenceError>(InOutContext.Results.Errors, InputDestination)
695     Обновляет BuildStatus операцией |= с FBuildStatus::NonFatalError
700 Перебор — for (const FSourceElement& Element : InOutContext.Graph.GetOutputDataSources())
702   Объявляет — bool bFoundDataReference = false;
703   Объявляет — const FOutputDataSource& OutputSource = Element.Value;
705   Объявляет — const FOperatorID OperatorID = GetOperatorID(OutputSource.Node);
706   Если (const FGraphOperatorData::FOperatorInfo* OperatorInfo = InOutContext.GraphOperatorData.OperatorMap.Find(OperatorID))
708     Объявляет — const FOutputVertexInterfaceData& NodeOutputData = OperatorInfo->VertexData.GetOutputs();
709     Если (const FAnyDataReference* DataReference = NodeOutputData.FindDataReference(OutputSource.Vertex.VertexName))
711       Если (IsCastable(DataReference->GetDataTypeName() , OutputSource.Vertex.DataTypeName))
713         Записывает в bFoundDataReference значение true
714         Вызывает OutVertexData.GetOutputs().SetVertex(OutputSource.Vertex.VertexName, FAnyDataReference{*DataReference})
717     Вызывает InOutContext.GraphOperatorData.OutputVertexMap.Emplace(OutputSource.Vertex.VertexName, OperatorID)
720   Если (!bFoundDataReference)
722     Вызывает AddBuildError<FMissingOutputDataReferenceError>(InOutContext.Results.Errors, OutputSource)
723     Обновляет BuildStatus операцией |= с FBuildStatus::NonFatalError
727 Возвращает BuildStatus
```

<a id="sym-689973"></a>

## Metasound::FOperatorBuilder::GetMaxErrorLevel

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilder.cpp, строка 730 · function

```
FOperatorBuilder::FBuildStatus::EStatus Metasound::FOperatorBuilder::GetMaxErrorLevel() const
```

Выбирает возвращаемое выражение по условию BuilderSettings.bFailOnAnyError. При истинном условии вычисляется FBuildStatus::NoError, при ложном — FBuildStatus::NonFatalError.

AST · строки 730–733

```
732 Возвращает BuilderSettings.bFailOnAnyError ? FBuildStatus::NoError : FBuildStatus::NonFatalError
```

<a id="sym-689974"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilderSettings.cpp, строка 10 · function

```
const FOperatorBuilderSettings & Metasound::FOperatorBuilderSettings::GetDefaultSettings()
```

Границы Ctags · строки 10–23

```
12 Ветка препроцессора — #if UE_BUILD_SHIPPING
13   Возвращает GetDefaultShippingSettings()
14   Ветка препроцессора — #elif UE_BUILD_TEST
15     Возвращает GetDefaultTestSettings()
16     Ветка препроцессора — #elif UE_BUILD_DEVELOPMENT
17       Возвращает GetDefaultDevelopementSettings()
18       Ветка препроцессора — #elif UE_BUILD_DEBUG
19         Возвращает GetDefaultDebugSettings()
20         Ветка препроцессора — #else
21           Возвращает GetDefaultShippingSettings()
```

<a id="sym-689975"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultDebugSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilderSettings.cpp, строка 25 · function

```
const FOperatorBuilderSettings & Metasound::FOperatorBuilderSettings::GetDefaultDebugSettings()
```

Границы Ctags · строки 25–42

```
27 Объявляет — auto CreateSettings = [&]() { FOperatorBuilderSettings Settings; Settings.PruningMode = EOperatorBuilderNodePruning::None; Settings.bValidateNoCyclesInGraph = true; Settings.bValidateNoDuplicateInputs = true; Settings.bValidateVerticesExist = true; Settings.bValidateEdgeDataTypesMatch = true; Settings.bValidateOperatorOutputsAreBound = true; Settings.bFailOnAnyError = false; return Settings; };
40 Объявляет — static const FOperatorBuilderSettings DebugSettings = CreateSettings();
41 Возвращает DebugSettings
```

<a id="sym-689976"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultDebugSettings::__anon2ccaa6d10102

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilderSettings.cpp, строка 28 · function

```
Metasound::FOperatorBuilderSettings::GetDefaultDebugSettings::__anon2ccaa6d10102()
```

Лямбда AST · строки 28–38

```
27 Захват лямбды — [&]
29 Объявляет — FOperatorBuilderSettings Settings;
30 Записывает в Settings.PruningMode значение EOperatorBuilderNodePruning::None
31 Записывает в Settings.bValidateNoCyclesInGraph значение true
32 Записывает в Settings.bValidateNoDuplicateInputs значение true
33 Записывает в Settings.bValidateVerticesExist значение true
34 Записывает в Settings.bValidateEdgeDataTypesMatch значение true
35 Записывает в Settings.bValidateOperatorOutputsAreBound значение true
36 Записывает в Settings.bFailOnAnyError значение false
37 Возвращает Settings
```

<a id="sym-689977"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultDevelopementSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilderSettings.cpp, строка 44 · function

```
const FOperatorBuilderSettings & Metasound::FOperatorBuilderSettings::GetDefaultDevelopementSettings()
```

Границы Ctags · строки 44–61

```
46 Объявляет — auto CreateSettings = [&]() { FOperatorBuilderSettings Settings; Settings.PruningMode = EOperatorBuilderNodePruning::PruneNodesWithoutExternalDependency; Settings.bValidateNoCyclesInGraph = true; Settings.bValidateNoDuplicateInputs = true; Settings.bValidateVerticesExist = true; Settings.bValidateEdgeDataTypesMatch = true; Settings.bValidateOperatorOutputsAreBound = true; Settings.bFailOnAnyError = false; return Settings; };
59 Объявляет — static const FOperatorBuilderSettings DevSettings = CreateSettings();
60 Возвращает DevSettings
```

<a id="sym-689978"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultDevelopementSettings::__anon2ccaa6d10202

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilderSettings.cpp, строка 47 · function

```
Metasound::FOperatorBuilderSettings::GetDefaultDevelopementSettings::__anon2ccaa6d10202()
```

Лямбда AST · строки 47–57

```
46 Захват лямбды — [&]
48 Объявляет — FOperatorBuilderSettings Settings;
49 Записывает в Settings.PruningMode значение EOperatorBuilderNodePruning::PruneNodesWithoutExternalDependency
50 Записывает в Settings.bValidateNoCyclesInGraph значение true
51 Записывает в Settings.bValidateNoDuplicateInputs значение true
52 Записывает в Settings.bValidateVerticesExist значение true
53 Записывает в Settings.bValidateEdgeDataTypesMatch значение true
54 Записывает в Settings.bValidateOperatorOutputsAreBound значение true
55 Записывает в Settings.bFailOnAnyError значение false
56 Возвращает Settings
```

<a id="sym-689979"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultTestSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilderSettings.cpp, строка 63 · function

```
const FOperatorBuilderSettings & Metasound::FOperatorBuilderSettings::GetDefaultTestSettings()
```

Границы Ctags · строки 63–80

```
65 Объявляет — auto CreateSettings = [&]() { FOperatorBuilderSettings Settings; Settings.PruningMode = EOperatorBuilderNodePruning::PruneNodesWithoutExternalDependency; Settings.bValidateNoCyclesInGraph = false; Settings.bValidateNoDuplicateInputs = false; Settings.bValidateVerticesExist = false; Settings.bValidateEdgeDataTypesMatch = false; Settings.bValidateOperatorOutputsAreBound = false; Settings.bFailOnAnyError = false; return Settings; };
78 Объявляет — static const FOperatorBuilderSettings TestSettings = CreateSettings();
79 Возвращает TestSettings
```

<a id="sym-689980"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultTestSettings::__anon2ccaa6d10302

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilderSettings.cpp, строка 66 · function

```
Metasound::FOperatorBuilderSettings::GetDefaultTestSettings::__anon2ccaa6d10302()
```

Лямбда AST · строки 66–76

```
65 Захват лямбды — [&]
67 Объявляет — FOperatorBuilderSettings Settings;
68 Записывает в Settings.PruningMode значение EOperatorBuilderNodePruning::PruneNodesWithoutExternalDependency
69 Записывает в Settings.bValidateNoCyclesInGraph значение false
70 Записывает в Settings.bValidateNoDuplicateInputs значение false
71 Записывает в Settings.bValidateVerticesExist значение false
72 Записывает в Settings.bValidateEdgeDataTypesMatch значение false
73 Записывает в Settings.bValidateOperatorOutputsAreBound значение false
74 Записывает в Settings.bFailOnAnyError значение false
75 Возвращает Settings
```

<a id="sym-689981"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultShippingSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilderSettings.cpp, строка 82 · function

```
const FOperatorBuilderSettings & Metasound::FOperatorBuilderSettings::GetDefaultShippingSettings()
```

Границы Ctags · строки 82–99

```
84 Объявляет — auto CreateSettings = [&]() { FOperatorBuilderSettings Settings; Settings.PruningMode = EOperatorBuilderNodePruning::PruneNodesWithoutExternalDependency; Settings.bValidateNoCyclesInGraph = false; Settings.bValidateNoDuplicateInputs = false; Settings.bValidateVerticesExist = false; Settings.bValidateEdgeDataTypesMatch = false; Settings.bValidateOperatorOutputsAreBound = false; Settings.bFailOnAnyError = false; return Settings; };
97 Объявляет — static const FOperatorBuilderSettings ShippingSettings = CreateSettings();
98 Возвращает ShippingSettings
```

<a id="sym-689982"></a>

## Metasound::FOperatorBuilderSettings::GetDefaultShippingSettings::__anon2ccaa6d10402

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorBuilderSettings.cpp, строка 85 · function

```
Metasound::FOperatorBuilderSettings::GetDefaultShippingSettings::__anon2ccaa6d10402()
```

Лямбда AST · строки 85–95

```
84 Захват лямбды — [&]
86 Объявляет — FOperatorBuilderSettings Settings;
87 Записывает в Settings.PruningMode значение EOperatorBuilderNodePruning::PruneNodesWithoutExternalDependency
88 Записывает в Settings.bValidateNoCyclesInGraph значение false
89 Записывает в Settings.bValidateNoDuplicateInputs значение false
90 Записывает в Settings.bValidateVerticesExist значение false
91 Записывает в Settings.bValidateEdgeDataTypesMatch значение false
92 Записывает в Settings.bValidateOperatorOutputsAreBound значение false
93 Записывает в Settings.bFailOnAnyError значение false
94 Возвращает Settings
```

<a id="sym-689983"></a>

## Metasound::MetasoundOperatorInterfacePrivate::WarnMissingBindImplementation

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorInterface.cpp, строка 33 · function

```
void Metasound::MetasoundOperatorInterfacePrivate::WarnMissingBindImplementation()
```

AST · строки 33–45

```
35 Если (!bHasWarnedMissingBindImplementation)
37   Записывает в bHasWarnedMissingBindImplementation значение true
38   Вызывает UE_LOGF(LogMetaSound, Warning, "One or more MetaSound IOperator derived classes have not overridden the BindInputs(...) and/or BindOutputs(...) methods. Please override these methods and ensure that the IOperator derived class conforms to the most recent IOperator API. Enable console variable au.MetaSound.Debug.EnableOperatorMissingOverrideLog for additional information in logs.")
41 Если (bEnableMetaSoundOperatorMissingOverrideLog)
43   Вызывает UE_LOGF(LogMetaSound, Warning, "MetaSound Node %ls produced IOperator which does not override BindInputs(...) or BindOutputs(...). Please override these methods and ensure that the IOperator derived class conforms to the most recent IOperator API.", METASOUND_DEBUG_ACTIVE_NODE_NAME)
```

<a id="sym-689984"></a>

## Metasound::IOperator::GetInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorInterface.cpp, строка 48 · function

```
FDataReferenceCollection Metasound::IOperator::GetInputs() const
```

Возвращает результат FDataReferenceCollection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FDataReferenceCollection()
```

<a id="sym-689985"></a>

## Metasound::IOperator::GetOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorInterface.cpp, строка 53 · function

```
FDataReferenceCollection Metasound::IOperator::GetOutputs() const
```

Возвращает результат FDataReferenceCollection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FDataReferenceCollection()
```

<a id="sym-689986"></a>

## Metasound::IOperator::Bind

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorInterface.cpp, строка 58 · function

```
void Metasound::IOperator::Bind(FVertexInterfaceData & InVertexData) const
```

AST с фрагментами · строки 58–64

```
60 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InVertexData.GetInputs().Set(GetInputs());
62 Вызывает InVertexData.GetOutputs().Set(GetOutputs())
63 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-689987"></a>

## Metasound::IOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorInterface.cpp, строка 67 · function

```
void Metasound::IOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 67–77

```
69 Вызывает MetasoundOperatorInterfacePrivate::WarnMissingBindImplementation()
71 Объявляет — FVertexInterfaceData Data;
72 Записывает в Data.GetInputs() значение InVertexData
73 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Bind(Data);
75 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InVertexData = Data.GetInputs();
```

<a id="sym-689988"></a>

## Metasound::IOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorInterface.cpp, строка 79 · function

```
void Metasound::IOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 79–89

```
81 Вызывает MetasoundOperatorInterfacePrivate::WarnMissingBindImplementation()
83 Объявляет — FVertexInterfaceData Data;
84 Записывает в Data.GetOutputs() значение InVertexData
85 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Bind(Data);
87 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InVertexData = Data.GetOutputs();
```

<a id="sym-689989"></a>

## Metasound::FOperatorSettings::FOperatorSettings

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorSettings.cpp, строка 23 · function

```
Metasound::FOperatorSettings::FOperatorSettings(FSampleRate InSampleRate,float InTargetBlockRate)
```

AST · строки 23–27

```
25 Вызывает SetSampleRate(InSampleRate)
26 Вызывает SetTargetBlockRate(InTargetBlockRate)
```

<a id="sym-689990"></a>

## Metasound::FOperatorSettings::SetSampleRate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorSettings.cpp, строка 29 · function

```
void Metasound::FOperatorSettings::SetSampleRate(FSampleRate InSampleRate)
```

AST · строки 29–44

```
31 Объявляет — using namespace MetasoundOperatorSettingsPrivate;
33 Если (ensureMsgf(InSampleRate > 0, TEXT("Invalid sample rate %d. Defaulting to %f"), InSampleRate, DefaultSampleRate))
35   Записывает в SampleRate значение InSampleRate
37 Иначе
39   Записывает в SampleRate значение DefaultSampleRate
43 Вызывает Update()
```

<a id="sym-689991"></a>

## Metasound::FOperatorSettings::SetTargetBlockRate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorSettings.cpp, строка 46 · function

```
void Metasound::FOperatorSettings::SetTargetBlockRate(float InTargetBlockRate)
```

AST · строки 46–61

```
48 Объявляет — using namespace MetasoundOperatorSettingsPrivate;
50 Если (ensureMsgf(InTargetBlockRate >= MinimumTargetBlockRate, TEXT("Invalid block rate %f. Defaulting to %f"), InTargetBlockRate, MinimumTargetBlockRate))
52   Записывает в TargetBlockRate значение InTargetBlockRate
54 Иначе
56   Записывает в TargetBlockRate значение MinimumTargetBlockRate
60 Вызывает Update()
```

<a id="sym-689992"></a>

## Metasound::FOperatorSettings::GetTargetBlockRate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorSettings.cpp, строка 63 · function

```
float Metasound::FOperatorSettings::GetTargetBlockRate() const
```

AST · строки 63–66

```
65 Возвращает TargetBlockRate
```

<a id="sym-689993"></a>

## Metasound::FOperatorSettings::GetActualBlockRate

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorSettings.cpp, строка 68 · function

```
float Metasound::FOperatorSettings::GetActualBlockRate() const
```

AST · строки 68–71

```
70 Возвращает ActualBlockRate
```

<a id="sym-689994"></a>

## Metasound::FOperatorSettings::Update

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorSettings.cpp, строка 73 · function

```
void Metasound::FOperatorSettings::Update()
```

AST · строки 73–93

```
75 Объявляет — using namespace MetasoundOperatorSettingsPrivate;
78 Вызывает check(MinimumNumFramesPerBlock > 0)
81 Объявляет — float TargetNumFramesPerBlock = SampleRate / FMath::Max(TargetBlockRate, MinimumTargetBlockRate);
83 Записывает в NumFramesPerBlock значение RoundToAligned(FloatAlignment, FMath::RoundToInt(TargetNumFramesPerBlock))
87 Вызывает checkf(RoundToAligned(FloatAlignment, MinimumNumFramesPerBlock) == MinimumNumFramesPerBlock, TEXT("MinimumNumFramesPerBlock (%d) is not aligned to required buffer alignment (%d)"), MinimumNumFramesPerBlock, FloatAlignment)
88 Вызывает checkf(RoundToAligned(FloatAlignment, MaximumNumFramesPerBlock) == MaximumNumFramesPerBlock, TEXT("MaximumNumFramesPerBlock (%d) is not aligned to required buffer alignment (%d)"), MaximumNumFramesPerBlock, FloatAlignment)
90 Записывает в NumFramesPerBlock значение FMath::Clamp(NumFramesPerBlock, MinimumNumFramesPerBlock, MaximumNumFramesPerBlock)
92 Записывает в ActualBlockRate значение SampleRate / static_cast<float>(NumFramesPerBlock)
```

<a id="sym-689995"></a>

## Metasound::FOperatorSettings::RoundToAligned

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorSettings.cpp, строка 95 · function

```
int32 Metasound::FOperatorSettings::RoundToAligned(int32 Alignment,int32 InNum) const
```

AST · строки 95–106

```
97 Вызывает check(Alignment > 0)
101 Объявляет — int32 AlignedNum = InNum + (Alignment / 2);
103 Записывает в AlignedNum значение AlignedNum - (AlignedNum % Alignment)
105 Возвращает AlignedNum
```

<a id="sym-689996"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorSettings.cpp, строка 108 · function

```
bool Metasound::operator <(const FOperatorSettings & InLHS,const FOperatorSettings & InRHS)
```

AST · строки 108–123

```
110 Если (InLHS.SampleRate < InRHS.SampleRate)
112   Возвращает true
114 Иначе
114   Если (InRHS.SampleRate < InLHS.SampleRate)
116     Возвращает false
122 Возвращает InLHS.NumFramesPerBlock < InRHS.NumFramesPerBlock
```

<a id="sym-689997"></a>

## Metasound::FOperatorSettings::ToString

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorSettings.cpp, строка 125 · function

```
FString Metasound::FOperatorSettings::ToString() const
```

AST · строки 125–128

```
127 Возвращает FString::Printf(TEXT("SampleRate:%d BlockSize:%d"), SampleRate, NumFramesPerBlock)
```

<a id="sym-689998"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundOperatorSettings.cpp, строка 130 · function

```
bool Metasound::operator ==(const FOperatorSettings & InLHS,const FOperatorSettings & InRHS)
```

AST · строки 130–135

```
134 Возвращает (InLHS.SampleRate == InRHS.SampleRate) && (InLHS.NumFramesPerBlock == InRHS.NumFramesPerBlock)
```

<a id="sym-689999"></a>

## Metasound::FPolyRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundPolymorphic.cpp, строка 7 · function

```
FPolyRegistry & Metasound::FPolyRegistry::Get()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FPolyRegistry Instance;
10 Возвращает Instance
```

<a id="sym-690000"></a>

## Metasound::FPolyRegistry::Register

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/Private/MetasoundPolymorphic.cpp, строка 13 · function

```
void Metasound::FPolyRegistry::Register(const FPolyTypeInfo & Info)
```

Передаёт управление Map.Add с аргументами Info.TypeName, Info. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Map.Add(Info.TypeName, Info)
```

