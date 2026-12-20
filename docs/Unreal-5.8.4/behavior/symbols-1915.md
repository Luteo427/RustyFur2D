# Записи 1914001–1915000

[По модулям](README.md) · [Предыдущий том](symbols-1914.md) · [Следующий том](symbols-1916.md)

<a id="sym-1914001"></a>

## llvm::MapVector::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 91 · function

```
std::pair<iterator,bool> llvm::MapVector::insert(const std::pair<KeyT,ValueT> & KV)
```

AST · строки 91–101

```
92 Объявляет — std::pair<KeyT, unsigned> Pair = std::make_pair(KV.first, 0);
93 Объявляет — std::pair<typename MapType::iterator, bool> Result = Map.insert(Pair);
94 Объявляет — unsigned &I = Result.first->second;
95 Если (Result.second)
96   Вызывает Vector.push_back(std::make_pair(KV.first, KV.second))
97   Записывает в I значение Vector.size() - 1
98   Возвращает std::make_pair(std::prev(end()), true)
100 Возвращает std::make_pair(begin() + I, false)
```

<a id="sym-1914002"></a>

## llvm::MapVector::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 103 · function

```
size_type llvm::MapVector::count(const KeyT & Key) const
```

AST · строки 103–106

```
104 Объявляет — typename MapType::const_iterator Pos = Map.find(Key);
105 Возвращает Pos == Map.end()? 0 : 1
```

<a id="sym-1914003"></a>

## llvm::MapVector::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 108 · function

```
iterator llvm::MapVector::find(const KeyT & Key)
```

AST · строки 108–112

```
109 Объявляет — typename MapType::const_iterator Pos = Map.find(Key);
110 Возвращает Pos == Map.end()? Vector.end() : (Vector.begin() + Pos->second)
```

<a id="sym-1914004"></a>

## llvm::MapVector::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 114 · function

```
const_iterator llvm::MapVector::find(const KeyT & Key) const
```

AST · строки 114–118

```
115 Объявляет — typename MapType::const_iterator Pos = Map.find(Key);
116 Возвращает Pos == Map.end()? Vector.end() : (Vector.begin() + Pos->second)
```

<a id="sym-1914005"></a>

## llvm::MapVector::pop_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 121 · function

```
void llvm::MapVector::pop_back()
```

AST · строки 121–125

```
122 Объявляет — typename MapType::iterator Pos = Map.find(Vector.back().first);
123 Вызывает Map.erase(Pos)
124 Вызывает Vector.pop_back()
```

<a id="sym-1914006"></a>

## llvm::MapVector::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 134 · function

```
VectorType::iterator llvm::MapVector::erase(typename VectorType::iterator Iterator)
```

AST · строки 134–148

```
135 Вызывает Map.erase(Iterator->first)
136 Объявляет — auto Next = Vector.erase(Iterator);
137 Если (Next == Vector.end())
138   Возвращает Next
141 Объявляет — size_t Index = Next - Vector.begin();
142 Перебор — for (auto &I : Map)
143   Вызывает assert(I.second != Index && "Index was already erased!")
144   Если (I.second > Index)
145     Операция — --I.second
147 Возвращает Next
```

<a id="sym-1914007"></a>

## llvm::MapVector::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 153 · function

```
size_type llvm::MapVector::erase(const KeyT & Key)
```

AST · строки 153–159

```
154 Объявляет — auto Iterator = find(Key);
155 Если (Iterator == end())
156   Возвращает 0
157 Вызывает erase(Iterator)
158 Возвращает 1
```

<a id="sym-1914008"></a>

## llvm::MapVector::remove_if

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 165 · prototype

```
void llvm::MapVector::remove_if(Predicate Pred)
```

Комментарий исходника

```
\brief Remove the elements that match the predicate.

Erase all elements that match \c Pred in a single pass.  Takes linear
time.
```

<a id="sym-1914009"></a>

## llvm::MapVector::remove_if

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/MapVector.h, строка 170 · function

```
void llvm::MapVector::remove_if(Function Pred)
```

AST · строки 170–188

```
171 Объявляет — auto O = Vector.begin();
172 Цикл — for (auto I = O, E = Vector.end(); I != E; ++I)
173   Если (Pred(*I))
175     Вызывает Map.erase(I->first)
176     Переходит к следующей итерации — continue;
179   Если (I != O)
181     Записывает в *O значение std::move(*I)
182     Записывает в Map[O->first] значение O - Vector.begin()
184   Операция — ++O
187 Вызывает Vector.erase(O, Vector.end())
```

<a id="sym-1914010"></a>

## llvm::Optional::Optional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 35 · function

```
llvm::Optional::Optional(NoneType)
```

AST · строки 35–35

```
35 Инициализирует — : hasVal(false)
35 Пустое тело функции.
```

<a id="sym-1914011"></a>

## llvm::Optional::Optional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 36 · function

```
llvm::Optional::Optional()
```

AST · строки 36–36

```
36 Инициализирует — : hasVal(false)
36 Пустое тело функции.
```

<a id="sym-1914012"></a>

## llvm::Optional::Optional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 37 · function

```
llvm::Optional::Optional(const T & y)
```

AST · строки 37–39

```
37 Инициализирует — : hasVal(true)
38 Операция — new (storage.buffer) T(y)
```

<a id="sym-1914013"></a>

## llvm::Optional::Optional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 40 · function

```
llvm::Optional::Optional(const Optional & O)
```

AST · строки 40–43

```
40 Инициализирует — : hasVal(O.hasVal)
41 Если (hasVal)
42   Операция — new (storage.buffer) T(*O)
```

<a id="sym-1914014"></a>

## llvm::Optional::Optional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 45 · function

```
llvm::Optional::Optional(T && y)
```

AST · строки 45–47

```
45 Инициализирует — : hasVal(true)
46 Операция — new (storage.buffer) T(std::forward<T>(y))
```

<a id="sym-1914015"></a>

## llvm::Optional::Optional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 48 · function

```
llvm::Optional::Optional(Optional<T> && O)
```

AST · строки 48–53

```
48 Инициализирует — : hasVal(O)
49 Если (O)
50   Операция — new (storage.buffer) T(std::move(*O))
51   Вызывает O.reset()
```

<a id="sym-1914016"></a>

## llvm::Optional::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 54 · function

```
Optional & llvm::Optional::operator =(T && y)
```

Границы Ctags · строки 54–62

```
55 Если (hasVal)
56   Записывает в **this значение std::move(y)
57 Иначе
58   Операция — new (storage.buffer) T(std::move(y))
59   Записывает в hasVal значение true
61 Возвращает *this
```

<a id="sym-1914017"></a>

## llvm::Optional::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 63 · function

```
Optional & llvm::Optional::operator =(Optional && O)
```

Границы Ctags · строки 63–71

```
64 Если (!O)
65   Вызывает reset()
66 Иначе
67   Записывает в *this значение std::move(*O)
68   Вызывает O.reset()
70 Возвращает *this
```

<a id="sym-1914018"></a>

## llvm::Optional::emplace

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 75 · function

```
void llvm::Optional::emplace(ArgTypes &&...Args)
```

AST · строки 75–79

```
76 Вызывает reset()
77 Записывает в hasVal значение true
78 Операция — new (storage.buffer) T(std::forward<ArgTypes>(Args)...)
```

<a id="sym-1914019"></a>

## llvm::Optional::create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 81 · function

```
Optional llvm::Optional::create(const T * y)
```

AST · строки 81–83

```
82 Возвращает y ? Optional(*y) : Optional()
```

<a id="sym-1914020"></a>

## llvm::Optional::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 90 · function

```
Optional & llvm::Optional::operator =(const T & y)
```

Границы Ctags · строки 90–98

```
91 Если (hasVal)
92   Записывает в **this значение y
93 Иначе
94   Операция — new (storage.buffer) T(y)
95   Записывает в hasVal значение true
97 Возвращает *this
```

<a id="sym-1914021"></a>

## llvm::Optional::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 100 · function

```
Optional & llvm::Optional::operator =(const Optional & O)
```

Границы Ctags · строки 100–106

```
101 Если (!O)
102   Вызывает reset()
103 Иначе
104   Записывает в *this значение *O
105 Возвращает *this
```

<a id="sym-1914022"></a>

## llvm::Optional::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 108 · function

```
void llvm::Optional::reset()
```

AST · строки 108–113

```
109 Если (hasVal)
110   Вызывает (**this).~T()
111   Записывает в hasVal значение false
```

<a id="sym-1914023"></a>

## llvm::Optional::~Optional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 115 · function

```
llvm::Optional::~Optional()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–117

```
116 Вызывает reset()
```

<a id="sym-1914024"></a>

## llvm::Optional::getPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 119 · function

```
const T * llvm::Optional::getPointer() const
```

AST · строки 119–119

```
119 Вызывает assert(hasVal)
119 Возвращает reinterpret_cast<const T*>(storage.buffer)
```

<a id="sym-1914025"></a>

## llvm::Optional::getPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 120 · function

```
T * llvm::Optional::getPointer()
```

AST · строки 120–120

```
120 Вызывает assert(hasVal)
120 Возвращает reinterpret_cast<T*>(storage.buffer)
```

<a id="sym-1914026"></a>

## llvm::Optional::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 121 · function

```
const T & llvm::Optional::getValue() const
```

Границы Ctags · строки 121–121

```
121 Вызывает assert(hasVal)
121 Возвращает *getPointer()
```

<a id="sym-1914027"></a>

## llvm::Optional::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 122 · function

```
T & llvm::Optional::getValue()
```

Границы Ctags · строки 122–122

```
122 Вызывает assert(hasVal)
122 Возвращает *getPointer()
```

<a id="sym-1914028"></a>

## llvm::Optional::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 124 · function

```
llvm::Optional::operator bool() const
```

Границы Ctags · строки 124–124

```
124 Возвращает hasVal
```

<a id="sym-1914029"></a>

## llvm::Optional::hasValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 125 · function

```
bool llvm::Optional::hasValue() const
```

AST · строки 125–125

```
125 Возвращает hasVal
```

<a id="sym-1914030"></a>

## llvm::Optional::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 126 · function

```
const T * llvm::Optional::operator ->() const
```

Возвращает результат getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает getPointer()
```

<a id="sym-1914031"></a>

## llvm::Optional::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 127 · function

```
T * llvm::Optional::operator ->()
```

Возвращает результат getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает getPointer()
```

<a id="sym-1914032"></a>

## llvm::Optional::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 128 · function

```
const T & llvm::Optional::operator *() const
```

Границы Ctags · строки 128–128

```
128 Вызывает assert(hasVal)
128 Возвращает *getPointer()
```

<a id="sym-1914033"></a>

## llvm::Optional::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 129 · function

```
T & llvm::Optional::operator *()
```

Границы Ctags · строки 129–129

```
129 Вызывает assert(hasVal)
129 Возвращает *getPointer()
```

<a id="sym-1914034"></a>

## llvm::Optional::getValueOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 132 · function

```
LLVM_CONSTEXPR T llvm::Optional::getValueOr(U && value) const
```

Границы Ctags · строки 132–134

```
133 Возвращает hasValue() ? getValue() : std::forward<U>(value)
```

<a id="sym-1914035"></a>

## llvm::Optional::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 137 · function

```
T && llvm::Optional::getValue()
```

Границы Ctags · строки 137–137

```
137 Вызывает assert(hasVal)
137 Возвращает std::move(*getPointer())
```

<a id="sym-1914036"></a>

## llvm::Optional::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 138 · function

```
T && llvm::Optional::operator *()
```

Границы Ctags · строки 138–138

```
138 Вызывает assert(hasVal)
138 Возвращает std::move(*getPointer())
```

<a id="sym-1914037"></a>

## llvm::Optional::getValueOr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 141 · function

```
T llvm::Optional::getValueOr(U && value)
```

AST · строки 141–143

```
142 Возвращает hasValue() ? std::move(getValue()) : std::forward<U>(value)
```

<a id="sym-1914038"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 160 · prototype

```
void llvm::operator ==(const Optional<T> & X,const Optional<U> & Y)
```

Комментарий исходника

```
\brief Poison comparison between two \c Optional objects. Clients needs to
explicitly compare the underlying values and account for empty \c Optional
objects.

This routine will never be defined. It returns \c void to help diagnose
errors at compile time.
```

<a id="sym-1914039"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 169 · prototype

```
void llvm::operator !=(const Optional<T> & X,const Optional<U> & Y)
```

Комментарий исходника

```
\brief Poison comparison between two \c Optional objects. Clients needs to
explicitly compare the underlying values and account for empty \c Optional
objects.

This routine will never be defined. It returns \c void to help diagnose
errors at compile time.
```

<a id="sym-1914040"></a>

## llvm::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 178 · prototype

```
void llvm::operator <(const Optional<T> & X,const Optional<U> & Y)
```

Комментарий исходника

```
\brief Poison comparison between two \c Optional objects. Clients needs to
explicitly compare the underlying values and account for empty \c Optional
objects.

This routine will never be defined. It returns \c void to help diagnose
errors at compile time.
```

<a id="sym-1914041"></a>

## llvm::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 187 · prototype

```
void llvm::operator <=(const Optional<T> & X,const Optional<U> & Y)
```

Комментарий исходника

```
\brief Poison comparison between two \c Optional objects. Clients needs to
explicitly compare the underlying values and account for empty \c Optional
objects.

This routine will never be defined. It returns \c void to help diagnose
errors at compile time.
```

<a id="sym-1914042"></a>

## llvm::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 196 · prototype

```
void llvm::operator >=(const Optional<T> & X,const Optional<U> & Y)
```

Комментарий исходника

```
\brief Poison comparison between two \c Optional objects. Clients needs to
explicitly compare the underlying values and account for empty \c Optional
objects.

This routine will never be defined. It returns \c void to help diagnose
errors at compile time.
```

<a id="sym-1914043"></a>

## llvm::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Optional.h, строка 205 · prototype

```
void llvm::operator >(const Optional<T> & X,const Optional<U> & Y)
```

Комментарий исходника

```
\brief Poison comparison between two \c Optional objects. Clients needs to
explicitly compare the underlying values and account for empty \c Optional
objects.

This routine will never be defined. It returns \c void to help diagnose
errors at compile time.
```

<a id="sym-1914044"></a>

## llvm::PackedVectorBase::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 30 · function

```
T llvm::PackedVectorBase::getValue(const BitVectorTy & Bits,unsigned Idx)
```

AST · строки 30–35

```
31 Объявляет — T val = T();
32 Цикл — for (unsigned i = 0; i != BitNum; ++i)
33   Записывает в val значение T(val | ((Bits[(Idx << (BitNum-1)) + i] ? 1UL : 0UL) << i))
34 Возвращает val
```

<a id="sym-1914045"></a>

## llvm::PackedVectorBase::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 37 · function

```
void llvm::PackedVectorBase::setValue(BitVectorTy & Bits,unsigned Idx,T val)
```

AST · строки 37–41

```
38 Вызывает assert((val >> BitNum) == 0 && "value is too big")
39 Цикл — for (unsigned i = 0; i != BitNum; ++i)
40   Записывает в Bits[(Idx << (BitNum-1)) + i] значение val & (T(1) << i)
```

<a id="sym-1914046"></a>

## llvm::PackedVectorBase::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 47 · function

```
T llvm::PackedVectorBase::getValue(const BitVectorTy & Bits,unsigned Idx)
```

AST · строки 47–54

```
48 Объявляет — T val = T();
49 Цикл — for (unsigned i = 0; i != BitNum-1; ++i)
50   Записывает в val значение T(val | ((Bits[(Idx << (BitNum-1)) + i] ? 1UL : 0UL) << i))
51 Если (Bits[(Idx << (BitNum-1)) + BitNum-1])
52   Записывает в val значение ~val
53 Возвращает val
```

<a id="sym-1914047"></a>

## llvm::PackedVectorBase::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 56 · function

```
void llvm::PackedVectorBase::setValue(BitVectorTy & Bits,unsigned Idx,T val)
```

AST · строки 56–64

```
57 Если (val < 0)
58   Записывает в val значение ~val
59   Вызывает Bits.set((Idx << (BitNum-1)) + BitNum-1)
61 Вызывает assert((val >> (BitNum-1)) == 0 && "value is too big")
62 Цикл — for (unsigned i = 0; i != BitNum-1; ++i)
63   Записывает в Bits[(Idx << (BitNum-1)) + i] значение val & (T(1) << i)
```

<a id="sym-1914048"></a>

## llvm::PackedVector::reference::reference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 86 · prototype

```
llvm::PackedVector::reference::reference()
```

Реализация для этой записи пока не установлена.

<a id="sym-1914049"></a>

## llvm::PackedVector::reference::reference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 88 · function

```
llvm::PackedVector::reference::reference(PackedVector & vec,unsigned idx)
```

AST · строки 88–88

```
88 Инициализирует — : Vec(vec), Idx(idx)
88 Пустое тело функции.
```

<a id="sym-1914050"></a>

## llvm::PackedVector::reference::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 90 · function

```
reference & llvm::PackedVector::reference::operator =(T val)
```

Границы Ctags · строки 90–93

```
91 Вызывает Vec.setValue(Vec.Bits, Idx, val)
92 Возвращает *this
```

<a id="sym-1914051"></a>

## llvm::PackedVector::reference::operator T

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 94 · function

```
llvm::PackedVector::reference::operator T() const
```

Возвращает результат Vec.getValue с аргументами Vec.Bits, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–96

```
95 Возвращает Vec.getValue(Vec.Bits, Idx)
```

<a id="sym-1914052"></a>

## llvm::PackedVector::PackedVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 99 · function

```
llvm::PackedVector::PackedVector()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1914053"></a>

## llvm::PackedVector::PackedVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 100 · function

```
llvm::PackedVector::PackedVector(unsigned size)
```

AST · строки 100–100

```
100 Инициализирует — : Bits(size << (BitNum-1))
100 Пустое тело функции.
```

<a id="sym-1914054"></a>

## llvm::PackedVector::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 102 · function

```
bool llvm::PackedVector::empty() const
```

Возвращает результат Bits.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает Bits.empty()
```

<a id="sym-1914055"></a>

## llvm::PackedVector::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 104 · function

```
unsigned llvm::PackedVector::size() const
```

AST · строки 104–104

```
104 Возвращает Bits.size() >> (BitNum-1)
```

<a id="sym-1914056"></a>

## llvm::PackedVector::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 106 · function

```
void llvm::PackedVector::clear()
```

Передаёт управление Bits.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает Bits.clear()
```

<a id="sym-1914057"></a>

## llvm::PackedVector::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 108 · function

```
void llvm::PackedVector::resize(unsigned N)
```

AST · строки 108–108

```
108 Вызывает Bits.resize(N << (BitNum-1))
```

<a id="sym-1914058"></a>

## llvm::PackedVector::reserve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 110 · function

```
void llvm::PackedVector::reserve(unsigned N)
```

AST · строки 110–110

```
110 Вызывает Bits.reserve(N << (BitNum-1))
```

<a id="sym-1914059"></a>

## llvm::PackedVector::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 112 · function

```
PackedVector & llvm::PackedVector::reset()
```

Границы Ctags · строки 112–115

```
113 Вызывает Bits.reset()
114 Возвращает *this
```

<a id="sym-1914060"></a>

## llvm::PackedVector::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 117 · function

```
void llvm::PackedVector::push_back(T val)
```

AST · строки 117–120

```
118 Вызывает resize(size()+1)
119 Записывает в (*this)[size()-1] значение val
```

<a id="sym-1914061"></a>

## llvm::PackedVector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 122 · function

```
reference llvm::PackedVector::operator [](unsigned Idx)
```

Возвращает результат reference с аргументами *this, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–124

```
123 Возвращает reference(*this, Idx)
```

<a id="sym-1914062"></a>

## llvm::PackedVector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 126 · function

```
T llvm::PackedVector::operator [](unsigned Idx) const
```

Возвращает результат base::getValue с аргументами Bits, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–128

```
127 Возвращает base::getValue(Bits, Idx)
```

<a id="sym-1914063"></a>

## llvm::PackedVector::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 130 · function

```
bool llvm::PackedVector::operator ==(const PackedVector & RHS) const
```

Результат определяет оператор == для левого операнда Bits и правого операнда RHS.Bits.

AST · строки 130–132

```
131 Возвращает Bits == RHS.Bits
```

<a id="sym-1914064"></a>

## llvm::PackedVector::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 134 · function

```
bool llvm::PackedVector::operator !=(const PackedVector & RHS) const
```

Результат определяет оператор != для левого операнда Bits и правого операнда RHS.Bits.

AST · строки 134–136

```
135 Возвращает Bits != RHS.Bits
```

<a id="sym-1914065"></a>

## llvm::PackedVector::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 138 · function

```
PackedVector & llvm::PackedVector::operator |=(const PackedVector & RHS)
```

Границы Ctags · строки 138–141

```
139 Обновляет Bits операцией |= с RHS.Bits
140 Возвращает *this
```

<a id="sym-1914066"></a>

## llvm::PackedVector::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PackedVector.h, строка 143 · function

```
void llvm::PackedVector::swap(PackedVector & RHS)
```

Передаёт управление Bits.swap с аргументами RHS.Bits. Сам вызов записан как отдельная инструкция.

AST · строки 143–145

```
144 Вызывает Bits.swap(RHS.Bits)
```

<a id="sym-1914067"></a>

## llvm::PointerIntPair::PointerIntPair

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 66 · function

```
llvm::PointerIntPair::PointerIntPair()
```

AST · строки 66–66

```
66 Инициализирует — : Value(0)
66 Пустое тело функции.
```

<a id="sym-1914068"></a>

## llvm::PointerIntPair::PointerIntPair

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 67 · function

```
llvm::PointerIntPair::PointerIntPair(PointerTy PtrVal,IntType IntVal)
```

Передаёт управление setPointerAndInt с аргументами PtrVal, IntVal. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает setPointerAndInt(PtrVal, IntVal)
```

<a id="sym-1914069"></a>

## llvm::PointerIntPair::PointerIntPair

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 70 · function

```
llvm::PointerIntPair::PointerIntPair(PointerTy PtrVal)
```

Передаёт управление initWithPointer с аргументами PtrVal. Сам вызов записан как отдельная инструкция.

AST · строки 70–72

```
71 Вызывает initWithPointer(PtrVal)
```

<a id="sym-1914070"></a>

## llvm::PointerIntPair::getPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 74 · function

```
PointerTy llvm::PointerIntPair::getPointer() const
```

AST · строки 74–77

```
75 Возвращает PtrTraits::getFromVoidPointer( reinterpret_cast<void*>(Value & PointerBitMask))
```

<a id="sym-1914071"></a>

## llvm::PointerIntPair::getInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 79 · function

```
IntType llvm::PointerIntPair::getInt() const
```

AST · строки 79–81

```
80 Возвращает (IntType)((Value >> IntShift) & IntMask)
```

<a id="sym-1914072"></a>

## llvm::PointerIntPair::setPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 83 · function

```
void llvm::PointerIntPair::setPointer(PointerTy PtrVal)
```

AST · строки 83–90

```
84 Объявляет — intptr_t PtrWord = reinterpret_cast<intptr_t>(PtrTraits::getAsVoidPointer(PtrVal));
86 Вызывает assert((PtrWord & ~PointerBitMask) == 0 && "Pointer is not sufficiently aligned")
89 Записывает в Value значение PtrWord | (Value & ~PointerBitMask)
```

<a id="sym-1914073"></a>

## llvm::PointerIntPair::setInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 92 · function

```
void llvm::PointerIntPair::setInt(IntType IntVal)
```

AST · строки 92–99

```
93 Объявляет — intptr_t IntWord = static_cast<intptr_t>(IntVal);
94 Вызывает assert((IntWord & ~IntMask) == 0 && "Integer too large for field")
97 Обновляет Value операцией &= с ~ShiftedIntMask
98 Обновляет Value операцией |= с IntWord << IntShift
```

<a id="sym-1914074"></a>

## llvm::PointerIntPair::initWithPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 101 · function

```
void llvm::PointerIntPair::initWithPointer(PointerTy PtrVal)
```

AST · строки 101–107

```
102 Объявляет — intptr_t PtrWord = reinterpret_cast<intptr_t>(PtrTraits::getAsVoidPointer(PtrVal));
104 Вызывает assert((PtrWord & ~PointerBitMask) == 0 && "Pointer is not sufficiently aligned")
106 Записывает в Value значение PtrWord
```

<a id="sym-1914075"></a>

## llvm::PointerIntPair::setPointerAndInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 109 · function

```
void llvm::PointerIntPair::setPointerAndInt(PointerTy PtrVal,IntType IntVal)
```

AST · строки 109–118

```
110 Объявляет — intptr_t PtrWord = reinterpret_cast<intptr_t>(PtrTraits::getAsVoidPointer(PtrVal));
112 Вызывает assert((PtrWord & ~PointerBitMask) == 0 && "Pointer is not sufficiently aligned")
114 Объявляет — intptr_t IntWord = static_cast<intptr_t>(IntVal);
115 Вызывает assert((IntWord & ~IntMask) == 0 && "Integer too large for field")
117 Записывает в Value значение PtrWord | (IntWord << IntShift)
```

<a id="sym-1914076"></a>

## llvm::PointerIntPair::getAddrOfPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 120 · function

```
PointerTy const * llvm::PointerIntPair::getAddrOfPointer() const
```

AST · строки 120–122

```
121 Возвращает const_cast<PointerIntPair *>(this)->getAddrOfPointer()
```

<a id="sym-1914077"></a>

## llvm::PointerIntPair::getAddrOfPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 124 · function

```
PointerTy * llvm::PointerIntPair::getAddrOfPointer()
```

AST · строки 124–129

```
125 Вызывает assert(Value == reinterpret_cast<intptr_t>(getPointer()) && "Can only return the address if IntBits is cleared and " "PtrTraits doesn't change the pointer")
128 Возвращает reinterpret_cast<PointerTy *>(&Value)
```

<a id="sym-1914078"></a>

## llvm::PointerIntPair::getOpaqueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 131 · function

```
void * llvm::PointerIntPair::getOpaqueValue() const
```

AST · строки 131–131

```
131 Возвращает reinterpret_cast<void*>(Value)
```

<a id="sym-1914079"></a>

## llvm::PointerIntPair::setFromOpaqueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 132 · function

```
void llvm::PointerIntPair::setFromOpaqueValue(void * Val)
```

AST · строки 132–132

```
132 Записывает в Value значение reinterpret_cast<intptr_t>(Val)
```

<a id="sym-1914080"></a>

## llvm::PointerIntPair::getFromOpaqueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 134 · function

```
PointerIntPair llvm::PointerIntPair::getFromOpaqueValue(void * V)
```

AST · строки 134–136

```
135 Объявляет — PointerIntPair P;
135 Вызывает P.setFromOpaqueValue(V)
135 Возвращает P
```

<a id="sym-1914081"></a>

## llvm::PointerIntPair::getFromOpaqueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 140 · function

```
PointerIntPair llvm::PointerIntPair::getFromOpaqueValue(const void * V)
```

AST · строки 140–143

```
141 Операция — (void)PtrTraits::getFromVoidPointer(V)
142 Возвращает getFromOpaqueValue(const_cast<void *>(V))
```

<a id="sym-1914082"></a>

## llvm::PointerIntPair::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 145 · function

```
bool llvm::PointerIntPair::operator ==(const PointerIntPair & RHS) const
```

Результат определяет оператор == для левого операнда Value и правого операнда RHS.Value.

AST · строки 145–145

```
145 Возвращает Value == RHS.Value
```

<a id="sym-1914083"></a>

## llvm::PointerIntPair::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 146 · function

```
bool llvm::PointerIntPair::operator !=(const PointerIntPair & RHS) const
```

Результат определяет оператор != для левого операнда Value и правого операнда RHS.Value.

AST · строки 146–146

```
146 Возвращает Value != RHS.Value
```

<a id="sym-1914084"></a>

## llvm::PointerIntPair::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 147 · function

```
bool llvm::PointerIntPair::operator <(const PointerIntPair & RHS) const
```

Результат определяет оператор < для левого операнда Value и правого операнда RHS.Value.

AST · строки 147–147

```
147 Возвращает Value < RHS.Value
```

<a id="sym-1914085"></a>

## llvm::PointerIntPair::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 148 · function

```
bool llvm::PointerIntPair::operator >(const PointerIntPair & RHS) const
```

Результат определяет оператор > для левого операнда Value и правого операнда RHS.Value.

AST · строки 148–148

```
148 Возвращает Value > RHS.Value
```

<a id="sym-1914086"></a>

## llvm::PointerIntPair::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 149 · function

```
bool llvm::PointerIntPair::operator <=(const PointerIntPair & RHS) const
```

Результат определяет оператор <= для левого операнда Value и правого операнда RHS.Value.

AST · строки 149–149

```
149 Возвращает Value <= RHS.Value
```

<a id="sym-1914087"></a>

## llvm::PointerIntPair::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 150 · function

```
bool llvm::PointerIntPair::operator >=(const PointerIntPair & RHS) const
```

Результат определяет оператор >= для левого операнда Value и правого операнда RHS.Value.

AST · строки 150–150

```
150 Возвращает Value >= RHS.Value
```

<a id="sym-1914088"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 163 · function

```
Ty llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 163–167

```
164 Объявляет — uintptr_t Val = static_cast<uintptr_t>(-1);
165 Обновляет Val операцией <<= с PointerLikeTypeTraits<Ty>::NumLowBitsAvailable
166 Возвращает Ty::getFromOpaqueValue(reinterpret_cast<void *>(Val))
```

<a id="sym-1914089"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 168 · function

```
Ty llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 168–172

```
169 Объявляет — uintptr_t Val = static_cast<uintptr_t>(-2);
170 Обновляет Val операцией <<= с PointerLikeTypeTraits<PointerTy>::NumLowBitsAvailable
171 Возвращает Ty::getFromOpaqueValue(reinterpret_cast<void *>(Val))
```

<a id="sym-1914090"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 173 · function

```
unsigned llvm::DenseMapInfo::getHashValue(Ty V)
```

AST · строки 173–176

```
174 Объявляет — uintptr_t IV = reinterpret_cast<uintptr_t>(V.getOpaqueValue());
175 Возвращает unsigned(IV) ^ unsigned(IV >> 9)
```

<a id="sym-1914091"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 177 · function

```
bool llvm::DenseMapInfo::isEqual(const Ty & LHS,const Ty & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 177–177

```
177 Возвращает LHS == RHS
```

<a id="sym-1914092"></a>

## llvm::PointerLikeTypeTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 187 · function

```
void * llvm::PointerLikeTypeTraits::getAsVoidPointer(const PointerIntPair<PointerTy,IntBits,IntType> & P)
```

Возвращает результат P.getOpaqueValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–189

```
188 Возвращает P.getOpaqueValue()
```

<a id="sym-1914093"></a>

## llvm::PointerLikeTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 191 · function

```
PointerIntPair<PointerTy,IntBits,IntType> llvm::PointerLikeTypeTraits::getFromVoidPointer(void * P)
```

AST · строки 191–193

```
192 Возвращает PointerIntPair<PointerTy, IntBits, IntType>::getFromOpaqueValue(P)
```

<a id="sym-1914094"></a>

## llvm::PointerLikeTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerIntPair.h, строка 195 · function

```
PointerIntPair<PointerTy,IntBits,IntType> llvm::PointerLikeTypeTraits::getFromVoidPointer(const void * P)
```

AST · строки 195–197

```
196 Возвращает PointerIntPair<PointerTy, IntBits, IntType>::getFromOpaqueValue(P)
```

<a id="sym-1914095"></a>

## llvm::PointerUnionUIntTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 56 · function

```
void * llvm::PointerUnionUIntTraits::getAsVoidPointer(void * P)
```

AST · строки 56–56

```
56 Возвращает P
```

<a id="sym-1914096"></a>

## llvm::PointerUnionUIntTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 57 · function

```
void * llvm::PointerUnionUIntTraits::getFromVoidPointer(void * P)
```

AST · строки 57–57

```
57 Возвращает P
```

<a id="sym-1914097"></a>

## llvm::PointerUnion::PointerUnion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 98 · function

```
llvm::PointerUnion::PointerUnion()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1914098"></a>

## llvm::PointerUnion::PointerUnion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 100 · function

```
llvm::PointerUnion::PointerUnion(PT1 V)
```

AST · строки 100–102

```
100 Инициализирует — : Val( const_cast<void *>(PointerLikeTypeTraits<PT1>::getAsVoidPointer(V)))
101 Пустое тело функции.
```

<a id="sym-1914099"></a>

## llvm::PointerUnion::PointerUnion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 103 · function

```
llvm::PointerUnion::PointerUnion(PT2 V)
```

AST · строки 103–105

```
103 Инициализирует — : Val( const_cast<void *>(PointerLikeTypeTraits<PT2>::getAsVoidPointer(V)), 1)
104 Пустое тело функции.
```

<a id="sym-1914100"></a>

## llvm::PointerUnion::isNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 109 · function

```
bool llvm::PointerUnion::isNull() const
```

AST · строки 109–113

```
112 Возвращает !PointerLikeTypeTraits<PT1>::getFromVoidPointer(Val.getPointer())
```

<a id="sym-1914101"></a>

## llvm::PointerUnion::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 114 · function

```
llvm::PointerUnion::operator bool() const
```

Границы Ctags · строки 114–114

```
114 Возвращает !isNull()
```

<a id="sym-1914102"></a>

## llvm::PointerUnion::is

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 118 · function

```
int llvm::PointerUnion::is() const
```

AST · строки 118–125

```
119 Операция — typedef typename ::llvm::PointerUnionTypeSelector<PT1, T, IsPT1, ::llvm::PointerUnionTypeSelector<PT2, T, IsPT2, UNION_DOESNT_CONTAIN_TYPE<T> > >::Return Ty;
123 Объявляет — int TyNo = Ty::Num;
124 Возвращает static_cast<int>(Val.getInt()) == TyNo
```

<a id="sym-1914103"></a>

## llvm::PointerUnion::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 130 · function

```
T llvm::PointerUnion::get() const
```

AST · строки 130–133

```
131 Вызывает assert(is<T>() && "Invalid accessor called")
132 Возвращает PointerLikeTypeTraits<T>::getFromVoidPointer(Val.getPointer())
```

<a id="sym-1914104"></a>

## llvm::PointerUnion::dyn_cast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 138 · function

```
T llvm::PointerUnion::dyn_cast() const
```

AST · строки 138–141

```
139 Если (is<T>())
139   Возвращает get<T>()
140 Возвращает T()
```

<a id="sym-1914105"></a>

## llvm::PointerUnion::getAddrOfPtr1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 145 · function

```
PT1 const * llvm::PointerUnion::getAddrOfPtr1() const
```

AST · строки 145–147

```
146 Возвращает const_cast<PointerUnion *>(this)->getAddrOfPtr1()
```

<a id="sym-1914106"></a>

## llvm::PointerUnion::getAddrOfPtr1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 151 · function

```
PT1 * llvm::PointerUnion::getAddrOfPtr1()
```

AST · строки 151–157

```
152 Вызывает assert(is<PT1>() && "Val is not the first pointer")
153 Вызывает assert(get<PT1>() == Val.getPointer() && "Can't get the address because PointerLikeTypeTraits changes the ptr")
155 Возвращает const_cast<PT1 *>( reinterpret_cast<const PT1 *>(Val.getAddrOfPointer()))
```

<a id="sym-1914107"></a>

## llvm::PointerUnion::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 160 · function

```
const PointerUnion & llvm::PointerUnion::operator =(std::nullptr_t)
```

Границы Ctags · строки 160–163

```
161 Вызывает Val.initWithPointer(nullptr)
162 Возвращает *this
```

<a id="sym-1914108"></a>

## llvm::PointerUnion::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 167 · function

```
const PointerUnion & llvm::PointerUnion::operator =(const PT1 & RHS)
```

Границы Ctags · строки 167–171

```
168 Вызывает Val.initWithPointer( const_cast<void *>(PointerLikeTypeTraits<PT1>::getAsVoidPointer(RHS)))
170 Возвращает *this
```

<a id="sym-1914109"></a>

## llvm::PointerUnion::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 172 · function

```
const PointerUnion & llvm::PointerUnion::operator =(const PT2 & RHS)
```

Границы Ctags · строки 172–177

```
173 Вызывает Val.setPointerAndInt( const_cast<void *>(PointerLikeTypeTraits<PT2>::getAsVoidPointer(RHS)), 1)
176 Возвращает *this
```

<a id="sym-1914110"></a>

## llvm::PointerUnion::getOpaqueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 179 · function

```
void * llvm::PointerUnion::getOpaqueValue() const
```

Возвращает результат Val.getOpaqueValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает Val.getOpaqueValue()
```

<a id="sym-1914111"></a>

## llvm::PointerUnion::getFromOpaqueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 180 · function

```
PointerUnion llvm::PointerUnion::getFromOpaqueValue(void * VP)
```

AST · строки 180–184

```
181 Объявляет — PointerUnion V;
182 Записывает в V.Val значение ValTy::getFromOpaqueValue(VP)
183 Возвращает V
```

<a id="sym-1914112"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 188 · function

```
bool llvm::operator ==(PointerUnion<PT1,PT2> lhs,PointerUnion<PT1,PT2> rhs)
```

AST · строки 188–191

```
190 Возвращает lhs.getOpaqueValue() == rhs.getOpaqueValue()
```

<a id="sym-1914113"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 194 · function

```
bool llvm::operator !=(PointerUnion<PT1,PT2> lhs,PointerUnion<PT1,PT2> rhs)
```

AST · строки 194–197

```
196 Возвращает lhs.getOpaqueValue() != rhs.getOpaqueValue()
```

<a id="sym-1914114"></a>

## llvm::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 200 · function

```
bool llvm::operator <(PointerUnion<PT1,PT2> lhs,PointerUnion<PT1,PT2> rhs)
```

AST · строки 200–203

```
202 Возвращает lhs.getOpaqueValue() < rhs.getOpaqueValue()
```

<a id="sym-1914115"></a>

## llvm::PointerLikeTypeTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 211 · function

```
void * llvm::PointerLikeTypeTraits::getAsVoidPointer(const PointerUnion<PT1,PT2> & P)
```

Возвращает результат P.getOpaqueValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–213

```
212 Возвращает P.getOpaqueValue()
```

<a id="sym-1914116"></a>

## llvm::PointerLikeTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 215 · function

```
PointerUnion<PT1,PT2> llvm::PointerLikeTypeTraits::getFromVoidPointer(void * P)
```

AST · строки 215–217

```
216 Возвращает PointerUnion<PT1, PT2>::getFromOpaqueValue(P)
```

<a id="sym-1914117"></a>

## llvm::PointerUnion3::IsInnerUnion::IsInnerUnion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 240 · function

```
llvm::PointerUnion3::IsInnerUnion::IsInnerUnion(ValTy val)
```

AST · строки 240–240

```
240 Инициализирует — : Val(val)
240 Пустое тело функции.
```

<a id="sym-1914118"></a>

## llvm::PointerUnion3::IsInnerUnion::is

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 242 · function

```
int llvm::PointerUnion3::IsInnerUnion::is() const
```

AST · строки 242–245

```
243 Возвращает Val.template is<InnerUnion>() && Val.template get<InnerUnion>().template is<T>()
```

<a id="sym-1914119"></a>

## llvm::PointerUnion3::IsInnerUnion::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 247 · function

```
T llvm::PointerUnion3::IsInnerUnion::get() const
```

AST · строки 247–249

```
248 Возвращает Val.template get<InnerUnion>().template get<T>()
```

<a id="sym-1914120"></a>

## llvm::PointerUnion3::IsPT3::IsPT3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 254 · function

```
llvm::PointerUnion3::IsPT3::IsPT3(ValTy val)
```

AST · строки 254–254

```
254 Инициализирует — : Val(val)
254 Пустое тело функции.
```

<a id="sym-1914121"></a>

## llvm::PointerUnion3::IsPT3::is

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 256 · function

```
int llvm::PointerUnion3::IsPT3::is() const
```

AST · строки 256–258

```
257 Возвращает Val.template is<T>()
```

<a id="sym-1914122"></a>

## llvm::PointerUnion3::IsPT3::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 260 · function

```
T llvm::PointerUnion3::IsPT3::get() const
```

AST · строки 260–262

```
261 Возвращает Val.template get<T>()
```

<a id="sym-1914123"></a>

## llvm::PointerUnion3::PointerUnion3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 266 · function

```
llvm::PointerUnion3::PointerUnion3()
```

AST · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-1914124"></a>

## llvm::PointerUnion3::PointerUnion3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 268 · function

```
llvm::PointerUnion3::PointerUnion3(PT1 V)
```

AST · строки 268–270

```
269 Записывает в Val значение InnerUnion(V)
```

<a id="sym-1914125"></a>

## llvm::PointerUnion3::PointerUnion3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 271 · function

```
llvm::PointerUnion3::PointerUnion3(PT2 V)
```

AST · строки 271–273

```
272 Записывает в Val значение InnerUnion(V)
```

<a id="sym-1914126"></a>

## llvm::PointerUnion3::PointerUnion3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 274 · function

```
llvm::PointerUnion3::PointerUnion3(PT3 V)
```

Выполняет присваивание Val из V. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–276

```
275 Записывает в Val значение V
```

<a id="sym-1914127"></a>

## llvm::PointerUnion3::isNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 280 · function

```
bool llvm::PointerUnion3::isNull() const
```

Возвращает результат Val.isNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает Val.isNull()
```

<a id="sym-1914128"></a>

## llvm::PointerUnion3::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 281 · function

```
llvm::PointerUnion3::operator bool() const
```

Границы Ctags · строки 281–281

```
281 Возвращает !isNull()
```

<a id="sym-1914129"></a>

## llvm::PointerUnion3::is

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 285 · function

```
int llvm::PointerUnion3::is() const
```

AST · строки 285–292

```
287 Операция — typedef typename ::llvm::PointerUnionTypeSelector<PT1, T, IsInnerUnion, ::llvm::PointerUnionTypeSelector<PT2, T, IsInnerUnion, IsPT3 > >::Return Ty;
291 Возвращает Ty(Val).template is<T>()
```

<a id="sym-1914130"></a>

## llvm::PointerUnion3::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 297 · function

```
T llvm::PointerUnion3::get() const
```

AST · строки 297–305

```
298 Вызывает assert(is<T>() && "Invalid accessor called")
300 Операция — typedef typename ::llvm::PointerUnionTypeSelector<PT1, T, IsInnerUnion, ::llvm::PointerUnionTypeSelector<PT2, T, IsInnerUnion, IsPT3 > >::Return Ty;
304 Возвращает Ty(Val).template get<T>()
```

<a id="sym-1914131"></a>

## llvm::PointerUnion3::dyn_cast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 310 · function

```
T llvm::PointerUnion3::dyn_cast() const
```

AST · строки 310–313

```
311 Если (is<T>())
311   Возвращает get<T>()
312 Возвращает T()
```

<a id="sym-1914132"></a>

## llvm::PointerUnion3::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 316 · function

```
const PointerUnion3 & llvm::PointerUnion3::operator =(std::nullptr_t)
```

Границы Ctags · строки 316–319

```
317 Записывает в Val значение nullptr
318 Возвращает *this
```

<a id="sym-1914133"></a>

## llvm::PointerUnion3::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 323 · function

```
const PointerUnion3 & llvm::PointerUnion3::operator =(const PT1 & RHS)
```

Границы Ctags · строки 323–326

```
324 Записывает в Val значение InnerUnion(RHS)
325 Возвращает *this
```

<a id="sym-1914134"></a>

## llvm::PointerUnion3::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 327 · function

```
const PointerUnion3 & llvm::PointerUnion3::operator =(const PT2 & RHS)
```

Границы Ctags · строки 327–330

```
328 Записывает в Val значение InnerUnion(RHS)
329 Возвращает *this
```

<a id="sym-1914135"></a>

## llvm::PointerUnion3::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 331 · function

```
const PointerUnion3 & llvm::PointerUnion3::operator =(const PT3 & RHS)
```

Границы Ctags · строки 331–334

```
332 Записывает в Val значение RHS
333 Возвращает *this
```

<a id="sym-1914136"></a>

## llvm::PointerUnion3::getOpaqueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 336 · function

```
void * llvm::PointerUnion3::getOpaqueValue() const
```

Возвращает результат Val.getOpaqueValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает Val.getOpaqueValue()
```

<a id="sym-1914137"></a>

## llvm::PointerUnion3::getFromOpaqueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 337 · function

```
PointerUnion3 llvm::PointerUnion3::getFromOpaqueValue(void * VP)
```

AST · строки 337–341

```
338 Объявляет — PointerUnion3 V;
339 Записывает в V.Val значение ValTy::getFromOpaqueValue(VP)
340 Возвращает V
```

<a id="sym-1914138"></a>

## llvm::PointerLikeTypeTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 350 · function

```
void * llvm::PointerLikeTypeTraits::getAsVoidPointer(const PointerUnion3<PT1,PT2,PT3> & P)
```

Возвращает результат P.getOpaqueValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–352

```
351 Возвращает P.getOpaqueValue()
```

<a id="sym-1914139"></a>

## llvm::PointerLikeTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 354 · function

```
PointerUnion3<PT1,PT2,PT3> llvm::PointerLikeTypeTraits::getFromVoidPointer(void * P)
```

AST · строки 354–356

```
355 Возвращает PointerUnion3<PT1, PT2, PT3>::getFromOpaqueValue(P)
```

<a id="sym-1914140"></a>

## llvm::PointerUnion4::PointerUnion4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 377 · function

```
llvm::PointerUnion4::PointerUnion4()
```

AST · строки 377–377

```
377 Пустое тело функции.
```

<a id="sym-1914141"></a>

## llvm::PointerUnion4::PointerUnion4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 379 · function

```
llvm::PointerUnion4::PointerUnion4(PT1 V)
```

AST · строки 379–381

```
380 Записывает в Val значение InnerUnion1(V)
```

<a id="sym-1914142"></a>

## llvm::PointerUnion4::PointerUnion4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 382 · function

```
llvm::PointerUnion4::PointerUnion4(PT2 V)
```

AST · строки 382–384

```
383 Записывает в Val значение InnerUnion1(V)
```

<a id="sym-1914143"></a>

## llvm::PointerUnion4::PointerUnion4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 385 · function

```
llvm::PointerUnion4::PointerUnion4(PT3 V)
```

AST · строки 385–387

```
386 Записывает в Val значение InnerUnion2(V)
```

<a id="sym-1914144"></a>

## llvm::PointerUnion4::PointerUnion4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 388 · function

```
llvm::PointerUnion4::PointerUnion4(PT4 V)
```

AST · строки 388–390

```
389 Записывает в Val значение InnerUnion2(V)
```

<a id="sym-1914145"></a>

## llvm::PointerUnion4::isNull

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 394 · function

```
bool llvm::PointerUnion4::isNull() const
```

Возвращает результат Val.isNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает Val.isNull()
```

<a id="sym-1914146"></a>

## llvm::PointerUnion4::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 395 · function

```
llvm::PointerUnion4::operator bool() const
```

Границы Ctags · строки 395–395

```
395 Возвращает !isNull()
```

<a id="sym-1914147"></a>

## llvm::PointerUnion4::is

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 399 · function

```
int llvm::PointerUnion4::is() const
```

AST · строки 399–407

```
401 Операция — typedef typename ::llvm::PointerUnionTypeSelector<PT1, T, InnerUnion1, ::llvm::PointerUnionTypeSelector<PT2, T, InnerUnion1, InnerUnion2 > >::Return Ty;
405 Возвращает Val.template is<Ty>() && Val.template get<Ty>().template is<T>()
```

<a id="sym-1914148"></a>

## llvm::PointerUnion4::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 412 · function

```
T llvm::PointerUnion4::get() const
```

AST · строки 412–420

```
413 Вызывает assert(is<T>() && "Invalid accessor called")
415 Операция — typedef typename ::llvm::PointerUnionTypeSelector<PT1, T, InnerUnion1, ::llvm::PointerUnionTypeSelector<PT2, T, InnerUnion1, InnerUnion2 > >::Return Ty;
419 Возвращает Val.template get<Ty>().template get<T>()
```

<a id="sym-1914149"></a>

## llvm::PointerUnion4::dyn_cast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 425 · function

```
T llvm::PointerUnion4::dyn_cast() const
```

AST · строки 425–428

```
426 Если (is<T>())
426   Возвращает get<T>()
427 Возвращает T()
```

<a id="sym-1914150"></a>

## llvm::PointerUnion4::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 431 · function

```
const PointerUnion4 & llvm::PointerUnion4::operator =(std::nullptr_t)
```

Границы Ctags · строки 431–434

```
432 Записывает в Val значение nullptr
433 Возвращает *this
```

<a id="sym-1914151"></a>

## llvm::PointerUnion4::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 438 · function

```
const PointerUnion4 & llvm::PointerUnion4::operator =(const PT1 & RHS)
```

Границы Ctags · строки 438–441

```
439 Записывает в Val значение InnerUnion1(RHS)
440 Возвращает *this
```

<a id="sym-1914152"></a>

## llvm::PointerUnion4::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 442 · function

```
const PointerUnion4 & llvm::PointerUnion4::operator =(const PT2 & RHS)
```

Границы Ctags · строки 442–445

```
443 Записывает в Val значение InnerUnion1(RHS)
444 Возвращает *this
```

<a id="sym-1914153"></a>

## llvm::PointerUnion4::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 446 · function

```
const PointerUnion4 & llvm::PointerUnion4::operator =(const PT3 & RHS)
```

Границы Ctags · строки 446–449

```
447 Записывает в Val значение InnerUnion2(RHS)
448 Возвращает *this
```

<a id="sym-1914154"></a>

## llvm::PointerUnion4::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 450 · function

```
const PointerUnion4 & llvm::PointerUnion4::operator =(const PT4 & RHS)
```

Границы Ctags · строки 450–453

```
451 Записывает в Val значение InnerUnion2(RHS)
452 Возвращает *this
```

<a id="sym-1914155"></a>

## llvm::PointerUnion4::getOpaqueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 455 · function

```
void * llvm::PointerUnion4::getOpaqueValue() const
```

Возвращает результат Val.getOpaqueValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–455

```
455 Возвращает Val.getOpaqueValue()
```

<a id="sym-1914156"></a>

## llvm::PointerUnion4::getFromOpaqueValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 456 · function

```
PointerUnion4 llvm::PointerUnion4::getFromOpaqueValue(void * VP)
```

AST · строки 456–460

```
457 Объявляет — PointerUnion4 V;
458 Записывает в V.Val значение ValTy::getFromOpaqueValue(VP)
459 Возвращает V
```

<a id="sym-1914157"></a>

## llvm::PointerLikeTypeTraits::getAsVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 469 · function

```
void * llvm::PointerLikeTypeTraits::getAsVoidPointer(const PointerUnion4<PT1,PT2,PT3,PT4> & P)
```

Возвращает результат P.getOpaqueValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–471

```
470 Возвращает P.getOpaqueValue()
```

<a id="sym-1914158"></a>

## llvm::PointerLikeTypeTraits::getFromVoidPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 473 · function

```
PointerUnion4<PT1,PT2,PT3,PT4> llvm::PointerLikeTypeTraits::getFromVoidPointer(void * P)
```

AST · строки 473–475

```
474 Возвращает PointerUnion4<PT1, PT2, PT3, PT4>::getFromOpaqueValue(P)
```

<a id="sym-1914159"></a>

## llvm::DenseMapInfo::getEmptyKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 492 · function

```
Pair llvm::DenseMapInfo::getEmptyKey()
```

AST · строки 492–494

```
493 Возвращает Pair(FirstInfo::getEmptyKey())
```

<a id="sym-1914160"></a>

## llvm::DenseMapInfo::getTombstoneKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 495 · function

```
Pair llvm::DenseMapInfo::getTombstoneKey()
```

AST · строки 495–497

```
496 Возвращает Pair(FirstInfo::getTombstoneKey())
```

<a id="sym-1914161"></a>

## llvm::DenseMapInfo::getHashValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 498 · function

```
unsigned llvm::DenseMapInfo::getHashValue(const Pair & PairVal)
```

AST · строки 498–501

```
499 Объявляет — intptr_t key = (intptr_t)PairVal.getOpaqueValue();
500 Возвращает DenseMapInfo<intptr_t>::getHashValue(key)
```

<a id="sym-1914162"></a>

## llvm::DenseMapInfo::isEqual

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PointerUnion.h, строка 502 · function

```
bool llvm::DenseMapInfo::isEqual(const Pair & LHS,const Pair & RHS)
```

AST · строки 502–509

```
503 Возвращает LHS.template is<T>() == RHS.template is<T>() && (LHS.template is<T>() ? FirstInfo::isEqual(LHS.template get<T>(), RHS.template get<T>()) : SecondInfo::isEqual(LHS.template get<U>(), RHS.template get<U>()))
```

<a id="sym-1914163"></a>

## llvm::po_iterator_storage::insertEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 60 · function

```
bool llvm::po_iterator_storage::insertEdge(NodeType * From,NodeType * To)
```

AST · строки 60–62

```
61 Возвращает Visited.insert(To).second
```

<a id="sym-1914164"></a>

## llvm::po_iterator_storage::finishPostorder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 66 · function

```
void llvm::po_iterator_storage::finishPostorder(NodeType * BB)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1914165"></a>

## llvm::po_iterator_storage::po_iterator_storage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 74 · function

```
llvm::po_iterator_storage::po_iterator_storage(SetType & VSet)
```

AST · строки 74–74

```
74 Инициализирует — : Visited(VSet)
74 Пустое тело функции.
```

<a id="sym-1914166"></a>

## llvm::po_iterator_storage::po_iterator_storage

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 75 · function

```
llvm::po_iterator_storage::po_iterator_storage(const po_iterator_storage & S)
```

AST · строки 75–75

```
75 Инициализирует — : Visited(S.Visited)
75 Пустое тело функции.
```

<a id="sym-1914167"></a>

## llvm::po_iterator_storage::insertEdge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 80 · function

```
bool llvm::po_iterator_storage::insertEdge(NodeType * From,NodeType * To)
```

AST · строки 80–82

```
81 Возвращает Visited.insert(To).second
```

<a id="sym-1914168"></a>

## llvm::po_iterator_storage::finishPostorder

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 86 · function

```
void llvm::po_iterator_storage::finishPostorder(NodeType * BB)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1914169"></a>

## llvm::po_iterator::traverseChild

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 108 · function

```
void llvm::po_iterator::traverseChild()
```

AST · строки 108–116

```
109 Цикл с условием — while (VisitStack.back().second != GT::child_end(VisitStack.back().first))
110   Объявляет — NodeType *BB = *VisitStack.back().second++;
111   Если (this->insertEdge(VisitStack.back().first, BB))
113     Вызывает VisitStack.push_back(std::make_pair(BB, GT::child_begin(BB)))
```

<a id="sym-1914170"></a>

## llvm::po_iterator::po_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 118 · function

```
llvm::po_iterator::po_iterator(NodeType * BB)
```

AST · строки 118–122

```
119 Вызывает this->insertEdge((NodeType*)nullptr, BB)
120 Вызывает VisitStack.push_back(std::make_pair(BB, GT::child_begin(BB)))
121 Вызывает traverseChild()
```

<a id="sym-1914171"></a>

## llvm::po_iterator::po_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 123 · function

```
llvm::po_iterator::po_iterator()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1914172"></a>

## llvm::po_iterator::po_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 125 · function

```
llvm::po_iterator::po_iterator(NodeType * BB,SetType & S)
```

AST · строки 125–131

```
126 Инициализирует — : po_iterator_storage<SetType, ExtStorage>(S)
127 Если (this->insertEdge((NodeType*)nullptr, BB))
128   Вызывает VisitStack.push_back(std::make_pair(BB, GT::child_begin(BB)))
129   Вызывает traverseChild()
```

<a id="sym-1914173"></a>

## llvm::po_iterator::po_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 133 · function

```
llvm::po_iterator::po_iterator(SetType & S)
```

AST · строки 133–135

```
134 Инициализирует — : po_iterator_storage<SetType, ExtStorage>(S)
134 Пустое тело функции.
```

<a id="sym-1914174"></a>

## llvm::po_iterator::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 138 · function

```
po_iterator llvm::po_iterator::begin(GraphT G)
```

AST · строки 138–140

```
139 Возвращает po_iterator(GT::getEntryNode(G))
```

<a id="sym-1914175"></a>

## llvm::po_iterator::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 141 · function

```
po_iterator llvm::po_iterator::end(GraphT G)
```

Возвращает результат po_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает po_iterator()
```

<a id="sym-1914176"></a>

## llvm::po_iterator::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 143 · function

```
po_iterator llvm::po_iterator::begin(GraphT G,SetType & S)
```

AST · строки 143–145

```
144 Возвращает po_iterator(GT::getEntryNode(G), S)
```

<a id="sym-1914177"></a>

## llvm::po_iterator::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 146 · function

```
po_iterator llvm::po_iterator::end(GraphT G,SetType & S)
```

Возвращает результат po_iterator с аргументами S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает po_iterator(S)
```

<a id="sym-1914178"></a>

## llvm::po_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 148 · function

```
bool llvm::po_iterator::operator ==(const po_iterator & x) const
```

Результат определяет оператор == для левого операнда VisitStack и правого операнда x.VisitStack.

AST · строки 148–150

```
149 Возвращает VisitStack == x.VisitStack
```

<a id="sym-1914179"></a>

## llvm::po_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 151 · function

```
bool llvm::po_iterator::operator !=(const po_iterator & x) const
```

AST · строки 151–151

```
151 Возвращает !(*this == x)
```

<a id="sym-1914180"></a>

## llvm::po_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 153 · function

```
pointer llvm::po_iterator::operator *() const
```

AST · строки 153–153

```
153 Возвращает VisitStack.back().first
```

<a id="sym-1914181"></a>

## llvm::po_iterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 159 · function

```
NodeType * llvm::po_iterator::operator ->() const
```

AST · строки 159–159

```
159 Возвращает **this
```

<a id="sym-1914182"></a>

## llvm::po_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 161 · function

```
po_iterator & llvm::po_iterator::operator ++()
```

Границы Ctags · строки 161–167

```
162 Вызывает this->finishPostorder(VisitStack.back().first)
163 Вызывает VisitStack.pop_back()
164 Если (!VisitStack.empty())
165   Вызывает traverseChild()
166 Возвращает *this
```

<a id="sym-1914183"></a>

## llvm::po_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 169 · function

```
po_iterator llvm::po_iterator::operator ++(int)
```

AST · строки 169–173

```
170 Объявляет — po_iterator tmp = *this;
171 Операция — ++*this
172 Возвращает tmp
```

<a id="sym-1914184"></a>

## llvm::po_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 179 · function

```
po_iterator<T> llvm::po_begin(const T & G)
```

AST · строки 179–179

```
179 Возвращает po_iterator<T>::begin(G)
```

<a id="sym-1914185"></a>

## llvm::po_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 181 · function

```
po_iterator<T> llvm::po_end(const T & G)
```

AST · строки 181–181

```
181 Возвращает po_iterator<T>::end(G)
```

<a id="sym-1914186"></a>

## llvm::post_order

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 183 · function

```
iterator_range<po_iterator<T>> llvm::post_order(const T & G)
```

AST · строки 183–185

```
184 Возвращает make_range(po_begin(G), po_end(G))
```

<a id="sym-1914187"></a>

## llvm::po_ext_iterator::po_ext_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 190 · function

```
llvm::po_ext_iterator::po_ext_iterator(const po_iterator<T,SetType,true> & V)
```

AST · строки 190–191

```
190 Инициализирует — : po_iterator<T, SetType, true>(V)
191 Пустое тело функции.
```

<a id="sym-1914188"></a>

## llvm::po_ext_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 195 · function

```
po_ext_iterator<T,SetType> llvm::po_ext_begin(T G,SetType & S)
```

AST · строки 195–197

```
196 Возвращает po_ext_iterator<T, SetType>::begin(G, S)
```

<a id="sym-1914189"></a>

## llvm::po_ext_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 200 · function

```
po_ext_iterator<T,SetType> llvm::po_ext_end(T G,SetType & S)
```

AST · строки 200–202

```
201 Возвращает po_ext_iterator<T, SetType>::end(G, S)
```

<a id="sym-1914190"></a>

## llvm::post_order_ext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 205 · function

```
iterator_range<po_ext_iterator<T,SetType>> llvm::post_order_ext(const T & G,SetType & S)
```

AST · строки 205–207

```
206 Возвращает make_range(po_ext_begin(G, S), po_ext_end(G, S))
```

<a id="sym-1914191"></a>

## llvm::ipo_iterator::ipo_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 214 · function

```
llvm::ipo_iterator::ipo_iterator(const po_iterator<Inverse<T>,SetType,External> & V)
```

AST · строки 214–215

```
214 Инициализирует — : po_iterator<Inverse<T>, SetType, External> (V)
215 Пустое тело функции.
```

<a id="sym-1914192"></a>

## llvm::ipo_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 219 · function

```
ipo_iterator<T> llvm::ipo_begin(const T & G,bool Reverse=false)
```

AST · строки 219–221

```
220 Возвращает ipo_iterator<T>::begin(G, Reverse)
```

<a id="sym-1914193"></a>

## llvm::ipo_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 224 · function

```
ipo_iterator<T> llvm::ipo_end(const T & G)
```

AST · строки 224–226

```
225 Возвращает ipo_iterator<T>::end(G)
```

<a id="sym-1914194"></a>

## llvm::inverse_post_order

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 229 · function

```
iterator_range<ipo_iterator<T>> llvm::inverse_post_order(const T & G,bool Reverse=false)
```

AST · строки 229–231

```
230 Возвращает make_range(ipo_begin(G, Reverse), ipo_end(G))
```

<a id="sym-1914195"></a>

## llvm::ipo_ext_iterator::ipo_ext_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 237 · function

```
llvm::ipo_ext_iterator::ipo_ext_iterator(const ipo_iterator<T,SetType,true> & V)
```

AST · строки 237–238

```
237 Инициализирует — : ipo_iterator<T, SetType, true>(V)
238 Пустое тело функции.
```

<a id="sym-1914196"></a>

## llvm::ipo_ext_iterator::ipo_ext_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 239 · function

```
llvm::ipo_ext_iterator::ipo_ext_iterator(const po_iterator<Inverse<T>,SetType,true> & V)
```

AST · строки 239–240

```
239 Инициализирует — : ipo_iterator<T, SetType, true>(V)
240 Пустое тело функции.
```

<a id="sym-1914197"></a>

## llvm::ipo_ext_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 244 · function

```
ipo_ext_iterator<T,SetType> llvm::ipo_ext_begin(const T & G,SetType & S)
```

AST · строки 244–246

```
245 Возвращает ipo_ext_iterator<T, SetType>::begin(G, S)
```

<a id="sym-1914198"></a>

## llvm::ipo_ext_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 249 · function

```
ipo_ext_iterator<T,SetType> llvm::ipo_ext_end(const T & G,SetType & S)
```

AST · строки 249–251

```
250 Возвращает ipo_ext_iterator<T, SetType>::end(G, S)
```

<a id="sym-1914199"></a>

## llvm::inverse_post_order_ext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 255 · function

```
iterator_range<ipo_ext_iterator<T,SetType>> llvm::inverse_post_order_ext(const T & G,SetType & S)
```

AST · строки 255–257

```
256 Возвращает make_range(ipo_ext_begin(G, S), ipo_ext_end(G, S))
```

<a id="sym-1914200"></a>

## llvm::ReversePostOrderTraversal::Initialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 286 · function

```
void llvm::ReversePostOrderTraversal::Initialize(NodeType * BB)
```

AST · строки 286–288

```
287 Вызывает std::copy(po_begin(BB), po_end(BB), std::back_inserter(Blocks))
```

<a id="sym-1914201"></a>

## llvm::ReversePostOrderTraversal::ReversePostOrderTraversal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 292 · function

```
llvm::ReversePostOrderTraversal::ReversePostOrderTraversal(GraphT G)
```

AST · строки 292–292

```
292 Вызывает Initialize(GT::getEntryNode(G))
```

<a id="sym-1914202"></a>

## llvm::ReversePostOrderTraversal::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 295 · function

```
rpo_iterator llvm::ReversePostOrderTraversal::begin()
```

Возвращает результат Blocks.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает Blocks.rbegin()
```

<a id="sym-1914203"></a>

## llvm::ReversePostOrderTraversal::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PostOrderIterator.h, строка 296 · function

```
rpo_iterator llvm::ReversePostOrderTraversal::end()
```

Возвращает результат Blocks.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает Blocks.rend()
```

<a id="sym-1914204"></a>

## llvm::PriorityQueue::PriorityQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PriorityQueue.h, строка 30 · function

```
llvm::PriorityQueue::PriorityQueue(const Compare & compare=Compare (),const Sequence & sequence=Sequence ())
```

AST · строки 30–33

```
32 Инициализирует — : std::priority_queue<T, Sequence, Compare>(compare, sequence)
33 Пустое тело функции.
```

<a id="sym-1914205"></a>

## llvm::PriorityQueue::PriorityQueue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PriorityQueue.h, строка 36 · function

```
llvm::PriorityQueue::PriorityQueue(Iterator begin,Iterator end,const Compare & compare=Compare (),const Sequence & sequence=Sequence ())
```

AST · строки 36–40

```
39 Инициализирует — : std::priority_queue<T, Sequence, Compare>(begin, end, compare, sequence)
40 Пустое тело функции.
```

<a id="sym-1914206"></a>

## llvm::PriorityQueue::erase_one

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PriorityQueue.h, строка 47 · function

```
void llvm::PriorityQueue::erase_one(const T & t)
```

AST · строки 47–62

```
49 Объявляет — typename Sequence::size_type i = std::find(this->c.begin(), this->c.end(), t) - this->c.begin();
53 Цикл с условием — while (i != 0)
54   Объявляет — typename Sequence::size_type parent = (i - 1) / 2;
55   Записывает в this->c[i] значение this->c[parent]
56   Записывает в i значение parent
61 Вызывает this->pop()
```

<a id="sym-1914207"></a>

## llvm::PriorityQueue::reheapify

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PriorityQueue.h, строка 71 · function

```
void llvm::PriorityQueue::reheapify()
```

AST · строки 71–73

```
72 Вызывает std::make_heap(this->c.begin(), this->c.end(), this->comp)
```

<a id="sym-1914208"></a>

## llvm::PriorityQueue::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/PriorityQueue.h, строка 77 · function

```
void llvm::PriorityQueue::clear()
```

Передаёт управление this->c.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–79

```
78 Вызывает this->c.clear()
```

<a id="sym-1914209"></a>

## llvm::scc_iterator::StackElement::StackElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 55 · function

```
llvm::scc_iterator::StackElement::StackElement(NodeType * Node,const ChildItTy & Child,unsigned Min)
```

AST · строки 55–56

```
56 Инициализирует — : Node(Node), NextChild(Child), MinVisited(Min)
56 Пустое тело функции.
```

<a id="sym-1914210"></a>

## llvm::scc_iterator::StackElement::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 58 · function

```
bool llvm::scc_iterator::StackElement::operator ==(const StackElement & Other) const
```

AST · строки 58–62

```
59 Возвращает Node == Other.Node && NextChild == Other.NextChild && MinVisited == Other.MinVisited
```

<a id="sym-1914211"></a>

## llvm::scc_iterator::DFSVisitOne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 83 · prototype

```
void llvm::scc_iterator::DFSVisitOne(NodeType * N)
```

[Разбор связанной реализации](symbols-1915.md#sym-1914224)

Комментарий исходника

```
A single "visit" within the non-recursive DFS traversal.
```

<a id="sym-1914212"></a>

## llvm::scc_iterator::DFSVisitChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 86 · prototype

```
void llvm::scc_iterator::DFSVisitChildren()
```

[Разбор связанной реализации](symbols-1915.md#sym-1914225)

Комментарий исходника

```
The stack-based DFS traversal; defined below.
```

<a id="sym-1914213"></a>

## llvm::scc_iterator::GetNextSCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 89 · prototype

```
void llvm::scc_iterator::GetNextSCC()
```

[Разбор связанной реализации](symbols-1915.md#sym-1914226)

Комментарий исходника

```
Compute the next SCC using the DFS traversal.
```

<a id="sym-1914214"></a>

## llvm::scc_iterator::scc_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 91 · function

```
llvm::scc_iterator::scc_iterator(NodeType * entryN)
```

AST · строки 91–94

```
91 Инициализирует — : visitNum(0)
92 Вызывает DFSVisitOne(entryN)
93 Вызывает GetNextSCC()
```

<a id="sym-1914215"></a>

## llvm::scc_iterator::scc_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 97 · function

```
llvm::scc_iterator::scc_iterator()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1914216"></a>

## llvm::scc_iterator::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 100 · function

```
scc_iterator llvm::scc_iterator::begin(const GraphT & G)
```

AST · строки 100–102

```
101 Возвращает scc_iterator(GT::getEntryNode(G))
```

<a id="sym-1914217"></a>

## llvm::scc_iterator::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 103 · function

```
scc_iterator llvm::scc_iterator::end(const GraphT &)
```

Возвращает результат scc_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает scc_iterator()
```

<a id="sym-1914218"></a>

## llvm::scc_iterator::isAtEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 107 · function

```
bool llvm::scc_iterator::isAtEnd() const
```

AST · строки 107–110

```
108 Вызывает assert(!CurrentSCC.empty() || VisitStack.empty())
109 Возвращает CurrentSCC.empty()
```

<a id="sym-1914219"></a>

## llvm::scc_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 112 · function

```
bool llvm::scc_iterator::operator ==(const scc_iterator & x) const
```

AST · строки 112–114

```
113 Возвращает VisitStack == x.VisitStack && CurrentSCC == x.CurrentSCC
```

<a id="sym-1914220"></a>

## llvm::scc_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 116 · function

```
scc_iterator & llvm::scc_iterator::operator ++()
```

Границы Ctags · строки 116–119

```
117 Вызывает GetNextSCC()
118 Возвращает *this
```

<a id="sym-1914221"></a>

## llvm::scc_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 121 · function

```
reference llvm::scc_iterator::operator *() const
```

AST · строки 121–124

```
122 Вызывает assert(!CurrentSCC.empty() && "Dereferencing END SCC iterator!")
123 Возвращает CurrentSCC
```

<a id="sym-1914222"></a>

## llvm::scc_iterator::hasLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 130 · prototype

```
bool llvm::scc_iterator::hasLoop() const
```

[Разбор связанной реализации](symbols-1915.md#sym-1914227)

Комментарий исходника

```
\brief Test if the current SCC has a loop.

If the SCC has more than one node, this is trivially true.  If not, it may
still contain a loop if the node has an edge back to itself.
```

<a id="sym-1914223"></a>

## llvm::scc_iterator::ReplaceNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 134 · function

```
void llvm::scc_iterator::ReplaceNode(NodeType * Old,NodeType * New)
```

AST · строки 134–138

```
135 Вызывает assert(nodeVisitNumbers.count(Old) && "Old not in scc_iterator?")
136 Записывает в nodeVisitNumbers[New] значение nodeVisitNumbers[Old]
137 Вызывает nodeVisitNumbers.erase(Old)
```

<a id="sym-1914224"></a>

## llvm::scc_iterator::DFSVisitOne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 142 · function

```
void llvm::scc_iterator::DFSVisitOne(NodeType * N)
```

AST · строки 142–151

```
143 Операция — ++visitNum
144 Записывает в nodeVisitNumbers[N] значение visitNum
145 Вызывает SCCNodeStack.push_back(N)
146 Вызывает VisitStack.push_back(StackElement(N, GT::child_begin(N), visitNum))
147 Ветка препроцессора — #if 0 // Enable if needed when debugging.
148   Операция — dbgs() << "TarjanSCC: Node " << N << " : visitNum = " << visitNum << "\n"
```

<a id="sym-1914225"></a>

## llvm::scc_iterator::DFSVisitChildren

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 154 · function

```
void llvm::scc_iterator::DFSVisitChildren()
```

AST · строки 154–171

```
155 Вызывает assert(!VisitStack.empty())
156 Цикл с условием — while (VisitStack.back().NextChild != GT::child_end(VisitStack.back().Node))
158   Объявляет — NodeType *childN = *VisitStack.back().NextChild++;
159   Объявляет — typename DenseMap<NodeType *, unsigned>::iterator Visited = nodeVisitNumbers.find(childN);
161   Если (Visited == nodeVisitNumbers.end())
163     Вызывает DFSVisitOne(childN)
164     Переходит к следующей итерации — continue;
167   Объявляет — unsigned childNum = Visited->second;
168   Если (VisitStack.back().MinVisited > childNum)
169     Записывает в VisitStack.back().MinVisited значение childNum
```

<a id="sym-1914226"></a>

## llvm::scc_iterator::GetNextSCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 173 · function

```
void llvm::scc_iterator::GetNextSCC()
```

AST · строки 173–208

```
174 Вызывает CurrentSCC.clear()
175 Цикл с условием — while (!VisitStack.empty())
176   Вызывает DFSVisitChildren()
179   Объявляет — NodeType *visitingN = VisitStack.back().Node;
180   Объявляет — unsigned minVisitNum = VisitStack.back().MinVisited;
181   Вызывает assert(VisitStack.back().NextChild == GT::child_end(visitingN))
182   Вызывает VisitStack.pop_back()
185   Если (!VisitStack.empty() && VisitStack.back().MinVisited > minVisitNum)
186     Записывает в VisitStack.back().MinVisited значение minVisitNum
188   Ветка препроцессора — #if 0 // Enable if needed when debugging.
189     Операция — dbgs() << "TarjanSCC: Popped node " << visitingN << " : minVisitNum = " << minVisitNum << "; Node visit num = " << nodeVisitNumbers[visitingN] << "\n"
194   Если (minVisitNum != nodeVisitNumbers[visitingN])
195     Переходит к следующей итерации — continue;
201   Тело цикла — do
202     Вызывает CurrentSCC.push_back(SCCNodeStack.back())
203     Вызывает SCCNodeStack.pop_back()
204     Записывает в nodeVisitNumbers[CurrentSCC.back()] значение ~0U
201   Условие продолжения — (CurrentSCC.back() != visitingN)
206   Завершает вызов без значения
```

<a id="sym-1914227"></a>

## llvm::scc_iterator::hasLoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 211 · function

```
bool llvm::scc_iterator::hasLoop() const
```

AST · строки 211–221

```
212 Вызывает assert(!CurrentSCC.empty() && "Dereferencing END SCC iterator!")
213 Если (CurrentSCC.size() > 1)
214   Возвращает true
215 Объявляет — NodeType *N = CurrentSCC.front();
216 Цикл — for (ChildItTy CI = GT::child_begin(N), CE = GT::child_end(N); CI != CE; ++CI)
218   Если (*CI == N)
219     Возвращает true
220 Возвращает false
```

<a id="sym-1914228"></a>

## llvm::scc_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 224 · function

```
scc_iterator<T> llvm::scc_begin(const T & G)
```

AST · строки 224–226

```
225 Возвращает scc_iterator<T>::begin(G)
```

<a id="sym-1914229"></a>

## llvm::scc_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 229 · function

```
scc_iterator<T> llvm::scc_end(const T & G)
```

AST · строки 229–231

```
230 Возвращает scc_iterator<T>::end(G)
```

<a id="sym-1914230"></a>

## llvm::scc_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 234 · function

```
scc_iterator<Inverse<T>> llvm::scc_begin(const Inverse<T> & G)
```

AST · строки 234–236

```
235 Возвращает scc_iterator<Inverse<T> >::begin(G)
```

<a id="sym-1914231"></a>

## llvm::scc_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SCCIterator.h, строка 239 · function

```
scc_iterator<Inverse<T>> llvm::scc_end(const Inverse<T> & G)
```

AST · строки 239–241

```
240 Возвращает scc_iterator<Inverse<T> >::end(G)
```

<a id="sym-1914232"></a>

## llvm::identity::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 52 · function

```
Ty & llvm::identity::operator ()(Ty & self) const
```

Границы Ctags · строки 52–54

```
53 Возвращает self
```

<a id="sym-1914233"></a>

## llvm::identity::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 55 · function

```
const Ty & llvm::identity::operator ()(const Ty & self) const
```

Границы Ctags · строки 55–57

```
56 Возвращает self
```

<a id="sym-1914234"></a>

## llvm::less_ptr::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 62 · function

```
bool llvm::less_ptr::operator ()(const Ty * left,const Ty * right) const
```

AST · строки 62–64

```
63 Возвращает *left < *right
```

<a id="sym-1914235"></a>

## llvm::greater_ptr::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 69 · function

```
bool llvm::greater_ptr::operator ()(const Ty * left,const Ty * right) const
```

AST · строки 69–71

```
70 Возвращает *right < *left
```

<a id="sym-1914236"></a>

## llvm::function_ref::callback_fn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 88 · function

```
Ret llvm::function_ref::callback_fn(intptr_t callable,Params...params)
```

AST · строки 88–91

```
89 Возвращает (*reinterpret_cast<Callable*>(callable))( std::forward<Params>(params)...)
```

<a id="sym-1914237"></a>

## llvm::function_ref::function_ref

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 95 · function

```
llvm::function_ref::function_ref(Callable && callable,typename std::enable_if<!std::is_same<typename std::remove_reference<Callable>::type,function_ref>::value>::type * =nullptr)
```

AST · строки 95–100

```
99 Инициализирует — : callback(callback_fn<typename std::remove_reference<Callable>::type>), callable(reinterpret_cast<intptr_t>(&callable))
100 Пустое тело функции.
```

<a id="sym-1914238"></a>

## llvm::function_ref::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 101 · function

```
Ret llvm::function_ref::operator ()(Params...params) const
```

AST · строки 101–103

```
102 Возвращает callback(callable, std::forward<Params>(params)...)
```

<a id="sym-1914239"></a>

## llvm::deleter

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 112 · function

```
void llvm::deleter(T * Ptr)
```

AST · строки 112–114

```
113 Операция — delete Ptr
```

<a id="sym-1914240"></a>

## llvm::mapped_iterator::getCurrent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 143 · function

```
const RootIt & llvm::mapped_iterator::getCurrent() const
```

Границы Ctags · строки 143–143

```
143 Возвращает current
```

<a id="sym-1914241"></a>

## llvm::mapped_iterator::getFunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 144 · function

```
const UnaryFunc & llvm::mapped_iterator::getFunc() const
```

Границы Ctags · строки 144–144

```
144 Возвращает Fn
```

<a id="sym-1914242"></a>

## llvm::mapped_iterator::mapped_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 146 · function

```
llvm::mapped_iterator::mapped_iterator(const RootIt & I,UnaryFunc F)
```

AST · строки 146–147

```
147 Инициализирует — : current(I), Fn(F)
147 Пустое тело функции.
```

<a id="sym-1914243"></a>

## llvm::mapped_iterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 149 · function

```
value_type llvm::mapped_iterator::operator *() const
```

Возвращает результат Fn с аргументами *current. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–151

```
150 Возвращает Fn(*current)
```

<a id="sym-1914244"></a>

## llvm::mapped_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 153 · function

```
mapped_iterator & llvm::mapped_iterator::operator ++()
```

Границы Ctags · строки 153–156

```
154 Операция — ++current
155 Возвращает *this
```

<a id="sym-1914245"></a>

## llvm::mapped_iterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 157 · function

```
mapped_iterator & llvm::mapped_iterator::operator --()
```

Границы Ctags · строки 157–160

```
158 Операция — --current
159 Возвращает *this
```

<a id="sym-1914246"></a>

## llvm::mapped_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 161 · function

```
mapped_iterator llvm::mapped_iterator::operator ++(int)
```

AST · строки 161–165

```
162 Объявляет — mapped_iterator __tmp = *this;
163 Операция — ++current
164 Возвращает __tmp
```

<a id="sym-1914247"></a>

## llvm::mapped_iterator::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 166 · function

```
mapped_iterator llvm::mapped_iterator::operator --(int)
```

AST · строки 166–170

```
167 Объявляет — mapped_iterator __tmp = *this;
168 Операция — --current
169 Возвращает __tmp
```

<a id="sym-1914248"></a>

## llvm::mapped_iterator::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 171 · function

```
mapped_iterator llvm::mapped_iterator::operator +(difference_type n) const
```

Возвращает результат mapped_iterator с аргументами current + n, Fn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–173

```
172 Возвращает mapped_iterator(current + n, Fn)
```

<a id="sym-1914249"></a>

## llvm::mapped_iterator::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 174 · function

```
mapped_iterator & llvm::mapped_iterator::operator +=(difference_type n)
```

Границы Ctags · строки 174–177

```
175 Обновляет current операцией += с n
176 Возвращает *this
```

<a id="sym-1914250"></a>

## llvm::mapped_iterator::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 178 · function

```
mapped_iterator llvm::mapped_iterator::operator -(difference_type n) const
```

Возвращает результат mapped_iterator с аргументами current - n, Fn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает mapped_iterator(current - n, Fn)
```

<a id="sym-1914251"></a>

## llvm::mapped_iterator::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 181 · function

```
mapped_iterator & llvm::mapped_iterator::operator -=(difference_type n)
```

Границы Ctags · строки 181–184

```
182 Обновляет current операцией -= с n
183 Возвращает *this
```

<a id="sym-1914252"></a>

## llvm::mapped_iterator::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 185 · function

```
reference llvm::mapped_iterator::operator [](difference_type n) const
```

AST · строки 185–185

```
185 Возвращает *(*this + n)
```

<a id="sym-1914253"></a>

## llvm::mapped_iterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 187 · function

```
bool llvm::mapped_iterator::operator !=(const mapped_iterator & X) const
```

AST · строки 187–187

```
187 Возвращает !operator==(X)
```

<a id="sym-1914254"></a>

## llvm::mapped_iterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 188 · function

```
bool llvm::mapped_iterator::operator ==(const mapped_iterator & X) const
```

Результат определяет оператор == для левого операнда current и правого операнда X.current.

AST · строки 188–190

```
189 Возвращает current == X.current
```

<a id="sym-1914255"></a>

## llvm::mapped_iterator::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 191 · function

```
bool llvm::mapped_iterator::operator <(const mapped_iterator & X) const
```

Результат определяет оператор < для левого операнда current и правого операнда X.current.

AST · строки 191–191

```
191 Возвращает current < X.current
```

<a id="sym-1914256"></a>

## llvm::mapped_iterator::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 193 · function

```
difference_type llvm::mapped_iterator::operator -(const mapped_iterator & X) const
```

AST · строки 193–195

```
194 Возвращает current - X.current
```

<a id="sym-1914257"></a>

## llvm::operator +

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 200 · function

```
mapped_iterator<Iterator,Func> llvm::operator +(typename mapped_iterator<Iterator,Func>::difference_type N,const mapped_iterator<Iterator,Func> & X)
```

AST · строки 200–203

```
202 Возвращает mapped_iterator<Iterator, Func>(X.getCurrent() - N, X.getFunc())
```

<a id="sym-1914258"></a>

## llvm::map_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 210 · function

```
mapped_iterator<ItTy,FuncTy> llvm::map_iterator(const ItTy & I,FuncTy F)
```

AST · строки 210–212

```
211 Возвращает mapped_iterator<ItTy, FuncTy>(I, F)
```

<a id="sym-1914259"></a>

## llvm::has_rbegin_impl::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 223 · prototype

```
no & llvm::has_rbegin_impl::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914260"></a>

## llvm::reverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 237 · function

```
decltype(make_range (C.rbegin (),C.rend ())) llvm::reverse(ContainerTy && C,typename std::enable_if<has_rbegin<ContainerTy>::value>::type * =nullptr)
```

AST · строки 237–241

```
240 Возвращает make_range(C.rbegin(), C.rend())
```

<a id="sym-1914261"></a>

## llvm::make_reverse_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 245 · function

```
std::reverse_iterator<IteratorTy> llvm::make_reverse_iterator(IteratorTy It)
```

AST · строки 245–247

```
246 Возвращает std::reverse_iterator<IteratorTy>(It)
```

<a id="sym-1914262"></a>

## llvm::reverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 253 · function

```
decltype(make_range (make_reverse_iterator (std::end (C)),make_reverse_iterator (std::begin (C)))) llvm::reverse(ContainerTy && C,typename std::enable_if<!has_rbegin<ContainerTy>::value>::type * =nullptr)
```

AST · строки 253–260

```
258 Возвращает make_range(make_reverse_iterator(std::end(C)), make_reverse_iterator(std::begin(C)))
```

<a id="sym-1914263"></a>

## llvm::filter_iterator::findNextValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 296 · function

```
void llvm::filter_iterator::findNextValid()
```

AST · строки 296–300

```
297 Вызывает assert(Payload && "Payload should be engaged when findNextValid is called")
298 Цикл с условием — while (this->I != Payload->End && !Payload->Pred(*this->I))
299   Вызывает BaseT::operator++()
```

<a id="sym-1914264"></a>

## llvm::filter_iterator::filter_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 304 · function

```
llvm::filter_iterator::filter_iterator(WrappedIteratorT Begin,WrappedIteratorT End,PredicateT Pred)
```

AST · строки 304–308

```
305 Инициализирует — : BaseT(std::move(Begin)), Payload(PayloadType{std::move(End), std::move(Pred)})
307 Вызывает findNextValid()
```

<a id="sym-1914265"></a>

## llvm::filter_iterator::filter_iterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 312 · function

```
llvm::filter_iterator::filter_iterator(WrappedIteratorT End)
```

AST · строки 312–312

```
312 Инициализирует — : BaseT(End)
312 Пустое тело функции.
```

<a id="sym-1914266"></a>

## llvm::filter_iterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 317 · function

```
filter_iterator & llvm::filter_iterator::operator ++()
```

Границы Ctags · строки 317–321

```
318 Вызывает BaseT::operator++()
319 Вызывает findNextValid()
320 Возвращает *this
```

<a id="sym-1914267"></a>

## llvm::make_filter_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 337 · function

```
iterator_range<filter_iterator<detail::IterOfRange<RangeT>,PredicateT>> llvm::make_filter_range(RangeT && Range,PredicateT Pred)
```

AST · строки 337–344

```
338 Операция — using FilterIteratorT = filter_iterator<detail::IterOfRange<RangeT>, PredicateT>;
340 Возвращает make_range(FilterIteratorT(std::begin(std::forward<RangeT>(Range)), std::end(std::forward<RangeT>(Range)), std::move(Pred)), FilterIteratorT(std::end(std::forward<RangeT>(Range))))
```

<a id="sym-1914268"></a>

## llvm::all_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 348 · prototype

```
bool llvm::all_of(R && range,UnaryPredicate && P)
```

[Разбор связанной реализации](symbols-1915.md#sym-1914295)

Комментарий исходника

```
forward declarations required by zip_shortest/zip_first
```

<a id="sym-1914269"></a>

## llvm::detail::zip_first::deres

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 362 · function

```
value_type llvm::detail::zip_first::deres(index_sequence<Ns...>)
```

AST · строки 362–364

```
363 Возвращает value_type(*std::get<Ns>(iterators)...)
```

<a id="sym-1914270"></a>

## llvm::detail::zip_first::tup_inc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 366 · function

```
decltype(iterators) llvm::detail::zip_first::tup_inc(index_sequence<Ns...>)
```

AST · строки 366–368

```
367 Возвращает std::tuple<Iters...>(std::next(std::get<Ns>(iterators))...)
```

<a id="sym-1914271"></a>

## llvm::detail::zip_first::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 371 · function

```
value_type llvm::detail::zip_first::operator *()
```

Возвращает результат deres с аргументами index_sequence_for<Iters...>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает deres(index_sequence_for<Iters...>{})
```

<a id="sym-1914272"></a>

## llvm::detail::zip_first::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 373 · function

```
void llvm::detail::zip_first::operator ++()
```

AST · строки 373–373

```
373 Записывает в iterators значение tup_inc(index_sequence_for<Iters...>{})
```

<a id="sym-1914273"></a>

## llvm::detail::zip_first::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 375 · function

```
bool llvm::detail::zip_first::operator !=(const zip_first<Iters...> & other) const
```

AST · строки 375–377

```
376 Возвращает std::get<0>(iterators) != std::get<0>(other.iterators)
```

<a id="sym-1914274"></a>

## llvm::detail::zip_first::zip_first

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 378 · function

```
llvm::detail::zip_first::zip_first(Iters &&...ts)
```

AST · строки 378–378

```
378 Инициализирует — : iterators(std::forward<Iters>(ts)...)
378 Пустое тело функции.
```

<a id="sym-1914275"></a>

## llvm::detail::zip_shortest::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 383 · function

```
bool llvm::detail::zip_shortest::test(const zip_first<Iters...> & other,index_sequence<Ns...>) const
```

AST · строки 383–387

```
384 Возвращает all_of(std::initializer_list<bool>{std::get<Ns>(this->iterators) != std::get<Ns>(other.iterators)...}, identity<bool>{})
```

<a id="sym-1914276"></a>

## llvm::detail::zip_shortest::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 390 · function

```
bool llvm::detail::zip_shortest::operator !=(const zip_first<Iters...> & other) const
```

Возвращает результат test с аргументами other, index_sequence_for<Iters...>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–392

```
391 Возвращает test(other, index_sequence_for<Iters...>{})
```

<a id="sym-1914277"></a>

## llvm::detail::zip_shortest::zip_shortest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 393 · function

```
llvm::detail::zip_shortest::zip_shortest(Iters &&...ts)
```

AST · строки 393–394

```
394 Инициализирует — : zip_first<Iters...>(std::forward<Iters>(ts)...)
394 Пустое тело функции.
```

<a id="sym-1914278"></a>

## llvm::detail::zippy::begin_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 404 · function

```
iterator llvm::detail::zippy::begin_impl(index_sequence<Ns...>)
```

AST · строки 404–406

```
405 Возвращает iterator(std::begin(std::get<Ns>(ts))...)
```

<a id="sym-1914279"></a>

## llvm::detail::zippy::end_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 407 · function

```
iterator llvm::detail::zippy::end_impl(index_sequence<Ns...>)
```

AST · строки 407–409

```
408 Возвращает iterator(std::end(std::get<Ns>(ts))...)
```

<a id="sym-1914280"></a>

## llvm::detail::zippy::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 412 · function

```
iterator llvm::detail::zippy::begin()
```

Возвращает результат begin_impl с аргументами index_sequence_for<Args...>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–412

```
412 Возвращает begin_impl(index_sequence_for<Args...>{})
```

<a id="sym-1914281"></a>

## llvm::detail::zippy::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 413 · function

```
iterator llvm::detail::zippy::end()
```

Возвращает результат end_impl с аргументами index_sequence_for<Args...>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–413

```
413 Возвращает end_impl(index_sequence_for<Args...>{})
```

<a id="sym-1914282"></a>

## llvm::detail::zippy::zippy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 414 · function

```
llvm::detail::zippy::zippy(Args &&...ts_)
```

AST · строки 414–414

```
414 Инициализирует — : ts(std::forward<Args>(ts_)...)
414 Пустое тело функции.
```

<a id="sym-1914283"></a>

## llvm::zip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 420 · function

```
detail::zippy<detail::zip_shortest,T,U,Args...> llvm::zip(T && t,U && u,Args &&...args)
```

AST · строки 420–424

```
422 Возвращает detail::zippy<detail::zip_shortest, T, U, Args...>( std::forward<T>(t), std::forward<U>(u), std::forward<Args>(args)...)
```

<a id="sym-1914284"></a>

## llvm::zip_first

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 429 · function

```
detail::zippy<detail::zip_first,T,U,Args...> llvm::zip_first(T && t,U && u,Args &&...args)
```

AST · строки 429–433

```
431 Возвращает detail::zippy<detail::zip_first, T, U, Args...>( std::forward<T>(t), std::forward<U>(u), std::forward<Args>(args)...)
```

<a id="sym-1914285"></a>

## llvm::less_first::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 442 · function

```
bool llvm::less_first::operator ()(const T & lhs,const T & rhs) const
```

Результат определяет оператор < для левого операнда lhs.first и правого операнда rhs.first.

AST · строки 442–444

```
443 Возвращает lhs.first < rhs.first
```

<a id="sym-1914286"></a>

## llvm::less_second::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 450 · function

```
bool llvm::less_second::operator ()(const T & lhs,const T & rhs) const
```

Результат определяет оператор < для левого операнда lhs.second и правого операнда rhs.second.

AST · строки 450–452

```
451 Возвращает lhs.second < rhs.second
```

<a id="sym-1914287"></a>

## llvm::integer_sequence::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 461 · function

```
LLVM_CONSTEXPR size_t llvm::integer_sequence::size()
```

AST · строки 461–461

```
461 Возвращает sizeof...(I)
```

<a id="sym-1914288"></a>

## llvm::array_lengthof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 483 · function

```
LLVM_CONSTEXPR size_t llvm::array_lengthof(T (&)[N])
```

AST · строки 483–485

```
484 Возвращает N
```

<a id="sym-1914289"></a>

## llvm::array_pod_sort_comparator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 490 · function

```
int __cdecl llvm::array_pod_sort_comparator(const void * P1,const void * P2)
```

AST · строки 490–498

```
491 Если (std::less<T>()(*reinterpret_cast<const T*>(P1), *reinterpret_cast<const T*>(P2)))
493   Возвращает -1
494 Если (std::less<T>()(*reinterpret_cast<const T*>(P2), *reinterpret_cast<const T*>(P1)))
496   Возвращает 1
497 Возвращает 0
```

<a id="sym-1914290"></a>

## llvm::get_array_pod_sort_comparator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 508 · function

```
llvm_cmp_func llvm::get_array_pod_sort_comparator(const T &)
```

AST · строки 508–510

```
509 Возвращает array_pod_sort_comparator<T>
```

<a id="sym-1914291"></a>

## llvm::array_pod_sort

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 528 · function

```
void llvm::array_pod_sort(IteratorTy Start,IteratorTy End)
```

AST · строки 528–534

```
531 Объявляет — auto NElts = End - Start;
532 Если (NElts <= 1)
532   Завершает вызов без значения
533 Вызывает qsort(&*Start, NElts, sizeof(*Start), get_array_pod_sort_comparator(*Start))
```

<a id="sym-1914292"></a>

## llvm::array_pod_sort

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 538 · function

```
void llvm::array_pod_sort(IteratorTy Start,IteratorTy End,int (__cdecl * Compare)(const typename std::iterator_traits<IteratorTy>::value_type *,const typename std::iterator_traits<IteratorTy>::value_type *))
```

AST · строки 538–549

```
545 Объявляет — auto NElts = End - Start;
546 Если (NElts <= 1)
546   Завершает вызов без значения
547 Вызывает qsort(&*Start, NElts, sizeof(*Start), reinterpret_cast<int (__cdecl *)(const void *, const void *)>(Compare))
```

<a id="sym-1914293"></a>

## llvm::DeleteContainerPointers

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 558 · function

```
void llvm::DeleteContainerPointers(Container & C)
```

AST · строки 558–562

```
559 Цикл — for (typename Container::iterator I = C.begin(), E = C.end(); I != E; ++I)
560   Операция — delete *I
561 Вызывает C.clear()
```

<a id="sym-1914294"></a>

## llvm::DeleteContainerSeconds

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 567 · function

```
void llvm::DeleteContainerSeconds(Container & C)
```

AST · строки 567–571

```
568 Цикл — for (typename Container::iterator I = C.begin(), E = C.end(); I != E; ++I)
569   Операция — delete I->second
570 Вызывает C.clear()
```

<a id="sym-1914295"></a>

## llvm::all_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 576 · function

```
bool llvm::all_of(R && Range,UnaryPredicate && P)
```

AST · строки 576–579

```
577 Возвращает std::all_of(Range.begin(), Range.end(), std::forward<UnaryPredicate>(P))
```

<a id="sym-1914296"></a>

## llvm::make_unique

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 597 · function

```
std::enable_if<!std::is_array<T>::value,std::unique_ptr<T>>::type llvm::make_unique(Args &&...args)
```

AST · строки 597–599

```
598 Возвращает std::unique_ptr<T>(new T(std::forward<Args>(args)...))
```

<a id="sym-1914297"></a>

## llvm::make_unique

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 612 · function

```
llvm::make_unique(size_t n)
```

AST · строки 612–614

```
613 Возвращает std::unique_ptr<T>(new typename std::remove_extent<T>::type[n]())
```

<a id="sym-1914298"></a>

## llvm::make_unique

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 619 · prototype

```
std::enable_if<std::extent<T>::value!=0>::type llvm::make_unique(Args &&...)
```

Явное объявление · строки 619–619

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1914299"></a>

## llvm::FreeDeleter::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 622 · function

```
void llvm::FreeDeleter::operator ()(void * v)
```

AST · строки 622–624

```
623 Вызывает ::free(v)
```

<a id="sym-1914300"></a>

## llvm::pair_hash::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 629 · function

```
size_t llvm::pair_hash::operator ()(const std::pair<First,Second> & P) const
```

AST · строки 629–631

```
630 Возвращает std::hash<First>()(P.first) * 31 + std::hash<Second>()(P.second)
```

<a id="sym-1914301"></a>

## llvm::less::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 636 · function

```
bool llvm::less::operator ()(A && a,B && b) const
```

AST · строки 636–638

```
637 Возвращает std::forward<A>(a) < std::forward<B>(b)
```

<a id="sym-1914302"></a>

## llvm::equal::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 643 · function

```
bool llvm::equal::operator ()(A && a,B && b) const
```

AST · строки 643–645

```
644 Возвращает std::forward<A>(a) == std::forward<B>(b)
```

<a id="sym-1914303"></a>

## llvm::deref::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/STLExtras.h, строка 656 · function

```
decltype(func (* lhs,* rhs)) llvm::deref::operator ()(A & lhs,B & rhs) const
```

AST · строки 656–660

```
657 Вызывает assert(lhs)
658 Вызывает assert(rhs)
659 Возвращает func(*lhs, *rhs)
```

<a id="sym-1914304"></a>

## llvm::ScopedHashTableVal::ScopedHashTableVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 49 · function

```
llvm::ScopedHashTableVal::ScopedHashTableVal(const K & key,const V & val)
```

AST · строки 49–49

```
49 Инициализирует — : Key(key), Val(val)
49 Пустое тело функции.
```

<a id="sym-1914305"></a>

## llvm::ScopedHashTableVal::getKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 52 · function

```
const K & llvm::ScopedHashTableVal::getKey() const
```

Границы Ctags · строки 52–52

```
52 Возвращает Key
```

<a id="sym-1914306"></a>

## llvm::ScopedHashTableVal::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 53 · function

```
const V & llvm::ScopedHashTableVal::getValue() const
```

Границы Ctags · строки 53–53

```
53 Возвращает Val
```

<a id="sym-1914307"></a>

## llvm::ScopedHashTableVal::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 54 · function

```
V & llvm::ScopedHashTableVal::getValue()
```

Границы Ctags · строки 54–54

```
54 Возвращает Val
```

<a id="sym-1914308"></a>

## llvm::ScopedHashTableVal::getNextForKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 56 · function

```
ScopedHashTableVal * llvm::ScopedHashTableVal::getNextForKey()
```

AST · строки 56–56

```
56 Возвращает NextForKey
```

<a id="sym-1914309"></a>

## llvm::ScopedHashTableVal::getNextForKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 57 · function

```
const ScopedHashTableVal * llvm::ScopedHashTableVal::getNextForKey() const
```

AST · строки 57–57

```
57 Возвращает NextForKey
```

<a id="sym-1914310"></a>

## llvm::ScopedHashTableVal::getNextInScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 58 · function

```
ScopedHashTableVal * llvm::ScopedHashTableVal::getNextInScope()
```

AST · строки 58–58

```
58 Возвращает NextInScope
```

<a id="sym-1914311"></a>

## llvm::ScopedHashTableVal::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 61 · function

```
ScopedHashTableVal * llvm::ScopedHashTableVal::Create(ScopedHashTableVal * nextInScope,ScopedHashTableVal * nextForKey,const K & key,const V & val,AllocatorTy & Allocator)
```

AST · строки 61–71

```
65 Объявляет — ScopedHashTableVal *New = Allocator.template Allocate<ScopedHashTableVal>();
67 Операция — new (New) ScopedHashTableVal(key, val)
68 Записывает в New->NextInScope значение nextInScope
69 Записывает в New->NextForKey значение nextForKey
70 Возвращает New
```

<a id="sym-1914312"></a>

## llvm::ScopedHashTableVal::Destroy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 74 · function

```
void llvm::ScopedHashTableVal::Destroy(AllocatorTy & Allocator)
```

AST · строки 74–78

```
76 Вызывает this->~ScopedHashTableVal()
77 Вызывает Allocator.Deallocate(this)
```

<a id="sym-1914313"></a>

## llvm::ScopedHashTableScope::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 93 · prototype

```
void llvm::ScopedHashTableScope::operator =(ScopedHashTableScope &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1914314"></a>

## llvm::ScopedHashTableScope::ScopedHashTableScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 94 · prototype

```
llvm::ScopedHashTableScope::ScopedHashTableScope(ScopedHashTableScope &)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1914315"></a>

## llvm::ScopedHashTableScope::ScopedHashTableScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 96 · prototype

```
llvm::ScopedHashTableScope::ScopedHashTableScope(ScopedHashTable<K,V,KInfo,AllocatorTy> & HT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914316"></a>

## llvm::ScopedHashTableScope::~ScopedHashTableScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 97 · prototype

```
llvm::ScopedHashTableScope::~ScopedHashTableScope()
```

[Разбор связанной реализации](symbols-1915.md#sym-1914344)

<a id="sym-1914317"></a>

## llvm::ScopedHashTableScope::getParentScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 99 · function

```
ScopedHashTableScope * llvm::ScopedHashTableScope::getParentScope()
```

AST · строки 99–99

```
99 Возвращает PrevScope
```

<a id="sym-1914318"></a>

## llvm::ScopedHashTableScope::getParentScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 100 · function

```
const ScopedHashTableScope * llvm::ScopedHashTableScope::getParentScope() const
```

AST · строки 100–100

```
100 Возвращает PrevScope
```

<a id="sym-1914319"></a>

## llvm::ScopedHashTableScope::getLastValInScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 104 · function

```
ScopedHashTableVal<K,V> * llvm::ScopedHashTableScope::getLastValInScope()
```

AST · строки 104–106

```
105 Возвращает LastValInScope
```

<a id="sym-1914320"></a>

## llvm::ScopedHashTableScope::setLastValInScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 107 · function

```
void llvm::ScopedHashTableScope::setLastValInScope(ScopedHashTableVal<K,V> * Val)
```

Выполняет присваивание LastValInScope из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–109

```
108 Записывает в LastValInScope значение Val
```

<a id="sym-1914321"></a>

## llvm::ScopedHashTableIterator::ScopedHashTableIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 117 · function

```
llvm::ScopedHashTableIterator::ScopedHashTableIterator(ScopedHashTableVal<K,V> * node)
```

AST · строки 117–117

```
117 Инициализирует — : Node(node)
117 Пустое тело функции.
```

<a id="sym-1914322"></a>

## llvm::ScopedHashTableIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 119 · function

```
V & llvm::ScopedHashTableIterator::operator *() const
```

Границы Ctags · строки 119–122

```
120 Вызывает assert(Node && "Dereference end()")
121 Возвращает Node->getValue()
```

<a id="sym-1914323"></a>

## llvm::ScopedHashTableIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 123 · function

```
V * llvm::ScopedHashTableIterator::operator ->() const
```

AST · строки 123–125

```
124 Возвращает &Node->getValue()
```

<a id="sym-1914324"></a>

## llvm::ScopedHashTableIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 127 · function

```
bool llvm::ScopedHashTableIterator::operator ==(const ScopedHashTableIterator & RHS) const
```

Результат определяет оператор == для левого операнда Node и правого операнда RHS.Node.

AST · строки 127–129

```
128 Возвращает Node == RHS.Node
```

<a id="sym-1914325"></a>

## llvm::ScopedHashTableIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 130 · function

```
bool llvm::ScopedHashTableIterator::operator !=(const ScopedHashTableIterator & RHS) const
```

Результат определяет оператор != для левого операнда Node и правого операнда RHS.Node.

AST · строки 130–132

```
131 Возвращает Node != RHS.Node
```

<a id="sym-1914326"></a>

## llvm::ScopedHashTableIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 134 · function

```
ScopedHashTableIterator & llvm::ScopedHashTableIterator::operator ++()
```

Границы Ctags · строки 134–138

```
135 Вызывает assert(Node && "incrementing past end()")
136 Записывает в Node значение Node->getNextForKey()
137 Возвращает *this
```

<a id="sym-1914327"></a>

## llvm::ScopedHashTableIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 139 · function

```
ScopedHashTableIterator llvm::ScopedHashTableIterator::operator ++(int)
```

AST · строки 139–141

```
140 Объявляет — ScopedHashTableIterator tmp = *this;
140 Операция — ++*this
140 Возвращает tmp
```

<a id="sym-1914328"></a>

## llvm::ScopedHashTable::ScopedHashTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 159 · prototype

```
llvm::ScopedHashTable::ScopedHashTable(const ScopedHashTable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914329"></a>

## llvm::ScopedHashTable::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 160 · prototype

```
void llvm::ScopedHashTable::operator =(const ScopedHashTable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914330"></a>

## llvm::ScopedHashTable::ScopedHashTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 163 · function

```
llvm::ScopedHashTable::ScopedHashTable()
```

AST · строки 163–163

```
163 Инициализирует — : CurScope(nullptr)
163 Пустое тело функции.
```

<a id="sym-1914331"></a>

## llvm::ScopedHashTable::ScopedHashTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 164 · function

```
llvm::ScopedHashTable::ScopedHashTable(AllocatorTy A)
```

AST · строки 164–164

```
164 Инициализирует — : CurScope(0), Allocator(A)
164 Пустое тело функции.
```

<a id="sym-1914332"></a>

## llvm::ScopedHashTable::~ScopedHashTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 165 · function

```
llvm::ScopedHashTable::~ScopedHashTable()
```

AST · строки 165–167

```
166 Вызывает assert(!CurScope && TopLevelMap.empty() && "Scope imbalance!")
```

<a id="sym-1914333"></a>

## llvm::ScopedHashTable::getAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 171 · function

```
AllocatorTy & llvm::ScopedHashTable::getAllocator()
```

Границы Ctags · строки 171–171

```
171 Возвращает Allocator
```

<a id="sym-1914334"></a>

## llvm::ScopedHashTable::getAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 172 · function

```
const AllocatorTy & llvm::ScopedHashTable::getAllocator() const
```

Границы Ctags · строки 172–172

```
172 Возвращает Allocator
```

<a id="sym-1914335"></a>

## llvm::ScopedHashTable::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 175 · function

```
size_type llvm::ScopedHashTable::count(const K & Key) const
```

Возвращает результат TopLevelMap.count с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–177

```
176 Возвращает TopLevelMap.count(Key)
```

<a id="sym-1914336"></a>

## llvm::ScopedHashTable::lookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 179 · function

```
V llvm::ScopedHashTable::lookup(const K & Key)
```

AST · строки 179–185

```
180 Объявляет — typename DenseMap<K, ValTy*, KInfo>::iterator I = TopLevelMap.find(Key);
181 Если (I != TopLevelMap.end())
182   Возвращает I->second->getValue()
184 Возвращает V()
```

<a id="sym-1914337"></a>

## llvm::ScopedHashTable::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 187 · function

```
void llvm::ScopedHashTable::insert(const K & Key,const V & Val)
```

Передаёт управление insertIntoScope с аргументами CurScope, Key, Val. Сам вызов записан как отдельная инструкция.

AST · строки 187–189

```
188 Вызывает insertIntoScope(CurScope, Key, Val)
```

<a id="sym-1914338"></a>

## llvm::ScopedHashTable::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 193 · function

```
iterator llvm::ScopedHashTable::end()
```

Возвращает результат iterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает iterator(0)
```

<a id="sym-1914339"></a>

## llvm::ScopedHashTable::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 195 · function

```
iterator llvm::ScopedHashTable::begin(const K & Key)
```

AST · строки 195–200

```
196 Объявляет — typename DenseMap<K, ValTy*, KInfo>::iterator I = TopLevelMap.find(Key);
198 Если (I == TopLevelMap.end())
198   Возвращает end()
199 Возвращает iterator(I->second)
```

<a id="sym-1914340"></a>

## llvm::ScopedHashTable::getCurScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 202 · function

```
ScopeTy * llvm::ScopedHashTable::getCurScope()
```

AST · строки 202–202

```
202 Возвращает CurScope
```

<a id="sym-1914341"></a>

## llvm::ScopedHashTable::getCurScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 203 · function

```
const ScopeTy * llvm::ScopedHashTable::getCurScope() const
```

AST · строки 203–203

```
203 Возвращает CurScope
```

<a id="sym-1914342"></a>

## llvm::ScopedHashTable::insertIntoScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 209 · function

```
void llvm::ScopedHashTable::insertIntoScope(ScopeTy * S,const K & Key,const V & Val)
```

AST · строки 209–215

```
210 Вызывает assert(S && "No scope active!")
211 Объявляет — ScopedHashTableVal<K, V> *&KeyEntry = TopLevelMap[Key];
212 Записывает в KeyEntry значение ValTy::Create(S->getLastValInScope(), KeyEntry, Key, Val, Allocator)
214 Вызывает S->setLastValInScope(KeyEntry)
```

<a id="sym-1914343"></a>

## llvm::ScopedHashTableScope::ScopedHashTableScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 222 · function

```
llvm::ScopedHashTableScope::ScopedHashTableScope(ScopedHashTable<K,V,KInfo,Allocator> & ht)
```

AST · строки 222–226

```
222 Инициализирует — : HT(ht)
223 Записывает в PrevScope значение HT.CurScope
224 Записывает в HT.CurScope значение this
225 Записывает в LastValInScope значение nullptr
```

<a id="sym-1914344"></a>

## llvm::ScopedHashTableScope::~ScopedHashTableScope

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/ScopedHashTable.h, строка 229 · function

```
llvm::ScopedHashTableScope::~ScopedHashTableScope()
```

AST · строки 229–252

```
230 Вызывает assert(HT.CurScope == this && "Scope imbalance!")
231 Записывает в HT.CurScope значение PrevScope
234 Цикл с условием — while (ScopedHashTableVal<K, V> *ThisEntry = LastValInScope)
236   Если (!ThisEntry->getNextForKey())
237     Вызывает assert(HT.TopLevelMap[ThisEntry->getKey()] == ThisEntry && "Scope imbalance!")
239     Вызывает HT.TopLevelMap.erase(ThisEntry->getKey())
240   Иначе
241     Объявляет — ScopedHashTableVal<K, V> *&KeyEntry = HT.TopLevelMap[ThisEntry->getKey()];
242     Вызывает assert(KeyEntry == ThisEntry && "Scope imbalance!")
243     Записывает в KeyEntry значение ThisEntry->getNextForKey()
247   Записывает в LastValInScope значение ThisEntry->getNextInScope()
250   Вызывает ThisEntry->Destroy(HT.getAllocator())
```

<a id="sym-1914345"></a>

## llvm::set_union

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetOperations.h, строка 23 · function

```
bool llvm::set_union(S1Ty & S1,const S2Ty & S2)
```

AST · строки 23–32

```
24 Объявляет — bool Changed = false;
26 Цикл — for (typename S2Ty::const_iterator SI = S2.begin(), SE = S2.end(); SI != SE; ++SI)
28   Если (S1.insert(*SI).second)
29     Записывает в Changed значение true
31 Возвращает Changed
```

<a id="sym-1914346"></a>

## llvm::set_intersect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetOperations.h, строка 40 · function

```
void llvm::set_intersect(S1Ty & S1,const S2Ty & S2)
```

AST · строки 40–46

```
41 Цикл — for (typename S1Ty::iterator I = S1.begin(); I != S1.end();)
42   Объявляет — const typename S1Ty::key_type &E = *I;
43   Операция — ++I
44   Если (!S2.count(E))
44     Вызывает S1.erase(E)
```

<a id="sym-1914347"></a>

## llvm::set_difference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetOperations.h, строка 51 · function

```
S1Ty llvm::set_difference(const S1Ty & S1,const S2Ty & S2)
```

AST · строки 51–58

```
52 Объявляет — S1Ty Result;
53 Цикл — for (typename S1Ty::const_iterator SI = S1.begin(), SE = S1.end(); SI != SE; ++SI)
55   Если (!S2.count(*SI))
56     Вызывает Result.insert(*SI)
57 Возвращает Result
```

<a id="sym-1914348"></a>

## llvm::set_subtract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetOperations.h, строка 63 · function

```
void llvm::set_subtract(S1Ty & S1,const S2Ty & S2)
```

AST · строки 63–67

```
64 Цикл — for (typename S2Ty::const_iterator SI = S2.begin(), SE = S2.end(); SI != SE; ++SI)
66   Вызывает S1.erase(*SI)
```

<a id="sym-1914349"></a>

## llvm::SetVector::SetVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 50 · function

```
llvm::SetVector::SetVector()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1914350"></a>

## llvm::SetVector::SetVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 54 · function

```
llvm::SetVector::SetVector(It Start,It End)
```

Передаёт управление insert с аргументами Start, End. Сам вызов записан как отдельная инструкция.

AST · строки 54–56

```
55 Вызывает insert(Start, End)
```

<a id="sym-1914351"></a>

## llvm::SetVector::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 59 · function

```
bool llvm::SetVector::empty() const
```

Возвращает результат vector_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает vector_.empty()
```

<a id="sym-1914352"></a>

## llvm::SetVector::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 64 · function

```
size_type llvm::SetVector::size() const
```

Возвращает результат vector_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает vector_.size()
```

<a id="sym-1914353"></a>

## llvm::SetVector::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 69 · function

```
iterator llvm::SetVector::begin()
```

Возвращает результат vector_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает vector_.begin()
```

<a id="sym-1914354"></a>

## llvm::SetVector::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 74 · function

```
const_iterator llvm::SetVector::begin() const
```

Возвращает результат vector_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает vector_.begin()
```

<a id="sym-1914355"></a>

## llvm::SetVector::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 79 · function

```
iterator llvm::SetVector::end()
```

Возвращает результат vector_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает vector_.end()
```

<a id="sym-1914356"></a>

## llvm::SetVector::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 84 · function

```
const_iterator llvm::SetVector::end() const
```

Возвращает результат vector_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает vector_.end()
```

<a id="sym-1914357"></a>

## llvm::SetVector::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 89 · function

```
const T & llvm::SetVector::back() const
```

Границы Ctags · строки 89–92

```
90 Вызывает assert(!empty() && "Cannot call back() on empty SetVector!")
91 Возвращает vector_.back()
```

<a id="sym-1914358"></a>

## llvm::SetVector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 95 · function

```
const_reference llvm::SetVector::operator [](size_type n) const
```

AST · строки 95–98

```
96 Вызывает assert(n < vector_.size() && "SetVector access out of range!")
97 Возвращает vector_[n]
```

<a id="sym-1914359"></a>

## llvm::SetVector::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 102 · function

```
bool llvm::SetVector::insert(const value_type & X)
```

AST · строки 102–107

```
103 Объявляет — bool result = set_.insert(X).second;
104 Если (result)
105   Вызывает vector_.push_back(X)
106 Возвращает result
```

<a id="sym-1914360"></a>

## llvm::SetVector::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 111 · function

```
void llvm::SetVector::insert(It Start,It End)
```

AST · строки 111–115

```
112 Цикл — for (; Start != End; ++Start)
113   Если (set_.insert(*Start).second)
114     Вызывает vector_.push_back(*Start)
```

<a id="sym-1914361"></a>

## llvm::SetVector::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 118 · function

```
bool llvm::SetVector::remove(const value_type & X)
```

AST · строки 118–127

```
119 Если (set_.erase(X))
120   Объявляет — typename vector_type::iterator I = std::find(vector_.begin(), vector_.end(), X);
122   Вызывает assert(I != vector_.end() && "Corrupted SetVector instances!")
123   Вызывает vector_.erase(I)
124   Возвращает true
126 Возвращает false
```

<a id="sym-1914362"></a>

## llvm::SetVector::remove_if

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 143 · function

```
bool llvm::SetVector::remove_if(UnaryPredicate P)
```

AST · строки 143–151

```
144 Объявляет — typename vector_type::iterator I = std::remove_if(vector_.begin(), vector_.end(), TestAndEraseFromSet<UnaryPredicate>(P, set_));
147 Если (I == vector_.end())
148   Возвращает false
149 Вызывает vector_.erase(I, vector_.end())
150 Возвращает true
```

<a id="sym-1914363"></a>

## llvm::SetVector::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 156 · function

```
size_type llvm::SetVector::count(const key_type & key) const
```

Возвращает результат set_.count с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–158

```
157 Возвращает set_.count(key)
```

<a id="sym-1914364"></a>

## llvm::SetVector::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 161 · function

```
void llvm::SetVector::clear()
```

AST · строки 161–164

```
162 Вызывает set_.clear()
163 Вызывает vector_.clear()
```

<a id="sym-1914365"></a>

## llvm::SetVector::pop_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 167 · function

```
void llvm::SetVector::pop_back()
```

AST · строки 167–171

```
168 Вызывает assert(!empty() && "Cannot remove an element from an empty SetVector!")
169 Вызывает set_.erase(back())
170 Вызывает vector_.pop_back()
```

<a id="sym-1914366"></a>

## llvm::SetVector::pop_back_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 173 · function

```
T LLVM_ATTRIBUTE_UNUSED_RESULT llvm::SetVector::pop_back_val()
```

AST · строки 173–177

```
174 Объявляет — T Ret = back();
175 Вызывает pop_back()
176 Возвращает Ret
```

<a id="sym-1914367"></a>

## llvm::SetVector::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 179 · function

```
bool llvm::SetVector::operator ==(const SetVector & that) const
```

Результат определяет оператор == для левого операнда vector_ и правого операнда that.vector_.

AST · строки 179–181

```
180 Возвращает vector_ == that.vector_
```

<a id="sym-1914368"></a>

## llvm::SetVector::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 183 · function

```
bool llvm::SetVector::operator !=(const SetVector & that) const
```

Результат определяет оператор != для левого операнда vector_ и правого операнда that.vector_.

AST · строки 183–185

```
184 Возвращает vector_ != that.vector_
```

<a id="sym-1914369"></a>

## llvm::SetVector::TestAndEraseFromSet::TestAndEraseFromSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 198 · function

```
llvm::SetVector::TestAndEraseFromSet::TestAndEraseFromSet(UnaryPredicate P,set_type & set_)
```

AST · строки 198–198

```
198 Инициализирует — : P(P), set_(set_)
198 Пустое тело функции.
```

<a id="sym-1914370"></a>

## llvm::SetVector::TestAndEraseFromSet::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 201 · function

```
bool llvm::SetVector::TestAndEraseFromSet::operator ()(const ArgumentT & Arg)
```

AST · строки 201–207

```
202 Если (P(Arg))
203   Вызывает set_.erase(Arg)
204   Возвращает true
206 Возвращает false
```

<a id="sym-1914371"></a>

## llvm::SmallSetVector::SmallSetVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 219 · function

```
llvm::SmallSetVector::SmallSetVector()
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1914372"></a>

## llvm::SmallSetVector::SmallSetVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SetVector.h, строка 223 · function

```
llvm::SmallSetVector::SmallSetVector(It Start,It End)
```

Передаёт управление this->insert с аргументами Start, End. Сам вызов записан как отдельная инструкция.

AST · строки 223–225

```
224 Вызывает this->insert(Start, End)
```

<a id="sym-1914373"></a>

## llvm::SmallBitVector::reference::reference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 67 · function

```
llvm::SmallBitVector::reference::reference(SmallBitVector & b,unsigned Idx)
```

AST · строки 67–67

```
67 Инициализирует — : TheVector(b), BitPos(Idx)
67 Пустое тело функции.
```

<a id="sym-1914374"></a>

## llvm::SmallBitVector::reference::reference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 69 · prototype

```
llvm::SmallBitVector::reference::reference(const reference &)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1914375"></a>

## llvm::SmallBitVector::reference::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 71 · function

```
reference & llvm::SmallBitVector::reference::operator =(reference t)
```

Границы Ctags · строки 71–74

```
72 Записывает в *this значение bool(t)
73 Возвращает *this
```

<a id="sym-1914376"></a>

## llvm::SmallBitVector::reference::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 76 · function

```
reference & llvm::SmallBitVector::reference::operator =(bool t)
```

Границы Ctags · строки 76–82

```
77 Если (t)
78   Вызывает TheVector.set(BitPos)
79 Иначе
80   Вызывает TheVector.reset(BitPos)
81 Возвращает *this
```

<a id="sym-1914377"></a>

## llvm::SmallBitVector::reference::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 84 · function

```
llvm::SmallBitVector::reference::operator bool() const
```

Границы Ctags с фрагментами · строки 84–86

```
85 Возвращает const_cast<const SmallBitVector &>(TheVector).operator[](BitPos)
```

<a id="sym-1914378"></a>

## llvm::SmallBitVector::isSmall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 90 · function

```
bool llvm::SmallBitVector::isSmall() const
```

AST · строки 90–92

```
91 Возвращает X & uintptr_t(1)
```

<a id="sym-1914379"></a>

## llvm::SmallBitVector::getPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 94 · function

```
BitVector * llvm::SmallBitVector::getPointer() const
```

AST · строки 94–97

```
95 Вызывает assert(!isSmall())
96 Возвращает reinterpret_cast<BitVector *>(X)
```

<a id="sym-1914380"></a>

## llvm::SmallBitVector::switchToSmall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 99 · function

```
void llvm::SmallBitVector::switchToSmall(uintptr_t NewSmallBits,size_t NewSize)
```

AST · строки 99–103

```
100 Записывает в X значение 1
101 Вызывает setSmallSize(NewSize)
102 Вызывает setSmallBits(NewSmallBits)
```

<a id="sym-1914381"></a>

## llvm::SmallBitVector::switchToLarge

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 105 · function

```
void llvm::SmallBitVector::switchToLarge(BitVector * BV)
```

AST · строки 105–108

```
106 Записывает в X значение reinterpret_cast<uintptr_t>(BV)
107 Вызывает assert(!isSmall() && "Tried to use an unaligned pointer")
```

<a id="sym-1914382"></a>

## llvm::SmallBitVector::getSmallRawBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 112 · function

```
uintptr_t llvm::SmallBitVector::getSmallRawBits() const
```

AST · строки 112–115

```
113 Вызывает assert(isSmall())
114 Возвращает X >> 1
```

<a id="sym-1914383"></a>

## llvm::SmallBitVector::setSmallRawBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 117 · function

```
void llvm::SmallBitVector::setSmallRawBits(uintptr_t NewRawBits)
```

AST · строки 117–120

```
118 Вызывает assert(isSmall())
119 Записывает в X значение (NewRawBits << 1) | uintptr_t(1)
```

<a id="sym-1914384"></a>

## llvm::SmallBitVector::getSmallSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 123 · function

```
size_t llvm::SmallBitVector::getSmallSize() const
```

AST · строки 123–125

```
124 Возвращает getSmallRawBits() >> SmallNumDataBits
```

<a id="sym-1914385"></a>

## llvm::SmallBitVector::setSmallSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 127 · function

```
void llvm::SmallBitVector::setSmallSize(size_t Size)
```

AST · строки 127–129

```
128 Вызывает setSmallRawBits(getSmallBits() | (Size << SmallNumDataBits))
```

<a id="sym-1914386"></a>

## llvm::SmallBitVector::getSmallBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 132 · function

```
uintptr_t llvm::SmallBitVector::getSmallBits() const
```

AST · строки 132–134

```
133 Возвращает getSmallRawBits() & ~(~uintptr_t(0) << getSmallSize())
```

<a id="sym-1914387"></a>

## llvm::SmallBitVector::setSmallBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 136 · function

```
void llvm::SmallBitVector::setSmallBits(uintptr_t NewBits)
```

AST · строки 136–139

```
137 Вызывает setSmallRawBits((NewBits & ~(~uintptr_t(0) << getSmallSize())) | (getSmallSize() << SmallNumDataBits))
```

<a id="sym-1914388"></a>

## llvm::SmallBitVector::SmallBitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 143 · function

```
llvm::SmallBitVector::SmallBitVector()
```

AST · строки 143–143

```
143 Инициализирует — : X(1)
143 Пустое тело функции.
```

<a id="sym-1914389"></a>

## llvm::SmallBitVector::SmallBitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 147 · function

```
llvm::SmallBitVector::SmallBitVector(unsigned s,bool t=false)
```

AST · строки 147–152

```
148 Если (s <= SmallNumDataBits)
149   Вызывает switchToSmall(t ? ~uintptr_t(0) : 0, s)
150 Иначе
151   Вызывает switchToLarge(new BitVector(s, t))
```

<a id="sym-1914390"></a>

## llvm::SmallBitVector::SmallBitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 155 · function

```
llvm::SmallBitVector::SmallBitVector(const SmallBitVector & RHS)
```

AST · строки 155–160

```
156 Если (RHS.isSmall())
157   Записывает в X значение RHS.X
158 Иначе
159   Вызывает switchToLarge(new BitVector(*RHS.getPointer()))
```

<a id="sym-1914391"></a>

## llvm::SmallBitVector::SmallBitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 162 · function

```
llvm::SmallBitVector::SmallBitVector(SmallBitVector && RHS)
```

AST · строки 162–164

```
162 Инициализирует — : X(RHS.X)
163 Записывает в RHS.X значение 1
```

<a id="sym-1914392"></a>

## llvm::SmallBitVector::~SmallBitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 166 · function

```
llvm::SmallBitVector::~SmallBitVector()
```

AST · строки 166–169

```
167 Если (!isSmall())
168   Операция — delete getPointer()
```

<a id="sym-1914393"></a>

## llvm::SmallBitVector::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 172 · function

```
bool llvm::SmallBitVector::empty() const
```

AST · строки 172–174

```
173 Возвращает isSmall() ? getSmallSize() == 0 : getPointer()->empty()
```

<a id="sym-1914394"></a>

## llvm::SmallBitVector::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 177 · function

```
size_t llvm::SmallBitVector::size() const
```

AST · строки 177–179

```
178 Возвращает isSmall() ? getSmallSize() : getPointer()->size()
```

<a id="sym-1914395"></a>

## llvm::SmallBitVector::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 182 · function

```
size_type llvm::SmallBitVector::count() const
```

AST · строки 182–188

```
183 Если (isSmall())
184   Объявляет — uintptr_t Bits = getSmallBits();
185   Возвращает countPopulation(Bits)
187 Возвращает getPointer()->count()
```

<a id="sym-1914396"></a>

## llvm::SmallBitVector::any

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 191 · function

```
bool llvm::SmallBitVector::any() const
```

AST · строки 191–195

```
192 Если (isSmall())
193   Возвращает getSmallBits() != 0
194 Возвращает getPointer()->any()
```

<a id="sym-1914397"></a>

## llvm::SmallBitVector::all

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 198 · function

```
bool llvm::SmallBitVector::all() const
```

AST · строки 198–202

```
199 Если (isSmall())
200   Возвращает getSmallBits() == (uintptr_t(1) << getSmallSize()) - 1
201 Возвращает getPointer()->all()
```

<a id="sym-1914398"></a>

## llvm::SmallBitVector::none

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 205 · function

```
bool llvm::SmallBitVector::none() const
```

AST · строки 205–209

```
206 Если (isSmall())
207   Возвращает getSmallBits() == 0
208 Возвращает getPointer()->none()
```

<a id="sym-1914399"></a>

## llvm::SmallBitVector::find_first

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 213 · function

```
int llvm::SmallBitVector::find_first() const
```

AST · строки 213–221

```
214 Если (isSmall())
215   Объявляет — uintptr_t Bits = getSmallBits();
216   Если (Bits == 0)
217     Возвращает -1
218   Возвращает countTrailingZeros(Bits)
220 Возвращает getPointer()->find_first()
```

<a id="sym-1914400"></a>

## llvm::SmallBitVector::find_next

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 225 · function

```
int llvm::SmallBitVector::find_next(unsigned Prev) const
```

AST · строки 225–235

```
226 Если (isSmall())
227   Объявляет — uintptr_t Bits = getSmallBits();
229   Обновляет Bits операцией &= с ~uintptr_t(0) << (Prev + 1)
230   Если (Bits == 0 || Prev + 1 >= getSmallSize())
231     Возвращает -1
232   Возвращает countTrailingZeros(Bits)
234 Возвращает getPointer()->find_next(Prev)
```

<a id="sym-1914401"></a>

## llvm::SmallBitVector::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 238 · function

```
void llvm::SmallBitVector::clear()
```

AST · строки 238–242

```
239 Если (!isSmall())
240   Операция — delete getPointer()
241 Вызывает switchToSmall(0, 0)
```

<a id="sym-1914402"></a>

## llvm::SmallBitVector::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 245 · function

```
void llvm::SmallBitVector::resize(unsigned N,bool t=false)
```

AST · строки 245–259

```
246 Если (!isSmall())
247   Вызывает getPointer()->resize(N, t)
248 Иначе
248   Если (SmallNumDataBits >= N)
249     Объявляет — uintptr_t NewBits = t ? ~uintptr_t(0) << getSmallSize() : 0;
250     Вызывает setSmallSize(N)
251     Вызывает setSmallBits(NewBits | getSmallBits())
252   Иначе
253     Объявляет — BitVector *BV = new BitVector(N, t);
254     Объявляет — uintptr_t OldBits = getSmallBits();
255     Цикл — for (size_t i = 0, e = getSmallSize(); i != e; ++i)
256       Записывает в (*BV)[i] значение (OldBits >> i) & 1
257     Вызывает switchToLarge(BV)
```

<a id="sym-1914403"></a>

## llvm::SmallBitVector::reserve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 261 · function

```
void llvm::SmallBitVector::reserve(unsigned N)
```

AST · строки 261–276

```
262 Если (isSmall())
263   Если (N > SmallNumDataBits)
264     Объявляет — uintptr_t OldBits = getSmallRawBits();
265     Объявляет — size_t SmallSize = getSmallSize();
266     Объявляет — BitVector *BV = new BitVector(SmallSize);
267     Цикл — for (size_t i = 0; i < SmallSize; ++i)
268       Если ((OldBits >> i) & 1)
269         Вызывает BV->set(i)
270     Вызывает BV->reserve(N)
271     Вызывает switchToLarge(BV)
273 Иначе
274   Вызывает getPointer()->reserve(N)
```

<a id="sym-1914404"></a>

## llvm::SmallBitVector::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 279 · function

```
SmallBitVector & llvm::SmallBitVector::set()
```

Границы Ctags · строки 279–285

```
280 Если (isSmall())
281   Вызывает setSmallBits(~uintptr_t(0))
282 Иначе
283   Вызывает getPointer()->set()
284 Возвращает *this
```

<a id="sym-1914405"></a>

## llvm::SmallBitVector::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 287 · function

```
SmallBitVector & llvm::SmallBitVector::set(unsigned Idx)
```

Границы Ctags · строки 287–297

```
288 Если (isSmall())
289   Вызывает assert(Idx <= static_cast<unsigned>( std::numeric_limits<uintptr_t>::digits) && "undefined behavior")
292   Вызывает setSmallBits(getSmallBits() | (uintptr_t(1) << Idx))
294 Иначе
295   Вызывает getPointer()->set(Idx)
296 Возвращает *this
```

<a id="sym-1914406"></a>

## llvm::SmallBitVector::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 300 · function

```
SmallBitVector & llvm::SmallBitVector::set(unsigned I,unsigned E)
```

Границы Ctags · строки 300–312

```
301 Вызывает assert(I <= E && "Attempted to set backwards range!")
302 Вызывает assert(E <= size() && "Attempted to set out-of-bounds range!")
303 Если (I == E)
303   Возвращает *this
304 Если (isSmall())
305   Объявляет — uintptr_t EMask = ((uintptr_t)1) << E;
306   Объявляет — uintptr_t IMask = ((uintptr_t)1) << I;
307   Объявляет — uintptr_t Mask = EMask - IMask;
308   Вызывает setSmallBits(getSmallBits() | Mask)
309 Иначе
310   Вызывает getPointer()->set(I, E)
311 Возвращает *this
```

<a id="sym-1914407"></a>

## llvm::SmallBitVector::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 314 · function

```
SmallBitVector & llvm::SmallBitVector::reset()
```

Границы Ctags · строки 314–320

```
315 Если (isSmall())
316   Вызывает setSmallBits(0)
317 Иначе
318   Вызывает getPointer()->reset()
319 Возвращает *this
```

<a id="sym-1914408"></a>

## llvm::SmallBitVector::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 322 · function

```
SmallBitVector & llvm::SmallBitVector::reset(unsigned Idx)
```

Границы Ctags · строки 322–328

```
323 Если (isSmall())
324   Вызывает setSmallBits(getSmallBits() & ~(uintptr_t(1) << Idx))
325 Иначе
326   Вызывает getPointer()->reset(Idx)
327 Возвращает *this
```

<a id="sym-1914409"></a>

## llvm::SmallBitVector::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 331 · function

```
SmallBitVector & llvm::SmallBitVector::reset(unsigned I,unsigned E)
```

Границы Ctags · строки 331–343

```
332 Вызывает assert(I <= E && "Attempted to reset backwards range!")
333 Вызывает assert(E <= size() && "Attempted to reset out-of-bounds range!")
334 Если (I == E)
334   Возвращает *this
335 Если (isSmall())
336   Объявляет — uintptr_t EMask = ((uintptr_t)1) << E;
337   Объявляет — uintptr_t IMask = ((uintptr_t)1) << I;
338   Объявляет — uintptr_t Mask = EMask - IMask;
339   Вызывает setSmallBits(getSmallBits() & ~Mask)
340 Иначе
341   Вызывает getPointer()->reset(I, E)
342 Возвращает *this
```

<a id="sym-1914410"></a>

## llvm::SmallBitVector::flip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 345 · function

```
SmallBitVector & llvm::SmallBitVector::flip()
```

Границы Ctags · строки 345–351

```
346 Если (isSmall())
347   Вызывает setSmallBits(~getSmallBits())
348 Иначе
349   Вызывает getPointer()->flip()
350 Возвращает *this
```

<a id="sym-1914411"></a>

## llvm::SmallBitVector::flip

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 353 · function

```
SmallBitVector & llvm::SmallBitVector::flip(unsigned Idx)
```

Границы Ctags · строки 353–359

```
354 Если (isSmall())
355   Вызывает setSmallBits(getSmallBits() ^ (uintptr_t(1) << Idx))
356 Иначе
357   Вызывает getPointer()->flip(Idx)
358 Возвращает *this
```

<a id="sym-1914412"></a>

## llvm::SmallBitVector::operator ~

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 362 · function

```
SmallBitVector llvm::SmallBitVector::operator ~() const
```

AST · строки 362–364

```
363 Возвращает SmallBitVector(*this).flip()
```

<a id="sym-1914413"></a>

## llvm::SmallBitVector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 367 · function

```
reference llvm::SmallBitVector::operator [](unsigned Idx)
```

AST · строки 367–370

```
368 Вызывает assert(Idx < size() && "Out-of-bounds Bit access.")
369 Возвращает reference(*this, Idx)
```

<a id="sym-1914414"></a>

## llvm::SmallBitVector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 372 · function

```
bool llvm::SmallBitVector::operator [](unsigned Idx) const
```

AST с фрагментами · строки 372–377

```
373 Вызывает assert(Idx < size() && "Out-of-bounds Bit access.")
374 Если (isSmall())
375   Возвращает ((getSmallBits() >> Idx) & 1) != 0
376 Возвращает getPointer()->operator[](Idx)
```

<a id="sym-1914415"></a>

## llvm::SmallBitVector::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 379 · function

```
bool llvm::SmallBitVector::test(unsigned Idx) const
```

AST · строки 379–381

```
380 Возвращает (*this)[Idx]
```

<a id="sym-1914416"></a>

## llvm::SmallBitVector::anyCommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 384 · function

```
bool llvm::SmallBitVector::anyCommon(const SmallBitVector & RHS) const
```

AST · строки 384–394

```
385 Если (isSmall() && RHS.isSmall())
386   Возвращает (getSmallBits() & RHS.getSmallBits()) != 0
387 Если (!isSmall() && !RHS.isSmall())
388   Возвращает getPointer()->anyCommon(*RHS.getPointer())
390 Цикл — for (unsigned i = 0, e = std::min(size(), RHS.size()); i != e; ++i)
391   Если (test(i) && RHS.test(i))
392     Возвращает true
393 Возвращает false
```

<a id="sym-1914417"></a>

## llvm::SmallBitVector::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 397 · function

```
bool llvm::SmallBitVector::operator ==(const SmallBitVector & RHS) const
```

AST · строки 397–404

```
398 Если (size() != RHS.size())
399   Возвращает false
400 Если (isSmall())
401   Возвращает getSmallBits() == RHS.getSmallBits()
402 Иначе
403   Возвращает *getPointer() == *RHS.getPointer()
```

<a id="sym-1914418"></a>

## llvm::SmallBitVector::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 406 · function

```
bool llvm::SmallBitVector::operator !=(const SmallBitVector & RHS) const
```

AST · строки 406–408

```
407 Возвращает !(*this == RHS)
```

<a id="sym-1914419"></a>

## llvm::SmallBitVector::operator &=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 411 · function

```
SmallBitVector & llvm::SmallBitVector::operator &=(const SmallBitVector & RHS)
```

Границы Ctags с фрагментами · строки 411–423

```
412 Вызывает resize(std::max(size(), RHS.size()))
413 Если (isSmall())
414   Вызывает setSmallBits(getSmallBits() & RHS.getSmallBits())
415 Иначе
415   Если (!RHS.isSmall())
416     Вызывает getPointer()->operator&=(*RHS.getPointer())
417   Иначе
418     Объявляет — SmallBitVector Copy = RHS;
419     Вызывает Copy.resize(size())
420     Фрагмент с неоднозначным синтаксисом — getPointer()->operator&=(
420     Операция — *Copy.getPointer()
422 Возвращает *this
```

<a id="sym-1914420"></a>

## llvm::SmallBitVector::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 426 · function

```
SmallBitVector & llvm::SmallBitVector::reset(const SmallBitVector & RHS)
```

Границы Ctags · строки 426–437

```
427 Если (isSmall() && RHS.isSmall())
428   Вызывает setSmallBits(getSmallBits() & ~RHS.getSmallBits())
429 Иначе
429   Если (!isSmall() && !RHS.isSmall())
430     Вызывает getPointer()->reset(*RHS.getPointer())
431   Иначе
432     Цикл — for (unsigned i = 0, e = std::min(size(), RHS.size()); i != e; ++i)
433       Если (RHS.test(i))
434         Вызывает reset(i)
436 Возвращает *this
```

<a id="sym-1914421"></a>

## llvm::SmallBitVector::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 441 · function

```
bool llvm::SmallBitVector::test(const SmallBitVector & RHS) const
```

AST · строки 441–457

```
442 Если (isSmall() && RHS.isSmall())
443   Возвращает (getSmallBits() & ~RHS.getSmallBits()) != 0
444 Если (!isSmall() && !RHS.isSmall())
445   Возвращает getPointer()->test(*RHS.getPointer())
447 Объявляет — unsigned i, e;
448 Цикл — for (i = 0, e = std::min(size(), RHS.size()); i != e; ++i)
449   Если (test(i) && !RHS.test(i))
450     Возвращает true
452 Цикл — for (e = size(); i != e; ++i)
453   Если (test(i))
454     Возвращает true
456 Возвращает false
```

<a id="sym-1914422"></a>

## llvm::SmallBitVector::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 459 · function

```
SmallBitVector & llvm::SmallBitVector::operator |=(const SmallBitVector & RHS)
```

Границы Ctags с фрагментами · строки 459–471

```
460 Вызывает resize(std::max(size(), RHS.size()))
461 Если (isSmall())
462   Вызывает setSmallBits(getSmallBits() | RHS.getSmallBits())
463 Иначе
463   Если (!RHS.isSmall())
464     Вызывает getPointer()->operator|=(*RHS.getPointer())
465   Иначе
466     Объявляет — SmallBitVector Copy = RHS;
467     Вызывает Copy.resize(size())
468     Вызывает getPointer()->operator|=(*Copy.getPointer())
470 Возвращает *this
```

<a id="sym-1914423"></a>

## llvm::SmallBitVector::operator ^=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 473 · function

```
SmallBitVector & llvm::SmallBitVector::operator ^=(const SmallBitVector & RHS)
```

Границы Ctags с фрагментами · строки 473–485

```
474 Вызывает resize(std::max(size(), RHS.size()))
475 Если (isSmall())
476   Вызывает setSmallBits(getSmallBits() ^ RHS.getSmallBits())
477 Иначе
477   Если (!RHS.isSmall())
478     Вызывает getPointer()->operator^=(*RHS.getPointer())
479   Иначе
480     Объявляет — SmallBitVector Copy = RHS;
481     Вызывает Copy.resize(size())
482     Вызывает getPointer()->operator^=(*Copy.getPointer())
484 Возвращает *this
```

<a id="sym-1914424"></a>

## llvm::SmallBitVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 488 · function

```
const SmallBitVector & llvm::SmallBitVector::operator =(const SmallBitVector & RHS)
```

Границы Ctags · строки 488–503

```
489 Если (isSmall())
490   Если (RHS.isSmall())
491     Записывает в X значение RHS.X
492   Иначе
493     Вызывает switchToLarge(new BitVector(*RHS.getPointer()))
494 Иначе
495   Если (!RHS.isSmall())
496     Записывает в *getPointer() значение *RHS.getPointer()
497   Иначе
498     Операция — delete getPointer()
499     Записывает в X значение RHS.X
502 Возвращает *this
```

<a id="sym-1914425"></a>

## llvm::SmallBitVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 505 · function

```
const SmallBitVector & llvm::SmallBitVector::operator =(SmallBitVector && RHS)
```

Границы Ctags · строки 505–511

```
506 Если (this != &RHS)
507   Вызывает clear()
508   Вызывает swap(RHS)
510 Возвращает *this
```

<a id="sym-1914426"></a>

## llvm::SmallBitVector::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 513 · function

```
void llvm::SmallBitVector::swap(SmallBitVector & RHS)
```

Передаёт управление std::swap с аргументами X, RHS.X. Сам вызов записан как отдельная инструкция.

AST · строки 513–515

```
514 Вызывает std::swap(X, RHS.X)
```

<a id="sym-1914427"></a>

## llvm::SmallBitVector::setBitsInMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 519 · function

```
void llvm::SmallBitVector::setBitsInMask(const uint32_t * Mask,unsigned MaskWords=~0u)
```

AST · строки 519–524

```
520 Если (isSmall())
521   Вызывает applyMask<true, false>(Mask, MaskWords)
522 Иначе
523   Вызывает getPointer()->setBitsInMask(Mask, MaskWords)
```

<a id="sym-1914428"></a>

## llvm::SmallBitVector::clearBitsInMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 528 · function

```
void llvm::SmallBitVector::clearBitsInMask(const uint32_t * Mask,unsigned MaskWords=~0u)
```

AST · строки 528–533

```
529 Если (isSmall())
530   Вызывает applyMask<false, false>(Mask, MaskWords)
531 Иначе
532   Вызывает getPointer()->clearBitsInMask(Mask, MaskWords)
```

<a id="sym-1914429"></a>

## llvm::SmallBitVector::setBitsNotInMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 537 · function

```
void llvm::SmallBitVector::setBitsNotInMask(const uint32_t * Mask,unsigned MaskWords=~0u)
```

AST · строки 537–542

```
538 Если (isSmall())
539   Вызывает applyMask<true, true>(Mask, MaskWords)
540 Иначе
541   Вызывает getPointer()->setBitsNotInMask(Mask, MaskWords)
```

<a id="sym-1914430"></a>

## llvm::SmallBitVector::clearBitsNotInMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 546 · function

```
void llvm::SmallBitVector::clearBitsNotInMask(const uint32_t * Mask,unsigned MaskWords=~0u)
```

AST · строки 546–551

```
547 Если (isSmall())
548   Вызывает applyMask<false, true>(Mask, MaskWords)
549 Иначе
550   Вызывает getPointer()->clearBitsNotInMask(Mask, MaskWords)
```

<a id="sym-1914431"></a>

## llvm::SmallBitVector::applyMask

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 555 · function

```
void llvm::SmallBitVector::applyMask(const uint32_t * Mask,unsigned MaskWords)
```

AST · строки 555–570

```
556 Если (NumBaseBits == 64 && MaskWords >= 2)
557   Объявляет — uint64_t M = Mask[0] | (uint64_t(Mask[1]) << 32);
558   Если (InvertMask)
558     Записывает в M значение ~M
559   Если (AddBits)
559     Вызывает setSmallBits(getSmallBits() | M)
560   Иначе
560     Вызывает setSmallBits(getSmallBits() & ~M)
561 Иначе
562   Операция — #pragma warning( push ) // HLSL Change
563   Операция — #pragma warning( disable: 4319 ) // HLSL Change - not a branch in 64-bit - '~': zero extending 'uint32_t' to 'uintptr_t' of greater size
564   Объявляет — uint32_t M = Mask[0];
565   Если (InvertMask)
565     Записывает в M значение ~M
566   Если (AddBits)
566     Вызывает setSmallBits(getSmallBits() | M)
567   Иначе
567     Вызывает setSmallBits(getSmallBits() & ~M)
568   Операция — #pragma warning( pop ) // HLSL Change
```

<a id="sym-1914432"></a>

## llvm::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 574 · function

```
SmallBitVector llvm::operator &(const SmallBitVector & LHS,const SmallBitVector & RHS)
```

AST · строки 574–578

```
575 Объявляет — SmallBitVector Result(LHS);
576 Обновляет Result операцией &= с RHS
577 Возвращает Result
```

<a id="sym-1914433"></a>

## llvm::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 581 · function

```
SmallBitVector llvm::operator |(const SmallBitVector & LHS,const SmallBitVector & RHS)
```

AST · строки 581–585

```
582 Объявляет — SmallBitVector Result(LHS);
583 Обновляет Result операцией |= с RHS
584 Возвращает Result
```

<a id="sym-1914434"></a>

## llvm::operator ^

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 588 · function

```
SmallBitVector llvm::operator ^(const SmallBitVector & LHS,const SmallBitVector & RHS)
```

AST · строки 588–592

```
589 Объявляет — SmallBitVector Result(LHS);
590 Обновляет Result операцией ^= с RHS
591 Возвращает Result
```

<a id="sym-1914435"></a>

## std::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallBitVector.h, строка 599 · function

```
void std::swap(llvm::SmallBitVector & LHS,llvm::SmallBitVector & RHS)
```

Передаёт управление LHS.swap с аргументами RHS. Сам вызов записан как отдельная инструкция.

AST · строки 599–601

```
600 Вызывает LHS.swap(RHS)
```

<a id="sym-1914436"></a>

## llvm::SmallPtrSetImplBase::SmallPtrSetImplBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 68 · prototype

```
llvm::SmallPtrSetImplBase::SmallPtrSetImplBase(const void ** SmallStorage,const SmallPtrSetImplBase & that)
```

Комментарий исходника

```
Helpers to copy and move construct a SmallPtrSet.
```

<a id="sym-1914437"></a>

## llvm::SmallPtrSetImplBase::SmallPtrSetImplBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 69 · prototype

```
llvm::SmallPtrSetImplBase::SmallPtrSetImplBase(const void ** SmallStorage,unsigned SmallSize,SmallPtrSetImplBase && that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914438"></a>

## llvm::SmallPtrSetImplBase::SmallPtrSetImplBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 71 · function

```
llvm::SmallPtrSetImplBase::SmallPtrSetImplBase(const void ** SmallStorage,unsigned SmallSize)
```

AST · строки 71–76

```
72 Инициализирует — : SmallArray(SmallStorage), CurArray(SmallStorage), CurArraySize(SmallSize), NumNonEmpty(0), NumTombstones(0)
74 Вызывает assert(SmallSize && (SmallSize & (SmallSize-1)) == 0 && "Initial size must be a power of two!")
```

<a id="sym-1914439"></a>

## llvm::SmallPtrSetImplBase::~SmallPtrSetImplBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 77 · prototype

```
llvm::SmallPtrSetImplBase::~SmallPtrSetImplBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1914440"></a>

## llvm::SmallPtrSetImplBase::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 81 · function

```
bool LLVM_ATTRIBUTE_UNUSED_RESULT llvm::SmallPtrSetImplBase::empty() const
```

AST · строки 81–81

```
81 Возвращает size() == 0
```

<a id="sym-1914441"></a>

## llvm::SmallPtrSetImplBase::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 82 · function

```
size_type llvm::SmallPtrSetImplBase::size() const
```

AST · строки 82–82

```
82 Возвращает NumNonEmpty - NumTombstones
```

<a id="sym-1914442"></a>

## llvm::SmallPtrSetImplBase::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 84 · function

```
void llvm::SmallPtrSetImplBase::clear()
```

AST · строки 84–96

```
87 Если (!isSmall())
88   Если (size() * 4 < CurArraySize && CurArraySize > 32)
89     Возвращает shrink_and_clear()
91   Вызывает memset(CurArray, -1, CurArraySize * sizeof(void *))
94 Записывает в NumNonEmpty значение 0
95 Записывает в NumTombstones значение 0
```

<a id="sym-1914443"></a>

## llvm::SmallPtrSetImplBase::getTombstoneMarker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 99 · function

```
void * llvm::SmallPtrSetImplBase::getTombstoneMarker()
```

AST · строки 99–99

```
99 Возвращает reinterpret_cast<void*>(-2)
```

<a id="sym-1914444"></a>

## llvm::SmallPtrSetImplBase::getEmptyMarker

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 100 · function

```
void * llvm::SmallPtrSetImplBase::getEmptyMarker()
```

AST · строки 100–104

```
103 Возвращает reinterpret_cast<void*>(-1)
```

<a id="sym-1914445"></a>

## llvm::SmallPtrSetImplBase::EndPointer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 106 · function

```
const void ** llvm::SmallPtrSetImplBase::EndPointer() const
```

AST · строки 106–108

```
107 Возвращает isSmall() ? CurArray + NumNonEmpty : CurArray + CurArraySize
```

<a id="sym-1914446"></a>

## llvm::SmallPtrSetImplBase::insert_imp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 113 · function

```
std::pair<const void * const *,bool> llvm::SmallPtrSetImplBase::insert_imp(const void * Ptr)
```

AST · строки 113–141

```
114 Если (isSmall())
116   Объявляет — const void **LastTombstone = nullptr;
117   Цикл — for (const void **APtr = SmallArray, **E = SmallArray + NumNonEmpty; APtr != E; ++APtr)
119     Объявляет — const void *Value = *APtr;
120     Если (Value == Ptr)
121       Возвращает std::make_pair(APtr, false)
122     Если (Value == getTombstoneMarker())
123       Записывает в LastTombstone значение APtr
127   Если (LastTombstone != nullptr)
128     Записывает в *LastTombstone значение Ptr
129     Операция — --NumTombstones
130     Возвращает std::make_pair(LastTombstone, true)
134   Если (NumNonEmpty < CurArraySize)
135     Записывает в SmallArray[NumNonEmpty++] значение Ptr
136     Возвращает std::make_pair(SmallArray + (NumNonEmpty - 1), true)
140 Возвращает insert_imp_big(Ptr)
```

<a id="sym-1914447"></a>

## llvm::SmallPtrSetImplBase::erase_imp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 147 · prototype

```
bool llvm::SmallPtrSetImplBase::erase_imp(const void * Ptr)
```

Комментарий исходника

```
erase_imp - If the set contains the specified pointer, remove it and
return true, otherwise return false.  This is hidden from the client so
that the derived class can check that the right type of pointer is passed
in.
```

<a id="sym-1914448"></a>

## llvm::SmallPtrSetImplBase::count_imp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 149 · function

```
bool llvm::SmallPtrSetImplBase::count_imp(const void * Ptr) const
```

AST · строки 149–161

```
150 Если (isSmall())
152   Цикл — for (const void *const *APtr = SmallArray, *const *E = SmallArray + NumNonEmpty; APtr != E; ++APtr)
154     Если (*APtr == Ptr)
155       Возвращает true
156   Возвращает false
160 Возвращает *FindBucketFor(Ptr) == Ptr
```

<a id="sym-1914449"></a>

## llvm::SmallPtrSetImplBase::isSmall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 164 · function

```
bool llvm::SmallPtrSetImplBase::isSmall() const
```

Результат определяет оператор == для левого операнда CurArray и правого операнда SmallArray.

AST · строки 164–164

```
164 Возвращает CurArray == SmallArray
```

<a id="sym-1914450"></a>

## llvm::SmallPtrSetImplBase::insert_imp_big

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 166 · prototype

```
std::pair<const void * const *,bool> llvm::SmallPtrSetImplBase::insert_imp_big(const void * Ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 140](symbols-1915.md#sym-1914446)

<a id="sym-1914451"></a>

## llvm::SmallPtrSetImplBase::FindBucketFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 168 · prototype

```
const void * const * llvm::SmallPtrSetImplBase::FindBucketFor(const void * Ptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1914452"></a>

## llvm::SmallPtrSetImplBase::shrink_and_clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 169 · prototype

```
void llvm::SmallPtrSetImplBase::shrink_and_clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 89](symbols-1915.md#sym-1914442)

<a id="sym-1914453"></a>

## llvm::SmallPtrSetImplBase::Grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 172 · prototype

```
void llvm::SmallPtrSetImplBase::Grow(unsigned NewSize)
```

Комментарий исходника

```
Grow - Allocate a larger backing store for the buckets and move it over.
```

<a id="sym-1914454"></a>

## llvm::SmallPtrSetImplBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 174 · prototype

```
void llvm::SmallPtrSetImplBase::operator =(const SmallPtrSetImplBase & RHS)
```

Явное объявление · строки 174–174

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1914455"></a>

## llvm::SmallPtrSetImplBase::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 178 · prototype

```
void llvm::SmallPtrSetImplBase::swap(SmallPtrSetImplBase & RHS)
```

Комментарий исходника

```
swap - Swaps the elements of two sets.
Note: This method assumes that both sets have the same small size.
```

<a id="sym-1914456"></a>

## llvm::SmallPtrSetImplBase::CopyFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 180 · prototype

```
void llvm::SmallPtrSetImplBase::CopyFrom(const SmallPtrSetImplBase & RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914457"></a>

## llvm::SmallPtrSetImplBase::MoveFrom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 181 · prototype

```
void llvm::SmallPtrSetImplBase::MoveFrom(unsigned SmallSize,SmallPtrSetImplBase && RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914458"></a>

## llvm::SmallPtrSetImplBase::MoveHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 185 · prototype

```
void llvm::SmallPtrSetImplBase::MoveHelper(unsigned SmallSize,SmallPtrSetImplBase && RHS)
```

Комментарий исходника

```
Code shared by MoveFrom() and move constructor.
```

<a id="sym-1914459"></a>

## llvm::SmallPtrSetImplBase::CopyHelper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 187 · prototype

```
void llvm::SmallPtrSetImplBase::CopyHelper(const SmallPtrSetImplBase & RHS)
```

Комментарий исходника

```
Code shared by CopyFrom() and copy constructor.
```

<a id="sym-1914460"></a>

## llvm::SmallPtrSetIteratorImpl::SmallPtrSetIteratorImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 197 · function

```
llvm::SmallPtrSetIteratorImpl::SmallPtrSetIteratorImpl(const void * const * BP,const void * const * E)
```

AST · строки 197–200

```
198 Инициализирует — : Bucket(BP), End(E)
199 Вызывает AdvanceIfNotValid()
```

<a id="sym-1914461"></a>

## llvm::SmallPtrSetIteratorImpl::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 202 · function

```
bool llvm::SmallPtrSetIteratorImpl::operator ==(const SmallPtrSetIteratorImpl & RHS) const
```

Результат определяет оператор == для левого операнда Bucket и правого операнда RHS.Bucket.

AST · строки 202–204

```
203 Возвращает Bucket == RHS.Bucket
```

<a id="sym-1914462"></a>

## llvm::SmallPtrSetIteratorImpl::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 205 · function

```
bool llvm::SmallPtrSetIteratorImpl::operator !=(const SmallPtrSetIteratorImpl & RHS) const
```

Результат определяет оператор != для левого операнда Bucket и правого операнда RHS.Bucket.

AST · строки 205–207

```
206 Возвращает Bucket != RHS.Bucket
```

<a id="sym-1914463"></a>

## llvm::SmallPtrSetIteratorImpl::AdvanceIfNotValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 213 · function

```
void llvm::SmallPtrSetIteratorImpl::AdvanceIfNotValid()
```

AST · строки 213–219

```
214 Вызывает assert(Bucket <= End)
215 Цикл с условием — while (Bucket != End && (*Bucket == SmallPtrSetImplBase::getEmptyMarker() || *Bucket == SmallPtrSetImplBase::getTombstoneMarker()))
218   Операция — ++Bucket
```

<a id="sym-1914464"></a>

## llvm::SmallPtrSetIterator::SmallPtrSetIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 234 · function

```
llvm::SmallPtrSetIterator::SmallPtrSetIterator(const void * const * BP,const void * const * E)
```

AST · строки 234–235

```
235 Инициализирует — : SmallPtrSetIteratorImpl(BP, E)
235 Пустое тело функции.
```

<a id="sym-1914465"></a>

## llvm::SmallPtrSetIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 239 · function

```
const PtrTy llvm::SmallPtrSetIterator::operator *() const
```

AST · строки 239–242

```
240 Вызывает assert(Bucket < End)
241 Возвращает PtrTraits::getFromVoidPointer(const_cast<void*>(*Bucket))
```

<a id="sym-1914466"></a>

## llvm::SmallPtrSetIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 244 · function

```
SmallPtrSetIterator & llvm::SmallPtrSetIterator::operator ++()
```

Границы Ctags · строки 244–248

```
245 Операция — ++Bucket
246 Вызывает AdvanceIfNotValid()
247 Возвращает *this
```

<a id="sym-1914467"></a>

## llvm::SmallPtrSetIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 250 · function

```
SmallPtrSetIterator llvm::SmallPtrSetIterator::operator ++(int)
```

AST · строки 250–252

```
251 Объявляет — SmallPtrSetIterator tmp = *this;
251 Операция — ++*this
251 Возвращает tmp
```

<a id="sym-1914468"></a>

## llvm::SmallPtrSetImpl::SmallPtrSetImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 290 · prototype

```
llvm::SmallPtrSetImpl::SmallPtrSetImpl(const SmallPtrSetImpl &)
```

Явное объявление · строки 290–290

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1914469"></a>

## llvm::SmallPtrSetImpl::SmallPtrSetImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 293 · function

```
llvm::SmallPtrSetImpl::SmallPtrSetImpl(const void ** SmallStorage,const SmallPtrSetImpl & that)
```

AST · строки 293–294

```
294 Инициализирует — : SmallPtrSetImplBase(SmallStorage, that)
294 Пустое тело функции.
```

<a id="sym-1914470"></a>

## llvm::SmallPtrSetImpl::SmallPtrSetImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 295 · function

```
llvm::SmallPtrSetImpl::SmallPtrSetImpl(const void ** SmallStorage,unsigned SmallSize,SmallPtrSetImpl && that)
```

AST · строки 295–297

```
297 Инициализирует — : SmallPtrSetImplBase(SmallStorage, SmallSize, std::move(that))
297 Пустое тело функции.
```

<a id="sym-1914471"></a>

## llvm::SmallPtrSetImpl::SmallPtrSetImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 298 · function

```
llvm::SmallPtrSetImpl::SmallPtrSetImpl(const void ** SmallStorage,unsigned SmallSize)
```

AST · строки 298–299

```
299 Инициализирует — : SmallPtrSetImplBase(SmallStorage, SmallSize)
299 Пустое тело функции.
```

<a id="sym-1914472"></a>

## llvm::SmallPtrSetImpl::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 309 · function

```
std::pair<iterator,bool> llvm::SmallPtrSetImpl::insert(PtrType Ptr)
```

AST · строки 309–312

```
310 Объявляет — auto p = insert_imp(PtrTraits::getAsVoidPointer(Ptr));
311 Возвращает std::make_pair(iterator(p.first, EndPointer()), p.second)
```

<a id="sym-1914473"></a>

## llvm::SmallPtrSetImpl::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 316 · function

```
bool llvm::SmallPtrSetImpl::erase(PtrType Ptr)
```

AST · строки 316–318

```
317 Возвращает erase_imp(PtrTraits::getAsVoidPointer(Ptr))
```

<a id="sym-1914474"></a>

## llvm::SmallPtrSetImpl::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 321 · function

```
size_type llvm::SmallPtrSetImpl::count(PtrType Ptr) const
```

AST · строки 321–323

```
322 Возвращает count_imp(PtrTraits::getAsVoidPointer(Ptr)) ? 1 : 0
```

<a id="sym-1914475"></a>

## llvm::SmallPtrSetImpl::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 326 · function

```
void llvm::SmallPtrSetImpl::insert(IterT I,IterT E)
```

AST · строки 326–329

```
327 Цикл — for (; I != E; ++I)
328   Вызывает insert(*I)
```

<a id="sym-1914476"></a>

## llvm::SmallPtrSetImpl::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 331 · function

```
iterator llvm::SmallPtrSetImpl::begin() const
```

AST · строки 331–333

```
332 Возвращает iterator(CurArray, EndPointer())
```

<a id="sym-1914477"></a>

## llvm::SmallPtrSetImpl::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 334 · function

```
iterator llvm::SmallPtrSetImpl::end() const
```

AST · строки 334–337

```
335 Объявляет — const void *const *End = EndPointer();
336 Возвращает iterator(End, End)
```

<a id="sym-1914478"></a>

## llvm::SmallPtrSet::SmallPtrSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 353 · function

```
llvm::SmallPtrSet::SmallPtrSet()
```

AST · строки 353–353

```
353 Инициализирует — : BaseT(SmallStorage, SmallSizePowTwo)
353 Пустое тело функции.
```

<a id="sym-1914479"></a>

## llvm::SmallPtrSet::SmallPtrSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 354 · function

```
llvm::SmallPtrSet::SmallPtrSet(const SmallPtrSet & that)
```

AST · строки 354–354

```
354 Инициализирует — : BaseT(SmallStorage, that)
354 Пустое тело функции.
```

<a id="sym-1914480"></a>

## llvm::SmallPtrSet::SmallPtrSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 355 · function

```
llvm::SmallPtrSet::SmallPtrSet(SmallPtrSet && that)
```

AST · строки 355–356

```
356 Инициализирует — : BaseT(SmallStorage, SmallSizePowTwo, std::move(that))
356 Пустое тело функции.
```

<a id="sym-1914481"></a>

## llvm::SmallPtrSet::SmallPtrSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 359 · function

```
llvm::SmallPtrSet::SmallPtrSet(It I,It E)
```

AST · строки 359–361

```
359 Инициализирует — : BaseT(SmallStorage, SmallSizePowTwo)
360 Вызывает this->insert(I, E)
```

<a id="sym-1914482"></a>

## llvm::SmallPtrSet::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 364 · function

```
SmallPtrSet<PtrType,SmallSize> & llvm::SmallPtrSet::operator =(const SmallPtrSet<PtrType,SmallSize> & RHS)
```

AST · строки 364–368

```
365 Если (&RHS != this)
366   Вызывает this->CopyFrom(RHS)
367 Возвращает *this
```

<a id="sym-1914483"></a>

## llvm::SmallPtrSet::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 371 · function

```
SmallPtrSet<PtrType,SmallSize> & llvm::SmallPtrSet::operator =(SmallPtrSet<PtrType,SmallSize> && RHS)
```

AST · строки 371–375

```
372 Если (&RHS != this)
373   Вызывает this->MoveFrom(SmallSizePowTwo, std::move(RHS))
374 Возвращает *this
```

<a id="sym-1914484"></a>

## llvm::SmallPtrSet::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 378 · function

```
void llvm::SmallPtrSet::swap(SmallPtrSet<PtrType,SmallSize> & RHS)
```

Передаёт управление SmallPtrSetImplBase::swap с аргументами RHS. Сам вызов записан как отдельная инструкция.

AST · строки 378–380

```
379 Вызывает SmallPtrSetImplBase::swap(RHS)
```

<a id="sym-1914485"></a>

## std::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallPtrSet.h, строка 388 · function

```
void std::swap(llvm::SmallPtrSet<T,N> & LHS,llvm::SmallPtrSet<T,N> & RHS)
```

Передаёт управление LHS.swap с аргументами RHS. Сам вызов записан как отдельная инструкция.

AST · строки 388–390

```
389 Вызывает LHS.swap(RHS)
```

<a id="sym-1914486"></a>

## llvm::SmallSet::SmallSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallSet.h, строка 42 · function

```
llvm::SmallSet::SmallSet()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1914487"></a>

## llvm::SmallSet::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallSet.h, строка 44 · function

```
bool LLVM_ATTRIBUTE_UNUSED_RESULT llvm::SmallSet::empty() const
```

AST · строки 44–46

```
45 Возвращает Vector.empty() && Set.empty()
```

<a id="sym-1914488"></a>

## llvm::SmallSet::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallSet.h, строка 48 · function

```
size_type llvm::SmallSet::size() const
```

AST · строки 48–50

```
49 Возвращает isSmall() ? Vector.size() : Set.size()
```

<a id="sym-1914489"></a>

## llvm::SmallSet::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallSet.h, строка 53 · function

```
size_type llvm::SmallSet::count(const T & V) const
```

AST · строки 53–60

```
54 Если (isSmall())
56   Возвращает vfind(V) == Vector.end() ? 0 : 1
57 Иначе
58   Возвращает Set.count(V)
```

<a id="sym-1914490"></a>

## llvm::SmallSet::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallSet.h, строка 69 · function

```
std::pair<NoneType,bool> llvm::SmallSet::insert(const T & V)
```

AST · строки 69–88

```
70 Если (!isSmall())
71   Возвращает std::make_pair(None, Set.insert(V).second)
73 Объявляет — VIterator I = vfind(V);
74 Если (I != Vector.end())
75   Возвращает std::make_pair(None, false)
76 Если (Vector.size() < N)
77   Вызывает Vector.push_back(V)
78   Возвращает std::make_pair(None, true)
82 Цикл с условием — while (!Vector.empty())
83   Вызывает Set.insert(Vector.back())
84   Вызывает Vector.pop_back()
86 Вызывает Set.insert(V)
87 Возвращает std::make_pair(None, true)
```

<a id="sym-1914491"></a>

## llvm::SmallSet::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallSet.h, строка 91 · function

```
void llvm::SmallSet::insert(IterT I,IterT E)
```

AST · строки 91–94

```
92 Цикл — for (; I != E; ++I)
93   Вызывает insert(*I)
```

<a id="sym-1914492"></a>

## llvm::SmallSet::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallSet.h, строка 96 · function

```
bool llvm::SmallSet::erase(const T & V)
```

AST · строки 96–105

```
97 Если (!isSmall())
98   Возвращает Set.erase(V)
99 Цикл — for (mutable_iterator I = Vector.begin(), E = Vector.end(); I != E; ++I)
100   Если (*I == V)
101     Вызывает Vector.erase(I)
102     Возвращает true
104 Возвращает false
```

<a id="sym-1914493"></a>

## llvm::SmallSet::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallSet.h, строка 107 · function

```
void llvm::SmallSet::clear()
```

AST · строки 107–110

```
108 Вызывает Vector.clear()
109 Вызывает Set.clear()
```

<a id="sym-1914494"></a>

## llvm::SmallSet::isSmall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallSet.h, строка 112 · function

```
bool llvm::SmallSet::isSmall() const
```

Возвращает результат Set.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает Set.empty()
```

<a id="sym-1914495"></a>

## llvm::SmallSet::vfind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallSet.h, строка 114 · function

```
VIterator llvm::SmallSet::vfind(const T & V) const
```

AST · строки 114–119

```
115 Цикл — for (VIterator I = Vector.begin(), E = Vector.end(); I != E; ++I)
116   Если (*I == V)
117     Возвращает I
118 Возвращает Vector.end()
```

<a id="sym-1914496"></a>

## llvm::SmallString::SmallString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 28 · function

```
llvm::SmallString::SmallString()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1914497"></a>

## llvm::SmallString::SmallString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 31 · function

```
llvm::SmallString::SmallString(StringRef S)
```

AST · строки 31–31

```
31 Инициализирует — : SmallVector<char, InternalLen>(S.begin(), S.end())
31 Пустое тело функции.
```

<a id="sym-1914498"></a>

## llvm::SmallString::SmallString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 35 · function

```
llvm::SmallString::SmallString(ItTy S,ItTy E)
```

AST · строки 35–35

```
35 Инициализирует — : SmallVector<char, InternalLen>(S, E)
35 Пустое тело функции.
```

<a id="sym-1914499"></a>

## llvm::SmallString::assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 45 · function

```
void llvm::SmallString::assign(size_t NumElts,char Elt)
```

AST · строки 45–47

```
46 Вызывает this->SmallVectorImpl<char>::assign(NumElts, Elt)
```

<a id="sym-1914500"></a>

## llvm::SmallString::assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 51 · function

```
void llvm::SmallString::assign(in_iter S,in_iter E)
```

AST · строки 51–54

```
52 Вызывает this->clear()
53 Вызывает SmallVectorImpl<char>::append(S, E)
```

<a id="sym-1914501"></a>

## llvm::SmallString::assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 57 · function

```
void llvm::SmallString::assign(StringRef RHS)
```

AST · строки 57–60

```
58 Вызывает this->clear()
59 Вызывает SmallVectorImpl<char>::append(RHS.begin(), RHS.end())
```

<a id="sym-1914502"></a>

## llvm::SmallString::assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 63 · function

```
void llvm::SmallString::assign(const SmallVectorImpl<char> & RHS)
```

AST · строки 63–66

```
64 Вызывает this->clear()
65 Вызывает SmallVectorImpl<char>::append(RHS.begin(), RHS.end())
```

<a id="sym-1914503"></a>

## llvm::SmallString::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 74 · function

```
void llvm::SmallString::append(in_iter S,in_iter E)
```

AST · строки 74–76

```
75 Вызывает SmallVectorImpl<char>::append(S, E)
```

<a id="sym-1914504"></a>

## llvm::SmallString::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 78 · function

```
void llvm::SmallString::append(size_t NumInputs,char Elt)
```

AST · строки 78–80

```
79 Вызывает SmallVectorImpl<char>::append(NumInputs, Elt)
```

<a id="sym-1914505"></a>

## llvm::SmallString::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 84 · function

```
void llvm::SmallString::append(StringRef RHS)
```

AST · строки 84–86

```
85 Вызывает SmallVectorImpl<char>::append(RHS.begin(), RHS.end())
```

<a id="sym-1914506"></a>

## llvm::SmallString::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 89 · function

```
void llvm::SmallString::append(const SmallVectorImpl<char> & RHS)
```

AST · строки 89–91

```
90 Вызывает SmallVectorImpl<char>::append(RHS.begin(), RHS.end())
```

<a id="sym-1914507"></a>

## llvm::SmallString::equals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 99 · function

```
bool llvm::SmallString::equals(StringRef RHS) const
```

AST · строки 99–101

```
100 Возвращает str().equals(RHS)
```

<a id="sym-1914508"></a>

## llvm::SmallString::equals_lower

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 104 · function

```
bool llvm::SmallString::equals_lower(StringRef RHS) const
```

AST · строки 104–106

```
105 Возвращает str().equals_lower(RHS)
```

<a id="sym-1914509"></a>

## llvm::SmallString::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 110 · function

```
int llvm::SmallString::compare(StringRef RHS) const
```

AST · строки 110–112

```
111 Возвращает str().compare(RHS)
```

<a id="sym-1914510"></a>

## llvm::SmallString::compare_lower

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 115 · function

```
int llvm::SmallString::compare_lower(StringRef RHS) const
```

AST · строки 115–117

```
116 Возвращает str().compare_lower(RHS)
```

<a id="sym-1914511"></a>

## llvm::SmallString::compare_numeric

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 121 · function

```
int llvm::SmallString::compare_numeric(StringRef RHS) const
```

AST · строки 121–123

```
122 Возвращает str().compare_numeric(RHS)
```

<a id="sym-1914512"></a>

## llvm::SmallString::startswith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 130 · function

```
bool llvm::SmallString::startswith(StringRef Prefix) const
```

AST · строки 130–132

```
131 Возвращает str().startswith(Prefix)
```

<a id="sym-1914513"></a>

## llvm::SmallString::endswith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 135 · function

```
bool llvm::SmallString::endswith(StringRef Suffix) const
```

AST · строки 135–137

```
136 Возвращает str().endswith(Suffix)
```

<a id="sym-1914514"></a>

## llvm::SmallString::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 147 · function

```
size_t llvm::SmallString::find(char C,size_t From=0) const
```

AST · строки 147–149

```
148 Возвращает str().find(C, From)
```

<a id="sym-1914515"></a>

## llvm::SmallString::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 155 · function

```
size_t llvm::SmallString::find(StringRef Str,size_t From=0) const
```

AST · строки 155–157

```
156 Возвращает str().find(Str, From)
```

<a id="sym-1914516"></a>

## llvm::SmallString::rfind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 163 · function

```
size_t llvm::SmallString::rfind(char C,size_t From=StringRef::npos) const
```

AST · строки 163–165

```
164 Возвращает str().rfind(C, From)
```

<a id="sym-1914517"></a>

## llvm::SmallString::rfind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 171 · function

```
size_t llvm::SmallString::rfind(StringRef Str) const
```

AST · строки 171–173

```
172 Возвращает str().rfind(Str)
```

<a id="sym-1914518"></a>

## llvm::SmallString::find_first_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 177 · function

```
size_t llvm::SmallString::find_first_of(char C,size_t From=0) const
```

AST · строки 177–179

```
178 Возвращает str().find_first_of(C, From)
```

<a id="sym-1914519"></a>

## llvm::SmallString::find_first_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 185 · function

```
size_t llvm::SmallString::find_first_of(StringRef Chars,size_t From=0) const
```

AST · строки 185–187

```
186 Возвращает str().find_first_of(Chars, From)
```

<a id="sym-1914520"></a>

## llvm::SmallString::find_first_not_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 191 · function

```
size_t llvm::SmallString::find_first_not_of(char C,size_t From=0) const
```

AST · строки 191–193

```
192 Возвращает str().find_first_not_of(C, From)
```

<a id="sym-1914521"></a>

## llvm::SmallString::find_first_not_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 199 · function

```
size_t llvm::SmallString::find_first_not_of(StringRef Chars,size_t From=0) const
```

AST · строки 199–201

```
200 Возвращает str().find_first_not_of(Chars, From)
```

<a id="sym-1914522"></a>

## llvm::SmallString::find_last_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 205 · function

```
size_t llvm::SmallString::find_last_of(char C,size_t From=StringRef::npos) const
```

AST · строки 205–207

```
206 Возвращает str().find_last_of(C, From)
```

<a id="sym-1914523"></a>

## llvm::SmallString::find_last_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 213 · function

```
size_t llvm::SmallString::find_last_of(StringRef Chars,size_t From=StringRef::npos) const
```

AST · строки 213–216

```
215 Возвращает str().find_last_of(Chars, From)
```

<a id="sym-1914524"></a>

## llvm::SmallString::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 223 · function

```
size_t llvm::SmallString::count(char C) const
```

AST · строки 223–225

```
224 Возвращает str().count(C)
```

<a id="sym-1914525"></a>

## llvm::SmallString::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 229 · function

```
size_t llvm::SmallString::count(StringRef Str) const
```

AST · строки 229–231

```
230 Возвращает str().count(Str)
```

<a id="sym-1914526"></a>

## llvm::SmallString::substr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 246 · function

```
StringRef llvm::SmallString::substr(size_t Start,size_t N=StringRef::npos) const
```

AST · строки 246–248

```
247 Возвращает str().substr(Start, N)
```

<a id="sym-1914527"></a>

## llvm::SmallString::slice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 260 · function

```
StringRef llvm::SmallString::slice(size_t Start,size_t End) const
```

AST · строки 260–262

```
261 Возвращает str().slice(Start, End)
```

<a id="sym-1914528"></a>

## llvm::SmallString::str

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 267 · function

```
StringRef llvm::SmallString::str() const
```

AST · строки 267–267

```
267 Возвращает StringRef(this->begin(), this->size())
```

<a id="sym-1914529"></a>

## llvm::SmallString::c_str

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 270 · function

```
const char * llvm::SmallString::c_str()
```

AST · строки 270–274

```
271 Вызывает this->push_back(0)
272 Вызывает this->pop_back()
273 Возвращает this->data()
```

<a id="sym-1914530"></a>

## llvm::SmallString::operator StringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 277 · function

```
llvm::SmallString::operator StringRef() const
```

Возвращает результат str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 277–277

```
277 Возвращает str()
```

<a id="sym-1914531"></a>

## llvm::SmallString::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 280 · function

```
const SmallString & llvm::SmallString::operator =(StringRef RHS)
```

Границы Ctags · строки 280–283

```
281 Вызывает this->clear()
282 Возвращает *this += RHS
```

<a id="sym-1914532"></a>

## llvm::SmallString::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 285 · function

```
SmallString & llvm::SmallString::operator +=(StringRef RHS)
```

Границы Ctags · строки 285–288

```
286 Вызывает this->append(RHS.begin(), RHS.end())
287 Возвращает *this
```

<a id="sym-1914533"></a>

## llvm::SmallString::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallString.h, строка 289 · function

```
SmallString & llvm::SmallString::operator +=(char C)
```

Границы Ctags · строки 289–292

```
290 Вызывает this->push_back(C)
291 Возвращает *this
```

<a id="sym-1914534"></a>

## llvm::SmallVectorBase::SmallVectorBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 39 · function

```
llvm::SmallVectorBase::SmallVectorBase(void * FirstEl,size_t Size)
```

AST · строки 39–40

```
40 Инициализирует — : BeginX(FirstEl), EndX(FirstEl), CapacityX((char*)FirstEl+Size)
40 Пустое тело функции.
```

<a id="sym-1914535"></a>

## llvm::SmallVectorBase::grow_pod

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 44 · prototype

```
void llvm::SmallVectorBase::grow_pod(void * FirstEl,size_t MinSizeInBytes,size_t TSize)
```

Комментарий исходника

```
This is an implementation of the grow() method which only works
on POD-like data types and is out of line to reduce code duplication.
```

<a id="sym-1914536"></a>

## llvm::SmallVectorBase::size_in_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 48 · function

```
size_t llvm::SmallVectorBase::size_in_bytes() const
```

AST · строки 48–50

```
49 Возвращает size_t((char*)EndX - (char*)BeginX)
```

<a id="sym-1914537"></a>

## llvm::SmallVectorBase::capacity_in_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 53 · function

```
size_t llvm::SmallVectorBase::capacity_in_bytes() const
```

AST · строки 53–55

```
54 Возвращает size_t((char*)CapacityX - (char*)BeginX)
```

<a id="sym-1914538"></a>

## llvm::SmallVectorBase::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 57 · function

```
bool LLVM_ATTRIBUTE_UNUSED_RESULT llvm::SmallVectorBase::empty() const
```

Результат определяет оператор == для левого операнда BeginX и правого операнда EndX.

AST · строки 57–57

```
57 Возвращает BeginX == EndX
```

<a id="sym-1914539"></a>

## llvm::SmallVectorTemplateCommon::SmallVectorTemplateCommon

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 78 · function

```
llvm::SmallVectorTemplateCommon::SmallVectorTemplateCommon(size_t Size)
```

AST · строки 78–78

```
78 Инициализирует — : SmallVectorBase(&FirstEl, Size)
78 Пустое тело функции.
```

<a id="sym-1914540"></a>

## llvm::SmallVectorTemplateCommon::grow_pod

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 80 · function

```
void llvm::SmallVectorTemplateCommon::grow_pod(size_t MinSizeInBytes,size_t TSize)
```

Передаёт управление SmallVectorBase::grow_pod с аргументами &FirstEl, MinSizeInBytes, TSize. Сам вызов записан как отдельная инструкция.

AST · строки 80–82

```
81 Вызывает SmallVectorBase::grow_pod(&FirstEl, MinSizeInBytes, TSize)
```

<a id="sym-1914541"></a>

## llvm::SmallVectorTemplateCommon::isSmall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 86 · function

```
bool llvm::SmallVectorTemplateCommon::isSmall() const
```

AST · строки 86–88

```
87 Возвращает BeginX == static_cast<const void*>(&FirstEl)
```

<a id="sym-1914542"></a>

## llvm::SmallVectorTemplateCommon::resetToSmall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 91 · function

```
void llvm::SmallVectorTemplateCommon::resetToSmall()
```

AST · строки 91–93

```
92 Записывает в BeginX значение EndX = CapacityX = &FirstEl
```

<a id="sym-1914543"></a>

## llvm::SmallVectorTemplateCommon::setEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 95 · function

```
void llvm::SmallVectorTemplateCommon::setEnd(T * P)
```

Выполняет присваивание this->EndX из P. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в this->EndX значение P
```

<a id="sym-1914544"></a>

## llvm::SmallVectorTemplateCommon::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 112 · function

```
iterator llvm::SmallVectorTemplateCommon::begin()
```

AST · строки 112–112

```
112 Возвращает (iterator)this->BeginX
```

<a id="sym-1914545"></a>

## llvm::SmallVectorTemplateCommon::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 113 · function

```
const_iterator llvm::SmallVectorTemplateCommon::begin() const
```

AST · строки 113–113

```
113 Возвращает (const_iterator)this->BeginX
```

<a id="sym-1914546"></a>

## llvm::SmallVectorTemplateCommon::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 114 · function

```
iterator llvm::SmallVectorTemplateCommon::end()
```

AST · строки 114–114

```
114 Возвращает (iterator)this->EndX
```

<a id="sym-1914547"></a>

## llvm::SmallVectorTemplateCommon::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 115 · function

```
const_iterator llvm::SmallVectorTemplateCommon::end() const
```

AST · строки 115–115

```
115 Возвращает (const_iterator)this->EndX
```

<a id="sym-1914548"></a>

## llvm::SmallVectorTemplateCommon::capacity_ptr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 117 · function

```
iterator llvm::SmallVectorTemplateCommon::capacity_ptr()
```

AST · строки 117–117

```
117 Возвращает (iterator)this->CapacityX
```

<a id="sym-1914549"></a>

## llvm::SmallVectorTemplateCommon::capacity_ptr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 118 · function

```
const_iterator llvm::SmallVectorTemplateCommon::capacity_ptr() const
```

AST · строки 118–118

```
118 Возвращает (const_iterator)this->CapacityX
```

<a id="sym-1914550"></a>

## llvm::SmallVectorTemplateCommon::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 122 · function

```
reverse_iterator llvm::SmallVectorTemplateCommon::rbegin()
```

AST · строки 122–122

```
122 Возвращает reverse_iterator(end())
```

<a id="sym-1914551"></a>

## llvm::SmallVectorTemplateCommon::rbegin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 123 · function

```
const_reverse_iterator llvm::SmallVectorTemplateCommon::rbegin() const
```

AST · строки 123–123

```
123 Возвращает const_reverse_iterator(end())
```

<a id="sym-1914552"></a>

## llvm::SmallVectorTemplateCommon::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 124 · function

```
reverse_iterator llvm::SmallVectorTemplateCommon::rend()
```

AST · строки 124–124

```
124 Возвращает reverse_iterator(begin())
```

<a id="sym-1914553"></a>

## llvm::SmallVectorTemplateCommon::rend

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 125 · function

```
const_reverse_iterator llvm::SmallVectorTemplateCommon::rend() const
```

AST · строки 125–125

```
125 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1914554"></a>

## llvm::SmallVectorTemplateCommon::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 127 · function

```
size_type llvm::SmallVectorTemplateCommon::size() const
```

AST · строки 127–127

```
127 Возвращает end()-begin()
```

<a id="sym-1914555"></a>

## llvm::SmallVectorTemplateCommon::max_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 128 · function

```
size_type llvm::SmallVectorTemplateCommon::max_size() const
```

AST · строки 128–128

```
128 Возвращает size_type(-1) / sizeof(T)
```

<a id="sym-1914556"></a>

## llvm::SmallVectorTemplateCommon::capacity

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 131 · function

```
size_t llvm::SmallVectorTemplateCommon::capacity() const
```

AST · строки 131–131

```
131 Возвращает capacity_ptr() - begin()
```

<a id="sym-1914557"></a>

## llvm::SmallVectorTemplateCommon::data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 134 · function

```
pointer llvm::SmallVectorTemplateCommon::data()
```

AST · строки 134–134

```
134 Возвращает pointer(begin())
```

<a id="sym-1914558"></a>

## llvm::SmallVectorTemplateCommon::data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 136 · function

```
const_pointer llvm::SmallVectorTemplateCommon::data() const
```

AST · строки 136–136

```
136 Возвращает const_pointer(begin())
```

<a id="sym-1914559"></a>

## llvm::SmallVectorTemplateCommon::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 138 · function

```
reference llvm::SmallVectorTemplateCommon::operator [](size_type idx)
```

AST · строки 138–141

```
139 Вызывает assert(idx < size())
140 Возвращает begin()[idx]
```

<a id="sym-1914560"></a>

## llvm::SmallVectorTemplateCommon::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 142 · function

```
const_reference llvm::SmallVectorTemplateCommon::operator [](size_type idx) const
```

AST · строки 142–145

```
143 Вызывает assert(idx < size())
144 Возвращает begin()[idx]
```

<a id="sym-1914561"></a>

## llvm::SmallVectorTemplateCommon::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 147 · function

```
reference llvm::SmallVectorTemplateCommon::front()
```

AST · строки 147–150

```
148 Вызывает assert(!empty())
149 Возвращает begin()[0]
```

<a id="sym-1914562"></a>

## llvm::SmallVectorTemplateCommon::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 151 · function

```
const_reference llvm::SmallVectorTemplateCommon::front() const
```

AST · строки 151–154

```
152 Вызывает assert(!empty())
153 Возвращает begin()[0]
```

<a id="sym-1914563"></a>

## llvm::SmallVectorTemplateCommon::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 156 · function

```
reference llvm::SmallVectorTemplateCommon::back()
```

AST · строки 156–159

```
157 Вызывает assert(!empty())
158 Возвращает end()[-1]
```

<a id="sym-1914564"></a>

## llvm::SmallVectorTemplateCommon::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 160 · function

```
const_reference llvm::SmallVectorTemplateCommon::back() const
```

AST · строки 160–163

```
161 Вызывает assert(!empty())
162 Возвращает end()[-1]
```

<a id="sym-1914565"></a>

## llvm::SmallVectorTemplateBase::SmallVectorTemplateBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 171 · function

```
llvm::SmallVectorTemplateBase::SmallVectorTemplateBase(size_t Size)
```

AST · строки 171–171

```
171 Инициализирует — : SmallVectorTemplateCommon<T>(Size)
171 Пустое тело функции.
```

<a id="sym-1914566"></a>

## llvm::SmallVectorTemplateBase::destroy_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 173 · function

```
void llvm::SmallVectorTemplateBase::destroy_range(T * S,T * E)
```

AST · строки 173–178

```
174 Цикл с условием — while (S != E)
175   Операция — --E
176   Вызывает E->~T()
```

<a id="sym-1914567"></a>

## llvm::SmallVectorTemplateBase::move

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 184 · function

```
It2 llvm::SmallVectorTemplateBase::move(It1 I,It1 E,It2 Dest)
```

AST · строки 184–188

```
185 Цикл — for (; I != E; ++I, ++Dest)
186   Записывает в *Dest значение ::std::move(*I)
187 Возвращает Dest
```

<a id="sym-1914568"></a>

## llvm::SmallVectorTemplateBase::move_backward

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 195 · function

```
It2 llvm::SmallVectorTemplateBase::move_backward(It1 I,It1 E,It2 Dest)
```

AST · строки 195–199

```
196 Цикл с условием — while (I != E)
197   Записывает в *--Dest значение ::std::move(*--E)
198 Возвращает Dest
```

<a id="sym-1914569"></a>

## llvm::SmallVectorTemplateBase::uninitialized_move

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 204 · function

```
void llvm::SmallVectorTemplateBase::uninitialized_move(It1 I,It1 E,It2 Dest)
```

AST · строки 204–207

```
205 Цикл — for (; I != E; ++I, ++Dest)
206   Операция — ::new ((void*) &*Dest) T(::std::move(*I))
```

<a id="sym-1914570"></a>

## llvm::SmallVectorTemplateBase::uninitialized_copy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 212 · function

```
void llvm::SmallVectorTemplateBase::uninitialized_copy(It1 I,It1 E,It2 Dest)
```

Передаёт управление std::uninitialized_copy с аргументами I, E, Dest. Сам вызов записан как отдельная инструкция.

AST · строки 212–214

```
213 Вызывает std::uninitialized_copy(I, E, Dest)
```

<a id="sym-1914571"></a>

## llvm::SmallVectorTemplateBase::grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 219 · prototype

```
void llvm::SmallVectorTemplateBase::grow(size_t MinSize=0)
```

[Разбор связанной реализации](symbols-1915.md#sym-1914583)

Комментарий исходника

```
Grow the allocated memory (without initializing new elements), doubling
the size of the allocated memory. Guarantees space for at least one more
element, or MinSize more elements if specified.
```

<a id="sym-1914572"></a>

## llvm::SmallVectorTemplateBase::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 222 · function

```
void llvm::SmallVectorTemplateBase::push_back(const T & Elt)
```

AST · строки 222–227

```
223 Если (LLVM_UNLIKELY(this->EndX >= this->CapacityX))
224   Вызывает this->grow()
225 Операция — ::new ((void*) this->end()) T(Elt)
226 Вызывает this->setEnd(this->end()+1)
```

<a id="sym-1914573"></a>

## llvm::SmallVectorTemplateBase::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 229 · function

```
void llvm::SmallVectorTemplateBase::push_back(T && Elt)
```

AST · строки 229–234

```
230 Если (LLVM_UNLIKELY(this->EndX >= this->CapacityX))
231   Вызывает this->grow()
232 Операция — ::new ((void*) this->end()) T(::std::move(Elt))
233 Вызывает this->setEnd(this->end()+1)
```

<a id="sym-1914574"></a>

## llvm::SmallVectorTemplateBase::pop_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 236 · function

```
void llvm::SmallVectorTemplateBase::pop_back()
```

AST · строки 236–239

```
237 Вызывает this->setEnd(this->end()-1)
238 Вызывает this->end()->~T()
```

<a id="sym-1914575"></a>

## llvm::SmallVectorTemplateBase::grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 244 · function

```
void llvm::SmallVectorTemplateBase::grow(size_t MinSize)
```

AST с фрагментами · строки 244–266

```
245 Объявляет — size_t CurCapacity = this->capacity();
246 Объявляет — size_t CurSize = this->size();
248 Объявляет — size_t NewCapacity = size_t(NextPowerOf2(CurCapacity+2));
249 Если (NewCapacity < MinSize)
250   Записывает в NewCapacity значение MinSize
251 Объявляет — T *NewElts = (T*)new char[NewCapacity*sizeof(T)];
254 Вызывает this->uninitialized_move(this->begin(), this->end(), NewElts)
257 Вызывает destroy_range(this->begin(), this->end())
260 Если (!this->isSmall())
261   Операция — delete[] (char*)this->begin()
263 Вызывает this->setEnd(NewElts+CurSize)
264 Записывает в this->BeginX значение NewElts
265 Записывает в this->CapacityX значение this->begin()+NewCapacity
```

<a id="sym-1914576"></a>

## llvm::SmallVectorTemplateBase::SmallVectorTemplateBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 274 · function

```
llvm::SmallVectorTemplateBase::SmallVectorTemplateBase(size_t Size)
```

AST · строки 274–274

```
274 Инициализирует — : SmallVectorTemplateCommon<T>(Size)
274 Пустое тело функции.
```

<a id="sym-1914577"></a>

## llvm::SmallVectorTemplateBase::destroy_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 277 · function

```
void llvm::SmallVectorTemplateBase::destroy_range(T *,T *)
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-1914578"></a>

## llvm::SmallVectorTemplateBase::move

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 282 · function

```
It2 llvm::SmallVectorTemplateBase::move(It1 I,It1 E,It2 Dest)
```

AST · строки 282–284

```
283 Возвращает ::std::copy(I, E, Dest)
```

<a id="sym-1914579"></a>

## llvm::SmallVectorTemplateBase::move_backward

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 289 · function

```
It2 llvm::SmallVectorTemplateBase::move_backward(It1 I,It1 E,It2 Dest)
```

AST · строки 289–291

```
290 Возвращает ::std::copy_backward(I, E, Dest)
```

<a id="sym-1914580"></a>

## llvm::SmallVectorTemplateBase::uninitialized_move

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 296 · function

```
void llvm::SmallVectorTemplateBase::uninitialized_move(It1 I,It1 E,It2 Dest)
```

Передаёт управление uninitialized_copy с аргументами I, E, Dest. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает uninitialized_copy(I, E, Dest)
```

<a id="sym-1914581"></a>

## llvm::SmallVectorTemplateBase::uninitialized_copy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 304 · function

```
void llvm::SmallVectorTemplateBase::uninitialized_copy(It1 I,It1 E,It2 Dest)
```

Передаёт управление std::uninitialized_copy с аргументами I, E, Dest. Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает std::uninitialized_copy(I, E, Dest)
```

<a id="sym-1914582"></a>

## llvm::SmallVectorTemplateBase::uninitialized_copy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 312 · function

```
void llvm::SmallVectorTemplateBase::uninitialized_copy(T1 * I,T1 * E,T2 * Dest,typename std::enable_if<std::is_same<typename std::remove_const<T1>::type,T2>::value>::type * =nullptr)
```

AST · строки 312–322

```
320 Если (I != E)
321   Вызывает memcpy(reinterpret_cast<void *>(Dest), I, (E - I) * sizeof(T))
```

<a id="sym-1914583"></a>

## llvm::SmallVectorTemplateBase::grow

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 326 · function

```
void llvm::SmallVectorTemplateBase::grow(size_t MinSize=0)
```

AST · строки 326–328

```
327 Вызывает this->grow_pod(MinSize*sizeof(T), sizeof(T))
```

<a id="sym-1914584"></a>

## llvm::SmallVectorTemplateBase::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 330 · function

```
void llvm::SmallVectorTemplateBase::push_back(const T & Elt)
```

AST · строки 330–335

```
331 Если (LLVM_UNLIKELY(this->EndX >= this->CapacityX))
332   Вызывает this->grow()
333 Вызывает memcpy(reinterpret_cast<void *>(this->end()), &Elt, sizeof(T))
334 Вызывает this->setEnd(this->end()+1)
```

<a id="sym-1914585"></a>

## llvm::SmallVectorTemplateBase::pop_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 337 · function

```
void llvm::SmallVectorTemplateBase::pop_back()
```

AST · строки 337–339

```
338 Вызывает this->setEnd(this->end()-1)
```

<a id="sym-1914586"></a>

## llvm::SmallVectorImpl::SmallVectorImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 349 · prototype

```
llvm::SmallVectorImpl::SmallVectorImpl(const SmallVectorImpl &)
```

Явное объявление · строки 349–349

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1914587"></a>

## llvm::SmallVectorImpl::SmallVectorImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 356 · function

```
llvm::SmallVectorImpl::SmallVectorImpl(unsigned N)
```

AST · строки 356–358

```
357 Инициализирует — : SmallVectorTemplateBase<T, isPodLike<T>::value>(N*sizeof(T))
357 Пустое тело функции.
```

<a id="sym-1914588"></a>

## llvm::SmallVectorImpl::~SmallVectorImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 361 · function

```
llvm::SmallVectorImpl::~SmallVectorImpl()
```

AST с фрагментами · строки 361–368

```
363 Вызывает this->destroy_range(this->begin(), this->end())
366 Если (!this->isSmall())
367   Операция — delete[] (char*)this->begin()
```

<a id="sym-1914589"></a>

## llvm::SmallVectorImpl::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 371 · function

```
void llvm::SmallVectorImpl::clear()
```

AST · строки 371–374

```
372 Вызывает this->destroy_range(this->begin(), this->end())
373 Записывает в this->EndX значение this->BeginX
```

<a id="sym-1914590"></a>

## llvm::SmallVectorImpl::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 376 · function

```
void llvm::SmallVectorImpl::resize(size_type N)
```

AST · строки 376–387

```
377 Если (N < this->size())
378   Вызывает this->destroy_range(this->begin()+N, this->end())
379   Вызывает this->setEnd(this->begin()+N)
380 Иначе
380   Если (N > this->size())
381     Если (this->capacity() < N)
382       Вызывает this->grow(N)
383     Цикл — for (auto I = this->end(), E = this->begin() + N; I != E; ++I)
384       Операция — new (&*I) T()
385     Вызывает this->setEnd(this->begin()+N)
```

<a id="sym-1914591"></a>

## llvm::SmallVectorImpl::resize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 389 · function

```
void llvm::SmallVectorImpl::resize(size_type N,const T & NV)
```

AST · строки 389–399

```
390 Если (N < this->size())
391   Вызывает this->destroy_range(this->begin()+N, this->end())
392   Вызывает this->setEnd(this->begin()+N)
393 Иначе
393   Если (N > this->size())
394     Если (this->capacity() < N)
395       Вызывает this->grow(N)
396     Вызывает std::uninitialized_fill(this->end(), this->begin()+N, NV)
397     Вызывает this->setEnd(this->begin()+N)
```

<a id="sym-1914592"></a>

## llvm::SmallVectorImpl::reserve

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 401 · function

```
void llvm::SmallVectorImpl::reserve(size_type N)
```

AST · строки 401–404

```
402 Если (this->capacity() < N)
403   Вызывает this->grow(N)
```

<a id="sym-1914593"></a>

## llvm::SmallVectorImpl::pop_back_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 406 · function

```
T LLVM_ATTRIBUTE_UNUSED_RESULT llvm::SmallVectorImpl::pop_back_val()
```

AST · строки 406–410

```
407 Объявляет — T Result = ::std::move(this->back());
408 Вызывает this->pop_back()
409 Возвращает Result
```

<a id="sym-1914594"></a>

## llvm::SmallVectorImpl::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 412 · prototype

```
void llvm::SmallVectorImpl::swap(SmallVectorImpl & RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914595"></a>

## llvm::SmallVectorImpl::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 416 · function

```
void llvm::SmallVectorImpl::append(in_iter in_start,in_iter in_end)
```

AST · строки 416–425

```
417 Объявляет — size_type NumInputs = std::distance(in_start, in_end);
419 Если (NumInputs > size_type(this->capacity_ptr()-this->end()))
420   Вызывает this->grow(this->size()+NumInputs)
423 Вызывает this->uninitialized_copy(in_start, in_end, this->end())
424 Вызывает this->setEnd(this->end() + NumInputs)
```

<a id="sym-1914596"></a>

## llvm::SmallVectorImpl::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 428 · function

```
void llvm::SmallVectorImpl::append(size_type NumInputs,const T & Elt)
```

AST · строки 428–436

```
430 Если (NumInputs > size_type(this->capacity_ptr()-this->end()))
431   Вызывает this->grow(this->size()+NumInputs)
434 Вызывает std::uninitialized_fill_n(this->end(), NumInputs, Elt)
435 Вызывает this->setEnd(this->end() + NumInputs)
```

<a id="sym-1914597"></a>

## llvm::SmallVectorImpl::append

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 438 · function

```
void llvm::SmallVectorImpl::append(std::initializer_list<T> IL)
```

AST · строки 438–440

```
439 Вызывает append(IL.begin(), IL.end())
```

<a id="sym-1914598"></a>

## llvm::SmallVectorImpl::assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 442 · function

```
void llvm::SmallVectorImpl::assign(size_type NumElts,const T & Elt)
```

AST · строки 442–448

```
443 Вызывает clear()
444 Если (this->capacity() < NumElts)
445   Вызывает this->grow(NumElts)
446 Вызывает this->setEnd(this->begin()+NumElts)
447 Вызывает std::uninitialized_fill(this->begin(), this->end(), Elt)
```

<a id="sym-1914599"></a>

## llvm::SmallVectorImpl::assign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 450 · function

```
void llvm::SmallVectorImpl::assign(std::initializer_list<T> IL)
```

AST · строки 450–453

```
451 Вызывает clear()
452 Вызывает append(IL)
```

<a id="sym-1914600"></a>

## llvm::SmallVectorImpl::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 455 · function

```
iterator llvm::SmallVectorImpl::erase(iterator I)
```

AST · строки 455–465

```
456 Вызывает assert(I >= this->begin() && "Iterator to erase is out of bounds.")
457 Вызывает assert(I < this->end() && "Erasing at past-the-end iterator.")
459 Объявляет — iterator N = I;
461 Вызывает this->move(I+1, this->end(), I)
463 Вызывает this->pop_back()
464 Возвращает (N)
```

<a id="sym-1914601"></a>

## llvm::SmallVectorImpl::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 467 · function

```
iterator llvm::SmallVectorImpl::erase(iterator S,iterator E)
```

AST · строки 467–479

```
468 Вызывает assert(S >= this->begin() && "Range to erase is out of bounds.")
469 Вызывает assert(S <= E && "Trying to erase invalid range.")
470 Вызывает assert(E <= this->end() && "Trying to erase past the end.")
472 Объявляет — iterator N = S;
474 Объявляет — iterator I = this->move(E, this->end(), S);
476 Вызывает this->destroy_range(I, this->end())
477 Вызывает this->setEnd(I)
478 Возвращает (N)
```

<a id="sym-1914602"></a>

## llvm::SmallVectorImpl::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 481 · function

```
iterator llvm::SmallVectorImpl::insert(iterator I,T && Elt)
```

AST · строки 481–509

```
482 Если (I == this->end())
483   Вызывает this->push_back(::std::move(Elt))
484   Возвращает this->end()-1
487 Вызывает assert(I >= this->begin() && "Insertion iterator is out of bounds.")
488 Вызывает assert(I <= this->end() && "Inserting past the end of the vector.")
490 Если (this->EndX >= this->CapacityX)
491   Объявляет — size_t EltNo = I-this->begin();
492   Вызывает this->grow()
493   Записывает в I значение this->begin()+EltNo
496 Операция — ::new ((void*) this->end()) T(::std::move(this->back()))
498 Вызывает this->move_backward(I, this->end()-1, this->end())
499 Вызывает this->setEnd(this->end()+1)
503 Объявляет — T *EltPtr = &Elt;
504 Если (I <= EltPtr && EltPtr < this->EndX)
505   Операция — ++EltPtr
507 Записывает в *I значение ::std::move(*EltPtr)
508 Возвращает I
```

<a id="sym-1914603"></a>

## llvm::SmallVectorImpl::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 511 · function

```
iterator llvm::SmallVectorImpl::insert(iterator I,const T & Elt)
```

AST · строки 511–538

```
512 Если (I == this->end())
513   Вызывает this->push_back(Elt)
514   Возвращает this->end()-1
517 Вызывает assert(I >= this->begin() && "Insertion iterator is out of bounds.")
518 Вызывает assert(I <= this->end() && "Inserting past the end of the vector.")
520 Если (this->EndX >= this->CapacityX)
521   Объявляет — size_t EltNo = I-this->begin();
522   Вызывает this->grow()
523   Записывает в I значение this->begin()+EltNo
525 Операция — ::new ((void*) this->end()) T(std::move(this->back()))
527 Вызывает this->move_backward(I, this->end()-1, this->end())
528 Вызывает this->setEnd(this->end()+1)
532 Объявляет — const T *EltPtr = &Elt;
533 Если (I <= EltPtr && EltPtr < this->EndX)
534   Операция — ++EltPtr
536 Записывает в *I значение *EltPtr
537 Возвращает I
```

<a id="sym-1914604"></a>

## llvm::SmallVectorImpl::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 540 · function

```
iterator llvm::SmallVectorImpl::insert(iterator I,size_type NumToInsert,const T & Elt)
```

AST · строки 540–589

```
542 Объявляет — size_t InsertElt = I - this->begin();
544 Если (I == this->end())
545   Вызывает append(NumToInsert, Elt)
546   Возвращает this->begin()+InsertElt
549 Вызывает assert(I >= this->begin() && "Insertion iterator is out of bounds.")
550 Вызывает assert(I <= this->end() && "Inserting past the end of the vector.")
553 Вызывает reserve(this->size() + NumToInsert)
556 Записывает в I значение this->begin()+InsertElt
562 Если (size_t(this->end()-I) >= NumToInsert)
563   Объявляет — T *OldEnd = this->end();
564   Вызывает append(std::move_iterator<iterator>(this->end() - NumToInsert), std::move_iterator<iterator>(this->end()))
568   Вызывает this->move_backward(I, OldEnd-NumToInsert, OldEnd)
570   Вызывает std::fill_n(I, NumToInsert, Elt)
571   Возвращает I
578 Объявляет — T *OldEnd = this->end();
579 Вызывает this->setEnd(this->end() + NumToInsert)
580 Объявляет — size_t NumOverwritten = OldEnd-I;
581 Вызывает this->uninitialized_move(I, OldEnd, this->end()-NumOverwritten)
584 Вызывает std::fill_n(I, NumOverwritten, Elt)
587 Вызывает std::uninitialized_fill_n(OldEnd, NumToInsert-NumOverwritten, Elt)
588 Возвращает I
```

<a id="sym-1914605"></a>

## llvm::SmallVectorImpl::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 592 · function

```
iterator llvm::SmallVectorImpl::insert(iterator I,ItTy From,ItTy To)
```

AST · строки 592–646

```
594 Объявляет — size_t InsertElt = I - this->begin();
596 Если (I == this->end())
597   Вызывает append(From, To)
598   Возвращает this->begin()+InsertElt
601 Вызывает assert(I >= this->begin() && "Insertion iterator is out of bounds.")
602 Вызывает assert(I <= this->end() && "Inserting past the end of the vector.")
604 Объявляет — size_t NumToInsert = std::distance(From, To);
607 Вызывает reserve(this->size() + NumToInsert)
610 Записывает в I значение this->begin()+InsertElt
616 Если (size_t(this->end()-I) >= NumToInsert)
617   Объявляет — T *OldEnd = this->end();
618   Вызывает append(std::move_iterator<iterator>(this->end() - NumToInsert), std::move_iterator<iterator>(this->end()))
622   Вызывает this->move_backward(I, OldEnd-NumToInsert, OldEnd)
624   Вызывает std::copy(From, To, I)
625   Возвращает I
632 Объявляет — T *OldEnd = this->end();
633 Вызывает this->setEnd(this->end() + NumToInsert)
634 Объявляет — size_t NumOverwritten = OldEnd-I;
635 Вызывает this->uninitialized_move(I, OldEnd, this->end()-NumOverwritten)
638 Цикл — for (T *J = I; NumOverwritten > 0; --NumOverwritten)
639   Записывает в *J значение *From
640   Операция — ++J
640   Операция — ++From
644 Вызывает this->uninitialized_copy(From, To, OldEnd)
645 Возвращает I
```

<a id="sym-1914606"></a>

## llvm::SmallVectorImpl::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 648 · function

```
void llvm::SmallVectorImpl::insert(iterator I,std::initializer_list<T> IL)
```

AST · строки 648–650

```
649 Вызывает insert(I, IL.begin(), IL.end())
```

<a id="sym-1914607"></a>

## llvm::SmallVectorImpl::emplace_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 652 · function

```
void llvm::SmallVectorImpl::emplace_back(ArgTypes &&...Args)
```

AST · строки 652–657

```
653 Если (LLVM_UNLIKELY(this->EndX >= this->CapacityX))
654   Вызывает this->grow()
655 Операция — ::new ((void *)this->end()) T(std::forward<ArgTypes>(Args)...)
656 Вызывает this->setEnd(this->end() + 1)
```

<a id="sym-1914608"></a>

## llvm::SmallVectorImpl::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 659 · prototype

```
SmallVectorImpl & llvm::SmallVectorImpl::operator =(const SmallVectorImpl & RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914609"></a>

## llvm::SmallVectorImpl::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 661 · prototype

```
SmallVectorImpl & llvm::SmallVectorImpl::operator =(SmallVectorImpl && RHS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914610"></a>

## llvm::SmallVectorImpl::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 663 · function

```
bool llvm::SmallVectorImpl::operator ==(const SmallVectorImpl & RHS) const
```

AST · строки 663–666

```
664 Если (this->size() != RHS.size())
664   Возвращает false
665 Возвращает std::equal(this->begin(), this->end(), RHS.begin())
```

<a id="sym-1914611"></a>

## llvm::SmallVectorImpl::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 667 · function

```
bool llvm::SmallVectorImpl::operator !=(const SmallVectorImpl & RHS) const
```

AST · строки 667–669

```
668 Возвращает !(*this == RHS)
```

<a id="sym-1914612"></a>

## llvm::SmallVectorImpl::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 671 · function

```
bool llvm::SmallVectorImpl::operator <(const SmallVectorImpl & RHS) const
```

AST · строки 671–674

```
672 Возвращает std::lexicographical_compare(this->begin(), this->end(), RHS.begin(), RHS.end())
```

<a id="sym-1914613"></a>

## llvm::SmallVectorImpl::set_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 685 · function

```
void llvm::SmallVectorImpl::set_size(size_type N)
```

AST · строки 685–688

```
686 Вызывает assert(N <= this->capacity())
687 Вызывает this->setEnd(this->begin() + N)
```

<a id="sym-1914614"></a>

## llvm::SmallVectorImpl::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 693 · function

```
void llvm::SmallVectorImpl::swap(SmallVectorImpl<T> & RHS)
```

AST · строки 693–728

```
694 Если (this == &RHS)
694   Завершает вызов без значения
697 Если (!this->isSmall() && !RHS.isSmall())
698   Вызывает std::swap(this->BeginX, RHS.BeginX)
699   Вызывает std::swap(this->EndX, RHS.EndX)
700   Вызывает std::swap(this->CapacityX, RHS.CapacityX)
701   Завершает вызов без значения
703 Если (RHS.size() > this->capacity())
704   Вызывает this->grow(RHS.size())
705 Если (this->size() > RHS.capacity())
706   Вызывает RHS.grow(this->size())
709 Объявляет — size_t NumShared = this->size();
710 Если (NumShared > RHS.size())
710   Записывает в NumShared значение RHS.size()
711 Цикл — for (size_type i = 0; i != NumShared; ++i)
712   Вызывает std::swap((*this)[i], RHS[i])
715 Если (this->size() > RHS.size())
716   Объявляет — size_t EltDiff = this->size() - RHS.size();
717   Вызывает this->uninitialized_copy(this->begin()+NumShared, this->end(), RHS.end())
718   Вызывает RHS.setEnd(RHS.end()+EltDiff)
719   Вызывает this->destroy_range(this->begin()+NumShared, this->end())
720   Вызывает this->setEnd(this->begin()+NumShared)
721 Иначе
721   Если (RHS.size() > this->size())
722     Объявляет — size_t EltDiff = RHS.size() - this->size();
723     Вызывает this->uninitialized_copy(RHS.begin()+NumShared, RHS.end(), this->end())
724     Вызывает this->setEnd(this->end() + EltDiff)
725     Вызывает this->destroy_range(RHS.begin()+NumShared, RHS.end())
726     Вызывает RHS.setEnd(RHS.begin()+NumShared)
```

<a id="sym-1914615"></a>

## llvm::SmallVectorImpl::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 732 · function

```
SmallVectorImpl<T> & llvm::SmallVectorImpl::operator =(const SmallVectorImpl<T> & RHS)
```

AST · строки 732–777

```
734 Если (this == &RHS)
734   Возвращает *this
738 Объявляет — size_t RHSSize = RHS.size();
739 Объявляет — size_t CurSize = this->size();
740 Если (CurSize >= RHSSize)
742   Объявляет — iterator NewEnd;
743   Если (RHSSize)
744     Записывает в NewEnd значение std::copy(RHS.begin(), RHS.begin()+RHSSize, this->begin())
745   Иначе
746     Записывает в NewEnd значение this->begin()
749   Вызывает this->destroy_range(NewEnd, this->end())
752   Вызывает this->setEnd(NewEnd)
753   Возвращает *this
759 Если (this->capacity() < RHSSize)
761   Вызывает this->destroy_range(this->begin(), this->end())
762   Вызывает this->setEnd(this->begin())
763   Записывает в CurSize значение 0
764   Вызывает this->grow(RHSSize)
765 Иначе
765   Если (CurSize)
767     Вызывает std::copy(RHS.begin(), RHS.begin()+CurSize, this->begin())
771 Вызывает this->uninitialized_copy(RHS.begin()+CurSize, RHS.end(), this->begin()+CurSize)
775 Вызывает this->setEnd(this->begin()+RHSSize)
776 Возвращает *this
```

<a id="sym-1914616"></a>

## llvm::SmallVectorImpl::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 780 · function

```
SmallVectorImpl<T> & llvm::SmallVectorImpl::operator =(SmallVectorImpl<T> && RHS)
```

Границы Ctags с фрагментами · строки 780–839

```
782 Если (this == &RHS)
782   Возвращает *this
785 Если (!RHS.isSmall())
786   Вызывает this->destroy_range(this->begin(), this->end())
787   Если (!this->isSmall())
787     Операция — delete[] (char*)this->begin()
788   Записывает в this->BeginX значение RHS.BeginX
789   Записывает в this->EndX значение RHS.EndX
790   Записывает в this->CapacityX значение RHS.CapacityX
791   Вызывает RHS.resetToSmall()
792   Возвращает *this
797 Объявляет — size_t RHSSize = RHS.size();
798 Объявляет — size_t CurSize = this->size();
799 Если (CurSize >= RHSSize)
801   Объявляет — iterator NewEnd = this->begin();
802   Если (RHSSize)
803     Записывает в NewEnd значение this->move(RHS.begin(), RHS.end(), NewEnd)
806   Вызывает this->destroy_range(NewEnd, this->end())
807   Вызывает this->setEnd(NewEnd)
810   Вызывает RHS.clear()
812   Возвращает *this
819 Если (this->capacity() < RHSSize)
821   Вызывает this->destroy_range(this->begin(), this->end())
822   Вызывает this->setEnd(this->begin())
823   Записывает в CurSize значение 0
824   Вызывает this->grow(RHSSize)
825 Иначе
825   Если (CurSize)
827     Вызывает this->move(RHS.begin(), RHS.begin()+CurSize, this->begin())
831 Вызывает this->uninitialized_move(RHS.begin()+CurSize, RHS.end(), this->begin()+CurSize)
835 Вызывает this->setEnd(this->begin()+RHSSize)
837 Вызывает RHS.clear()
838 Возвращает *this
```

<a id="sym-1914617"></a>

## llvm::SmallVector::SmallVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 865 · function

```
llvm::SmallVector::SmallVector()
```

AST · строки 865–866

```
865 Инициализирует — : SmallVectorImpl<T>(N)
865 Пустое тело функции.
```

<a id="sym-1914618"></a>

## llvm::SmallVector::SmallVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 868 · function

```
llvm::SmallVector::SmallVector(size_t Size,const T & Value=T ())
```

AST · строки 868–871

```
869 Инициализирует — : SmallVectorImpl<T>(N)
870 Вызывает this->assign(Size, Value)
```

<a id="sym-1914619"></a>

## llvm::SmallVector::SmallVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 874 · function

```
llvm::SmallVector::SmallVector(ItTy S,ItTy E)
```

AST · строки 874–876

```
874 Инициализирует — : SmallVectorImpl<T>(N)
875 Вызывает this->append(S, E)
```

<a id="sym-1914620"></a>

## llvm::SmallVector::SmallVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 879 · function

```
llvm::SmallVector::SmallVector(const llvm::iterator_range<RangeTy> R)
```

AST · строки 879–882

```
880 Инициализирует — : SmallVectorImpl<T>(N)
881 Вызывает this->append(R.begin(), R.end())
```

<a id="sym-1914621"></a>

## llvm::SmallVector::SmallVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 884 · function

```
llvm::SmallVector::SmallVector(std::initializer_list<T> IL)
```

AST · строки 884–886

```
884 Инициализирует — : SmallVectorImpl<T>(N)
885 Вызывает this->assign(IL)
```

<a id="sym-1914622"></a>

## llvm::SmallVector::SmallVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 888 · function

```
llvm::SmallVector::SmallVector(const SmallVector & RHS)
```

AST · строки 888–891

```
888 Инициализирует — : SmallVectorImpl<T>(N)
889 Если (!RHS.empty())
890   Вызывает SmallVectorImpl<T>::operator=(RHS)
```

<a id="sym-1914623"></a>

## llvm::SmallVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 893 · function

```
const SmallVector & llvm::SmallVector::operator =(const SmallVector & RHS)
```

Границы Ctags · строки 893–896

```
894 Вызывает SmallVectorImpl<T>::operator=(RHS)
895 Возвращает *this
```

<a id="sym-1914624"></a>

## llvm::SmallVector::SmallVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 898 · function

```
llvm::SmallVector::SmallVector(SmallVector && RHS)
```

AST · строки 898–901

```
898 Инициализирует — : SmallVectorImpl<T>(N)
899 Если (!RHS.empty())
900   Вызывает SmallVectorImpl<T>::operator=(::std::move(RHS))
```

<a id="sym-1914625"></a>

## llvm::SmallVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 903 · function

```
const SmallVector & llvm::SmallVector::operator =(SmallVector && RHS)
```

Границы Ctags · строки 903–906

```
904 Вызывает SmallVectorImpl<T>::operator=(::std::move(RHS))
905 Возвращает *this
```

<a id="sym-1914626"></a>

## llvm::SmallVector::SmallVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 908 · function

```
llvm::SmallVector::SmallVector(SmallVectorImpl<T> && RHS)
```

AST · строки 908–911

```
908 Инициализирует — : SmallVectorImpl<T>(N)
909 Если (!RHS.empty())
910   Вызывает SmallVectorImpl<T>::operator=(::std::move(RHS))
```

<a id="sym-1914627"></a>

## llvm::SmallVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 913 · function

```
const SmallVector & llvm::SmallVector::operator =(SmallVectorImpl<T> && RHS)
```

Границы Ctags · строки 913–916

```
914 Вызывает SmallVectorImpl<T>::operator=(::std::move(RHS))
915 Возвращает *this
```

<a id="sym-1914628"></a>

## llvm::SmallVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 918 · function

```
const SmallVector & llvm::SmallVector::operator =(std::initializer_list<T> IL)
```

Границы Ctags · строки 918–921

```
919 Вызывает this->assign(IL)
920 Возвращает *this
```

<a id="sym-1914629"></a>

## llvm::capacity_in_bytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 925 · function

```
size_t llvm::capacity_in_bytes(const SmallVector<T,N> & X)
```

Возвращает результат X.capacity_in_bytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 925–927

```
926 Возвращает X.capacity_in_bytes()
```

<a id="sym-1914630"></a>

## std::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 935 · function

```
void std::swap(llvm::SmallVectorImpl<T> & LHS,llvm::SmallVectorImpl<T> & RHS)
```

Передаёт управление LHS.swap с аргументами RHS. Сам вызов записан как отдельная инструкция.

AST · строки 935–937

```
936 Вызывает LHS.swap(RHS)
```

<a id="sym-1914631"></a>

## std::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SmallVector.h, строка 942 · function

```
void std::swap(llvm::SmallVector<T,N> & LHS,llvm::SmallVector<T,N> & RHS)
```

Передаёт управление LHS.swap с аргументами RHS. Сам вызов записан как отдельная инструкция.

AST · строки 942–944

```
943 Вызывает LHS.swap(RHS)
```

<a id="sym-1914632"></a>

## llvm::SparseBitVectorElement::SparseBitVectorElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 61 · function

```
llvm::SparseBitVectorElement::SparseBitVectorElement()
```

AST · строки 61–64

```
62 Записывает в ElementIndex значение ~0U
63 Вызывает memset(&Bits[0], 0, sizeof (BitWord) * BITWORDS_PER_ELEMENT)
```

<a id="sym-1914633"></a>

## llvm::SparseBitVectorElement::SparseBitVectorElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 67 · function

```
llvm::SparseBitVectorElement::SparseBitVectorElement(unsigned Idx)
```

AST · строки 67–70

```
68 Записывает в ElementIndex значение Idx
69 Вызывает memset(&Bits[0], 0, sizeof (BitWord) * BITWORDS_PER_ELEMENT)
```

<a id="sym-1914634"></a>

## llvm::SparseBitVectorElement::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 73 · function

```
bool llvm::SparseBitVectorElement::operator ==(const SparseBitVectorElement & RHS) const
```

AST · строки 73–80

```
74 Если (ElementIndex != RHS.ElementIndex)
75   Возвращает false
76 Цикл — for (unsigned i = 0; i < BITWORDS_PER_ELEMENT; ++i)
77   Если (Bits[i] != RHS.Bits[i])
78     Возвращает false
79 Возвращает true
```

<a id="sym-1914635"></a>

## llvm::SparseBitVectorElement::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 82 · function

```
bool llvm::SparseBitVectorElement::operator !=(const SparseBitVectorElement & RHS) const
```

AST · строки 82–84

```
83 Возвращает !(*this == RHS)
```

<a id="sym-1914636"></a>

## llvm::SparseBitVectorElement::word

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 87 · function

```
BitWord llvm::SparseBitVectorElement::word(unsigned Idx) const
```

AST · строки 87–90

```
88 Вызывает assert (Idx < BITWORDS_PER_ELEMENT)
89 Возвращает Bits[Idx]
```

<a id="sym-1914637"></a>

## llvm::SparseBitVectorElement::index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 92 · function

```
unsigned llvm::SparseBitVectorElement::index() const
```

AST · строки 92–94

```
93 Возвращает ElementIndex
```

<a id="sym-1914638"></a>

## llvm::SparseBitVectorElement::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 96 · function

```
bool llvm::SparseBitVectorElement::empty() const
```

AST · строки 96–101

```
97 Цикл — for (unsigned i = 0; i < BITWORDS_PER_ELEMENT; ++i)
98   Если (Bits[i])
99     Возвращает false
100 Возвращает true
```

<a id="sym-1914639"></a>

## llvm::SparseBitVectorElement::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 103 · function

```
void llvm::SparseBitVectorElement::set(unsigned Idx)
```

AST · строки 103–105

```
104 Обновляет Bits[Idx / BITWORD_SIZE] операцией |= с 1L << (Idx % BITWORD_SIZE)
```

<a id="sym-1914640"></a>

## llvm::SparseBitVectorElement::test_and_set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 107 · function

```
bool llvm::SparseBitVectorElement::test_and_set(unsigned Idx)
```

AST · строки 107–114

```
108 Объявляет — bool old = test(Idx);
109 Если (!old)
110   Вызывает set(Idx)
111   Возвращает true
113 Возвращает false
```

<a id="sym-1914641"></a>

## llvm::SparseBitVectorElement::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 116 · function

```
void llvm::SparseBitVectorElement::reset(unsigned Idx)
```

AST · строки 116–118

```
117 Обновляет Bits[Idx / BITWORD_SIZE] операцией &= с ~(1L << (Idx % BITWORD_SIZE))
```

<a id="sym-1914642"></a>

## llvm::SparseBitVectorElement::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 120 · function

```
bool llvm::SparseBitVectorElement::test(unsigned Idx) const
```

AST · строки 120–122

```
121 Возвращает Bits[Idx / BITWORD_SIZE] & (1L << (Idx % BITWORD_SIZE))
```

<a id="sym-1914643"></a>

## llvm::SparseBitVectorElement::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 124 · function

```
size_type llvm::SparseBitVectorElement::count() const
```

AST · строки 124–129

```
125 Объявляет — unsigned NumBits = 0;
126 Цикл — for (unsigned i = 0; i < BITWORDS_PER_ELEMENT; ++i)
127   Обновляет NumBits операцией += с countPopulation(Bits[i])
128 Возвращает NumBits
```

<a id="sym-1914644"></a>

## llvm::SparseBitVectorElement::find_first

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 132 · function

```
int llvm::SparseBitVectorElement::find_first() const
```

AST · строки 132–137

```
133 Цикл — for (unsigned i = 0; i < BITWORDS_PER_ELEMENT; ++i)
134   Если (Bits[i] != 0)
135     Возвращает i * BITWORD_SIZE + countTrailingZeros(Bits[i])
136 Вызывает llvm_unreachable("Illegal empty element")
```

<a id="sym-1914645"></a>

## llvm::SparseBitVectorElement::find_next

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 141 · function

```
int llvm::SparseBitVectorElement::find_next(unsigned Curr) const
```

AST · строки 141–162

```
142 Если (Curr >= BITS_PER_ELEMENT)
143   Возвращает -1
145 Объявляет — unsigned WordPos = Curr / BITWORD_SIZE;
146 Объявляет — unsigned BitPos = Curr % BITWORD_SIZE;
147 Объявляет — BitWord Copy = Bits[WordPos];
148 Вызывает assert (WordPos <= BITWORDS_PER_ELEMENT && "Word Position outside of element")
152 Обновляет Copy операцией &= с ~0UL << BitPos
154 Если (Copy != 0)
155   Возвращает WordPos * BITWORD_SIZE + countTrailingZeros(Copy)
158 Цикл — for (unsigned i = WordPos+1; i < BITWORDS_PER_ELEMENT; ++i)
159   Если (Bits[i] != 0)
160     Возвращает i * BITWORD_SIZE + countTrailingZeros(Bits[i])
161 Возвращает -1
```

<a id="sym-1914646"></a>

## llvm::SparseBitVectorElement::unionWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 165 · function

```
bool llvm::SparseBitVectorElement::unionWith(const SparseBitVectorElement & RHS)
```

AST · строки 165–175

```
166 Объявляет — bool changed = false;
167 Цикл — for (unsigned i = 0; i < BITWORDS_PER_ELEMENT; ++i)
168   Объявляет — BitWord old = changed ? 0 : Bits[i];
170   Обновляет Bits[i] операцией |= с RHS.Bits[i]
171   Если (!changed && old != Bits[i])
172     Записывает в changed значение true
174 Возвращает changed
```

<a id="sym-1914647"></a>

## llvm::SparseBitVectorElement::intersects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 178 · function

```
bool llvm::SparseBitVectorElement::intersects(const SparseBitVectorElement & RHS) const
```

AST · строки 178–184

```
179 Цикл — for (unsigned i = 0; i < BITWORDS_PER_ELEMENT; ++i)
180   Если (RHS.Bits[i] & Bits[i])
181     Возвращает true
183 Возвращает false
```

<a id="sym-1914648"></a>

## llvm::SparseBitVectorElement::intersectWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 188 · function

```
bool llvm::SparseBitVectorElement::intersectWith(const SparseBitVectorElement & RHS,bool & BecameZero)
```

AST · строки 188–206

```
190 Объявляет — bool changed = false;
191 Объявляет — bool allzero = true;
193 Записывает в BecameZero значение false
194 Цикл — for (unsigned i = 0; i < BITWORDS_PER_ELEMENT; ++i)
195   Объявляет — BitWord old = changed ? 0 : Bits[i];
197   Обновляет Bits[i] операцией &= с RHS.Bits[i]
198   Если (Bits[i] != 0)
199     Записывает в allzero значение false
201   Если (!changed && old != Bits[i])
202     Записывает в changed значение true
204 Записывает в BecameZero значение allzero
205 Возвращает changed
```

<a id="sym-1914649"></a>

## llvm::SparseBitVectorElement::intersectWithComplement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 210 · function

```
bool llvm::SparseBitVectorElement::intersectWithComplement(const SparseBitVectorElement & RHS,bool & BecameZero)
```

AST · строки 210–228

```
212 Объявляет — bool changed = false;
213 Объявляет — bool allzero = true;
215 Записывает в BecameZero значение false
216 Цикл — for (unsigned i = 0; i < BITWORDS_PER_ELEMENT; ++i)
217   Объявляет — BitWord old = changed ? 0 : Bits[i];
219   Обновляет Bits[i] операцией &= с ~RHS.Bits[i]
220   Если (Bits[i] != 0)
221     Записывает в allzero значение false
223   Если (!changed && old != Bits[i])
224     Записывает в changed значение true
226 Записывает в BecameZero значение allzero
227 Возвращает changed
```

<a id="sym-1914650"></a>

## llvm::SparseBitVectorElement::intersectWithComplement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 231 · function

```
void llvm::SparseBitVectorElement::intersectWithComplement(const SparseBitVectorElement & RHS1,const SparseBitVectorElement & RHS2,bool & BecameZero)
```

AST · строки 231–243

```
234 Объявляет — bool allzero = true;
236 Записывает в BecameZero значение false
237 Цикл — for (unsigned i = 0; i < BITWORDS_PER_ELEMENT; ++i)
238   Записывает в Bits[i] значение RHS1.Bits[i] & ~RHS2.Bits[i]
239   Если (Bits[i] != 0)
240     Записывает в allzero значение false
242 Записывает в BecameZero значение allzero
```

<a id="sym-1914651"></a>

## llvm::ilist_traits::createSentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 251 · function

```
Element * llvm::ilist_traits::createSentinel() const
```

AST · строки 251–251

```
251 Возвращает static_cast<Element *>(&Sentinel)
```

<a id="sym-1914652"></a>

## llvm::ilist_traits::destroySentinel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 252 · function

```
void llvm::ilist_traits::destroySentinel(Element *)
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-1914653"></a>

## llvm::ilist_traits::provideInitialHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 254 · function

```
Element * llvm::ilist_traits::provideInitialHead() const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает createSentinel()
```

<a id="sym-1914654"></a>

## llvm::ilist_traits::ensureHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 255 · function

```
Element * llvm::ilist_traits::ensureHead(Element *) const
```

Возвращает результат createSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–255

```
255 Возвращает createSentinel()
```

<a id="sym-1914655"></a>

## llvm::ilist_traits::noteHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 256 · function

```
void llvm::ilist_traits::noteHead(Element *,Element *)
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1914656"></a>

## llvm::SparseBitVector::FindLowerBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 277 · function

```
ElementListIter llvm::SparseBitVector::FindLowerBound(unsigned ElementIndex)
```

AST · строки 277–304

```
279 Если (Elements.empty())
280   Записывает в CurrElementIter значение Elements.begin()
281   Возвращает Elements.begin()
285 Если (CurrElementIter == Elements.end())
286   Операция — --CurrElementIter
290 Объявляет — ElementListIter ElementIter = CurrElementIter;
291 Если (CurrElementIter->index() == ElementIndex)
292   Возвращает ElementIter
293 Иначе
293   Если (CurrElementIter->index() > ElementIndex)
294     Цикл с условием — while (ElementIter != Elements.begin() && ElementIter->index() > ElementIndex)
296       Операция — --ElementIter
297   Иначе
298     Цикл с условием — while (ElementIter != Elements.end() && ElementIter->index() < ElementIndex)
300       Операция — ++ElementIter
302 Записывает в CurrElementIter значение ElementIter
303 Возвращает ElementIter
```

<a id="sym-1914657"></a>

## llvm::SparseBitVector::SparseBitVectorIterator::AdvanceToFirstNonZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 327 · function

```
void llvm::SparseBitVector::SparseBitVectorIterator::AdvanceToFirstNonZero()
```

AST · строки 327–341

```
328 Если (AtEnd)
329   Завершает вызов без значения
330 Если (BitVector->Elements.empty())
331   Записывает в AtEnd значение true
332   Завершает вызов без значения
334 Записывает в Iter значение BitVector->Elements.begin()
335 Записывает в BitNumber значение Iter->index() * ElementSize
336 Объявляет — unsigned BitPos = Iter->find_first();
337 Обновляет BitNumber операцией += с BitPos
338 Записывает в WordNumber значение (BitNumber % ElementSize) / BITWORD_SIZE
339 Записывает в Bits значение Iter->word(WordNumber)
340 Обновляет Bits операцией >>= с BitPos % BITWORD_SIZE
```

<a id="sym-1914658"></a>

## llvm::SparseBitVector::SparseBitVectorIterator::AdvanceToNextNonZero

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 344 · function

```
void llvm::SparseBitVector::SparseBitVectorIterator::AdvanceToNextNonZero()
```

AST · строки 344–381

```
345 Если (AtEnd)
346   Завершает вызов без значения
348 Цикл с условием — while (Bits && !(Bits & 1))
349   Обновляет Bits операцией >>= с 1
350   Обновляет BitNumber операцией += с 1
354 Если (!Bits)
355   Объявляет — int NextSetBitNumber = Iter->find_next(BitNumber % ElementSize) ;
357   Если (NextSetBitNumber == -1 || (BitNumber % ElementSize == 0))
358     Операция — ++Iter
359     Записывает в WordNumber значение 0
362     Если (Iter == BitVector->Elements.end())
363       Записывает в AtEnd значение true
364       Завершает вызов без значения
367     Записывает в BitNumber значение Iter->index() * ElementSize
368     Записывает в NextSetBitNumber значение Iter->find_first()
369     Обновляет BitNumber операцией += с NextSetBitNumber
370     Записывает в WordNumber значение (BitNumber % ElementSize) / BITWORD_SIZE
371     Записывает в Bits значение Iter->word(WordNumber)
372     Обновляет Bits операцией >>= с NextSetBitNumber % BITWORD_SIZE
373   Иначе
374     Записывает в WordNumber значение (NextSetBitNumber % ElementSize) / BITWORD_SIZE
375     Записывает в Bits значение Iter->word(WordNumber)
376     Обновляет Bits операцией >>= с NextSetBitNumber % BITWORD_SIZE
377     Записывает в BitNumber значение Iter->index() * ElementSize
378     Обновляет BitNumber операцией += с NextSetBitNumber
```

<a id="sym-1914659"></a>

## llvm::SparseBitVector::SparseBitVectorIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 384 · function

```
SparseBitVectorIterator & llvm::SparseBitVector::SparseBitVectorIterator::operator ++()
```

Границы Ctags · строки 384–389

```
385 Операция — ++BitNumber
386 Обновляет Bits операцией >>= с 1
387 Вызывает AdvanceToNextNonZero()
388 Возвращает *this
```

<a id="sym-1914660"></a>

## llvm::SparseBitVector::SparseBitVectorIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 392 · function

```
SparseBitVectorIterator llvm::SparseBitVector::SparseBitVectorIterator::operator ++(int)
```

AST · строки 392–396

```
393 Объявляет — SparseBitVectorIterator tmp = *this;
394 Операция — ++*this
395 Возвращает tmp
```

<a id="sym-1914661"></a>

## llvm::SparseBitVector::SparseBitVectorIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 399 · function

```
unsigned llvm::SparseBitVector::SparseBitVectorIterator::operator *() const
```

AST · строки 399–401

```
400 Возвращает BitNumber
```

<a id="sym-1914662"></a>

## llvm::SparseBitVector::SparseBitVectorIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 403 · function

```
bool llvm::SparseBitVector::SparseBitVectorIterator::operator ==(const SparseBitVectorIterator & RHS) const
```

AST · строки 403–410

```
405 Если (AtEnd && RHS.AtEnd)
406   Возвращает true
409 Возвращает AtEnd == RHS.AtEnd && RHS.BitNumber == BitNumber
```

<a id="sym-1914663"></a>

## llvm::SparseBitVector::SparseBitVectorIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 411 · function

```
bool llvm::SparseBitVector::SparseBitVectorIterator::operator !=(const SparseBitVectorIterator & RHS) const
```

AST · строки 411–413

```
412 Возвращает !(*this == RHS)
```

<a id="sym-1914664"></a>

## llvm::SparseBitVector::SparseBitVectorIterator::SparseBitVectorIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 414 · function

```
llvm::SparseBitVector::SparseBitVectorIterator::SparseBitVectorIterator()
```

AST · строки 414–415

```
414 Инициализирует — : BitVector(NULL)
414 Пустое тело функции.
```

<a id="sym-1914665"></a>

## llvm::SparseBitVector::SparseBitVectorIterator::SparseBitVectorIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 418 · function

```
llvm::SparseBitVector::SparseBitVectorIterator::SparseBitVectorIterator(const SparseBitVector<ElementSize> * RHS,bool end=false)
```

AST · строки 418–426

```
419 Инициализирует — :BitVector(RHS)
420 Записывает в Iter значение BitVector->Elements.begin()
421 Записывает в BitNumber значение 0
422 Записывает в Bits значение 0
423 Записывает в WordNumber значение ~0
424 Записывает в AtEnd значение end
425 Вызывает AdvanceToFirstNonZero()
```

<a id="sym-1914666"></a>

## llvm::SparseBitVector::SparseBitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 431 · function

```
llvm::SparseBitVector::SparseBitVector()
```

AST · строки 431–433

```
432 Записывает в CurrElementIter значение Elements.begin ()
```

<a id="sym-1914667"></a>

## llvm::SparseBitVector::~SparseBitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 435 · function

```
llvm::SparseBitVector::~SparseBitVector()
```

AST · строки 435–436

```
435 Пустое тело функции.
```

<a id="sym-1914668"></a>

## llvm::SparseBitVector::SparseBitVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 439 · function

```
llvm::SparseBitVector::SparseBitVector(const SparseBitVector & RHS)
```

AST · строки 439–447

```
440 Объявляет — ElementListConstIter ElementIter = RHS.Elements.begin();
441 Цикл с условием — while (ElementIter != RHS.Elements.end())
442   Вызывает Elements.push_back(SparseBitVectorElement<ElementSize>(*ElementIter))
443   Операция — ++ElementIter
446 Записывает в CurrElementIter значение Elements.begin ()
```

<a id="sym-1914669"></a>

## llvm::SparseBitVector::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 450 · function

```
void llvm::SparseBitVector::clear()
```

Передаёт управление Elements.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 450–452

```
451 Вызывает Elements.clear()
```

<a id="sym-1914670"></a>

## llvm::SparseBitVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 455 · function

```
SparseBitVector & llvm::SparseBitVector::operator =(const SparseBitVector & RHS)
```

Границы Ctags · строки 455–467

```
456 Вызывает Elements.clear()
458 Объявляет — ElementListConstIter ElementIter = RHS.Elements.begin();
459 Цикл с условием — while (ElementIter != RHS.Elements.end())
460   Вызывает Elements.push_back(SparseBitVectorElement<ElementSize>(*ElementIter))
461   Операция — ++ElementIter
464 Записывает в CurrElementIter значение Elements.begin ()
466 Возвращает *this
```

<a id="sym-1914671"></a>

## llvm::SparseBitVector::test

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 470 · function

```
bool llvm::SparseBitVector::test(unsigned Idx)
```

AST · строки 470–483

```
471 Если (Elements.empty())
472   Возвращает false
474 Объявляет — unsigned ElementIndex = Idx / ElementSize;
475 Объявляет — ElementListIter ElementIter = FindLowerBound(ElementIndex);
479 Если (ElementIter == Elements.end() || ElementIter->index() != ElementIndex)
481   Возвращает false
482 Возвращает ElementIter->test(Idx % ElementSize)
```

<a id="sym-1914672"></a>

## llvm::SparseBitVector::reset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 485 · function

```
void llvm::SparseBitVector::reset(unsigned Idx)
```

AST · строки 485–504

```
486 Если (Elements.empty())
487   Завершает вызов без значения
489 Объявляет — unsigned ElementIndex = Idx / ElementSize;
490 Объявляет — ElementListIter ElementIter = FindLowerBound(ElementIndex);
494 Если (ElementIter == Elements.end() || ElementIter->index() != ElementIndex)
496   Завершает вызов без значения
497 Вызывает ElementIter->reset(Idx % ElementSize)
500 Если (ElementIter->empty())
501   Операция — ++CurrElementIter
502   Вызывает Elements.erase(ElementIter)
```

<a id="sym-1914673"></a>

## llvm::SparseBitVector::set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 506 · function

```
void llvm::SparseBitVector::set(unsigned Idx)
```

AST · строки 506–533

```
507 Объявляет — unsigned ElementIndex = Idx / ElementSize;
508 Объявляет — SparseBitVectorElement<ElementSize> *Element;
509 Объявляет — ElementListIter ElementIter;
510 Если (Elements.empty())
511   Записывает в Element значение new SparseBitVectorElement<ElementSize>(ElementIndex)
512   Записывает в ElementIter значение Elements.insert(Elements.end(), Element)
514 Иначе
515   Записывает в ElementIter значение FindLowerBound(ElementIndex)
517   Если (ElementIter == Elements.end() || ElementIter->index() != ElementIndex)
519     Записывает в Element значение new SparseBitVectorElement<ElementSize>(ElementIndex)
523     Если (ElementIter != Elements.end() && ElementIter->index() < ElementIndex)
525       Записывает в ElementIter значение Elements.insert(++ElementIter, Element)
526     Иначе
527       Записывает в ElementIter значение Elements.insert(ElementIter, Element)
530 Записывает в CurrElementIter значение ElementIter
532 Вызывает ElementIter->set(Idx % ElementSize)
```

<a id="sym-1914674"></a>

## llvm::SparseBitVector::test_and_set

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 535 · function

```
bool llvm::SparseBitVector::test_and_set(unsigned Idx)
```

AST · строки 535–542

```
536 Объявляет — bool old = test(Idx);
537 Если (!old)
538   Вызывает set(Idx)
539   Возвращает true
541 Возвращает false
```

<a id="sym-1914675"></a>

## llvm::SparseBitVector::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 544 · function

```
bool llvm::SparseBitVector::operator !=(const SparseBitVector & RHS) const
```

AST · строки 544–546

```
545 Возвращает !(*this == RHS)
```

<a id="sym-1914676"></a>

## llvm::SparseBitVector::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 548 · function

```
bool llvm::SparseBitVector::operator ==(const SparseBitVector & RHS) const
```

AST · строки 548–558

```
549 Объявляет — ElementListConstIter Iter1 = Elements.begin();
550 Объявляет — ElementListConstIter Iter2 = RHS.Elements.begin();
552 Цикл — for (; Iter1 != Elements.end() && Iter2 != RHS.Elements.end(); ++Iter1, ++Iter2)
554   Если (*Iter1 != *Iter2)
555     Возвращает false
557 Возвращает Iter1 == Elements.end() && Iter2 == RHS.Elements.end()
```

<a id="sym-1914677"></a>

## llvm::SparseBitVector::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 561 · function

```
bool llvm::SparseBitVector::operator |=(const SparseBitVector & RHS)
```

AST · строки 561–586

```
562 Объявляет — bool changed = false;
563 Объявляет — ElementListIter Iter1 = Elements.begin();
564 Объявляет — ElementListConstIter Iter2 = RHS.Elements.begin();
567 Если (RHS.Elements.empty())
568   Возвращает false
570 Цикл с условием — while (Iter2 != RHS.Elements.end())
571   Если (Iter1 == Elements.end() || Iter1->index() > Iter2->index())
572     Вызывает Elements.insert(Iter1, new SparseBitVectorElement<ElementSize>(*Iter2))
574     Операция — ++Iter2
575     Записывает в changed значение true
576   Иначе
576     Если (Iter1->index() == Iter2->index())
577       Обновляет changed операцией |= с Iter1->unionWith(*Iter2)
578       Операция — ++Iter1
579       Операция — ++Iter2
580     Иначе
581       Операция — ++Iter1
584 Записывает в CurrElementIter значение Elements.begin()
585 Возвращает changed
```

<a id="sym-1914678"></a>

## llvm::SparseBitVector::operator &=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 589 · function

```
bool llvm::SparseBitVector::operator &=(const SparseBitVector & RHS)
```

AST · строки 589–627

```
590 Объявляет — bool changed = false;
591 Объявляет — ElementListIter Iter1 = Elements.begin();
592 Объявляет — ElementListConstIter Iter2 = RHS.Elements.begin();
595 Если (Elements.empty() && RHS.Elements.empty())
596   Возвращает false
599 Цикл с условием — while (Iter2 != RHS.Elements.end())
600   Если (Iter1 == Elements.end())
601     Записывает в CurrElementIter значение Elements.begin()
602     Возвращает changed
605   Если (Iter1->index() > Iter2->index())
606     Операция — ++Iter2
607   Иначе
607     Если (Iter1->index() == Iter2->index())
608       Объявляет — bool BecameZero;
609       Обновляет changed операцией |= с Iter1->intersectWith(*Iter2, BecameZero)
610       Если (BecameZero)
611         Объявляет — ElementListIter IterTmp = Iter1;
612         Операция — ++Iter1
613         Вызывает Elements.erase(IterTmp)
614       Иначе
615         Операция — ++Iter1
617       Операция — ++Iter2
618     Иначе
619       Объявляет — ElementListIter IterTmp = Iter1;
620       Операция — ++Iter1
621       Вызывает Elements.erase(IterTmp)
624 Вызывает Elements.erase(Iter1, Elements.end())
625 Записывает в CurrElementIter значение Elements.begin()
626 Возвращает changed
```

<a id="sym-1914679"></a>

## llvm::SparseBitVector::intersectWithComplement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 631 · function

```
bool llvm::SparseBitVector::intersectWithComplement(const SparseBitVector & RHS)
```

AST · строки 631–666

```
632 Объявляет — bool changed = false;
633 Объявляет — ElementListIter Iter1 = Elements.begin();
634 Объявляет — ElementListConstIter Iter2 = RHS.Elements.begin();
637 Если (Elements.empty() || RHS.Elements.empty())
638   Возвращает false
641 Цикл с условием — while (Iter2 != RHS.Elements.end())
642   Если (Iter1 == Elements.end())
643     Записывает в CurrElementIter значение Elements.begin()
644     Возвращает changed
647   Если (Iter1->index() > Iter2->index())
648     Операция — ++Iter2
649   Иначе
649     Если (Iter1->index() == Iter2->index())
650       Объявляет — bool BecameZero;
651       Обновляет changed операцией |= с Iter1->intersectWithComplement(*Iter2, BecameZero)
652       Если (BecameZero)
653         Объявляет — ElementListIter IterTmp = Iter1;
654         Операция — ++Iter1
655         Вызывает Elements.erase(IterTmp)
656       Иначе
657         Операция — ++Iter1
659       Операция — ++Iter2
660     Иначе
661       Операция — ++Iter1
664 Записывает в CurrElementIter значение Elements.begin()
665 Возвращает changed
```

<a id="sym-1914680"></a>

## llvm::SparseBitVector::intersectWithComplement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 668 · function

```
bool llvm::SparseBitVector::intersectWithComplement(const SparseBitVector<ElementSize> * RHS) const
```

Возвращает результат intersectWithComplement с аргументами *RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–670

```
669 Возвращает intersectWithComplement(*RHS)
```

<a id="sym-1914681"></a>

## llvm::SparseBitVector::intersectWithComplement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 675 · function

```
void llvm::SparseBitVector::intersectWithComplement(const SparseBitVector<ElementSize> & RHS1,const SparseBitVector<ElementSize> & RHS2)
```

AST · строки 675–724

```
678 Вызывает Elements.clear()
679 Записывает в CurrElementIter значение Elements.begin()
680 Объявляет — ElementListConstIter Iter1 = RHS1.Elements.begin();
681 Объявляет — ElementListConstIter Iter2 = RHS2.Elements.begin();
685 Если (RHS1.Elements.empty())
686   Завершает вызов без значения
689 Цикл с условием — while (Iter2 != RHS2.Elements.end())
690   Если (Iter1 == RHS1.Elements.end())
691     Завершает вызов без значения
693   Если (Iter1->index() > Iter2->index())
694     Операция — ++Iter2
695   Иначе
695     Если (Iter1->index() == Iter2->index())
696       Объявляет — bool BecameZero = false;
697       Объявляет — SparseBitVectorElement<ElementSize> *NewElement = new SparseBitVectorElement<ElementSize>(Iter1->index());
699       Вызывает NewElement->intersectWithComplement(*Iter1, *Iter2, BecameZero)
700       Если (!BecameZero)
701         Вызывает Elements.push_back(NewElement)
703       Иначе
704         Операция — delete NewElement
705       Операция — ++Iter1
706       Операция — ++Iter2
707     Иначе
708       Объявляет — SparseBitVectorElement<ElementSize> *NewElement = new SparseBitVectorElement<ElementSize>(*Iter1);
710       Вызывает Elements.push_back(NewElement)
711       Операция — ++Iter1
716 Цикл с условием — while (Iter1 != RHS1.Elements.end())
717   Объявляет — SparseBitVectorElement<ElementSize> *NewElement = new SparseBitVectorElement<ElementSize>(*Iter1);
719   Вызывает Elements.push_back(NewElement)
720   Операция — ++Iter1
723 Завершает вызов без значения
```

<a id="sym-1914682"></a>

## llvm::SparseBitVector::intersectWithComplement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 726 · function

```
void llvm::SparseBitVector::intersectWithComplement(const SparseBitVector<ElementSize> * RHS1,const SparseBitVector<ElementSize> * RHS2)
```

Передаёт управление intersectWithComplement с аргументами *RHS1, *RHS2. Сам вызов записан как отдельная инструкция.

AST · строки 726–729

```
728 Вызывает intersectWithComplement(*RHS1, *RHS2)
```

<a id="sym-1914683"></a>

## llvm::SparseBitVector::intersects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 731 · function

```
bool llvm::SparseBitVector::intersects(const SparseBitVector<ElementSize> * RHS) const
```

Возвращает результат intersects с аргументами *RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–733

```
732 Возвращает intersects(*RHS)
```

<a id="sym-1914684"></a>

## llvm::SparseBitVector::intersects

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 736 · function

```
bool llvm::SparseBitVector::intersects(const SparseBitVector<ElementSize> & RHS) const
```

AST · строки 736–761

```
737 Объявляет — ElementListConstIter Iter1 = Elements.begin();
738 Объявляет — ElementListConstIter Iter2 = RHS.Elements.begin();
741 Если (Elements.empty() && RHS.Elements.empty())
742   Возвращает false
745 Цикл с условием — while (Iter2 != RHS.Elements.end())
746   Если (Iter1 == Elements.end())
747     Возвращает false
749   Если (Iter1->index() > Iter2->index())
750     Операция — ++Iter2
751   Иначе
751     Если (Iter1->index() == Iter2->index())
752       Если (Iter1->intersects(*Iter2))
753         Возвращает true
754       Операция — ++Iter1
755       Операция — ++Iter2
756     Иначе
757       Операция — ++Iter1
760 Возвращает false
```

<a id="sym-1914685"></a>

## llvm::SparseBitVector::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 765 · function

```
bool llvm::SparseBitVector::contains(const SparseBitVector<ElementSize> & RHS) const
```

AST · строки 765–769

```
766 Объявляет — SparseBitVector<ElementSize> Result(*this);
767 Обновляет Result операцией &= с RHS
768 Возвращает (Result == RHS)
```

<a id="sym-1914686"></a>

## llvm::SparseBitVector::find_first

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 772 · function

```
int llvm::SparseBitVector::find_first() const
```

AST · строки 772–777

```
773 Если (Elements.empty())
774   Возвращает -1
775 Объявляет — const SparseBitVectorElement<ElementSize> &First = *(Elements.begin());
776 Возвращает (First.index() * ElementSize) + First.find_first()
```

<a id="sym-1914687"></a>

## llvm::SparseBitVector::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 780 · function

```
bool llvm::SparseBitVector::empty() const
```

Возвращает результат Elements.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–782

```
781 Возвращает Elements.empty()
```

<a id="sym-1914688"></a>

## llvm::SparseBitVector::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 784 · function

```
unsigned llvm::SparseBitVector::count() const
```

AST · строки 784–792

```
785 Объявляет — unsigned BitCount = 0;
786 Цикл — for (ElementListConstIter Iter = Elements.begin(); Iter != Elements.end(); ++Iter)
789   Обновляет BitCount операцией += с Iter->count()
791 Возвращает BitCount
```

<a id="sym-1914689"></a>

## llvm::SparseBitVector::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 793 · function

```
iterator llvm::SparseBitVector::begin() const
```

Возвращает результат iterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–795

```
794 Возвращает iterator(this)
```

<a id="sym-1914690"></a>

## llvm::SparseBitVector::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 797 · function

```
iterator llvm::SparseBitVector::end() const
```

Возвращает результат iterator с аргументами this, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–799

```
798 Возвращает iterator(this, true)
```

<a id="sym-1914691"></a>

## llvm::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 806 · function

```
bool llvm::operator |=(SparseBitVector<ElementSize> & LHS,const SparseBitVector<ElementSize> * RHS)
```

AST · строки 806–809

```
808 Возвращает LHS |= *RHS
```

<a id="sym-1914692"></a>

## llvm::operator |=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 812 · function

```
bool llvm::operator |=(SparseBitVector<ElementSize> * LHS,const SparseBitVector<ElementSize> & RHS)
```

AST с фрагментами · строки 812–815

```
814 Возвращает LHS->operator|=(RHS)
```

<a id="sym-1914693"></a>

## llvm::operator &=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 818 · function

```
bool llvm::operator &=(SparseBitVector<ElementSize> * LHS,const SparseBitVector<ElementSize> & RHS)
```

AST с фрагментами · строки 818–821

```
820 Возвращает LHS->operator&=(RHS)
```

<a id="sym-1914694"></a>

## llvm::operator &=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 824 · function

```
bool llvm::operator &=(SparseBitVector<ElementSize> & LHS,const SparseBitVector<ElementSize> * RHS)
```

AST · строки 824–827

```
826 Возвращает LHS &= *RHS
```

<a id="sym-1914695"></a>

## llvm::operator |

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 833 · function

```
SparseBitVector<ElementSize> llvm::operator |(const SparseBitVector<ElementSize> & LHS,const SparseBitVector<ElementSize> & RHS)
```

AST · строки 833–838

```
835 Объявляет — SparseBitVector<ElementSize> Result(LHS);
836 Обновляет Result операцией |= с RHS
837 Возвращает Result
```

<a id="sym-1914696"></a>

## llvm::operator &

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 842 · function

```
SparseBitVector<ElementSize> llvm::operator &(const SparseBitVector<ElementSize> & LHS,const SparseBitVector<ElementSize> & RHS)
```

AST · строки 842–847

```
844 Объявляет — SparseBitVector<ElementSize> Result(LHS);
845 Обновляет Result операцией &= с RHS
846 Возвращает Result
```

<a id="sym-1914697"></a>

## llvm::operator -

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 851 · function

```
SparseBitVector<ElementSize> llvm::operator -(const SparseBitVector<ElementSize> & LHS,const SparseBitVector<ElementSize> & RHS)
```

AST · строки 851–856

```
853 Объявляет — SparseBitVector<ElementSize> Result;
854 Вызывает Result.intersectWithComplement(LHS, RHS)
855 Возвращает Result
```

<a id="sym-1914698"></a>

## llvm::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseBitVector.h, строка 863 · function

```
void llvm::dump(const SparseBitVector<ElementSize> & LHS,raw_ostream & out)
```

AST · строки 863–875

```
864 Операция — out << "["
866 Объявляет — typename SparseBitVector<ElementSize>::iterator bi = LHS.begin(), be = LHS.end();
868 Если (bi != be)
869   Операция — out << *bi
870   Цикл — for (++bi; bi != be; ++bi)
871     Операция — out << " " << *bi
874 Операция — out << "]\n"
```

<a id="sym-1914699"></a>

## llvm::SparseMultiSet::SMSNode::SMSNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 96 · function

```
llvm::SparseMultiSet::SMSNode::SMSNode(ValueT D,unsigned P,unsigned N)
```

AST · строки 96–96

```
96 Инициализирует — : Data(D), Prev(P), Next(N)
96 Пустое тело функции.
```

<a id="sym-1914700"></a>

## llvm::SparseMultiSet::SMSNode::isTail

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 99 · function

```
bool llvm::SparseMultiSet::SMSNode::isTail() const
```

Результат определяет оператор == для левого операнда Next и правого операнда INVALID.

AST · строки 99–101

```
100 Возвращает Next == INVALID
```

<a id="sym-1914701"></a>

## llvm::SparseMultiSet::SMSNode::isTombstone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 104 · function

```
bool llvm::SparseMultiSet::SMSNode::isTombstone() const
```

Результат определяет оператор == для левого операнда Prev и правого операнда INVALID.

AST · строки 104–106

```
105 Возвращает Prev == INVALID
```

<a id="sym-1914702"></a>

## llvm::SparseMultiSet::SMSNode::isValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 110 · function

```
bool llvm::SparseMultiSet::SMSNode::isValid() const
```

Результат определяет оператор != для левого операнда Prev и правого операнда INVALID.

AST · строки 110–110

```
110 Возвращает Prev != INVALID
```

<a id="sym-1914703"></a>

## llvm::SparseMultiSet::sparseIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 127 · function

```
unsigned llvm::SparseMultiSet::sparseIndex(const ValueT & Val) const
```

AST · строки 127–131

```
128 Вызывает assert(ValIndexOf(Val) < Universe && "Invalid key in set. Did object mutate?")
130 Возвращает ValIndexOf(Val)
```

<a id="sym-1914704"></a>

## llvm::SparseMultiSet::sparseIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 132 · function

```
unsigned llvm::SparseMultiSet::sparseIndex(const SMSNode & N) const
```

Возвращает результат sparseIndex с аргументами N.Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает sparseIndex(N.Data)
```

<a id="sym-1914705"></a>

## llvm::SparseMultiSet::SparseMultiSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 136 · prototype

```
llvm::SparseMultiSet::SparseMultiSet(const SparseMultiSet &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1914706"></a>

## llvm::SparseMultiSet::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 137 · prototype

```
SparseMultiSet & llvm::SparseMultiSet::operator =(const SparseMultiSet &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1914707"></a>

## llvm::SparseMultiSet::isHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 142 · function

```
bool llvm::SparseMultiSet::isHead(const SMSNode & D) const
```

AST · строки 142–145

```
143 Вызывает assert(D.isValid() && "Invalid node for head")
144 Возвращает Dense[D.Prev].isTail()
```

<a id="sym-1914708"></a>

## llvm::SparseMultiSet::isSingleton

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 149 · function

```
bool llvm::SparseMultiSet::isSingleton(const SMSNode & N) const
```

AST · строки 149–153

```
150 Вызывает assert(N.isValid() && "Invalid node for singleton")
152 Возвращает &Dense[N.Prev] == &N
```

<a id="sym-1914709"></a>

## llvm::SparseMultiSet::addValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 157 · function

```
unsigned llvm::SparseMultiSet::addValue(const ValueT & V,unsigned Prev,unsigned Next)
```

AST · строки 157–172

```
158 Если (NumFree == 0)
159   Вызывает Dense.push_back(SMSNode(V, Prev, Next))
160   Возвращает Dense.size() - 1
164 Объявляет — unsigned Idx = FreelistIdx;
165 Объявляет — unsigned NextFree = Dense[Idx].Next;
166 Вызывает assert(Dense[Idx].isTombstone() && "Non-tombstone free?")
168 Записывает в Dense[Idx] значение SMSNode(V, Prev, Next)
169 Записывает в FreelistIdx значение NextFree
170 Операция — --NumFree
171 Возвращает Idx
```

<a id="sym-1914710"></a>

## llvm::SparseMultiSet::makeTombstone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 175 · function

```
void llvm::SparseMultiSet::makeTombstone(unsigned Idx)
```

AST · строки 175–180

```
176 Записывает в Dense[Idx].Prev значение SMSNode::INVALID
177 Записывает в Dense[Idx].Next значение FreelistIdx
178 Записывает в FreelistIdx значение Idx
179 Операция — ++NumFree
```

<a id="sym-1914711"></a>

## llvm::SparseMultiSet::SparseMultiSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 190 · function

```
llvm::SparseMultiSet::SparseMultiSet()
```

AST · строки 190–191

```
191 Инициализирует — : Sparse(nullptr), Universe(0), FreelistIdx(SMSNode::INVALID), NumFree(0)
191 Пустое тело функции.
```

<a id="sym-1914712"></a>

## llvm::SparseMultiSet::~SparseMultiSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 193 · function

```
llvm::SparseMultiSet::~SparseMultiSet()
```

AST · строки 193–193

```
193 Операция — delete[] Sparse
```

<a id="sym-1914713"></a>

## llvm::SparseMultiSet::setUniverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 200 · function

```
void llvm::SparseMultiSet::setUniverse(unsigned U)
```

AST · строки 200–216

```
203 Вызывает assert(empty() && "Can only resize universe on an empty map")
205 Если (U >= Universe/4 && U <= Universe)
206   Завершает вызов без значения
208 Операция — delete[] Sparse
212 Записывает в Sparse значение new SparseT[U]
213 Вызывает std::memset(Sparse, 0, U * sizeof(SparseT))
215 Записывает в Universe значение U
```

<a id="sym-1914714"></a>

## llvm::SparseMultiSet::iterator_base::iterator_base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 236 · function

```
llvm::SparseMultiSet::iterator_base::iterator_base(SMSPtrTy P,unsigned I,unsigned SI)
```

AST · строки 236–237

```
237 Инициализирует — : SMS(P), Idx(I), SparseIdx(SI)
237 Пустое тело функции.
```

<a id="sym-1914715"></a>

## llvm::SparseMultiSet::iterator_base::isEnd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 240 · function

```
bool llvm::SparseMultiSet::iterator_base::isEnd() const
```

AST · строки 240–246

```
241 Если (Idx == SMSNode::INVALID)
242   Возвращает true
244 Вызывает assert(Idx < SMS->Dense.size() && "Out of range, non-INVALID Idx?")
245 Возвращает false
```

<a id="sym-1914716"></a>

## llvm::SparseMultiSet::iterator_base::isKeyed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 249 · function

```
bool llvm::SparseMultiSet::iterator_base::isKeyed() const
```

Результат определяет оператор < для левого операнда SparseIdx и правого операнда SMS->Universe.

AST · строки 249–249

```
249 Возвращает SparseIdx < SMS->Universe
```

<a id="sym-1914717"></a>

## llvm::SparseMultiSet::iterator_base::Prev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 251 · function

```
unsigned llvm::SparseMultiSet::iterator_base::Prev() const
```

AST · строки 251–251

```
251 Возвращает SMS->Dense[Idx].Prev
```

<a id="sym-1914718"></a>

## llvm::SparseMultiSet::iterator_base::Next

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 252 · function

```
unsigned llvm::SparseMultiSet::iterator_base::Next() const
```

AST · строки 252–252

```
252 Возвращает SMS->Dense[Idx].Next
```

<a id="sym-1914719"></a>

## llvm::SparseMultiSet::iterator_base::setPrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 254 · function

```
void llvm::SparseMultiSet::iterator_base::setPrev(unsigned P)
```

AST · строки 254–254

```
254 Записывает в SMS->Dense[Idx].Prev значение P
```

<a id="sym-1914720"></a>

## llvm::SparseMultiSet::iterator_base::setNext

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 255 · function

```
void llvm::SparseMultiSet::iterator_base::setNext(unsigned N)
```

AST · строки 255–255

```
255 Записывает в SMS->Dense[Idx].Next значение N
```

<a id="sym-1914721"></a>

## llvm::SparseMultiSet::iterator_base::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 258 · function

```
reference llvm::SparseMultiSet::iterator_base::operator *() const
```

AST · строки 258–263

```
259 Вызывает assert(isKeyed() && SMS->sparseIndex(SMS->Dense[Idx].Data) == SparseIdx && "Dereferencing iterator of invalid key or index")
262 Возвращает SMS->Dense[Idx].Data
```

<a id="sym-1914722"></a>

## llvm::SparseMultiSet::iterator_base::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 264 · function

```
pointer llvm::SparseMultiSet::iterator_base::operator ->() const
```

AST с фрагментами · строки 264–264

```
264 Возвращает &operator*()
```

<a id="sym-1914723"></a>

## llvm::SparseMultiSet::iterator_base::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 267 · function

```
bool llvm::SparseMultiSet::iterator_base::operator ==(const iterator_base & RHS) const
```

AST · строки 267–276

```
269 Если (SMS == RHS.SMS && Idx == RHS.Idx)
270   Вызывает assert((isEnd() || SparseIdx == RHS.SparseIdx) && "Same dense entry, but different keys?")
272   Возвращает true
275 Возвращает false
```

<a id="sym-1914724"></a>

## llvm::SparseMultiSet::iterator_base::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 278 · function

```
bool llvm::SparseMultiSet::iterator_base::operator !=(const iterator_base & RHS) const
```

AST · строки 278–280

```
279 Возвращает !operator==(RHS)
```

<a id="sym-1914725"></a>

## llvm::SparseMultiSet::iterator_base::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 283 · function

```
iterator_base & llvm::SparseMultiSet::iterator_base::operator --()
```

Границы Ctags · строки 283–295

```
284 Вызывает assert(isKeyed() && "Decrementing an invalid iterator")
285 Вызывает assert((isEnd() || !SMS->isHead(SMS->Dense[Idx])) && "Decrementing head of list")
289 Если (isEnd())
290   Записывает в Idx значение SMS->findIndex(SparseIdx).Prev()
291 Иначе
292   Записывает в Idx значение Prev()
294 Возвращает *this
```

<a id="sym-1914726"></a>

## llvm::SparseMultiSet::iterator_base::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 296 · function

```
iterator_base & llvm::SparseMultiSet::iterator_base::operator ++()
```

Границы Ctags · строки 296–300

```
297 Вызывает assert(!isEnd() && isKeyed() && "Incrementing an invalid/end iterator")
298 Записывает в Idx значение Next()
299 Возвращает *this
```

<a id="sym-1914727"></a>

## llvm::SparseMultiSet::iterator_base::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 301 · function

```
iterator_base llvm::SparseMultiSet::iterator_base::operator --(int)
```

AST · строки 301–305

```
302 Объявляет — iterator_base I(*this);
303 Операция — --*this
304 Возвращает I
```

<a id="sym-1914728"></a>

## llvm::SparseMultiSet::iterator_base::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 306 · function

```
iterator_base llvm::SparseMultiSet::iterator_base::operator ++(int)
```

AST · строки 306–310

```
307 Объявляет — iterator_base I(*this);
308 Операция — ++*this
309 Возвращает I
```

<a id="sym-1914729"></a>

## llvm::SparseMultiSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 320 · function

```
iterator llvm::SparseMultiSet::end()
```

Возвращает результат iterator с аргументами this, SMSNode::INVALID, SMSNode::INVALID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает iterator(this, SMSNode::INVALID, SMSNode::INVALID)
```

<a id="sym-1914730"></a>

## llvm::SparseMultiSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 321 · function

```
const_iterator llvm::SparseMultiSet::end() const
```

Возвращает результат const_iterator с аргументами this, SMSNode::INVALID, SMSNode::INVALID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–323

```
322 Возвращает const_iterator(this, SMSNode::INVALID, SMSNode::INVALID)
```

<a id="sym-1914731"></a>

## llvm::SparseMultiSet::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 329 · function

```
bool llvm::SparseMultiSet::empty() const
```

AST · строки 329–329

```
329 Возвращает size() == 0
```

<a id="sym-1914732"></a>

## llvm::SparseMultiSet::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 336 · function

```
size_type llvm::SparseMultiSet::size() const
```

AST · строки 336–339

```
337 Вызывает assert(NumFree <= Dense.size() && "Out-of-bounds free entries")
338 Возвращает Dense.size() - NumFree
```

<a id="sym-1914733"></a>

## llvm::SparseMultiSet::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 343 · function

```
void llvm::SparseMultiSet::clear()
```

AST · строки 343–348

```
345 Вызывает Dense.clear()
346 Записывает в NumFree значение 0
347 Записывает в FreelistIdx значение SMSNode::INVALID
```

<a id="sym-1914734"></a>

## llvm::SparseMultiSet::findIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 355 · function

```
iterator llvm::SparseMultiSet::findIndex(unsigned Idx)
```

AST · строки 355–369

```
356 Вызывает assert(Idx < Universe && "Key out of range")
357 Объявляет — const unsigned Stride = std::numeric_limits<SparseT>::max() + 1u;
358 Цикл — for (unsigned i = Sparse[Idx], e = Dense.size(); i < e; i += Stride)
359   Объявляет — const unsigned FoundIdx = sparseIndex(Dense[i]);
362   Если (Idx == FoundIdx && Dense[i].isValid() && isHead(Dense[i]))
363     Возвращает iterator(this, i, Idx)
365   Если (!Stride)
366     Выходит из ближайшего цикла или switch — break;
368 Возвращает end()
```

<a id="sym-1914735"></a>

## llvm::SparseMultiSet::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 376 · function

```
iterator llvm::SparseMultiSet::find(const KeyT & Key)
```

AST · строки 376–378

```
377 Возвращает findIndex(KeyIndexOf(Key))
```

<a id="sym-1914736"></a>

## llvm::SparseMultiSet::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 380 · function

```
const_iterator llvm::SparseMultiSet::find(const KeyT & Key) const
```

AST · строки 380–383

```
381 Объявляет — iterator I = const_cast<SparseMultiSet*>(this)->findIndex(KeyIndexOf(Key));
382 Возвращает const_iterator(I.SMS, I.Idx, KeyIndexOf(Key))
```

<a id="sym-1914737"></a>

## llvm::SparseMultiSet::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 387 · function

```
size_type llvm::SparseMultiSet::count(const KeyT & Key) const
```

AST · строки 387–393

```
388 Объявляет — unsigned Ret = 0;
389 Цикл — for (const_iterator It = find(Key); It != end(); ++It)
390   Операция — ++Ret
392 Возвращает Ret
```

<a id="sym-1914738"></a>

## llvm::SparseMultiSet::contains

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 396 · function

```
bool llvm::SparseMultiSet::contains(const KeyT & Key) const
```

AST · строки 396–398

```
397 Возвращает find(Key) != end()
```

<a id="sym-1914739"></a>

## llvm::SparseMultiSet::getHead

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 401 · function

```
iterator llvm::SparseMultiSet::getHead(const KeyT & Key)
```

Возвращает результат find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–401

```
401 Возвращает find(Key)
```

<a id="sym-1914740"></a>

## llvm::SparseMultiSet::getTail

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 402 · function

```
iterator llvm::SparseMultiSet::getTail(const KeyT & Key)
```

AST · строки 402–407

```
403 Объявляет — iterator I = find(Key);
404 Если (I != end())
405   Записывает в I значение iterator(this, I.Prev(), KeyIndexOf(Key))
406 Возвращает I
```

<a id="sym-1914741"></a>

## llvm::SparseMultiSet::equal_range

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 412 · function

```
RangePair llvm::SparseMultiSet::equal_range(const KeyT & K)
```

AST · строки 412–416

```
413 Объявляет — iterator B = find(K);
414 Объявляет — iterator E = iterator(this, SMSNode::INVALID, B.SparseIdx);
415 Возвращает std::make_pair(B, E)
```

<a id="sym-1914742"></a>

## llvm::SparseMultiSet::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 420 · function

```
iterator llvm::SparseMultiSet::insert(const ValueT & Val)
```

AST · строки 420–441

```
421 Объявляет — unsigned Idx = sparseIndex(Val);
422 Объявляет — iterator I = findIndex(Idx);
424 Объявляет — unsigned NodeIdx = addValue(Val, SMSNode::INVALID, SMSNode::INVALID);
426 Если (I == end())
428   Записывает в Sparse[Idx] значение NodeIdx
429   Записывает в Dense[NodeIdx].Prev значение NodeIdx
430   Возвращает iterator(this, NodeIdx, Idx)
434 Объявляет — unsigned HeadIdx = I.Idx;
435 Объявляет — unsigned TailIdx = I.Prev();
436 Записывает в Dense[TailIdx].Next значение NodeIdx
437 Записывает в Dense[HeadIdx].Prev значение NodeIdx
438 Записывает в Dense[NodeIdx].Prev значение TailIdx
440 Возвращает iterator(this, NodeIdx, Idx)
```

<a id="sym-1914743"></a>

## llvm::SparseMultiSet::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 467 · function

```
iterator llvm::SparseMultiSet::erase(iterator I)
```

AST · строки 467–479

```
468 Вызывает assert(I.isKeyed() && !I.isEnd() && !Dense[I.Idx].isTombstone() && "erasing invalid/end/tombstone iterator")
473 Объявляет — iterator NextI = unlink(Dense[I.Idx]);
476 Вызывает makeTombstone(I.Idx)
478 Возвращает NextI
```

<a id="sym-1914744"></a>

## llvm::SparseMultiSet::eraseAll

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 483 · function

```
void llvm::SparseMultiSet::eraseAll(const KeyT & K)
```

AST · строки 483–486

```
484 Цикл — for (iterator I = find(K); I != end(); /* empty */)
485   Записывает в I значение erase(I)
```

<a id="sym-1914745"></a>

## llvm::SparseMultiSet::unlink

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseMultiSet.h, строка 490 · function

```
iterator llvm::SparseMultiSet::unlink(const SMSNode & N)
```

AST · строки 490–518

```
491 Если (isSingleton(N))
493   Вызывает assert(N.Next == SMSNode::INVALID && "Singleton has next?")
494   Возвращает iterator(this, SMSNode::INVALID, ValIndexOf(N.Data))
497 Если (isHead(N))
499   Записывает в Sparse[sparseIndex(N)] значение N.Next
500   Записывает в Dense[N.Next].Prev значение N.Prev
501   Возвращает iterator(this, N.Next, ValIndexOf(N.Data))
504 Если (N.isTail())
506   Вызывает findIndex(sparseIndex(N)).setPrev(N.Prev)
507   Записывает в Dense[N.Prev].Next значение N.Next
510   Объявляет — iterator I(this, N.Prev, ValIndexOf(N.Data));
511   Возвращает ++I
515 Записывает в Dense[N.Next].Prev значение N.Prev
516 Записывает в Dense[N.Prev].Next значение N.Next
517 Возвращает iterator(this, N.Next, ValIndexOf(N.Data))
```

<a id="sym-1914746"></a>

## llvm::SparseSetValTraits::getValIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 54 · function

```
unsigned llvm::SparseSetValTraits::getValIndex(const ValueT & Val)
```

Возвращает результат Val.getSparseSetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–56

```
55 Возвращает Val.getSparseSetIndex()
```

<a id="sym-1914747"></a>

## llvm::SparseSetValFunctor::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 65 · function

```
unsigned llvm::SparseSetValFunctor::operator ()(const ValueT & Val) const
```

AST · строки 65–67

```
66 Возвращает SparseSetValTraits<ValueT>::getValIndex(Val)
```

<a id="sym-1914748"></a>

## llvm::SparseSetValFunctor::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 74 · function

```
unsigned llvm::SparseSetValFunctor::operator ()(const KeyT & Key) const
```

AST · строки 74–76

```
75 Возвращает KeyFunctorT()(Key)
```

<a id="sym-1914749"></a>

## llvm::SparseSet::SparseSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 136 · prototype

```
llvm::SparseSet::SparseSet(const SparseSet &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1914750"></a>

## llvm::SparseSet::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 137 · prototype

```
SparseSet & llvm::SparseSet::operator =(const SparseSet &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1914751"></a>

## llvm::SparseSet::SparseSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 146 · function

```
llvm::SparseSet::SparseSet()
```

AST · строки 146–146

```
146 Инициализирует — : Sparse(nullptr), Universe(0)
146 Пустое тело функции.
```

<a id="sym-1914752"></a>

## llvm::SparseSet::~SparseSet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 147 · function

```
llvm::SparseSet::~SparseSet()
```

AST · строки 147–147

```
147 Операция — delete[] Sparse
```

<a id="sym-1914753"></a>

## llvm::SparseSet::setUniverse

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 155 · function

```
void llvm::SparseSet::setUniverse(unsigned U)
```

AST · строки 155–171

```
158 Вызывает assert(empty() && "Can only resize universe on an empty map")
160 Если (U >= Universe/4 && U <= Universe)
161   Завершает вызов без значения
163 Операция — delete[] Sparse
167 Записывает в Sparse значение new SparseT[U]
168 Вызывает std::memset(Sparse, 0, U * sizeof(SparseT))
170 Записывает в Universe значение U
```

<a id="sym-1914754"></a>

## llvm::SparseSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 177 · function

```
const_iterator llvm::SparseSet::begin() const
```

Возвращает результат Dense.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает Dense.begin()
```

<a id="sym-1914755"></a>

## llvm::SparseSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 178 · function

```
const_iterator llvm::SparseSet::end() const
```

Возвращает результат Dense.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает Dense.end()
```

<a id="sym-1914756"></a>

## llvm::SparseSet::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 179 · function

```
iterator llvm::SparseSet::begin()
```

Возвращает результат Dense.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает Dense.begin()
```

<a id="sym-1914757"></a>

## llvm::SparseSet::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 180 · function

```
iterator llvm::SparseSet::end()
```

Возвращает результат Dense.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает Dense.end()
```

<a id="sym-1914758"></a>

## llvm::SparseSet::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 186 · function

```
bool llvm::SparseSet::empty() const
```

Возвращает результат Dense.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает Dense.empty()
```

<a id="sym-1914759"></a>

## llvm::SparseSet::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 193 · function

```
size_type llvm::SparseSet::size() const
```

Возвращает результат Dense.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает Dense.size()
```

<a id="sym-1914760"></a>

## llvm::SparseSet::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 197 · function

```
void llvm::SparseSet::clear()
```

Передаёт управление Dense.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает Dense.clear()
```

<a id="sym-1914761"></a>

## llvm::SparseSet::findIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 207 · function

```
iterator llvm::SparseSet::findIndex(unsigned Idx)
```

AST · строки 207–220

```
208 Вызывает assert(Idx < Universe && "Key out of range")
209 Объявляет — const unsigned Stride = std::numeric_limits<SparseT>::max() + 1u;
210 Цикл — for (unsigned i = Sparse[Idx], e = size(); i < e; i += Stride)
211   Объявляет — const unsigned FoundIdx = ValIndexOf(Dense[i]);
212   Вызывает assert(FoundIdx < Universe && "Invalid key in set. Did object mutate?")
213   Если (Idx == FoundIdx)
214     Возвращает begin() + i
216   Если (!Stride)
217     Выходит из ближайшего цикла или switch — break;
219 Возвращает end()
```

<a id="sym-1914762"></a>

## llvm::SparseSet::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 227 · function

```
iterator llvm::SparseSet::find(const KeyT & Key)
```

AST · строки 227–229

```
228 Возвращает findIndex(KeyIndexOf(Key))
```

<a id="sym-1914763"></a>

## llvm::SparseSet::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 231 · function

```
const_iterator llvm::SparseSet::find(const KeyT & Key) const
```

AST · строки 231–233

```
232 Возвращает const_cast<SparseSet*>(this)->findIndex(KeyIndexOf(Key))
```

<a id="sym-1914764"></a>

## llvm::SparseSet::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 238 · function

```
size_type llvm::SparseSet::count(const KeyT & Key) const
```

AST · строки 238–240

```
239 Возвращает find(Key) == end() ? 0 : 1
```

<a id="sym-1914765"></a>

## llvm::SparseSet::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 252 · function

```
std::pair<iterator,bool> llvm::SparseSet::insert(const ValueT & Val)
```

AST · строки 252–260

```
253 Объявляет — unsigned Idx = ValIndexOf(Val);
254 Объявляет — iterator I = findIndex(Idx);
255 Если (I != end())
256   Возвращает std::make_pair(I, false)
257 Записывает в Sparse[Idx] значение size()
258 Вызывает Dense.push_back(Val)
259 Возвращает std::make_pair(end() - 1, true)
```

<a id="sym-1914766"></a>

## llvm::SparseSet::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 265 · function

```
ValueT & llvm::SparseSet::operator [](const KeyT & Key)
```

Границы Ctags · строки 265–267

```
266 Возвращает *insert(ValueT(Key)).first
```

<a id="sym-1914767"></a>

## llvm::SparseSet::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 283 · function

```
iterator llvm::SparseSet::erase(iterator I)
```

AST · строки 283–295

```
284 Вызывает assert(unsigned(I - begin()) < size() && "Invalid iterator")
285 Если (I != end() - 1)
286   Записывает в *I значение Dense.back()
287   Объявляет — unsigned BackIdx = ValIndexOf(Dense.back());
288   Вызывает assert(BackIdx < Universe && "Invalid key in set. Did object mutate?")
289   Записывает в Sparse[BackIdx] значение I - begin()
293 Вызывает Dense.pop_back()
294 Возвращает I
```

<a id="sym-1914768"></a>

## llvm::SparseSet::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/SparseSet.h, строка 302 · function

```
bool llvm::SparseSet::erase(const KeyT & Key)
```

AST · строки 302–308

```
303 Объявляет — iterator I = find(Key);
304 Если (I == end())
305   Возвращает false
306 Вызывает erase(I)
307 Возвращает true
```

<a id="sym-1914769"></a>

## llvm::Statistic::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 42 · function

```
llvm::sys::cas_flag llvm::Statistic::getValue() const
```

AST · строки 42–42

```
42 Возвращает Value
```

<a id="sym-1914770"></a>

## llvm::Statistic::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 43 · function

```
const char * llvm::Statistic::getName() const
```

AST · строки 43–43

```
43 Возвращает Name
```

<a id="sym-1914771"></a>

## llvm::Statistic::getDesc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 44 · function

```
const char * llvm::Statistic::getDesc() const
```

AST · строки 44–44

```
44 Возвращает Desc
```

<a id="sym-1914772"></a>

## llvm::Statistic::construct

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 47 · function

```
void llvm::Statistic::construct(const char * name,const char * desc)
```

AST · строки 47–50

```
48 Записывает в Name значение name
48 Записывает в Desc значение desc
49 Записывает в Value значение 0
49 Записывает в Initialized значение false
```

<a id="sym-1914773"></a>

## llvm::Statistic::operator unsigned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 53 · function

```
llvm::Statistic::operator unsigned() const
```

Границы Ctags · строки 53–53

```
53 Возвращает Value
```

<a id="sym-1914774"></a>

## llvm::Statistic::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 56 · function

```
const Statistic & llvm::Statistic::operator =(unsigned Val)
```

Границы Ctags · строки 56–59

```
57 Записывает в Value значение Val
58 Возвращает init()
```

<a id="sym-1914775"></a>

## llvm::Statistic::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 61 · function

```
const Statistic & llvm::Statistic::operator ++()
```

Границы Ctags · строки 61–68

```
66 Вызывает sys::AtomicIncrement(&Value)
67 Возвращает init()
```

<a id="sym-1914776"></a>

## llvm::Statistic::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 70 · function

```
unsigned llvm::Statistic::operator ++(int)
```

AST · строки 70–75

```
71 Вызывает init()
72 Объявляет — unsigned OldValue = Value;
73 Вызывает sys::AtomicIncrement(&Value)
74 Возвращает OldValue
```

<a id="sym-1914777"></a>

## llvm::Statistic::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 77 · function

```
const Statistic & llvm::Statistic::operator --()
```

Границы Ctags · строки 77–80

```
78 Вызывает sys::AtomicDecrement(&Value)
79 Возвращает init()
```

<a id="sym-1914778"></a>

## llvm::Statistic::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 82 · function

```
unsigned llvm::Statistic::operator --(int)
```

AST · строки 82–87

```
83 Вызывает init()
84 Объявляет — unsigned OldValue = Value;
85 Вызывает sys::AtomicDecrement(&Value)
86 Возвращает OldValue
```

<a id="sym-1914779"></a>

## llvm::Statistic::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 89 · function

```
const Statistic & llvm::Statistic::operator +=(const unsigned & V)
```

Границы Ctags · строки 89–93

```
90 Если (!V)
90   Возвращает *this
91 Вызывает sys::AtomicAdd(&Value, V)
92 Возвращает init()
```

<a id="sym-1914780"></a>

## llvm::Statistic::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 95 · function

```
const Statistic & llvm::Statistic::operator -=(const unsigned & V)
```

Границы Ctags · строки 95–99

```
96 Если (!V)
96   Возвращает *this
97 Вызывает sys::AtomicAdd(&Value, -V)
98 Возвращает init()
```

<a id="sym-1914781"></a>

## llvm::Statistic::operator *=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 101 · function

```
const Statistic & llvm::Statistic::operator *=(const unsigned & V)
```

Границы Ctags · строки 101–104

```
102 Вызывает sys::AtomicMul(&Value, V)
103 Возвращает init()
```

<a id="sym-1914782"></a>

## llvm::Statistic::operator /=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 106 · function

```
const Statistic & llvm::Statistic::operator /=(const unsigned & V)
```

Границы Ctags · строки 106–109

```
107 Вызывает sys::AtomicDiv(&Value, V)
108 Возвращает init()
```

<a id="sym-1914783"></a>

## llvm::Statistic::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 113 · function

```
const Statistic & llvm::Statistic::operator =(unsigned Val)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 113–115

```
114 Возвращает *this
```

<a id="sym-1914784"></a>

## llvm::Statistic::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 117 · function

```
const Statistic & llvm::Statistic::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 117–119

```
118 Возвращает *this
```

<a id="sym-1914785"></a>

## llvm::Statistic::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 121 · function

```
unsigned llvm::Statistic::operator ++(int)
```

AST · строки 121–123

```
122 Возвращает 0
```

<a id="sym-1914786"></a>

## llvm::Statistic::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 125 · function

```
const Statistic & llvm::Statistic::operator --()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 125–127

```
126 Возвращает *this
```

<a id="sym-1914787"></a>

## llvm::Statistic::operator --

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 129 · function

```
unsigned llvm::Statistic::operator --(int)
```

AST · строки 129–131

```
130 Возвращает 0
```

<a id="sym-1914788"></a>

## llvm::Statistic::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 133 · function

```
const Statistic & llvm::Statistic::operator +=(const unsigned & V)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 133–135

```
134 Возвращает *this
```

<a id="sym-1914789"></a>

## llvm::Statistic::operator -=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 137 · function

```
const Statistic & llvm::Statistic::operator -=(const unsigned & V)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 137–139

```
138 Возвращает *this
```

<a id="sym-1914790"></a>

## llvm::Statistic::operator *=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 141 · function

```
const Statistic & llvm::Statistic::operator *=(const unsigned & V)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 141–143

```
142 Возвращает *this
```

<a id="sym-1914791"></a>

## llvm::Statistic::operator /=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 145 · function

```
const Statistic & llvm::Statistic::operator /=(const unsigned & V)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 145–147

```
146 Возвращает *this
```

<a id="sym-1914792"></a>

## llvm::Statistic::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 152 · function

```
Statistic & llvm::Statistic::init()
```

Границы Ctags · строки 152–158

```
153 Объявляет — bool tmp = Initialized;
154 Вызывает sys::MemoryFence()
155 Если (!tmp)
155   Вызывает RegisterStatistic()
156 Вызывает TsanHappensAfter(this)
157 Возвращает *this
```

<a id="sym-1914793"></a>

## llvm::Statistic::RegisterStatistic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 159 · prototype

```
void llvm::Statistic::RegisterStatistic()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 155](symbols-1915.md#sym-1914792)

<a id="sym-1914794"></a>

## llvm::EnableStatistics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 168 · prototype

```
void llvm::EnableStatistics()
```

Комментарий исходника

```
\brief Enable the collection and printing of statistics.
```

<a id="sym-1914795"></a>

## llvm::AreStatisticsEnabled

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 171 · prototype

```
bool llvm::AreStatisticsEnabled()
```

Комментарий исходника

```
\brief Check if statistics are enabled.
```

<a id="sym-1914796"></a>

## llvm::PrintStatistics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 174 · prototype

```
void llvm::PrintStatistics()
```

Комментарий исходника

```
\brief Print statistics to the file returned by CreateInfoOutputFile().
```

<a id="sym-1914797"></a>

## llvm::PrintStatistics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Statistic.h, строка 177 · prototype

```
void llvm::PrintStatistics(raw_ostream & OS)
```

Комментарий исходника

```
\brief Print statistics to the given output stream.
```

<a id="sym-1914798"></a>

## llvm::hexdigit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 26 · function

```
char llvm::hexdigit(unsigned X,bool LowerCase=false)
```

AST · строки 26–29

```
27 Объявляет — const char HexChar = LowerCase ? 'a' : 'A';
28 Возвращает X < 10 ? '0' + X : HexChar + X - 10
```

<a id="sym-1914799"></a>

## llvm::toStringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 32 · function

```
StringRef llvm::toStringRef(bool B)
```

Возвращает результат StringRef с аргументами B ? "true" : "false". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–34

```
33 Возвращает StringRef(B ? "true" : "false")
```

<a id="sym-1914800"></a>

## llvm::hexDigitValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 40 · function

```
unsigned llvm::hexDigitValue(char C)
```

AST · строки 40–45

```
41 Если (C >= '0' && C <= '9')
41   Возвращает C-'0'
42 Если (C >= 'a' && C <= 'f')
42   Возвращает C-'a'+10U
43 Если (C >= 'A' && C <= 'F')
43   Возвращает C-'A'+10U
44 Возвращает -1U
```

<a id="sym-1914801"></a>

## llvm::utohex_buffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 56 · function

```
char * llvm::utohex_buffer(IntTy X,char * BufferEnd,bool LowerCase=false)
```

AST · строки 56–72

```
57 Объявляет — char *BufPtr = BufferEnd;
58 Записывает в *--BufPtr значение 0
59 Если (X == 0)
60   Операция — #pragma prefast(suppress: 22102, "buffer for BufferEnd always has room for one char")
61   Записывает в *--BufPtr значение '0'
62   Возвращает BufPtr
65 Цикл с условием — while (X)
66   Объявляет — unsigned char Mod = static_cast<unsigned char>(X) & 15;
67   Операция — #pragma prefast(suppress: 22103, "X runs down to zero before end of buffer depending on type - cannot express for template in SAL")
68   Записывает в *--BufPtr значение hexdigit(Mod, LowerCase)
69   Обновляет X операцией >>= с 4
71 Возвращает BufPtr
```

<a id="sym-1914802"></a>

## llvm::utohexstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 74 · function

```
std::string llvm::utohexstr(uint64_t X,bool LowerCase=false)
```

AST · строки 74–77

```
75 Объявляет — char Buffer[17];
76 Возвращает utohex_buffer(X, Buffer+17, LowerCase)
```

<a id="sym-1914803"></a>

## llvm::utostr_32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 79 · function

```
std::string llvm::utostr_32(uint32_t X,bool isNeg=false)
```

AST · строки 79–94

```
80 Объявляет — char Buffer[11];
81 Объявляет — char *BufPtr = Buffer+11;
83 Если (X == 0)
83   Записывает в *--BufPtr значение '0'
85 Цикл с условием — while (X)
86   Операция — #pragma prefast(suppress: 22102, "X runs down to zero before end of buffer")
87   Записывает в *--BufPtr значение '0' + char(X % 10)
88   Обновляет X операцией /= с 10
91 Если (isNeg)
91   Записывает в *--BufPtr значение '-'
93 Возвращает std::string(BufPtr, Buffer+11)
```

<a id="sym-1914804"></a>

## llvm::utostr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 96 · function

```
std::string llvm::utostr(uint64_t X,bool isNeg=false)
```

AST · строки 96–110

```
97 Объявляет — char Buffer[21];
98 Объявляет — char *BufPtr = Buffer+21;
100 Если (X == 0)
100   Записывает в *--BufPtr значение '0'
102 Цикл с условием — while (X)
103   Операция — #pragma prefast(suppress: 22102, "X runs down to zero before end of buffer")
104   Записывает в *--BufPtr значение '0' + char(X % 10)
105   Обновляет X операцией /= с 10
108 Если (isNeg)
108   Записывает в *--BufPtr значение '-'
109 Возвращает std::string(BufPtr, Buffer+21)
```

<a id="sym-1914805"></a>

## llvm::itostr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 113 · function

```
std::string llvm::itostr(int64_t X)
```

AST · строки 113–118

```
114 Если (X < 0)
115   Возвращает utostr(static_cast<uint64_t>(-X), true)
116 Иначе
117   Возвращает utostr(static_cast<uint64_t>(X))
```

<a id="sym-1914806"></a>

## llvm::StrInStrNoCase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 123 · prototype

```
StringRef::size_type llvm::StrInStrNoCase(StringRef s1,StringRef s2)
```

Комментарий исходника

```
StrInStrNoCase - Portable version of strcasestr.  Locates the first
occurrence of string 's1' in string 's2', ignoring case.  Returns
the offset of s2 in s1 or npos if s2 cannot be found.
```

<a id="sym-1914807"></a>

## llvm::getToken

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 131 · prototype

```
std::pair<StringRef,StringRef> llvm::getToken(StringRef Source,StringRef Delimiters=" \t\n\v\f\r")
```

Комментарий исходника

```
getToken - This function extracts one token from source, ignoring any
leading characters that appear in the Delimiters string, and ending the
token at any of the characters that appear in the Delimiters string.  If
there are no tokens in the source string, an empty string is returned.
The function returns a pair containing the extracted token and the
remaining tail string.
```

<a id="sym-1914808"></a>

## llvm::SplitString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 136 · prototype

```
void llvm::SplitString(StringRef Source,SmallVectorImpl<StringRef> & OutFragments,StringRef Delimiters=" \t\n\v\f\r")
```

Комментарий исходника

```
SplitString - Split up the specified string according to the specified
delimiters, appending the result fragments to the output list.
```

<a id="sym-1914809"></a>

## llvm::HashString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 147 · function

```
unsigned llvm::HashString(StringRef Str,unsigned Result=0)
```

AST · строки 147–151

```
148 Цикл — for (StringRef::size_type i = 0, e = Str.size(); i != e; ++i)
149   Записывает в Result значение Result * 33 + (unsigned char)Str[i]
150 Возвращает Result
```

<a id="sym-1914810"></a>

## llvm::getOrdinalSuffix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 154 · function

```
StringRef llvm::getOrdinalSuffix(unsigned Val)
```

AST · строки 154–170

```
157 Выбор ветви — switch (Val % 100)
158   Ветка 11
159   Ветка 12
160   Ветка 13
161     Возвращает "th"
162   Ветка default
163     Выбор ветви — switch (Val % 10)
164       Ветка 1
164         Возвращает "st"
165       Ветка 2
165         Возвращает "nd"
166       Ветка 3
166         Возвращает "rd"
167       Ветка default
167         Возвращает "th"
```

<a id="sym-1914811"></a>

## llvm::join_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 173 · function

```
std::string llvm::join_impl(IteratorT Begin,IteratorT End,StringRef Separator,std::input_iterator_tag)
```

AST · строки 173–185

```
175 Объявляет — std::string S;
176 Если (Begin == End)
177   Возвращает S
179 Обновляет S операцией += с (*Begin)
180 Цикл с условием — while (++Begin != End)
181   Обновляет S операцией += с Separator
182   Обновляет S операцией += с (*Begin)
184 Возвращает S
```

<a id="sym-1914812"></a>

## llvm::join_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 188 · function

```
std::string llvm::join_impl(IteratorT Begin,IteratorT End,StringRef Separator,std::forward_iterator_tag)
```

AST · строки 188–204

```
190 Объявляет — std::string S;
191 Если (Begin == End)
192   Возвращает S
194 Объявляет — size_t Len = (std::distance(Begin, End) - 1) * Separator.size();
195 Цикл — for (IteratorT I = Begin; I != End; ++I)
196   Обновляет Len операцией += с (*Begin).size()
197 Вызывает S.reserve(Len)
198 Обновляет S операцией += с (*Begin)
199 Цикл с условием — while (++Begin != End)
200   Обновляет S операцией += с Separator
201   Обновляет S операцией += с (*Begin)
203 Возвращает S
```

<a id="sym-1914813"></a>

## llvm::join

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringExtras.h, строка 209 · function

```
std::string llvm::join(IteratorT Begin,IteratorT End,StringRef Separator)
```

AST · строки 209–212

```
210 Операция — typedef typename std::iterator_traits<IteratorT>::iterator_category tag;
211 Возвращает join_impl(Begin, End, Separator, tag())
```

<a id="sym-1914814"></a>

## llvm::StringMapEntryBase::StringMapEntryBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 34 · function

```
llvm::StringMapEntryBase::StringMapEntryBase(unsigned Len)
```

AST · строки 34–34

```
34 Инициализирует — : StrLen(Len)
34 Пустое тело функции.
```

<a id="sym-1914815"></a>

## llvm::StringMapEntryBase::getKeyLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 36 · function

```
unsigned llvm::StringMapEntryBase::getKeyLength() const
```

AST · строки 36–36

```
36 Возвращает StrLen
```

<a id="sym-1914816"></a>

## llvm::StringMapImpl::StringMapImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 52 · function

```
llvm::StringMapImpl::StringMapImpl(unsigned itemSize)
```

AST · строки 52–55

```
53 Инициализирует — : TheTable(nullptr), // Initialize the map with zero buckets to allocation. NumBuckets(0), NumItems(0), NumTombstones(0), ItemSize(itemSize)
55 Пустое тело функции.
```

<a id="sym-1914817"></a>

## llvm::StringMapImpl::StringMapImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 56 · function

```
llvm::StringMapImpl::StringMapImpl(StringMapImpl && RHS)
```

AST · строки 56–64

```
57 Инициализирует — : TheTable(RHS.TheTable), NumBuckets(RHS.NumBuckets), NumItems(RHS.NumItems), NumTombstones(RHS.NumTombstones), ItemSize(RHS.ItemSize)
60 Записывает в RHS.TheTable значение nullptr
61 Записывает в RHS.NumBuckets значение 0
62 Записывает в RHS.NumItems значение 0
63 Записывает в RHS.NumTombstones значение 0
```

<a id="sym-1914818"></a>

## llvm::StringMapImpl::StringMapImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 66 · prototype

```
llvm::StringMapImpl::StringMapImpl(unsigned InitSize,unsigned ItemSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914819"></a>

## llvm::StringMapImpl::RehashTable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 67 · prototype

```
unsigned llvm::StringMapImpl::RehashTable(unsigned BucketNo=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914820"></a>

## llvm::StringMapImpl::LookupBucketFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 74 · prototype

```
unsigned llvm::StringMapImpl::LookupBucketFor(StringRef Key)
```

Комментарий исходника

```
LookupBucketFor - Look up the bucket that the specified string should end
up in.  If it already exists as a key in the map, the Item pointer for the
specified bucket will be non-null.  Otherwise, it will be null.  In either
case, the FullHashValue field of the bucket will be set to the hash value
of the string.
```

<a id="sym-1914821"></a>

## llvm::StringMapImpl::FindKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 79 · prototype

```
int llvm::StringMapImpl::FindKey(StringRef Key) const
```

Комментарий исходника

```
FindKey - Look up the bucket that contains the specified key. If it exists
in the map, return the bucket number of the key.  Otherwise return -1.
This does not modify the map.
```

<a id="sym-1914822"></a>

## llvm::StringMapImpl::RemoveKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 83 · prototype

```
void llvm::StringMapImpl::RemoveKey(StringMapEntryBase * V)
```

Комментарий исходника

```
RemoveKey - Remove the specified StringMapEntry from the table, but do not
delete it.  This aborts if the value isn't in the table.
```

<a id="sym-1914823"></a>

## llvm::StringMapImpl::RemoveKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 87 · prototype

```
StringMapEntryBase * llvm::StringMapImpl::RemoveKey(StringRef Key)
```

Комментарий исходника

```
RemoveKey - Remove the StringMapEntry for the specified key from the
table, returning it.  If the key is not in the table, this returns null.
```

<a id="sym-1914824"></a>

## llvm::StringMapImpl::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 89 · prototype

```
void llvm::StringMapImpl::init(unsigned Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914825"></a>

## llvm::StringMapImpl::getTombstoneVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 91 · function

```
StringMapEntryBase * llvm::StringMapImpl::getTombstoneVal()
```

AST · строки 91–93

```
92 Возвращает (StringMapEntryBase*)-1
```

<a id="sym-1914826"></a>

## llvm::StringMapImpl::getNumBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 95 · function

```
unsigned llvm::StringMapImpl::getNumBuckets() const
```

AST · строки 95–95

```
95 Возвращает NumBuckets
```

<a id="sym-1914827"></a>

## llvm::StringMapImpl::getNumItems

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 96 · function

```
unsigned llvm::StringMapImpl::getNumItems() const
```

AST · строки 96–96

```
96 Возвращает NumItems
```

<a id="sym-1914828"></a>

## llvm::StringMapImpl::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 98 · function

```
bool llvm::StringMapImpl::empty() const
```

Результат определяет оператор == для левого операнда NumItems и правого операнда 0.

AST · строки 98–98

```
98 Возвращает NumItems == 0
```

<a id="sym-1914829"></a>

## llvm::StringMapImpl::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 99 · function

```
unsigned llvm::StringMapImpl::size() const
```

AST · строки 99–99

```
99 Возвращает NumItems
```

<a id="sym-1914830"></a>

## llvm::StringMapImpl::swap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 101 · function

```
void llvm::StringMapImpl::swap(StringMapImpl & Other)
```

AST · строки 101–106

```
102 Вызывает std::swap(TheTable, Other.TheTable)
103 Вызывает std::swap(NumBuckets, Other.NumBuckets)
104 Вызывает std::swap(NumItems, Other.NumItems)
105 Вызывает std::swap(NumTombstones, Other.NumTombstones)
```

<a id="sym-1914831"></a>

## llvm::StringMapEntry::StringMapEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 114 · prototype

```
llvm::StringMapEntry::StringMapEntry(StringMapEntry & E)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1914832"></a>

## llvm::StringMapEntry::StringMapEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 118 · function

```
llvm::StringMapEntry::StringMapEntry(unsigned strLen)
```

AST · строки 118–119

```
119 Инициализирует — : StringMapEntryBase(strLen), second()
119 Пустое тело функции.
```

<a id="sym-1914833"></a>

## llvm::StringMapEntry::StringMapEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 121 · function

```
llvm::StringMapEntry::StringMapEntry(unsigned strLen,InitTy && V)
```

AST · строки 121–122

```
122 Инициализирует — : StringMapEntryBase(strLen), second(std::forward<InitTy>(V))
122 Пустое тело функции.
```

<a id="sym-1914834"></a>

## llvm::StringMapEntry::getKey

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 124 · function

```
StringRef llvm::StringMapEntry::getKey() const
```

AST · строки 124–126

```
125 Возвращает StringRef(getKeyData(), getKeyLength())
```

<a id="sym-1914835"></a>

## llvm::StringMapEntry::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 128 · function

```
const ValueTy & llvm::StringMapEntry::getValue() const
```

Границы Ctags · строки 128–128

```
128 Возвращает second
```

<a id="sym-1914836"></a>

## llvm::StringMapEntry::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 129 · function

```
ValueTy & llvm::StringMapEntry::getValue()
```

Границы Ctags · строки 129–129

```
129 Возвращает second
```

<a id="sym-1914837"></a>

## llvm::StringMapEntry::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 131 · function

```
void llvm::StringMapEntry::setValue(const ValueTy & V)
```

Выполняет присваивание second из V. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–131

```
131 Записывает в second значение V
```

<a id="sym-1914838"></a>

## llvm::StringMapEntry::getKeyData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 136 · function

```
const char * llvm::StringMapEntry::getKeyData() const
```

AST · строки 136–136

```
136 Возвращает reinterpret_cast<const char*>(this+1)
```

<a id="sym-1914839"></a>

## llvm::StringMapEntry::first

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 138 · function

```
StringRef llvm::StringMapEntry::first() const
```

AST · строки 138–138

```
138 Возвращает StringRef(getKeyData(), getKeyLength())
```

<a id="sym-1914840"></a>

## llvm::StringMapEntry::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 143 · function

```
StringMapEntry * llvm::StringMapEntry::Create(StringRef Key,AllocatorTy & Allocator,InitType && InitVal)
```

AST · строки 143–165

```
145 Объявляет — unsigned KeyLength = Key.size();
149 Объявляет — unsigned AllocSize = static_cast<unsigned>(sizeof(StringMapEntry))+ KeyLength+1;
151 Объявляет — unsigned Alignment = alignOf<StringMapEntry>();
153 Объявляет — StringMapEntry *NewItem = static_cast<StringMapEntry*>(Allocator.Allocate(AllocSize,Alignment));
157 Операция — new (NewItem) StringMapEntry(KeyLength, std::forward<InitType>(InitVal))
160 Объявляет — char *StrBuffer = const_cast<char*>(NewItem->getKeyData());
161 Если (KeyLength > 0)
162   Вызывает memcpy(StrBuffer, Key.data(), KeyLength)
163 Записывает в StrBuffer[KeyLength] значение 0
164 Возвращает NewItem
```

<a id="sym-1914841"></a>

## llvm::StringMapEntry::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 168 · function

```
StringMapEntry * llvm::StringMapEntry::Create(StringRef Key,AllocatorTy & Allocator)
```

AST · строки 168–170

```
169 Возвращает Create(Key, Allocator, ValueTy())
```

<a id="sym-1914842"></a>

## llvm::StringMapEntry::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 174 · function

```
StringMapEntry * llvm::StringMapEntry::Create(StringRef Key,InitType && InitVal)
```

AST · строки 174–177

```
175 Объявляет — MallocAllocator A;
176 Возвращает Create(Key, A, std::forward<InitType>(InitVal))
```

<a id="sym-1914843"></a>

## llvm::StringMapEntry::Create

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 179 · function

```
StringMapEntry * llvm::StringMapEntry::Create(StringRef Key)
```

AST · строки 179–181

```
180 Возвращает Create(Key, ValueTy())
```

<a id="sym-1914844"></a>

## llvm::StringMapEntry::GetStringMapEntryFromKeyData

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 185 · function

```
StringMapEntry & llvm::StringMapEntry::GetStringMapEntryFromKeyData(const char * KeyData)
```

Границы Ctags · строки 185–188

```
186 Объявляет — char *Ptr = const_cast<char*>(KeyData) - sizeof(StringMapEntry<ValueTy>);
187 Возвращает *reinterpret_cast<StringMapEntry*>(Ptr)
```

<a id="sym-1914845"></a>

## llvm::StringMapEntry::Destroy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 193 · function

```
void llvm::StringMapEntry::Destroy(AllocatorTy & Allocator)
```

AST · строки 193–199

```
195 Объявляет — unsigned AllocSize = static_cast<unsigned>(sizeof(StringMapEntry)) + getKeyLength() + 1;
197 Вызывает this->~StringMapEntry()
198 Вызывает Allocator.Deallocate(static_cast<void *>(this), AllocSize)
```

<a id="sym-1914846"></a>

## llvm::StringMapEntry::Destroy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 202 · function

```
void llvm::StringMapEntry::Destroy()
```

AST · строки 202–205

```
203 Объявляет — MallocAllocator A;
204 Вызывает Destroy(A)
```

<a id="sym-1914847"></a>

## llvm::StringMap::StringMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 219 · function

```
llvm::StringMap::StringMap()
```

AST · строки 219–219

```
219 Инициализирует — : StringMapImpl(static_cast<unsigned>(sizeof(MapEntryTy)))
219 Пустое тело функции.
```

<a id="sym-1914848"></a>

## llvm::StringMap::StringMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 220 · function

```
llvm::StringMap::StringMap(unsigned InitialSize)
```

AST · строки 220–221

```
221 Инициализирует — : StringMapImpl(InitialSize, static_cast<unsigned>(sizeof(MapEntryTy)))
221 Пустое тело функции.
```

<a id="sym-1914849"></a>

## llvm::StringMap::StringMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 223 · function

```
llvm::StringMap::StringMap(AllocatorTy A)
```

AST · строки 223–224

```
224 Инициализирует — : StringMapImpl(static_cast<unsigned>(sizeof(MapEntryTy))), Allocator(A)
224 Пустое тело функции.
```

<a id="sym-1914850"></a>

## llvm::StringMap::StringMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 226 · function

```
llvm::StringMap::StringMap(unsigned InitialSize,AllocatorTy A)
```

AST · строки 226–228

```
227 Инициализирует — : StringMapImpl(InitialSize, static_cast<unsigned>(sizeof(MapEntryTy))), Allocator(A)
228 Пустое тело функции.
```

<a id="sym-1914851"></a>

## llvm::StringMap::StringMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 230 · function

```
llvm::StringMap::StringMap(StringMap && RHS)
```

AST · строки 230–231

```
231 Инициализирует — : StringMapImpl(std::move(RHS)), Allocator(std::move(RHS.Allocator))
231 Пустое тело функции.
```

<a id="sym-1914852"></a>

## llvm::StringMap::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 233 · function

```
StringMap & llvm::StringMap::operator =(StringMap RHS)
```

Границы Ctags · строки 233–237

```
234 Вызывает StringMapImpl::swap(RHS)
235 Вызывает std::swap(Allocator, RHS.Allocator)
236 Возвращает *this
```

<a id="sym-1914853"></a>

## llvm::StringMap::getAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 241 · function

```
AllocatorTy & llvm::StringMap::getAllocator()
```

Границы Ctags · строки 241–241

```
241 Возвращает Allocator
```

<a id="sym-1914854"></a>

## llvm::StringMap::getAllocator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 242 · function

```
const AllocatorTy & llvm::StringMap::getAllocator() const
```

Границы Ctags · строки 242–242

```
242 Возвращает Allocator
```

<a id="sym-1914855"></a>

## llvm::StringMap::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 252 · function

```
iterator llvm::StringMap::begin()
```

Возвращает результат iterator с аргументами TheTable, NumBuckets == 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–254

```
253 Возвращает iterator(TheTable, NumBuckets == 0)
```

<a id="sym-1914856"></a>

## llvm::StringMap::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 255 · function

```
iterator llvm::StringMap::end()
```

Возвращает результат iterator с аргументами TheTable+NumBuckets, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–257

```
256 Возвращает iterator(TheTable+NumBuckets, true)
```

<a id="sym-1914857"></a>

## llvm::StringMap::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 258 · function

```
const_iterator llvm::StringMap::begin() const
```

Возвращает результат const_iterator с аргументами TheTable, NumBuckets == 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–260

```
259 Возвращает const_iterator(TheTable, NumBuckets == 0)
```

<a id="sym-1914858"></a>

## llvm::StringMap::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 261 · function

```
const_iterator llvm::StringMap::end() const
```

Возвращает результат const_iterator с аргументами TheTable+NumBuckets, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–263

```
262 Возвращает const_iterator(TheTable+NumBuckets, true)
```

<a id="sym-1914859"></a>

## llvm::StringMap::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 265 · function

```
iterator llvm::StringMap::find(StringRef Key)
```

AST · строки 265–269

```
266 Объявляет — int Bucket = FindKey(Key);
267 Если (Bucket == -1)
267   Возвращает end()
268 Возвращает iterator(TheTable+Bucket, true)
```

<a id="sym-1914860"></a>

## llvm::StringMap::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 271 · function

```
const_iterator llvm::StringMap::find(StringRef Key) const
```

AST · строки 271–275

```
272 Объявляет — int Bucket = FindKey(Key);
273 Если (Bucket == -1)
273   Возвращает end()
274 Возвращает const_iterator(TheTable+Bucket, true)
```

<a id="sym-1914861"></a>

## llvm::StringMap::lookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 279 · function

```
ValueTy llvm::StringMap::lookup(StringRef Key) const
```

AST · строки 279–284

```
280 Объявляет — const_iterator it = find(Key);
281 Если (it != end())
282   Возвращает it->second
283 Возвращает ValueTy()
```

<a id="sym-1914862"></a>

## llvm::StringMap::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 286 · function

```
ValueTy & llvm::StringMap::operator [](StringRef Key)
```

Границы Ctags · строки 286–288

```
287 Возвращает insert(std::make_pair(Key, ValueTy())).first->second
```

<a id="sym-1914863"></a>

## llvm::StringMap::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 291 · function

```
size_type llvm::StringMap::count(StringRef Key) const
```

AST · строки 291–293

```
292 Возвращает find(Key) == end() ? 0 : 1
```

<a id="sym-1914864"></a>

## llvm::StringMap::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 298 · function

```
bool llvm::StringMap::insert(MapEntryTy * KeyValue)
```

AST · строки 298–312

```
299 Объявляет — unsigned BucketNo = LookupBucketFor(KeyValue->getKey());
300 Объявляет — StringMapEntryBase *&Bucket = TheTable[BucketNo];
301 Если (Bucket && Bucket != getTombstoneVal())
302   Возвращает false
304 Если (Bucket == getTombstoneVal())
305   Операция — --NumTombstones
306 Записывает в Bucket значение KeyValue
307 Операция — ++NumItems
308 Вызывает assert(NumItems + NumTombstones <= NumBuckets)
310 Вызывает RehashTable()
311 Возвращает true
```

<a id="sym-1914865"></a>

## llvm::StringMap::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 318 · function

```
std::pair<iterator,bool> llvm::StringMap::insert(std::pair<StringRef,ValueTy> KV)
```

AST · строки 318–334

```
319 Объявляет — unsigned BucketNo = LookupBucketFor(KV.first);
320 Объявляет — StringMapEntryBase *&Bucket = TheTable[BucketNo];
321 Если (Bucket && Bucket != getTombstoneVal())
322   Возвращает std::make_pair(iterator(TheTable + BucketNo, false), false)
325 Если (Bucket == getTombstoneVal())
326   Операция — --NumTombstones
327 Записывает в Bucket значение MapEntryTy::Create(KV.first, Allocator, std::move(KV.second))
329 Операция — ++NumItems
330 Вызывает assert(NumItems + NumTombstones <= NumBuckets)
332 Записывает в BucketNo значение RehashTable(BucketNo)
333 Возвращает std::make_pair(iterator(TheTable + BucketNo, false), true)
```

<a id="sym-1914866"></a>

## llvm::StringMap::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 337 · function

```
void llvm::StringMap::clear()
```

AST · строки 337–352

```
338 Если (empty())
338   Завершает вызов без значения
342 Цикл — for (unsigned I = 0, E = NumBuckets; I != E; ++I)
343   Объявляет — StringMapEntryBase *&Bucket = TheTable[I];
344   Если (Bucket && Bucket != getTombstoneVal())
345     Вызывает static_cast<MapEntryTy*>(Bucket)->Destroy(Allocator)
347   Записывает в Bucket значение nullptr
350 Записывает в NumItems значение 0
351 Записывает в NumTombstones значение 0
```

<a id="sym-1914867"></a>

## llvm::StringMap::remove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 356 · function

```
void llvm::StringMap::remove(MapEntryTy * KeyValue)
```

Передаёт управление RemoveKey с аргументами KeyValue. Сам вызов записан как отдельная инструкция.

AST · строки 356–358

```
357 Вызывает RemoveKey(KeyValue)
```

<a id="sym-1914868"></a>

## llvm::StringMap::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 360 · function

```
void llvm::StringMap::erase(iterator I)
```

AST · строки 360–364

```
361 Объявляет — MapEntryTy &V = *I;
362 Вызывает remove(&V)
363 Вызывает V.Destroy(Allocator)
```

<a id="sym-1914869"></a>

## llvm::StringMap::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 366 · function

```
bool llvm::StringMap::erase(StringRef Key)
```

AST · строки 366–371

```
367 Объявляет — iterator I = find(Key);
368 Если (I == end())
368   Возвращает false
369 Вызывает erase(I)
370 Возвращает true
```

<a id="sym-1914870"></a>

## llvm::StringMap::~StringMap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 373 · function

```
llvm::StringMap::~StringMap()
```

AST · строки 373–386

```
377 Если (!empty())
378   Цикл — for (unsigned I = 0, E = NumBuckets; I != E; ++I)
379     Объявляет — StringMapEntryBase *Bucket = TheTable[I];
380     Если (Bucket && Bucket != getTombstoneVal())
381       Вызывает static_cast<MapEntryTy*>(Bucket)->Destroy(Allocator)
385 Вызывает ::operator delete(TheTable)
```

<a id="sym-1914871"></a>

## llvm::StringMapConstIterator::StringMapConstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 397 · function

```
llvm::StringMapConstIterator::StringMapConstIterator()
```

AST · строки 397–397

```
397 Инициализирует — : Ptr(nullptr)
397 Пустое тело функции.
```

<a id="sym-1914872"></a>

## llvm::StringMapConstIterator::StringMapConstIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 399 · function

```
llvm::StringMapConstIterator::StringMapConstIterator(StringMapEntryBase ** Bucket,bool NoAdvance=false)
```

AST · строки 399–403

```
401 Инициализирует — : Ptr(Bucket)
402 Если (!NoAdvance)
402   Вызывает AdvancePastEmptyBuckets()
```

<a id="sym-1914873"></a>

## llvm::StringMapConstIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 405 · function

```
const value_type & llvm::StringMapConstIterator::operator *() const
```

Границы Ctags · строки 405–407

```
406 Возвращает *static_cast<StringMapEntry<ValueTy>*>(*Ptr)
```

<a id="sym-1914874"></a>

## llvm::StringMapConstIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 408 · function

```
const value_type * llvm::StringMapConstIterator::operator ->() const
```

AST · строки 408–410

```
409 Возвращает static_cast<StringMapEntry<ValueTy>*>(*Ptr)
```

<a id="sym-1914875"></a>

## llvm::StringMapConstIterator::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 412 · function

```
bool llvm::StringMapConstIterator::operator ==(const StringMapConstIterator & RHS) const
```

Результат определяет оператор == для левого операнда Ptr и правого операнда RHS.Ptr.

AST · строки 412–414

```
413 Возвращает Ptr == RHS.Ptr
```

<a id="sym-1914876"></a>

## llvm::StringMapConstIterator::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 415 · function

```
bool llvm::StringMapConstIterator::operator !=(const StringMapConstIterator & RHS) const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда RHS.Ptr.

AST · строки 415–417

```
416 Возвращает Ptr != RHS.Ptr
```

<a id="sym-1914877"></a>

## llvm::StringMapConstIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 419 · function

```
StringMapConstIterator & llvm::StringMapConstIterator::operator ++()
```

Границы Ctags · строки 419–423

```
420 Операция — ++Ptr
421 Вызывает AdvancePastEmptyBuckets()
422 Возвращает *this
```

<a id="sym-1914878"></a>

## llvm::StringMapConstIterator::operator ++

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 424 · function

```
StringMapConstIterator llvm::StringMapConstIterator::operator ++(int)
```

AST · строки 424–426

```
425 Объявляет — StringMapConstIterator tmp = *this;
425 Операция — ++*this
425 Возвращает tmp
```

<a id="sym-1914879"></a>

## llvm::StringMapConstIterator::AdvancePastEmptyBuckets

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 429 · function

```
void llvm::StringMapConstIterator::AdvancePastEmptyBuckets()
```

AST · строки 429–432

```
430 Цикл с условием — while (*Ptr == nullptr || *Ptr == StringMapImpl::getTombstoneVal())
431   Операция — ++Ptr
```

<a id="sym-1914880"></a>

## llvm::StringMapIterator::StringMapIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 438 · function

```
llvm::StringMapIterator::StringMapIterator()
```

AST · строки 438–438

```
438 Пустое тело функции.
```

<a id="sym-1914881"></a>

## llvm::StringMapIterator::StringMapIterator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 439 · function

```
llvm::StringMapIterator::StringMapIterator(StringMapEntryBase ** Bucket,bool NoAdvance=false)
```

AST · строки 439–442

```
441 Инициализирует — : StringMapConstIterator<ValueTy>(Bucket, NoAdvance)
441 Пустое тело функции.
```

<a id="sym-1914882"></a>

## llvm::StringMapIterator::operator *

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 443 · function

```
StringMapEntry<ValueTy> & llvm::StringMapIterator::operator *() const
```

Границы Ctags · строки 443–445

```
444 Возвращает *static_cast<StringMapEntry<ValueTy>*>(*this->Ptr)
```

<a id="sym-1914883"></a>

## llvm::StringMapIterator::operator ->

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringMap.h, строка 446 · function

```
StringMapEntry<ValueTy> * llvm::StringMapIterator::operator ->() const
```

AST · строки 446–448

```
447 Возвращает static_cast<StringMapEntry<ValueTy>*>(*this->Ptr)
```

<a id="sym-1914884"></a>

## llvm::getAsUnsignedInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 28 · prototype

```
bool llvm::getAsUnsignedInteger(StringRef Str,unsigned Radix,unsigned long long & Result)
```

Комментарий исходника

```
Helper functions for StringRef::getAsInteger.
```

<a id="sym-1914885"></a>

## llvm::getAsSignedInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 31 · prototype

```
bool llvm::getAsSignedInteger(StringRef Str,unsigned Radix,long long & Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914886"></a>

## llvm::StringRef::compareMemory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 56 · function

```
int llvm::StringRef::compareMemory(const char * Lhs,const char * Rhs,size_t Length)
```

AST · строки 56–59

```
57 Если (Length == 0)
57   Возвращает 0
58 Возвращает ::memcmp(Lhs,Rhs,Length)
```

<a id="sym-1914887"></a>

## llvm::StringRef::StringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 66 · function

```
llvm::StringRef::StringRef()
```

AST · строки 66–66

```
66 Инициализирует — : Data(nullptr), Length(0)
66 Пустое тело функции.
```

<a id="sym-1914888"></a>

## llvm::StringRef::StringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 67 · prototype

```
llvm::StringRef::StringRef(std::nullptr_t)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1914889"></a>

## llvm::StringRef::StringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 70 · function

```
llvm::StringRef::StringRef(const char * Str)
```

AST · строки 70–74

```
71 Инициализирует — : Data(Str)
72 Вызывает assert(Str && "StringRef cannot be built from a NULL argument")
73 Записывает в Length значение ::strlen(Str)
```

<a id="sym-1914890"></a>

## llvm::StringRef::StringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 77 · function

```
llvm::StringRef::StringRef(const char * data,size_t length)
```

AST · строки 77–81

```
78 Инициализирует — : Data(data), Length(length)
79 Вызывает assert((data || length == 0) && "StringRef cannot be built from a NULL argument with non-null length")
```

<a id="sym-1914891"></a>

## llvm::StringRef::StringRef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 84 · function

```
llvm::StringRef::StringRef(const std::string & Str)
```

AST · строки 84–85

```
85 Инициализирует — : Data(Str.data()), Length(Str.length())
85 Пустое тело функции.
```

<a id="sym-1914892"></a>

## llvm::StringRef::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 91 · function

```
iterator llvm::StringRef::begin() const
```

AST · строки 91–91

```
91 Возвращает Data
```

<a id="sym-1914893"></a>

## llvm::StringRef::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 93 · function

```
iterator llvm::StringRef::end() const
```

AST · строки 93–93

```
93 Возвращает Data + Length
```

<a id="sym-1914894"></a>

## llvm::StringRef::bytes_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 95 · function

```
const unsigned char * llvm::StringRef::bytes_begin() const
```

AST · строки 95–97

```
96 Возвращает reinterpret_cast<const unsigned char *>(begin())
```

<a id="sym-1914895"></a>

## llvm::StringRef::bytes_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 98 · function

```
const unsigned char * llvm::StringRef::bytes_end() const
```

AST · строки 98–100

```
99 Возвращает reinterpret_cast<const unsigned char *>(end())
```

<a id="sym-1914896"></a>

## llvm::StringRef::data

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 108 · function

```
const char * llvm::StringRef::data() const
```

AST · строки 108–108

```
108 Возвращает Data
```

<a id="sym-1914897"></a>

## llvm::StringRef::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 111 · function

```
bool llvm::StringRef::empty() const
```

Результат определяет оператор == для левого операнда Length и правого операнда 0.

AST · строки 111–111

```
111 Возвращает Length == 0
```

<a id="sym-1914898"></a>

## llvm::StringRef::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 114 · function

```
size_t llvm::StringRef::size() const
```

AST · строки 114–114

```
114 Возвращает Length
```

<a id="sym-1914899"></a>

## llvm::StringRef::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 117 · function

```
char llvm::StringRef::front() const
```

AST · строки 117–120

```
118 Вызывает assert(!empty())
119 Возвращает Data[0]
```

<a id="sym-1914900"></a>

## llvm::StringRef::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 123 · function

```
char llvm::StringRef::back() const
```

AST · строки 123–126

```
124 Вызывает assert(!empty())
125 Возвращает Data[Length-1]
```

<a id="sym-1914901"></a>

## llvm::StringRef::copy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 129 · function

```
StringRef llvm::StringRef::copy(Allocator & A) const
```

AST · строки 129–133

```
130 Объявляет — char *S = A.template Allocate<char>(Length);
131 Вызывает std::copy(begin(), end(), S)
132 Возвращает StringRef(S, Length)
```

<a id="sym-1914902"></a>

## llvm::StringRef::equals

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 137 · function

```
bool llvm::StringRef::equals(StringRef RHS) const
```

AST · строки 137–140

```
138 Возвращает (Length == RHS.Length && compareMemory(Data, RHS.Data, RHS.Length) == 0)
```

<a id="sym-1914903"></a>

## llvm::StringRef::equals_lower

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 143 · function

```
bool llvm::StringRef::equals_lower(StringRef RHS) const
```

AST · строки 143–145

```
144 Возвращает Length == RHS.Length && compare_lower(RHS) == 0
```

<a id="sym-1914904"></a>

## llvm::StringRef::compare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 149 · function

```
int llvm::StringRef::compare(StringRef RHS) const
```

AST · строки 149–158

```
151 Если (int Res = compareMemory(Data, RHS.Data, std::min(Length, RHS.Length)))
152   Возвращает Res < 0 ? -1 : 1
155 Если (Length == RHS.Length)
156   Возвращает 0
157 Возвращает Length < RHS.Length ? -1 : 1
```

<a id="sym-1914905"></a>

## llvm::StringRef::compare_lower

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 161 · prototype

```
int llvm::StringRef::compare_lower(StringRef RHS) const
```

Комментарий исходника

```
compare_lower - Compare two strings, ignoring case.
```

<a id="sym-1914906"></a>

## llvm::StringRef::compare_numeric

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 165 · prototype

```
int llvm::StringRef::compare_numeric(StringRef RHS) const
```

Комментарий исходника

```
compare_numeric - Compare two strings, treating sequences of digits as
numbers.
```

<a id="sym-1914907"></a>

## llvm::StringRef::edit_distance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 185 · prototype

```
unsigned llvm::StringRef::edit_distance(StringRef Other,bool AllowReplacements=true,unsigned MaxEditDistance=0) const
```

Комментарий исходника

```
\brief Determine the edit distance between this string and another
string.

\param Other the string to compare this string against.

\param AllowReplacements whether to allow character
replacements (change one character into another) as a single
operation, rather than as two operations (an insertion and a
removal).

\param MaxEditDistance If non-zero, the maximum edit distance that
this routine is allowed to compute. If the edit distance will exceed
that maximum, returns \c MaxEditDistance+1.

\returns the minimum number of character insertions, removals,
or (if \p AllowReplacements is \c true) replacements needed to
transform one of the given strings into the other. If zero,
the strings are identical.
```

<a id="sym-1914908"></a>

## llvm::StringRef::str

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 189 · function

```
std::string llvm::StringRef::str() const
```

AST · строки 189–192

```
190 Если (!Data)
190   Возвращает std::string()
191 Возвращает std::string(Data, Length)
```

<a id="sym-1914909"></a>

## llvm::StringRef::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 198 · function

```
char llvm::StringRef::operator [](size_t Index) const
```

AST · строки 198–201

```
199 Вызывает assert(Index < Length && "Invalid index!")
200 Возвращает Data[Index]
```

<a id="sym-1914910"></a>

## llvm::StringRef::operator std::string

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 207 · function

```
llvm::StringRef::operator std::string() const
```

Возвращает результат str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 207–209

```
208 Возвращает str()
```

<a id="sym-1914911"></a>

## llvm::StringRef::startswith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 216 · function

```
bool llvm::StringRef::startswith(StringRef Prefix) const
```

AST · строки 216–219

```
217 Возвращает Length >= Prefix.Length && compareMemory(Data, Prefix.Data, Prefix.Length) == 0
```

<a id="sym-1914912"></a>

## llvm::StringRef::startswith_lower

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 222 · prototype

```
bool llvm::StringRef::startswith_lower(StringRef Prefix) const
```

Комментарий исходника

```
Check if this string starts with the given \p Prefix, ignoring case.
```

<a id="sym-1914913"></a>

## llvm::StringRef::endswith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 225 · function

```
bool llvm::StringRef::endswith(StringRef Suffix) const
```

AST · строки 225–228

```
226 Возвращает Length >= Suffix.Length && compareMemory(end() - Suffix.Length, Suffix.Data, Suffix.Length) == 0
```

<a id="sym-1914914"></a>

## llvm::StringRef::endswith_lower

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 231 · prototype

```
bool llvm::StringRef::endswith_lower(StringRef Suffix) const
```

Комментарий исходника

```
Check if this string ends with the given \p Suffix, ignoring case.
```

<a id="sym-1914915"></a>

## llvm::StringRef::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 241 · function

```
size_t llvm::StringRef::find(char C,size_t From=0) const
```

AST · строки 241–249

```
242 Объявляет — size_t FindBegin = std::min(From, Length);
243 Если (FindBegin < Length)
245   Если (const void *P = ::memchr(Data + FindBegin, C, Length - FindBegin))
246     Возвращает static_cast<const char *>(P) - Data
248 Возвращает npos
```

<a id="sym-1914916"></a>

## llvm::StringRef::find

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 255 · prototype

```
size_t llvm::StringRef::find(StringRef Str,size_t From=0) const
```

Комментарий исходника

```
Search for the first string \p Str in the string.

\returns The index of the first occurrence of \p Str, or npos if not
found.
```

<a id="sym-1914917"></a>

## llvm::StringRef::rfind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 261 · function

```
size_t llvm::StringRef::rfind(char C,size_t From=npos) const
```

AST · строки 261–270

```
262 Записывает в From значение std::min(From, Length)
263 Объявляет — size_t i = From;
264 Цикл с условием — while (i != 0)
265   Операция — --i
266   Если (Data[i] == C)
267     Возвращает i
269 Возвращает npos
```

<a id="sym-1914918"></a>

## llvm::StringRef::rfind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 276 · prototype

```
size_t llvm::StringRef::rfind(StringRef Str) const
```

Комментарий исходника

```
Search for the last string \p Str in the string.

\returns The index of the last occurrence of \p Str, or npos if not
found.
```

<a id="sym-1914919"></a>

## llvm::StringRef::find_first_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 280 · function

```
size_t llvm::StringRef::find_first_of(char C,size_t From=0) const
```

Возвращает результат find с аргументами C, From. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–282

```
281 Возвращает find(C, From)
```

<a id="sym-1914920"></a>

## llvm::StringRef::find_first_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 288 · prototype

```
size_t llvm::StringRef::find_first_of(StringRef Chars,size_t From=0) const
```

Комментарий исходника

```
Find the first character in the string that is in \p Chars, or npos if
not found.

Complexity: O(size() + Chars.size())
```

<a id="sym-1914921"></a>

## llvm::StringRef::find_first_not_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 292 · prototype

```
size_t llvm::StringRef::find_first_not_of(char C,size_t From=0) const
```

Комментарий исходника

```
Find the first character in the string that is not \p C or npos if not
found.
```

<a id="sym-1914922"></a>

## llvm::StringRef::find_first_not_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 298 · prototype

```
size_t llvm::StringRef::find_first_not_of(StringRef Chars,size_t From=0) const
```

Комментарий исходника

```
Find the first character in the string that is not in the string
\p Chars, or npos if not found.

Complexity: O(size() + Chars.size())
```

<a id="sym-1914923"></a>

## llvm::StringRef::find_last_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 302 · function

```
size_t llvm::StringRef::find_last_of(char C,size_t From=npos) const
```

Возвращает результат rfind с аргументами C, From. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–304

```
303 Возвращает rfind(C, From)
```

<a id="sym-1914924"></a>

## llvm::StringRef::find_last_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 310 · prototype

```
size_t llvm::StringRef::find_last_of(StringRef Chars,size_t From=npos) const
```

Комментарий исходника

```
Find the last character in the string that is in \p C, or npos if not
found.

Complexity: O(size() + Chars.size())
```

<a id="sym-1914925"></a>

## llvm::StringRef::find_last_not_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 314 · prototype

```
size_t llvm::StringRef::find_last_not_of(char C,size_t From=npos) const
```

Комментарий исходника

```
Find the last character in the string that is not \p C, or npos if not
found.
```

<a id="sym-1914926"></a>

## llvm::StringRef::find_last_not_of

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 320 · prototype

```
size_t llvm::StringRef::find_last_not_of(StringRef Chars,size_t From=npos) const
```

Комментарий исходника

```
Find the last character in the string that is not in \p Chars, or
npos if not found.

Complexity: O(size() + Chars.size())
```

<a id="sym-1914927"></a>

## llvm::StringRef::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 327 · function

```
size_t llvm::StringRef::count(char C) const
```

AST · строки 327–333

```
328 Объявляет — size_t Count = 0;
329 Цикл — for (size_t i = 0, e = Length; i != e; ++i)
330   Если (Data[i] == C)
331     Операция — ++Count
332 Возвращает Count
```

<a id="sym-1914928"></a>

## llvm::StringRef::count

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 337 · prototype

```
size_t llvm::StringRef::count(StringRef Str) const
```

Комментарий исходника

```
Return the number of non-overlapped occurrences of \p Str in
the string.
```

<a id="sym-1914929"></a>

## llvm::StringRef::getAsInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 348 · function

```
std::enable_if<std::numeric_limits<T>::is_signed,bool>::type llvm::StringRef::getAsInteger(unsigned Radix,T & Result) const
```

AST · строки 348–355

```
349 Объявляет — long long LLVal;
350 Если (getAsSignedInteger(*this, Radix, LLVal) || static_cast<T>(LLVal) != LLVal)
352   Возвращает true
353 Записывает в Result значение LLVal
354 Возвращает false
```

<a id="sym-1914930"></a>

## llvm::StringRef::getAsInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 359 · function

```
std::enable_if<!std::numeric_limits<T>::is_signed,bool>::type llvm::StringRef::getAsInteger(unsigned Radix,T & Result) const
```

AST · строки 359–369

```
360 Объявляет — unsigned long long ULLVal;
364 Если (getAsUnsignedInteger(*this, Radix, ULLVal) || static_cast<unsigned long long>(static_cast<T>(ULLVal)) != ULLVal)
366   Возвращает true
367 Записывает в Result значение ULLVal
368 Возвращает false
```

<a id="sym-1914931"></a>

## llvm::StringRef::getAsInteger

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 381 · prototype

```
bool llvm::StringRef::getAsInteger(unsigned Radix,APInt & Result) const
```

Комментарий исходника

```
Parse the current string as an integer of the specified \p Radix, or of
an autosensed radix if the \p Radix given is 0.  The current value in
\p Result is discarded, and the storage is changed to be wide enough to
store the parsed integer.

\returns true if the string does not solely consist of a valid
non-empty number in the appropriate base.

APInt::fromString is superficially similar but assumes the
string is well-formed in the given radix.
```

<a id="sym-1914932"></a>

## llvm::StringRef::lower

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 388 · prototype

```
std::string llvm::StringRef::lower() const
```

Комментарий исходника

```
Convert the given ASCII string to lowercase.
```

<a id="sym-1914933"></a>

## llvm::StringRef::upper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 391 · prototype

```
std::string llvm::StringRef::upper() const
```

Комментарий исходника

```
Convert the given ASCII string to uppercase.
```

<a id="sym-1914934"></a>

## llvm::StringRef::substr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 406 · function

```
StringRef llvm::StringRef::substr(size_t Start,size_t N=npos) const
```

AST · строки 406–409

```
407 Записывает в Start значение std::min(Start, Length)
408 Возвращает StringRef(Data + Start, std::min(N, Length - Start))
```

<a id="sym-1914935"></a>

## llvm::StringRef::drop_front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 413 · function

```
StringRef llvm::StringRef::drop_front(size_t N=1) const
```

AST · строки 413–416

```
414 Вызывает assert(size() >= N && "Dropping more elements than exist")
415 Возвращает substr(N)
```

<a id="sym-1914936"></a>

## llvm::StringRef::drop_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 420 · function

```
StringRef llvm::StringRef::drop_back(size_t N=1) const
```

AST · строки 420–423

```
421 Вызывает assert(size() >= N && "Dropping more elements than exist")
422 Возвращает substr(0, size()-N)
```

<a id="sym-1914937"></a>

## llvm::StringRef::slice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 435 · function

```
StringRef llvm::StringRef::slice(size_t Start,size_t End) const
```

AST · строки 435–439

```
436 Записывает в Start значение std::min(Start, Length)
437 Записывает в End значение std::min(std::max(Start, End), Length)
438 Возвращает StringRef(Data + Start, End - Start)
```

<a id="sym-1914938"></a>

## llvm::StringRef::split

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 451 · function

```
std::pair<StringRef,StringRef> llvm::StringRef::split(char Separator) const
```

AST · строки 451–456

```
452 Объявляет — size_t Idx = find(Separator);
453 Если (Idx == npos)
454   Возвращает std::make_pair(*this, StringRef())
455 Возвращает std::make_pair(slice(0, Idx), slice(Idx+1, npos))
```

<a id="sym-1914939"></a>

## llvm::StringRef::split

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 468 · function

```
std::pair<StringRef,StringRef> llvm::StringRef::split(StringRef Separator) const
```

AST · строки 468–473

```
469 Объявляет — size_t Idx = find(Separator);
470 Если (Idx == npos)
471   Возвращает std::make_pair(*this, StringRef())
472 Возвращает std::make_pair(slice(0, Idx), slice(Idx + Separator.size(), npos))
```

<a id="sym-1914940"></a>

## llvm::StringRef::split

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 489 · prototype

```
void llvm::StringRef::split(SmallVectorImpl<StringRef> & A,StringRef Separator,int MaxSplit=-1,bool KeepEmpty=true) const
```

Комментарий исходника

```
Split into substrings around the occurrences of a separator string.

Each substring is stored in \p A. If \p MaxSplit is >= 0, at most
\p MaxSplit splits are done and consequently <= \p MaxSplit
elements are added to A.
If \p KeepEmpty is false, empty strings are not added to \p A. They
still count when considering \p MaxSplit
An useful invariant is that
Separator.join(A) == *this if MaxSplit == -1 and KeepEmpty == true

\param A - Where to put the substrings.
\param Separator - The string to split on.
\param MaxSplit - The maximum number of times the string is split.
\param KeepEmpty - True if empty substring should be added.
```

<a id="sym-1914941"></a>

## llvm::StringRef::rsplit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 503 · function

```
std::pair<StringRef,StringRef> llvm::StringRef::rsplit(char Separator) const
```

AST · строки 503–508

```
504 Объявляет — size_t Idx = rfind(Separator);
505 Если (Idx == npos)
506   Возвращает std::make_pair(*this, StringRef())
507 Возвращает std::make_pair(slice(0, Idx), slice(Idx+1, npos))
```

<a id="sym-1914942"></a>

## llvm::StringRef::ltrim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 512 · function

```
StringRef llvm::StringRef::ltrim(StringRef Chars=" \t\n\v\f\r") const
```

AST · строки 512–514

```
513 Возвращает drop_front(std::min(Length, find_first_not_of(Chars)))
```

<a id="sym-1914943"></a>

## llvm::StringRef::rtrim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 518 · function

```
StringRef llvm::StringRef::rtrim(StringRef Chars=" \t\n\v\f\r") const
```

AST · строки 518–520

```
519 Возвращает drop_back(Length - std::min(Length, find_last_not_of(Chars) + 1))
```

<a id="sym-1914944"></a>

## llvm::StringRef::trim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 524 · function

```
StringRef llvm::StringRef::trim(StringRef Chars=" \t\n\v\f\r") const
```

AST · строки 524–526

```
525 Возвращает ltrim(Chars).rtrim(Chars)
```

<a id="sym-1914945"></a>

## llvm::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 534 · function

```
bool llvm::operator ==(StringRef LHS,StringRef RHS)
```

Возвращает результат LHS.equals с аргументами RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–536

```
535 Возвращает LHS.equals(RHS)
```

<a id="sym-1914946"></a>

## llvm::operator !=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 538 · function

```
bool llvm::operator !=(StringRef LHS,StringRef RHS)
```

AST · строки 538–540

```
539 Возвращает !(LHS == RHS)
```

<a id="sym-1914947"></a>

## llvm::operator <

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 542 · function

```
bool llvm::operator <(StringRef LHS,StringRef RHS)
```

AST · строки 542–544

```
543 Возвращает LHS.compare(RHS) == -1
```

<a id="sym-1914948"></a>

## llvm::operator <=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 546 · function

```
bool llvm::operator <=(StringRef LHS,StringRef RHS)
```

AST · строки 546–548

```
547 Возвращает LHS.compare(RHS) != 1
```

<a id="sym-1914949"></a>

## llvm::operator >

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 550 · function

```
bool llvm::operator >(StringRef LHS,StringRef RHS)
```

AST · строки 550–552

```
551 Возвращает LHS.compare(RHS) == 1
```

<a id="sym-1914950"></a>

## llvm::operator >=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 554 · function

```
bool llvm::operator >=(StringRef LHS,StringRef RHS)
```

AST · строки 554–556

```
555 Возвращает LHS.compare(RHS) != -1
```

<a id="sym-1914951"></a>

## llvm::operator +=

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 558 · function

```
std::string & llvm::operator +=(std::string & buffer,StringRef string)
```

Границы Ctags · строки 558–560

```
559 Возвращает buffer.append(string.data(), string.size())
```

<a id="sym-1914952"></a>

## llvm::hash_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringRef.h, строка 565 · prototype

```
hash_code llvm::hash_value(StringRef S)
```

Комментарий исходника

```
\brief Compute a hash_code for a StringRef.
```

<a id="sym-1914953"></a>

## llvm::StringSet::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringSet.h, строка 27 · function

```
std::pair<typename base::iterator,bool> llvm::StringSet::insert(StringRef Key)
```

AST · строки 27–30

```
28 Вызывает assert(!Key.empty())
29 Возвращает base::insert(std::make_pair(Key, '\0'))
```

<a id="sym-1914954"></a>

## llvm::StringSwitch::StringSwitch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringSwitch.h, строка 52 · function

```
llvm::StringSwitch::StringSwitch(StringRef S)
```

AST · строки 52–53

```
53 Инициализирует — : Str(S), Result(nullptr)
53 Пустое тело функции.
```

<a id="sym-1914955"></a>

## llvm::StringSwitch::Case

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringSwitch.h, строка 56 · function

```
StringSwitch & llvm::StringSwitch::Case(const char (& S)[N],const T & Value)
```

Границы Ctags · строки 56–63

```
57 Если (!Result && N-1 == Str.size() && (std::memcmp(S, Str.data(), N-1) == 0))
59   Записывает в Result значение &Value
62 Возвращает *this
```

<a id="sym-1914956"></a>

## llvm::StringSwitch::EndsWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringSwitch.h, строка 66 · function

```
StringSwitch & llvm::StringSwitch::EndsWith(const char (& S)[N],const T & Value)
```

Границы Ctags · строки 66–73

```
67 Если (!Result && Str.size() >= N-1 && std::memcmp(S, Str.data() + Str.size() + 1 - N, N-1) == 0)
69   Записывает в Result значение &Value
72 Возвращает *this
```

<a id="sym-1914957"></a>

## llvm::StringSwitch::StartsWith

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringSwitch.h, строка 76 · function

```
StringSwitch & llvm::StringSwitch::StartsWith(const char (& S)[N],const T & Value)
```

Границы Ctags · строки 76–83

```
77 Если (!Result && Str.size() >= N-1 && std::memcmp(S, Str.data(), N-1) == 0)
79   Записывает в Result значение &Value
82 Возвращает *this
```

<a id="sym-1914958"></a>

## llvm::StringSwitch::Cases

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringSwitch.h, строка 86 · function

```
StringSwitch & llvm::StringSwitch::Cases(const char (& S0)[N0],const char (& S1)[N1],const T & Value)
```

Границы Ctags · строки 86–89

```
88 Возвращает Case(S0, Value).Case(S1, Value)
```

<a id="sym-1914959"></a>

## llvm::StringSwitch::Cases

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringSwitch.h, строка 92 · function

```
StringSwitch & llvm::StringSwitch::Cases(const char (& S0)[N0],const char (& S1)[N1],const char (& S2)[N2],const T & Value)
```

Границы Ctags · строки 92–95

```
94 Возвращает Case(S0, Value).Case(S1, Value).Case(S2, Value)
```

<a id="sym-1914960"></a>

## llvm::StringSwitch::Cases

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringSwitch.h, строка 98 · function

```
StringSwitch & llvm::StringSwitch::Cases(const char (& S0)[N0],const char (& S1)[N1],const char (& S2)[N2],const char (& S3)[N3],const T & Value)
```

Границы Ctags · строки 98–102

```
101 Возвращает Case(S0, Value).Case(S1, Value).Case(S2, Value).Case(S3, Value)
```

<a id="sym-1914961"></a>

## llvm::StringSwitch::Cases

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringSwitch.h, строка 105 · function

```
StringSwitch & llvm::StringSwitch::Cases(const char (& S0)[N0],const char (& S1)[N1],const char (& S2)[N2],const char (& S3)[N3],const char (& S4)[N4],const T & Value)
```

Границы Ctags · строки 105–110

```
108 Возвращает Case(S0, Value).Case(S1, Value).Case(S2, Value).Case(S3, Value) .Case(S4, Value)
```

<a id="sym-1914962"></a>

## llvm::StringSwitch::Default

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringSwitch.h, строка 112 · function

```
R llvm::StringSwitch::Default(const T & Value) const
```

AST · строки 112–117

```
113 Если (Result)
114   Возвращает *Result
116 Возвращает Value
```

<a id="sym-1914963"></a>

## llvm::StringSwitch::operator R

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/StringSwitch.h, строка 119 · function

```
llvm::StringSwitch::operator R() const
```

Границы Ctags · строки 119–122

```
120 Вызывает assert(Result && "Fell off the end of a string-switch")
121 Возвращает *Result
```

<a id="sym-1914964"></a>

## llvm::TinyPtrVector::TinyPtrVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 36 · function

```
llvm::TinyPtrVector::TinyPtrVector()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1914965"></a>

## llvm::TinyPtrVector::~TinyPtrVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 37 · function

```
llvm::TinyPtrVector::~TinyPtrVector()
```

AST · строки 37–40

```
38 Если (VecTy *V = Val.template dyn_cast<VecTy*>())
39   Операция — delete V
```

<a id="sym-1914966"></a>

## llvm::TinyPtrVector::TinyPtrVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 42 · function

```
llvm::TinyPtrVector::TinyPtrVector(const TinyPtrVector & RHS)
```

AST · строки 42–45

```
42 Инициализирует — : Val(RHS.Val)
43 Если (VecTy *V = Val.template dyn_cast<VecTy*>())
44   Записывает в Val значение new VecTy(*V)
```

<a id="sym-1914967"></a>

## llvm::TinyPtrVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 46 · function

```
TinyPtrVector & llvm::TinyPtrVector::operator =(const TinyPtrVector & RHS)
```

Границы Ctags · строки 46–72

```
47 Если (this == &RHS)
48   Возвращает *this
49 Если (RHS.empty())
50   Вызывает this->clear()
51   Возвращает *this
56 Если (Val.template is<EltTy>())
57   Если (RHS.size() == 1)
58     Записывает в Val значение RHS.front()
59   Иначе
60     Записывает в Val значение new VecTy(*RHS.Val.template get<VecTy*>())
61   Возвращает *this
65 Если (RHS.Val.template is<EltTy>())
66   Вызывает Val.template get<VecTy*>()->clear()
67   Вызывает Val.template get<VecTy*>()->push_back(RHS.front())
68 Иначе
69   Записывает в *Val.template get<VecTy*>() значение *RHS.Val.template get<VecTy*>()
71 Возвращает *this
```

<a id="sym-1914968"></a>

## llvm::TinyPtrVector::TinyPtrVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 74 · function

```
llvm::TinyPtrVector::TinyPtrVector(TinyPtrVector && RHS)
```

AST · строки 74–76

```
74 Инициализирует — : Val(RHS.Val)
75 Записывает в RHS.Val значение (EltTy)nullptr
```

<a id="sym-1914969"></a>

## llvm::TinyPtrVector::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 77 · function

```
TinyPtrVector & llvm::TinyPtrVector::operator =(TinyPtrVector && RHS)
```

Границы Ctags · строки 77–100

```
78 Если (this == &RHS)
79   Возвращает *this
80 Если (RHS.empty())
81   Вызывает this->clear()
82   Возвращает *this
88 Если (VecTy *V = Val.template dyn_cast<VecTy*>())
89   Если (RHS.Val.template is<EltTy>())
90     Вызывает V->clear()
91     Вызывает V->push_back(RHS.front())
92     Возвращает *this
94   Операция — delete V
97 Записывает в Val значение RHS.Val
98 Записывает в RHS.Val значение (EltTy)nullptr
99 Возвращает *this
```

<a id="sym-1914970"></a>

## llvm::TinyPtrVector::TinyPtrVector

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 106 · function

```
llvm::TinyPtrVector::TinyPtrVector(ArrayRef<EltTy> Elts)
```

AST · строки 106–108

```
107 Инициализирует — : Val(Elts.size() == 1 ? PtrUnion(Elts[0]) : PtrUnion(new VecTy(Elts.begin(), Elts.end())))
108 Пустое тело функции.
```

<a id="sym-1914971"></a>

## llvm::TinyPtrVector::operator ArrayRef<EltTy>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 111 · function

```
llvm::TinyPtrVector::operator ArrayRef<EltTy>() const
```

Границы Ctags · строки 111–117

```
112 Если (Val.isNull())
113   Возвращает None
114 Если (Val.template is<EltTy>())
115   Возвращает *Val.getAddrOfPtr1()
116 Возвращает *Val.template get<VecTy*>()
```

<a id="sym-1914972"></a>

## llvm::TinyPtrVector::operator MutableArrayRef<EltTy>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 120 · function

```
llvm::TinyPtrVector::operator MutableArrayRef<EltTy>()
```

Границы Ctags · строки 120–126

```
121 Если (Val.isNull())
122   Возвращает None
123 Если (Val.template is<EltTy>())
124   Возвращает *Val.getAddrOfPtr1()
125 Возвращает *Val.template get<VecTy*>()
```

<a id="sym-1914973"></a>

## llvm::TinyPtrVector::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 128 · function

```
bool llvm::TinyPtrVector::empty() const
```

AST · строки 128–135

```
131 Если (Val.isNull())
131   Возвращает true
132 Если (VecTy *Vec = Val.template dyn_cast<VecTy*>())
133   Возвращает Vec->empty()
134 Возвращает false
```

<a id="sym-1914974"></a>

## llvm::TinyPtrVector::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 137 · function

```
unsigned llvm::TinyPtrVector::size() const
```

AST · строки 137–143

```
138 Если (empty())
139   Возвращает 0
140 Если (Val.template is<EltTy>())
141   Возвращает 1
142 Возвращает Val.template get<VecTy*>()->size()
```

<a id="sym-1914975"></a>

## llvm::TinyPtrVector::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 148 · function

```
iterator llvm::TinyPtrVector::begin()
```

AST · строки 148–154

```
149 Если (Val.template is<EltTy>())
150   Возвращает Val.getAddrOfPtr1()
152 Возвращает Val.template get<VecTy *>()->begin()
```

<a id="sym-1914976"></a>

## llvm::TinyPtrVector::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 155 · function

```
iterator llvm::TinyPtrVector::end()
```

AST · строки 155–160

```
156 Если (Val.template is<EltTy>())
157   Возвращает begin() + (Val.isNull() ? 0 : 1)
159 Возвращает Val.template get<VecTy *>()->end()
```

<a id="sym-1914977"></a>

## llvm::TinyPtrVector::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 162 · function

```
const_iterator llvm::TinyPtrVector::begin() const
```

AST · строки 162–164

```
163 Возвращает (const_iterator)const_cast<TinyPtrVector*>(this)->begin()
```

<a id="sym-1914978"></a>

## llvm::TinyPtrVector::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 166 · function

```
const_iterator llvm::TinyPtrVector::end() const
```

AST · строки 166–168

```
167 Возвращает (const_iterator)const_cast<TinyPtrVector*>(this)->end()
```

<a id="sym-1914979"></a>

## llvm::TinyPtrVector::operator []

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 170 · function

```
EltTy llvm::TinyPtrVector::operator [](unsigned i) const
```

AST · строки 170–180

```
171 Вызывает assert(!Val.isNull() && "can't index into an empty vector")
172 Если (EltTy V = Val.template dyn_cast<EltTy>())
173   Вызывает assert(i == 0 && "tinyvector index out of range")
174   Возвращает V
177 Вызывает assert(i < Val.template get<VecTy*>()->size() && "tinyvector index out of range")
179 Возвращает (*Val.template get<VecTy*>())[i]
```

<a id="sym-1914980"></a>

## llvm::TinyPtrVector::front

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 182 · function

```
EltTy llvm::TinyPtrVector::front() const
```

AST · строки 182–187

```
183 Вызывает assert(!empty() && "vector empty")
184 Если (EltTy V = Val.template dyn_cast<EltTy>())
185   Возвращает V
186 Возвращает Val.template get<VecTy*>()->front()
```

<a id="sym-1914981"></a>

## llvm::TinyPtrVector::back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 189 · function

```
EltTy llvm::TinyPtrVector::back() const
```

AST · строки 189–194

```
190 Вызывает assert(!empty() && "vector empty")
191 Если (EltTy V = Val.template dyn_cast<EltTy>())
192   Возвращает V
193 Возвращает Val.template get<VecTy*>()->back()
```

<a id="sym-1914982"></a>

## llvm::TinyPtrVector::push_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 196 · function

```
void llvm::TinyPtrVector::push_back(EltTy NewVal)
```

AST · строки 196–213

```
197 Вызывает assert(NewVal && "Can't add a null value")
200 Если (Val.isNull())
201   Записывает в Val значение NewVal
202   Завершает вызов без значения
206 Если (EltTy V = Val.template dyn_cast<EltTy>())
207   Записывает в Val значение new VecTy()
208   Вызывает Val.template get<VecTy*>()->push_back(V)
212 Вызывает Val.template get<VecTy*>()->push_back(NewVal)
```

<a id="sym-1914983"></a>

## llvm::TinyPtrVector::pop_back

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 215 · function

```
void llvm::TinyPtrVector::pop_back()
```

AST · строки 215–221

```
217 Если (Val.template is<EltTy>())
218   Записывает в Val значение (EltTy)nullptr
219 Иначе
219   Если (VecTy *Vec = Val.template get<VecTy*>())
220     Вызывает Vec->pop_back()
```

<a id="sym-1914984"></a>

## llvm::TinyPtrVector::clear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 223 · function

```
void llvm::TinyPtrVector::clear()
```

AST · строки 223–232

```
225 Если (Val.template is<EltTy>())
226   Записывает в Val значение (EltTy)nullptr
227 Иначе
227   Если (VecTy *Vec = Val.template dyn_cast<VecTy*>())
229     Вызывает Vec->clear()
```

<a id="sym-1914985"></a>

## llvm::TinyPtrVector::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 234 · function

```
iterator llvm::TinyPtrVector::erase(iterator I)
```

AST · строки 234–248

```
235 Вызывает assert(I >= begin() && "Iterator to erase is out of bounds.")
236 Вызывает assert(I < end() && "Erasing at past-the-end iterator.")
239 Если (Val.template is<EltTy>())
240   Если (I == begin())
241     Записывает в Val значение (EltTy)nullptr
242 Иначе
242   Если (VecTy *Vec = Val.template dyn_cast<VecTy*>())
245     Возвращает Vec->erase(I)
247 Возвращает end()
```

<a id="sym-1914986"></a>

## llvm::TinyPtrVector::erase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 250 · function

```
iterator llvm::TinyPtrVector::erase(iterator S,iterator E)
```

AST · строки 250–262

```
251 Вызывает assert(S >= begin() && "Range to erase is out of bounds.")
252 Вызывает assert(S <= E && "Trying to erase invalid range.")
253 Вызывает assert(E <= end() && "Trying to erase past the end.")
255 Если (Val.template is<EltTy>())
256   Если (S == begin() && S != E)
257     Записывает в Val значение (EltTy)nullptr
258 Иначе
258   Если (VecTy *Vec = Val.template dyn_cast<VecTy*>())
259     Возвращает Vec->erase(S, E)
261 Возвращает end()
```

<a id="sym-1914987"></a>

## llvm::TinyPtrVector::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 264 · function

```
iterator llvm::TinyPtrVector::insert(iterator I,const EltTy & Elt)
```

AST · строки 264–280

```
265 Вызывает assert(I >= this->begin() && "Insertion iterator is out of bounds.")
266 Вызывает assert(I <= this->end() && "Inserting past the end of the vector.")
267 Если (I == end())
268   Вызывает push_back(Elt)
269   Возвращает std::prev(end())
271 Вызывает assert(!Val.isNull() && "Null value with non-end insert iterator.")
272 Если (EltTy V = Val.template dyn_cast<EltTy>())
273   Вызывает assert(I == begin())
274   Записывает в Val значение Elt
275   Вызывает push_back(V)
276   Возвращает begin()
279 Возвращает Val.template get<VecTy*>()->insert(I, Elt)
```

<a id="sym-1914988"></a>

## llvm::TinyPtrVector::insert

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/TinyPtrVector.h, строка 283 · function

```
iterator llvm::TinyPtrVector::insert(iterator I,ItTy From,ItTy To)
```

AST · строки 283–303

```
284 Вызывает assert(I >= this->begin() && "Insertion iterator is out of bounds.")
285 Вызывает assert(I <= this->end() && "Inserting past the end of the vector.")
286 Если (From == To)
287   Возвращает I
290 Объявляет — ptrdiff_t Offset = I - begin();
291 Если (Val.isNull())
292   Если (std::next(From) == To)
293     Записывает в Val значение *From
294     Возвращает begin()
297   Записывает в Val значение new VecTy()
298 Иначе
298   Если (EltTy V = Val.template dyn_cast<EltTy>())
299     Записывает в Val значение new VecTy()
300     Вызывает Val.template get<VecTy*>()->push_back(V)
302 Возвращает Val.template get<VecTy*>()->insert(begin() + Offset, From, To)
```

<a id="sym-1914989"></a>

## llvm::Triple::Triple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 216 · function

```
llvm::Triple::Triple()
```

AST · строки 216–216

```
216 Инициализирует — : Data(), Arch(), Vendor(), OS(), Environment(), ObjectFormat()
216 Пустое тело функции.
```

<a id="sym-1914990"></a>

## llvm::Triple::Triple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 218 · prototype

```
llvm::Triple::Triple(const Twine & Str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914991"></a>

## llvm::Triple::Triple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 219 · prototype

```
llvm::Triple::Triple(const Twine & ArchStr,const Twine & VendorStr,const Twine & OSStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914992"></a>

## llvm::Triple::Triple

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 220 · prototype

```
llvm::Triple::Triple(const Twine & ArchStr,const Twine & VendorStr,const Twine & OSStr,const Twine & EnvironmentStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1914993"></a>

## llvm::Triple::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 223 · function

```
bool llvm::Triple::operator ==(const Triple & Other) const
```

AST · строки 223–228

```
224 Возвращает Arch == Other.Arch && SubArch == Other.SubArch && Vendor == Other.Vendor && OS == Other.OS && Environment == Other.Environment && ObjectFormat == Other.ObjectFormat
```

<a id="sym-1914994"></a>

## llvm::Triple::normalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 238 · prototype

```
std::string llvm::Triple::normalize(StringRef Str)
```

Комментарий исходника

```
normalize - Turn an arbitrary machine specification into the canonical
triple form (or something sensible that the Triple class understands if
nothing better can reasonably be done).  In particular, it handles the
common case in which otherwise valid components are in the wrong order.
```

<a id="sym-1914995"></a>

## llvm::Triple::normalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 241 · function

```
std::string llvm::Triple::normalize() const
```

Возвращает результат normalize с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает normalize(Data)
```

<a id="sym-1914996"></a>

## llvm::Triple::getArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 248 · function

```
ArchType llvm::Triple::getArch() const
```

AST · строки 248–248

```
248 Возвращает Arch
```

<a id="sym-1914997"></a>

## llvm::Triple::getSubArch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 251 · function

```
SubArchType llvm::Triple::getSubArch() const
```

AST · строки 251–251

```
251 Возвращает SubArch
```

<a id="sym-1914998"></a>

## llvm::Triple::getVendor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 254 · function

```
VendorType llvm::Triple::getVendor() const
```

AST · строки 254–254

```
254 Возвращает Vendor
```

<a id="sym-1914999"></a>

## llvm::Triple::getOS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 257 · function

```
OSType llvm::Triple::getOS() const
```

AST · строки 257–257

```
257 Возвращает OS
```

<a id="sym-1915000"></a>

## llvm::Triple::hasEnvironment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/ADT/Triple.h, строка 261 · function

```
bool llvm::Triple::hasEnvironment() const
```

AST · строки 261–263

```
262 Возвращает getEnvironmentName() != ""
```

